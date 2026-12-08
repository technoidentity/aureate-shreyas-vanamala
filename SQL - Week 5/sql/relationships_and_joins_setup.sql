-- Relationships and JOINs: setup
-- Run once against an empty database to create the tables and sample data.
-- relationships_and_joins.db is already populated; no setup rerun is needed.
-- Write and run exercises in relationships_and_joins_practice.sql.
-- Enable PRAGMA foreign_keys = ON in each new connection when editing data.
PRAGMA foreign_keys = ON;

-- SETUP: one course can have many students.
CREATE TABLE courses (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL
);

CREATE TABLE students (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    age INTEGER,
    course_id INTEGER REFERENCES courses(id)
);

INSERT INTO courses (id, title)
VALUES
    (101, 'Rust'),
    (102, 'SQL'),
    (103, 'Python');

INSERT INTO students (id, name, age, course_id)
VALUES
    (1, 'Arshad', 23, 101),
    (2, 'Shreyas', 22, 102),
    (3, 'Alex', 24, 101),
    (4, 'Priya', 21, NULL),
    (5, 'Rahul', 25, 102);
