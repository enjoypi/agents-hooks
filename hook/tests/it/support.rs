use core::error::Error;

use serde_json::{Value, from_str};

pub(crate) type Outcome<T> = Result<T, Box<dyn Error>>;

pub(crate) fn parsed(text: &str) -> Outcome<Value> {
    Ok(from_str(text)?)
}
