-- Your SQL goes here
CREATE TABLE users(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    email VARCHAR NOT NULL UNIQUE,
    display_name VARCHAR,
    created_at TIMESTAMP NOT NULL DEFAULT now()
);

CREATE TABLE identities(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    provider VARCHAR NOT NULL,
    provider_id VARCHAR NOT NULL,
    password_hash VARCHAR,
    UNIQUE(provider, provider_id) 
);

CREATE TABLE orchards(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name VARCHAR NOT NULL,
    location VARCHAR NOT NULL,
    illustrationPath VARCHAR,
    mapPath VARCHAR
);

CREATE TABLE fruits(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    name VARCHAR NOT NULL,
    description VARCHAR NOT NULL,
    timeRipe VARCHAR NOT NULL,
    timePlant VARCHAR NOT NULL,
    type VARCHAR NOT NULL,
    illustrationPath VARCHAR
);

CREATE TABLE trees(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    orchardId UUID NOT NULL REFERENCES orchards(id) ON DELETE CASCADE,
    fruitId UUID REFERENCES fruits(id),
    name VARCHAR NOT NULL,
    "row" VARCHAR NOT NULL,
    "column" VARCHAR NOT NULL,
    datePlant INTEGER NOT NULL
);

CREATE TABLE comments(
    id UUID PRIMARY KEY DEFAULT uuidv7(),
    treeId UUID NOT NULL REFERENCES trees(id) ON DELETE CASCADE,
    data VARCHAR NOT NULL
);

