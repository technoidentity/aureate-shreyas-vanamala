use sqlx::postgres::PgPoolOptions;

use std::time::Duration;

use axum::{
    Router,
    body::Body,
    extract::{Path, Query, State},
    http::{HeaderName, Request, StatusCode},
    response::Json,
    routing::{delete, get, patch, put},
};
use tower_http::{
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(serde::Deserialize)]
struct ProgrammerFilters {
    active: Option<bool>,
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "p6_api=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("failed to connect to PostgreSQL");

    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("database migrations failed");

    tracing::info!("database connection verified");

    let request_id_header = HeaderName::from_static("x-request-id");
    let state = AppState { pool: pool.clone() };

    let app = Router::new()
        .route("/health", get(health))
        .route("/hello/{name}", get(hello))
        .route("/programmers", get(list_programmers).post(create_programmer))
        .route("/programmers/{id}", get(get_programmer))
        .route("/programmers/{id}", patch(update_programmer))
        .route("/programmers/{id}", delete(deactivate_programmer))
        .route("/programmers/{id}", put(replace_programmer))
        .with_state(state)
        .layer(SetRequestIdLayer::new(request_id_header.clone(), MakeRequestUuid))
        .layer(PropagateRequestIdLayer::new(request_id_header.clone()))
        .layer(TraceLayer::new_for_http()
            .make_span_with(move |request: &Request<Body>| {
                let request_id = request.headers().get(&request_id_header).and_then(|v| v.to_str().ok()).unwrap_or("missing");
                tracing::info_span!("http_request", request_id, method = %request.method(), path = %request.uri().path())
            })
            .on_request(|request: &Request<Body>, _span: &tracing::Span| {
                tracing::info!(method = %request.method(), path = %request.uri().path(), "request started");
            })
            .on_response(|response: &axum::response::Response, latency: Duration, _span: &tracing::Span| {
                tracing::info!(status = response.status().as_u16(), duration_ms = latency.as_millis() as u64, "request completed");
            }));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("failed to bind server");
    tracing::info!(address = %listener.local_addr().unwrap(), "server started");
    axum::serve(listener, app).await.expect("server failed");
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn hello(Path(name): Path<String>) -> Json<GreetingResponse> {
    tracing::info!(name = %name, "greeting user");
    Json(GreetingResponse {
        message: format!("Hello, {name}!"),
    })
}

async fn list_programmers(
    State(state): State<AppState>,
    Query(filters): Query<ProgrammerFilters>,
) -> Result<Json<Vec<Programmer>>, (StatusCode, Json<ErrorResponse>)> {
    let programmers = sqlx::query_as::<_, Programmer>(
        "SELECT id, name, email, active FROM programmers ORDER BY id",
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|error| {
        tracing::error!(%error, "failed to list programmers");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "failed to list programmers",
            }),
        )
    })?;

    let filtered: Vec<Programmer> = programmers
        .iter()
        .filter(|programmer| {
            filters
                .active
                .map(|active| programmer.active == active)
                .unwrap_or(true)
        })
        .cloned()
        .collect();

    tracing::info!(count = filtered.len(), active = ?filters.active, "programmers listed");
    Ok(Json(filtered))
}

async fn get_programmer(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Programmer>, (StatusCode, Json<ErrorResponse>)> {
    match sqlx::query_as::<_, Programmer>(
        "SELECT id, name, email, active FROM programmers WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await
    {
        Ok(Some(programmer)) => {
            tracing::info!(programmer_id = id, "programmer retrieved");
            Ok(Json(programmer))
        }
        Ok(None) => Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "programmer not found",
            }),
        )),
        Err(error) => {
            tracing::error!(%error, "failed to retrieve programmer");
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "failed to retrieve programmer",
                }),
            ))
        }
    }
}

