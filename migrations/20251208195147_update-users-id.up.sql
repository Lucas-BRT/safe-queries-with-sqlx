-- Add up migration script here
ALTER TABLE users
DROP COLUMN id;

ALTER TABLE users
ADD COLUMN id UUID PRIMARY KEY NOT NULL DEFAULT gen_random_uuid();
