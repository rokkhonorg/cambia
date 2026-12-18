use std::{
    ops::{self},
    time::Duration,
};

use serde::{Deserialize, Serialize};
#[cfg(feature = "ts")]
use ts_rs::TS;

use crate::error::CambiaError;

#[derive(Clone, Copy, PartialEq)]
pub struct Time(Duration);

impl Time {
    pub fn from_ss(ss: &str) -> Result<Time, CambiaError> {
        Self::from_secs(ss.parse().ok())
    }

    pub fn from_mm_ss(mm_ss: &str) -> Result<Time, CambiaError> {
        Self::from_secs(
            leading_fields(mm_ss).and_then(|[m, s]| {
                Some(m.parse::<u64>().ok()? as f64 * 60.0 + s.parse::<f64>().ok()?)
            }),
        )
    }

    pub fn from_h_mm_ss(h_mm_ss: &str) -> Result<Time, CambiaError> {
        Self::from_secs(leading_fields(h_mm_ss).and_then(|[h, m, s]| {
            Some(
                h.parse::<u64>().ok()? as f64 * 3600.0
                    + m.parse::<u64>().ok()? as f64 * 60.0
                    + s.parse::<f64>().ok()?,
            )
        }))
    }

    pub fn from_mm_ss_cs(mm_ss_cs: &str) -> Result<Time, CambiaError> {
        Self::from_secs(leading_fields(mm_ss_cs).and_then(|[m, s, cs]| {
            Some(
                m.parse::<u64>().ok()? as f64 * 60.0
                    + s.parse::<u64>().ok()? as f64
                    + cs.parse::<u64>().ok()? as f64 / 100.0,
            )
        }))
    }

    pub fn from_mm_ss_ff(mm_ss_ff: &str) -> Result<Time, CambiaError> {
        let parse = || -> Option<f64> {
            let (m, rest) = mm_ss_ff.split_once(':')?;
            let (s, f) = rest.split_once('.')?;
            Some(
                m.parse::<f64>().ok()? * 60.0
                    + s.parse::<f64>().ok()?
                    + f.parse::<f64>().ok()? / 75.0,
            )
        };
        Self::from_secs(parse())
    }

    /// Fails on a missing, negative, NaN or too large value, on which `Duration::from_secs_f64` panics
    fn from_secs(secs: Option<f64>) -> Result<Time, CambiaError> {
        secs.and_then(|secs| Duration::try_from_secs_f64(secs).ok())
            .map(Time)
            .ok_or_else(CambiaError::malformed_log)
    }

    pub fn from_frames(frames: u32) -> Time {
        Time(Duration::from_secs_f64(f64::from(frames) / 75.0))
    }
}

impl ops::Add<Time> for Time {
    type Output = Time;

    fn add(self, rhs: Time) -> Self::Output {
        Time(self.0.saturating_add(rhs.0))
    }
}

impl ops::Sub<Time> for Time {
    type Output = Time;

    fn sub(self, rhs: Time) -> Self::Output {
        Time(self.0.saturating_sub(rhs.0))
    }
}

impl Serialize for Time {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.0.as_secs_f64().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Time {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        Time::from_ss(Deserialize::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

#[cfg(feature = "ts")]
impl TS for Time {
    fn name() -> String {
        String::from("string")
    }

    fn dependencies() -> Vec<ts_rs::Dependency> {
        Vec::new()
    }

    fn transparent() -> bool {
        false
    }
}

pub fn first_line(string: &str) -> &str {
    string.lines().next().unwrap_or_default()
}

pub fn env_getter(key: &str, default: &str) -> String {
    let env_val = std::env::var_os(key).unwrap_or_default();
    std::str::from_utf8(env_val.as_encoded_bytes())
        .unwrap_or(default)
        .to_owned()
}

/// The first `N` fields of a `:` separated time, the ones after them are ignored
fn leading_fields<const N: usize>(time: &str) -> Option<[&str; N]> {
    let mut fields = time.split(':');
    let mut leading = [""; N];
    for field in &mut leading {
        *field = fields.next()?;
    }
    Some(leading)
}

/// Parses a value captured from a log, failing on one that is out of range
pub fn parse_value<T: std::str::FromStr>(value: &str) -> Result<T, CambiaError> {
    value.parse().map_err(|_| CambiaError::malformed_log())
}