async fn update_programmer(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<UpdateProgrammer>,
) -> Result<Json<Programmer>, (StatusCode, Json<ErrorResponse>)> {
    let existing = sqlx::query_as::<_, Programmer>(
        "SELECT id, name, email, active FROM programmers WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await
    .map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse {
                error: "failed to retrieve programmer",
            }),
        )
    })?;
    let Some(existing) = existing else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "programmer not found",
            }),
        ));
    };

    let name = match input.name {
        Some(value) => {
            let value = value.trim().to_owned();
            if value.is_empty() {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(ErrorResponse {
                        error: "name must not be empty",
                    }),
                ));
            }
            value
        }
        None => existing.name,
    };
    let email = match input.email {
        Some(value) => {
            let value = value.trim().to_owned();
            if !value.contains('@') {
                return Err((
                    StatusCode::BAD_REQUEST,
                    Json(ErrorResponse {
                        error: "email must contain @",
                    }),
                ));
            }
            value
        }
        None => existing.email,
    };

    let programmer = sqlx::query_as::<_, Programmer>(
        "UPDATE programmers SET name = $1, email = $2 WHERE id = $3 RETURNING id, name, email, active",
    ).bind(name).bind(email).bind(id).fetch_one(&state.pool).await.map_err(|error| {
        tracing::error!(%error, "failed to update programmer");
        (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse { error: "failed to update programmer" }))
    })?;

    tracing::info!(programmer_id = id, "programmer updated");
    Ok(Json(programmer))
}

async fn deactivate_programmer(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let result = sqlx::query("UPDATE programmers SET active = false WHERE id = $1")
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(|error| {
            tracing::error!(%error, "failed to deactivate programmer");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ErrorResponse {
                    error: "failed to deactivate programmer",
                }),
            )
        })?;
    if result.rows_affected() == 0 {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "programmer not found",
            }),
        ));
    }
    tracing::info!(programmer_id = id, "programmer deactivated");
    Ok(StatusCode::NO_CONTENT)
}

async fn create_programmer(
    State(state): State<AppState>,
    Json(input): Json<CreateProgrammer>,
) -> Result<(StatusCode, Json<Programmer>), (StatusCode, Json<ErrorResponse>)> {
    let name = input.name.trim().to_owned();
    let email = input.email.trim().to_owned();
    if name.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "name must not be empty",
            }),
        ));
    }
    if !email.contains('@') {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "email must contain @",
            }),
        ));
    }

    let programmer = sqlx::query_as::<_, Programmer>(
        "INSERT INTO programmers (name, email, active) VALUES ($1, $2, true) RETURNING id, name, email, active",
    ).bind(name).bind(email).fetch_one(&state.pool).await.map_err(|error| {
        tracing::error!(%error, "failed to create programmer");
        (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse { error: "failed to create programmer" }))
    })?;

    tracing::info!(programmer_id = programmer.id, "programmer created");
    Ok((StatusCode::CREATED, Json(programmer)))
}

async fn replace_programmer(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(input): Json<CreateProgrammer>,
) -> Result<Json<Programmer>, (StatusCode, Json<ErrorResponse>)> {
    let name = input.name.trim().to_owned();
    let email = input.email.trim().to_owned();
    if name.is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "name must not be empty",
            }),
        ));
    }
    if !email.contains('@') {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "email must contain @",
            }),
        ));
    }

    let programmer = sqlx::query_as::<_, Programmer>(
        "UPDATE programmers SET name = $1, email = $2, active = true WHERE id = $3 RETURNING id, name, email, active",
    ).bind(name).bind(email).bind(id).fetch_optional(&state.pool).await.map_err(|error| {
        tracing::error!(%error, "failed to replace programmer");
        (StatusCode::INTERNAL_SERVER_ERROR, Json(ErrorResponse { error: "failed to replace programmer" }))
    })?;
    let Some(programmer) = programmer else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "programmer not found",
            }),
        ));
    };

    tracing::info!(programmer_id = id, "programmer replaced");
    Ok(Json(programmer))
}

#[derive(serde::Deserialize)]
struct CreateProgrammer {
    name: String,
    email: String,
}
#[derive(serde::Deserialize)]
struct UpdateProgrammer {
    name: Option<String>,
    email: Option<String>,
}
#[derive(serde::Serialize)]
struct HealthResponse {
    status: &'static str,
}
#[derive(serde::Serialize)]
struct GreetingResponse {
    message: String,
}
#[derive(serde::Serialize)]
struct ErrorResponse {
    error: &'static str,
}
#[derive(Clone)]
struct AppState {
    pool: sqlx::PgPool,
}
#[derive(serde::Serialize, sqlx::FromRow, Clone)]
struct Programmer {
    id: i64,
    name: String,
    email: String,
    active: bool,
}
