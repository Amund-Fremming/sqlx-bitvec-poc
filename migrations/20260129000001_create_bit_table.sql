-- Add migration script here
CREATE TABLE bit_table_varying (
    id SERIAL PRIMARY KEY,
    bit_vec BIT VARYING(64)
);

CREATE TABLE bit_table_fixed (
    id SERIAL PRIMARY KEY,
    bit_vec BIT(64)
);