//! Climate Watch. sources.rs has what the functions ask for and their columns, and json.rs their implementation.
//!
//! A port of functions of the DuckDB extension opendata (https://github.com/am2222/duckdb-opendata), MIT license,
//! Copyright 2026 The duckdb-opendata contributors.

mod http;
mod json;
mod pages;
mod sources;
mod value;

use json::Read;

dbdcx::export! {
    table "climatewatch_historical_emissions" => Read<sources::HistoricalEmissions>,
    table "climatewatch_ndc_content" => Read<sources::NdcContent>,
}
