-- Add migration script here
CREATE TABLE subscriptions(
    id UUID  PRIMARY KEY,
    email TEXT NOT NULL,
    name TEXT NOT NULL,
    subscribed TIMESTAMPTZ NOT NULL
);