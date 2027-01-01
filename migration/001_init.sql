CREATE TABLE IF NOT EXISTS currency
(
    user_id BIGINT         NOT NULL PRIMARY KEY,
    amount  NUMERIC(39, 0) NOT NULL DEFAULT 0
        CHECK ( amount >= 0 )
);

CREATE TABLE IF NOT EXISTS voice_pref
(
    user_id BIGINT       NOT NULL PRIMARY KEY,
    name    VARCHAR(100) NOT NULL
);
