-- Add down migration script here
ALTER TABLE users
DROP COLUMN IF EXISTS id;

ALTER TABLE users
ADD COLUMN id SERIAL PRIMARY KEY;
