//! The types of columns, and JSON records as Arrow.

use std::sync::Arc;

use dbdcx::Error;
use dbdcx::arrow_array::{ArrayRef, Int64Array, RecordBatch, StringArray};
use dbdcx::arrow_schema::{DataType, Field, Schema};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Varchar,
    BigInt,
    Json,
}

/// The name and the type of a column.
pub type Column = (&'static str, Type);

pub fn schema(columns: &[Column]) -> Schema {
    let field = |(name, kind): &Column| {
        let data_type = match kind {
            Type::Varchar => DataType::Utf8,
            Type::BigInt => DataType::Int64,
            Type::Json => {
                let json = [("dbdcx:type".to_owned(), "JSON".to_owned())];
                return Field::new(name.to_string(), DataType::Utf8, true).with_metadata(json);
            }
        };
        Field::new(name.to_string(), data_type, true)
    };
    Schema::new(columns.iter().map(field).collect::<Vec<_>>())
}

/// Records as rows. A value that does not have the type of its column is NULL.
pub fn rows(records: &[Value], columns: &[Column]) -> Result<RecordBatch, Error> {
    let column = |(name, kind): &Column| -> ArrayRef {
        let values = records.iter().map(|record| record.get(*name));
        match kind {
            Type::Varchar => Arc::new(StringArray::from_iter(values.map(|value| value?.as_str()))),
            Type::BigInt => Arc::new(Int64Array::from_iter(values.map(|value| value?.as_i64()))),
            Type::Json => Arc::new(StringArray::from_iter(
                values.map(|value| value.filter(|value| !value.is_null()).map(Value::to_string)),
            )),
        }
    };
    RecordBatch::try_new(Arc::new(schema(columns)), columns.iter().map(column).collect())
        .map_err(|e| Error::new(e.to_string()))
}

#[cfg(test)]
mod tests {
    use dbdcx::arrow_array::Array;
    use serde_json::json;

    use super::*;

    #[test]
    fn values_have_the_type_of_their_column_or_are_null() {
        let columns = [
            ("varchar", Type::Varchar),
            ("bigint", Type::BigInt),
            ("json", Type::Json),
        ];
        let records = [
            json!({"varchar": "a", "bigint": 9007199254740993_i64, "json": {"b": [1, null]}}),
            json!({"varchar": [], "bigint": "n/a", "json": null}),
            json!({}),
        ];
        let rows = rows(&records, &columns).unwrap();
        for column in rows.columns() {
            let nulls: Vec<_> = (0..3).map(|row| column.is_null(row)).collect();
            assert_eq!(nulls, [false, true, true], "{}", column.data_type());
        }
    }
}
