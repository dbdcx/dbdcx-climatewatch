//! The functions: what they ask the source for, and their columns.

use dbdcx::Error;
use dbdcx::functions::Metadata;

use crate::http::Url;
use crate::json::{PAGE_SIZE, Source};
use crate::value::{Column, Type};

/// Historical greenhouse gas emissions by country, sector and gas
pub struct HistoricalEmissions;

impl Source for HistoricalEmissions {
    const COLUMNS: &'static [Column] = &[
        ("id", Type::BigInt),
        ("iso_code3", Type::Varchar),
        ("country", Type::Varchar),
        ("data_source", Type::Varchar),
        ("sector", Type::Varchar),
        ("gas", Type::Varchar),
        ("unit", Type::Varchar),
        ("emissions", Type::Json),
    ];
    const RECORDS: &'static [&'static str] = &["data"];

    fn url(call: &Metadata) -> Result<Url, Error> {
        Ok(
            Url::new("https://www.climatewatchdata.org/api/v1/data/historical_emissions")
                .with_optional("regions[]", call.optional_string_argument(0)?)
                .with("per_page", PAGE_SIZE),
        )
    }
}

/// National climate pledges (NDCs): content by indicator
pub struct NdcContent;

impl Source for NdcContent {
    const COLUMNS: &'static [Column] = &[
        ("id", Type::BigInt),
        ("iso_code3", Type::Varchar),
        ("country", Type::Varchar),
        ("source", Type::Varchar),
        ("global_category", Type::Varchar),
        ("overview_category", Type::Varchar),
        ("sector", Type::Varchar),
        ("subsector", Type::Varchar),
        ("indicator_id", Type::Varchar),
        ("indicator_name", Type::Varchar),
        ("value", Type::Varchar),
    ];
    const RECORDS: &'static [&'static str] = &["data"];

    fn url(call: &Metadata) -> Result<Url, Error> {
        Ok(Url::new("https://www.climatewatchdata.org/api/v1/data/ndc_content")
            .with("countries[]", call.string_argument(0)?)
            .with("per_page", PAGE_SIZE))
    }
}
