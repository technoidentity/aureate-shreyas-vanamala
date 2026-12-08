PRAGMA foreign_keys = ON;

BEGIN;

CREATE TABLE customers (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    city TEXT,
    joined_on TEXT NOT NULL
);

CREATE TABLE products (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    category TEXT NOT NULL,
    price REAL NOT NULL CHECK (price > 0),
    stock INTEGER NOT NULL DEFAULT 0 CHECK (stock >= 0)
);

CREATE TABLE orders (
    id INTEGER PRIMARY KEY,
    customer_id INTEGER NOT NULL REFERENCES customers(id),
    ordered_on TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('pending', 'shipped', 'cancelled'))
);

CREATE TABLE order_items (
    order_id INTEGER NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    product_id INTEGER NOT NULL REFERENCES products(id),
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    unit_price REAL NOT NULL CHECK (unit_price > 0),
    PRIMARY KEY (order_id, product_id)
);

CREATE TABLE employees (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    manager_id INTEGER REFERENCES employees(id)
);

INSERT INTO customers (id, name, city, joined_on)
VALUES
    (1, 'Asha', 'Bengaluru', '2026-01-10'),
    (2, 'Ravi', 'Hyderabad', '2026-01-12'),
    (3, 'Meera', 'Bengaluru', '2026-02-01'),
    (4, 'Kabir', NULL, '2026-02-10'),
    (5, 'Nisha', 'Pune', '2026-03-05'),
    (6, 'Dev', 'Chennai', '2026-03-08');

INSERT INTO products (id, name, category, price, stock)
VALUES
    (101, 'Keyboard', 'Electronics', 2500.00, 8),
    (102, 'Mouse', 'Electronics', 900.00, 15),
    (103, 'Notebook', 'Stationery', 120.00, 40),
    (104, 'Pen Set', 'Stationery', 80.00, 0),
    (105, 'Backpack', 'Bags', 1800.00, 5),
    (106, 'Monitor', 'Electronics', 12000.00, 3),
    (107, 'Desk Lamp', 'Home', 1500.00, 7);

INSERT INTO orders (id, customer_id, ordered_on, status)
VALUES
    (1001, 1, '2026-03-10', 'shipped'),
    (1002, 2, '2026-03-11', 'pending'),
    (1003, 1, '2026-03-12', 'shipped'),
    (1004, 3, '2026-03-12', 'cancelled'),
    (1005, 5, '2026-03-13', 'shipped'),
    (1006, 3, '2026-03-14', 'pending');

INSERT INTO order_items (order_id, product_id, quantity, unit_price)
VALUES
    (1001, 101, 1, 2500.00),
    (1001, 102, 2, 900.00),
    (1002, 106, 1, 12000.00),
    (1003, 103, 5, 120.00),
    (1003, 105, 1, 1800.00),
    (1004, 103, 3, 120.00),
    (1005, 105, 2, 1750.00),
    (1005, 102, 1, 900.00),
    (1006, 107, 2, 1500.00),
    (1006, 103, 10, 110.00);

INSERT INTO employees (id, name, manager_id)
VALUES
    (1, 'Ira', NULL),
    (2, 'Aman', 1),
    (3, 'Leela', 1),
    (4, 'Omar', 2),
    (5, 'Tara', 2);

COMMIT;
