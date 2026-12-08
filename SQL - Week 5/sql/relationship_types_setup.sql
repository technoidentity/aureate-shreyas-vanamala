PRAGMA foreign_keys = ON;

BEGIN;

CREATE TABLE students (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE TABLE courses (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL
);

CREATE TABLE student_profiles (
    student_id INTEGER PRIMARY KEY REFERENCES students(id),
    bio TEXT
);

CREATE TABLE enrollments (
    student_id INTEGER NOT NULL REFERENCES students(id),
    course_id INTEGER NOT NULL REFERENCES courses(id),
    PRIMARY KEY (student_id, course_id)
);

INSERT INTO students (id, name)
VALUES
    (1, 'Arshad'),
    (2, 'Shreyas'),
    (3, 'Alex'),
    (4, 'Priya'),
    (5, 'Rahul');

INSERT INTO courses (id, title)
VALUES (101, 'Rust'), (102, 'SQL'), (103, 'Python');

INSERT INTO student_profiles (student_id, bio)
VALUES (1, 'Learning Rust'), (2, 'Learning databases');

INSERT INTO enrollments (student_id, course_id)
VALUES (1, 101), (1, 102), (2, 102), (3, 101), (5, 102);

COMMIT;
