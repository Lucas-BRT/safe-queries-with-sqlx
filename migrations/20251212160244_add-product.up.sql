-- Add up migration script here

CREATE TYPE ProductKind AS ENUM ('digital', 'physical');

CREATE TABLE products (
    id UUID PRIMARY KEY default gen_random_uuid(),
    name VARCHAR(255) NOT NULL,
    price DECIMAL(10, 2) NOT NULL,
    description TEXT,
    kind ProductKind NOT NULL
);
