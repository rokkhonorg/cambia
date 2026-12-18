use simple_text_decode::DecodedText;
use xxhash_rust::xxh3::xxh3_64;

use crate::error::CambiaError;
use crate::evaluate::{EvaluationCombined, Evaluator};
use crate::parser::{ParsedLogCombined, ParserCombined};
use crate::response::CambiaResponse;
use crate::util::first_line;

pub fn detect_ripper(encoded_log: DecodedText) -> Result<Box<dyn ParserCombined>, CambiaError> {
    match first_line(&encoded_log.text) {
        #[cfg(feature = "eac")]
        eac if eac.contains("Exact Audio Copy") || eac.contains("EAC") => Ok(Box::new(
            crate::parser::eac_parser::EacParser::new(encoded_log),
        )),
        #[cfg(feature = "xld")]
        xld if xld.contains("X Lossless Decoder version") => Ok(Box::new(
            crate::parser::xld_parser::XldParser::new(encoded_log),
        )),
        #[cfg(feature = "whipper")]
        whipper if whipper.contains("Log created by: whipper") => Ok(Box::new(
            crate::parser::whipper_parser::WhipperParser::new(encoded_log),
        )),
        #[cfg(feature = "cueripper")]
        cueripper if cueripper.contains("CUERipper") => Ok(Box::new(
            crate::parser::cueripper_parser::CueRipperParser::new(encoded_log),
        )),
        #[cfg(feature = "cyanrip")]
        cyanrip if cyanrip.contains("cyanrip") => Ok(Box::new(
            crate::parser::cyanrip_parser::CyanRipParser::new(encoded_log),
        )),
        #[cfg(feature = "dbpa")]
        dbpa if dbpa.contains("dBpoweramp") => Ok(Box::new(
            crate::parser::dbpa_parser::DbpaParser::new(encoded_log),
        )),
        #[cfg(feature = "morituri")]
        morituri if morituri.contains("Logfile created by: morituri") => Ok(Box::new(
            crate::parser::morituri_parser::MorituriParser::new(encoded_log),
        )),
        #[cfg(feature = "ezcd")]
        ezcd if ezcd.contains("EZ CD Audio Converter") => Ok(Box::new(
            crate::parser::ezcd_parser::EzcdParser::new(encoded_log),
        )),
        #[cfg(feature = "rip")]
        rip if rip.contains("Rip ") && rip.contains(" Audio Extraction Log") => Ok(Box::new(
            crate::parser::rip_parser::RipParser::new(encoded_log),
        )),
        #[cfg(feature = "freac")]
        freac if freac.contains("Conversion #") => Ok(Box::new(
            crate::parser::freac_parser::FreacParser::new(encoded_log),
        )),
        _ => Err(CambiaError::new_anon("Unsupported file.")),
    }
}

/// Parse and evaluate a log. The response id is the xxh3 hash of `log_raw`.
pub fn parse_log(log_raw: &[u8]) -> Result<CambiaResponse, CambiaError> {
    parse_log_bytes(Vec::new(), log_raw)
}

/// Like [`parse_log`], but with a caller-supplied response id (an empty `id` falls back to the hash).
pub fn parse_log_bytes(id: Vec<u8>, log_raw: &[u8]) -> Result<CambiaResponse, CambiaError> {
    if log_raw.is_empty() {
        return Err(CambiaError::new(id, "Empty request body"));
    }

    let res_id = if id.is_empty() {
        xxh3_64(log_raw).to_be_bytes().to_vec()
    } else {
        id
    };
    let encoded_log = DecodedText::new(log_raw).unwrap_or_default();

    tracing::debug!(
        "Log {}: {} encoding detected ",
        hex::encode(&res_id),
        encoded_log.orig_encoding
    );

    let parsed_logs: ParsedLogCombined =
        match detect_ripper(encoded_log).and_then(|parser| parser.parse_combined()) {
            Ok(parsed_logs) => parsed_logs,
            Err(mut e) => {
                e.id = res_id;
                return Err(e);
            }
        };

    let evaluation_combined: Vec<EvaluationCombined> = vec![
        #[cfg(feature = "ops_ev")]
        crate::evaluate::gazelle_evaluate::ops_evaluate::OpsEvaluator::new()
            .evaluate_combined(&parsed_logs),
        // #[cfg(feature = "cambia_ev")]
        // crate::evaluate::cambia_evaluate::CambiaEvaluator::new().evaluate_combined(&parsed_logs),
    ];

    Ok(CambiaResponse::new(
        res_id,
        parsed_logs,
        evaluation_combined,
    ))
}

pub fn translate_log_bytes(log_raw: Vec<u8>) -> Result<String, CambiaError> {
    if log_raw.is_empty() {
        return Err(CambiaError::new_anon("Empty request body"));
    }

    let encoded_log = DecodedText::new(&log_raw).unwrap_or_default();

    match detect_ripper(encoded_log) {
        Ok(parser) => Ok(parser.translate_combined()),
        Err(e) => Err(e),
    }
}
