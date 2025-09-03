-- Add migration script here
CREATE TABLE IF NOT EXISTS company (
    company_id VARCHAR(30) PRIMARY KEY,
    st_id TEXT,
    st_company_name TEXT,
    company_name TEXT,
    contact_wondow TEXT,
    contact_phone TEXT,
    contact_mobile TEXT,
    contact_email TEXT
);

CREATE TABLE IF NOT EXISTS cross_pipe_info (
    id VARCHAR(30) PRIMARY KEY,
    road TEXT,
    manhole TEXT,
    downstream_dist TEXT,
    image_ground TEXT,
    image_wall TEXT,
    image_cross_pipe TEXT
);

CREATE TABLE IF NOT EXISTS single_pipe_info (
    cross_pipe_id VARCHAR(30),
    id VARCHAR(30),
    amount VARCHAR(10),
    pipe_size TEXT,
    texture TEXT,
    details TEXT,
    image_url1 TEXT,
    image_url2 TEXT,
    image_url3 TEXT,
    image_url4 TEXT,
    PRIMARY KEY (cross_pipe_id, id)
);

CREATE TABLE IF NOT EXISTS single_pipe_investigate (
    cross_pipe_id VARCHAR(30),
    id VARCHAR(30),
    investigate_status VARCHAR(30) NOT NULL,
    image_url TEXT,
    details TEXT,
    PRIMARY KEY (cross_pipe_id, id, investigate_status)
);
