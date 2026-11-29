//! Numbers exchanged with R. JSON has no NaN or infinity: finite values are written as JSON
//! numbers (shortest representation that reads back to the same double), special values as
//! the strings `"NaN"`, `"Inf"`, `"-Inf"` and `"NA"` (R's missing value, read like NaN).

use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

/// A number that may be special.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Num {
    /// Finite value.
    Value(f64),
    /// Not a number (undefined result).
    NaN,
    /// +∞.
    PosInf,
    /// −∞.
    NegInf,
    /// R's missing value NA (treated as NaN by the comparator).
    Na,
}

impl Num {
    /// From a double.
    pub fn of(v: f64) -> Num {
        if v.is_nan() {
            Num::NaN
        } else if v == f64::INFINITY {
            Num::PosInf
        } else if v == f64::NEG_INFINITY {
            Num::NegInf
        } else {
            Num::Value(v)
        }
    }

    /// As a double (NA and NaN give NaN).
    pub fn f64(self) -> f64 {
        match self {
            Num::Value(v) => v,
            Num::PosInf => f64::INFINITY,
            Num::NegInf => f64::NEG_INFINITY,
            Num::NaN | Num::Na => f64::NAN,
        }
    }

    /// Whether the value is missing or undefined (NaN or NA).
    pub fn is_missing(self) -> bool {
        matches!(self, Num::NaN | Num::Na)
    }
}

impl fmt::Display for Num {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Num::Value(v) => write!(f, "{v}"),
            Num::NaN => f.write_str("NaN"),
            Num::PosInf => f.write_str("Inf"),
            Num::NegInf => f.write_str("-Inf"),
            Num::Na => f.write_str("NA"),
        }
    }
}

impl Serialize for Num {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        match self {
            Num::Value(v) => s.serialize_f64(*v),
            other => s.serialize_str(&other.to_string()),
        }
    }
}

/// Serde visitor accepting JSON numbers, special strings (`"NaN"`, `"Inf"`, `"-Inf"`, `"NA"`),
/// nulls and booleans.
struct NumVisitor;

impl Visitor<'_> for NumVisitor {
    type Value = Num;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a number or one of \"NaN\", \"Inf\", \"-Inf\", \"NA\"")
    }

    fn visit_f64<E: de::Error>(self, v: f64) -> Result<Num, E> {
        Ok(Num::of(v))
    }

    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Num, E> {
        Ok(Num::Value(v as f64))
    }

    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Num, E> {
        Ok(Num::Value(v as f64))
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Num, E> {
        match v {
            "NaN" => Ok(Num::NaN),
            "Inf" | "Infinity" => Ok(Num::PosInf),
            "-Inf" | "-Infinity" => Ok(Num::NegInf),
            "NA" => Ok(Num::Na),
            other => other
                .parse::<f64>()
                .map(Num::of)
                .map_err(|_| E::custom(format!("bad number '{other}'"))),
        }
    }

    fn visit_unit<E: de::Error>(self) -> Result<Num, E> {
        Ok(Num::Na)
    }

    fn visit_none<E: de::Error>(self) -> Result<Num, E> {
        Ok(Num::Na)
    }

    fn visit_bool<E: de::Error>(self, v: bool) -> Result<Num, E> {
        Ok(Num::Value(if v { 1.0 } else { 0.0 }))
    }
}

impl<'de> Deserialize<'de> for Num {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Num, D::Error> {
        d.deserialize_any(NumVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let v =
            vec![Num::Value(0.1), Num::NaN, Num::PosInf, Num::NegInf, Num::Na, Num::Value(-3e-300)];
        let s = serde_json::to_string(&v).unwrap();
        assert_eq!(s, r#"[0.1,"NaN","Inf","-Inf","NA",-3e-300]"#);
        let back: Vec<Num> = serde_json::from_str(&s).unwrap();
        assert_eq!(back, v);
        let r: Vec<Num> = serde_json::from_str("[1, null, 2.5e-320]").unwrap();
        assert_eq!(r[1], Num::Na);
        assert_eq!(r[2], Num::Value(2.5e-320));
    }
}
