PRAGMA foreign_keys = ON;

BEGIN;

CREATE TABLE enrollments_flat (
    student_id INTEGER NOT NULL,
    course_id INTEGER NOT NULL,
    student_name TEXT NOT NULL,
    course_title TEXT NOT NULL,
    instructor_id INTEGER NOT NULL,
    instructor_name TEXT NOT NULL,
    PRIMARY KEY (student_id, course_id)
);

INSERT INTO enrollments_flat
    (student_id, course_id, student_name, course_title, instructor_id, instructor_name)
VALUES
    (1, 101, 'Arshad', 'Rust', 201, 'Mira'),
    (1, 102, 'Arshad', 'SQL', 202, 'Neha'),
    (2, 102, 'Shreyas', 'SQL', 202, 'Neha'),
    (3, 101, 'Alex', 'Rust', 201, 'Mira');

CREATE TABLE courses_2nf (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    instructor_id INTEGER NOT NULL,
    instructor_name TEXT NOT NULL
);

INSERT INTO courses_2nf (id, title, instructor_id, instructor_name)
VALUES
    (101, 'Rust', 201, 'Mira'),
    (102, 'SQL', 202, 'Neha'),
    (103, 'Python', 202, 'Neha');

CREATE TABLE students (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE TABLE instructors (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE TABLE courses (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    instructor_id INTEGER NOT NULL REFERENCES instructors(id)
);

CREATE TABLE enrollments (
    student_id INTEGER NOT NULL REFERENCES students(id),
    course_id INTEGER NOT NULL REFERENCES courses(id),
    PRIMARY KEY (student_id, course_id)
);

INSERT INTO students (id, name)
VALUES (1, 'Arshad'), (2, 'Shreyas'), (3, 'Alex');

INSERT INTO instructors (id, name)
VALUES (201, 'Mira'), (202, 'Neha');

INSERT INTO courses (id, title, instructor_id)
VALUES (101, 'Rust', 201), (102, 'SQL', 202), (103, 'Python', 202);

INSERT INTO enrollments (student_id, course_id)
VALUES (1, 101), (1, 102), (2, 102), (3, 101);

COMMIT;
