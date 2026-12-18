use serde::{Deserialize, Serialize};
#[cfg(feature = "ts")]
use ts_rs::TS;

use crate::{evaluate::EvaluationCombined, parser::ParsedLogCombined};

#[derive(Serialize, Deserialize)]
#[cfg_attr(feature = "ts", derive(TS))]
#[cfg_attr(feature = "ts", ts(export))]
pub struct CambiaResponse {
    pub id: Vec<u8>,
    pub parsed: ParsedLogCombined,
    pub evaluation_combined: Vec<EvaluationCombined>,
}

impl CambiaResponse {
    pub fn new(
        id: Vec<u8>,
        parsed: ParsedLogCombined,
        evaluation_combined: Vec<EvaluationCombined>,
    ) -> Self {
        Self {
            id,
            parsed,
            evaluation_combined,
        }
    }
}
