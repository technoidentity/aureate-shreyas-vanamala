use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    Router,
    body::Body,
    extract::{Path, Query, State},
    http::{HeaderName, Request, StatusCode},
    response::Json,
    routing::{delete, get, patch},
};
use tower_http::{
    request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(serde::Deserialize)]
struct ProgrammerFilters {
    active: Option<bool>,
    page: Option<usize>,
    per_page: Option<usize>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "p6_api=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    let request_id_header = HeaderName::from_static("x-request-id");
    let state = AppState {
        programmers: Arc::new(Mutex::new(Vec::new())),
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/hello/{name}", get(hello))
        .route("/programmers", get(list_programmers).post(create_programmer))
        .route("/programmers/{id}", get(get_programmer))
        .route("/programmers/{id}", patch(update_programmer))
        .route("/programmers/{id}", delete(deactivate_programmer))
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
) -> Json<Vec<Programmer>> {
    let page = filters.page.unwrap_or(1).max(1);
    let per_page = filters.per_page.unwrap_or(10).clamp(1, 100);
    let programmers = state.programmers.lock().unwrap();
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
    Json(filtered)
}

async fn get_programmer(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Programmer>, (StatusCode, Json<ErrorResponse>)> {
    let programmers = state.programmers.lock().unwrap();

    match programmers.iter().find(|programmer| programmer.id == id) {
        Some(programmer) => {
            tracing::info!(programmer_id = id, "programmer retrieved");
            Ok(Json(programmer.clone()))
        }
        None => {
            tracing::warn!(programmer_id = id, "programmer not found");
            Err((
                StatusCode::NOT_FOUND,
                Json(ErrorResponse {
                    error: "programmer not found",
                }),
            ))
        }
    }
}

async fn update_programmer(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(input): Json<UpdateProgrammer>,
) -> Result<Json<Programmer>, (StatusCode, Json<ErrorResponse>)> {
    let mut programmers = state.programmers.lock().unwrap();
    let Some(programmer) = programmers
        .iter_mut()
        .find(|programmer| programmer.id == id)
    else {
        tracing::warn!(programmer_id = id, "programmer update target not found");
        return Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "programmer not found",
            }),
        ));
    };

    if let Some(name) = input.name {
        let name = name.trim().to_owned();
        if name.is_empty() {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    error: "name must not be empty",
                }),
            ));
        }
        programmer.name = name;
    }

    if let Some(email) = input.email {
        let email = email.trim().to_owned();
        if !email.contains('@') {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    error: "email must contain @",
                }),
            ));
        }
        programmer.email = email;
    }

    tracing::info!(programmer_id = id, "programmer updated");
    Ok(Json(programmer.clone()))
}

async fn deactivate_programmer(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<StatusCode, (StatusCode, Json<ErrorResponse>)> {
    let mut programmers = state.programmers.lock().unwrap();
    let Some(programmer) = programmers
        .iter_mut()
        .find(|programmer| programmer.id == id)
    else {
        tracing::warn!(
            programmer_id = id,
            "programmer deactivation target not found"
        );
        return Err((
            StatusCode::NOT_FOUND,
            Json(ErrorResponse {
                error: "programmer not found",
            }),
        ));
    };

    programmer.active = false;
    tracing::info!(programmer_id = id, "programmer deactivated");
    Ok(StatusCode::NO_CONTENT)
}

async fn create_programmer(
    State(state): State<AppState>,
    Json(input): Json<CreateProgrammer>,
) -> Result<(StatusCode, Json<Programmer>), (StatusCode, Json<ErrorResponse>)> {
    let name = input.name.trim().to_owned();
    let email = input.email.trim().to_owned();

    if !email.contains('@') {
        tracing::warn!(email = %email, "rejected programmer with invalid email");
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse {
                error: "email must contain @",
            }),
        ));
    }

    let mut programmers = state.programmers.lock().unwrap();
    let id = programmers.len() as u64 + 1;
    let programmer = Programmer {
        id,
        name,
        email,
        active: true,
    };
    tracing::info!(programmer_id = id, "programmer created");
    programmers.push(programmer.clone());
    Ok((StatusCode::CREATED, Json(programmer)))
}
#[derive(serde::Deserialize)]
struct CreateProgrammer {
    name: String,
    email: String,
}
#[derive(serde::Serialize)]
struct PaginatedResponse<T> {
    items: Vec<T>,
    page: usize,
    per_page: usize,
    total: usize,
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
    programmers: Arc<Mutex<Vec<Programmer>>>,
}
#[derive(Clone, serde::Serialize)]
struct Programmer {
    id: u64,
    name: String,
    email: String,
    active: bool,
}
