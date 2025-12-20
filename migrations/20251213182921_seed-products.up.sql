-- Add up migration script here

INSERT INTO products (name, price, description, kind)
VALUES ('Product A', 10.99, 'Description for Product A', 'digital'),
       ('Product B', 19.99, 'Description for Product B', 'digital'),
       ('Product C', 29.99, 'Description for Product C', 'digital');
