use std::result;
use std::error::Error;

pub type Result<T> = result::Result<T, Box<dyn Error>>;
