PRAGMA foreign_keys = ON;

BEGIN;

CREATE TABLE students (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    email TEXT NOT NULL UNIQUE,
    age INTEGER NOT NULL CHECK (age >= 18),
    status TEXT NOT NULL DEFAULT 'active'
);

INSERT INTO students (id, name, email, age)
VALUES
    (1, 'Arshad', 'arshad@example.com', 23),
    (2, 'Shreyas', 'shreyas@example.com', 22);

COMMIT;
