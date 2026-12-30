mod error;
mod read;
mod table;
mod value;
mod write;

pub use error::Error;
pub use table::Table;
pub use value::Value;

use serde::Serialize;
use serde::de::DeserializeOwned;

pub fn from_str<T: DeserializeOwned>(text: &str) -> Result<T, Error> {
    text.parse::<Table>()?.try_into()
}

pub fn to_string<T: Serialize + ?Sized>(value: &T) -> Result<String, Error> {
    match value.serialize(write::Writer)? {
        Some(Value::Table(table)) => Ok(write::text(&table)),
        _ => Err(Error::new("only a table can be written")),
    }
}

#[cfg(test)]
mod tests;
