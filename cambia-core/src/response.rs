use serde::{Serialize, Deserialize};
use ts_rs::TS;

use crate::parser::ParsedLogCombined;
#[cfg(feature = "ops_ev")]
use crate::evaluate::EvaluationCombined;

#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
pub struct CambiaResponse {
    pub id: Vec<u8>,
    pub parsed: ParsedLogCombined,
    #[cfg(feature = "ops_ev")]
    pub ops_evaluation: EvaluationCombined<i32>,
}