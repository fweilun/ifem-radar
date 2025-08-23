-- Add migration script here
CREATE TABLE IF NOT EXISTS company (
    company_id TEXT PRIMARY KEY,
    st_id TEXT,
    st_company_name TEXT,
    company_name TEXT,
    contact_wondow TEXT,
    contact_phone TEXT,
    contact_mobile TEXT,
    contact_email TEXT
);

CREATE TABLE IF NOT EXISTS investigate (
    inves_id TEXT PRIMARY KEY,
    describe TEXT,
    images TEXT
);