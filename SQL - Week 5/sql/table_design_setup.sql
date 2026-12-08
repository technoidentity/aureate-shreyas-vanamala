
PRAGMA foreign_keys = ON;

BEGIN;

CREATE TABLE students_unstructured (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    phone_numbers TEXT
);

INSERT INTO students_unstructured (id, name, phone_numbers)
VALUES
    (1, 'Arshad', '555-0101'),
    (2, 'Shreyas', '555-0102,555-0103'),
    (3, 'Alex', '555-0104');

-- Improved model: students and individual phone records have their own keys.
CREATE TABLE students (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE TABLE student_phones (
    id INTEGER PRIMARY KEY,
    student_id INTEGER NOT NULL REFERENCES students(id),
    phone_number TEXT NOT NULL
);

INSERT INTO students (id, name)
VALUES (1, 'Arshad'), (2, 'Shreyas'), (3, 'Alex');

-- Fictional sample numbers; store phone numbers as TEXT, not quantities.
INSERT INTO student_phones (id, student_id, phone_number)
VALUES
    (1, 1, '555-0101'),
    (2, 2, '555-0102'),
    (3, 2, '555-0103'),
    (4, 3, '555-0104');

COMMIT;
