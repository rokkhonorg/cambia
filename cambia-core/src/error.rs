use std::fmt;

use serde::{Deserialize, Serialize};
#[cfg(feature = "ts")]
use ts_rs::TS;

#[derive(Serialize, Deserialize, Debug)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "ts", ts(export))]
pub struct CambiaError {
    pub id: Vec<u8>,
    pub message: String,
}

impl CambiaError {
    pub fn new(id: Vec<u8>, _message: &str) -> Self {
        CambiaError {
            id,
            message: _message.to_string(),
        }
    }

    pub fn new_anon(_message: &str) -> Self {
        CambiaError {
            id: Vec::new(),
            message: _message.to_string(),
        }
    }

    /// A value of the log is out of range or unreadable
    pub fn malformed_log() -> Self {
        Self::new_anon("Malformed log")
    }
}

impl fmt::Display for CambiaError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}
