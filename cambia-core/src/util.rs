use std::{ops::{self}, time::Duration};

use serde::{Serialize, Deserialize};
use ts_rs::TS;

#[derive(Clone, Copy, PartialEq, TS)]
#[ts(type = "number")]
pub struct Time(Duration);

impl Time {
    pub fn from_ss(ss: &str) -> Time {
        Time(Duration::from_secs_f64(str::parse(ss).unwrap()))
    }

    pub fn from_mm_ss(mm_ss: &str) -> Time {
        let split: Vec<&str> = mm_ss.split(':').collect();
        let m: u64 = str::parse(split[0]).unwrap();
        let s: f64 = str::parse(split[1]).unwrap();
        Time(Duration::from_secs(m * 60) + Duration::from_secs_f64(s))
    }
    
    pub fn from_h_mm_ss(h_mm_ss: &str) -> Time {
        let split: Vec<&str> = h_mm_ss.split(':').collect();
        let h: u64 = str::parse(split[0]).unwrap();
        let m: u64 = str::parse(split[1]).unwrap();
        let s: f64 = str::parse(split[2]).unwrap();
        Time(Duration::from_secs(h * 3600) + Duration::from_secs(m * 60) + Duration::from_secs_f64(s))
    }

    pub fn from_mm_ss_cs(mm_ss_cs: &str) -> Time {
        let split: Vec<&str> = mm_ss_cs.split(':').collect();
        let m: u64 = str::parse(split[0]).unwrap();
        let s: u64 = str::parse(split[1]).unwrap();
        let cs: u64 = str::parse(split[2]).unwrap();
        Time(Duration::from_secs(m * 60) + Duration::from_secs(s) + Duration::from_millis(cs * 10))
    }

    pub fn from_mm_ss_ff(mm_ss_ff: &str) -> Time {
        let parse = || -> Option<f64> {
            let (m, rest) = mm_ss_ff.split_once(':')?;
            let (s, f) = rest.split_once('.')?;
            Some(m.parse::<f64>().ok()? * 60.0 + s.parse::<f64>().ok()? + f.parse::<f64>().ok()? / 75.0)
        };
        Time(Duration::from_secs_f64(parse().unwrap_or_default()))
    }

    pub fn from_frames(frames: u32) -> Time {
        Time(Duration::from_secs_f64(f64::from(frames) / 75.0))
    }
}

impl ops::Add<Time> for Time {
    type Output = Time;

    fn add(self, rhs: Time) -> Self::Output {
        Time(self.0 + rhs.0)
    }
}

impl ops::Sub<Time> for Time {
    type Output = Time;

    fn sub(self, rhs: Time) -> Self::Output {
        Time(self.0 - rhs.0)
    }
}

impl Serialize for Time {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: serde::Serializer {
        self.0.as_secs_f64().serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Time {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de> {
        match Deserialize::deserialize(deserializer) {
            Ok(v) => Ok(Time::from_ss(v)),
            Err(e) => Err(e),
        }
    }
}

pub fn first_line(string: &str) -> &str {
    string.lines().next().unwrap_or_default()
}

pub fn env_getter(key: &str, default: &str) -> String {
    let env_val = std::env::var_os(key).unwrap_or_default();
    std::str::from_utf8(env_val.as_encoded_bytes()).unwrap_or(default).to_owned()
}
