-- Add up migration script here

INSERT INTO products (name, price, description, kind)
VALUES ('Product A', 10.00, 'Description for Product A', 'digital'),
       ('Product B', 19.00, 'Description for Product B', 'digital'),
       ('Product C', 29.00, 'Description for Product C', 'digital');

INSERT INTO products (name, price, kind)
VALUES ('Product D', 39.00, 'physical');
