//! Analysis parameters: a small, serializable key/value store with typed accessors.

use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;

/// Value of a parameter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ParamValue {
    /// Boolean.
    Bool(bool),
    /// Number.
    Number(
        #[serde(
            serialize_with = "crate::nan_serde::f64::serialize",
            deserialize_with = "read_number"
        )]
        f64,
    ),
    /// Text or the identifier of a choice.
    Text(String),
    /// List of numbers.
    Numbers(
        #[serde(
            serialize_with = "crate::nan_serde::vec::serialize",
            deserialize_with = "read_numbers"
        )]
        Vec<f64>,
    ),
    /// List of texts.
    Texts(Vec<String>),
}

// Parameters have no type tag in .var files. Accept only the strings actually
// written for numeric infinities, leaving identifiers such as "001" as text.
#[derive(Deserialize)]
#[serde(untagged)]
enum StoredNumber {
    Finite(f64),
    Special(Option<Infinity>),
}

#[derive(Deserialize)]
enum Infinity {
    #[serde(rename = "inf")]
    Positive,
    #[serde(rename = "-inf")]
    Negative,
}

impl StoredNumber {
    fn value(self) -> f64 {
        match self {
            Self::Finite(x) => x,
            Self::Special(None) => f64::NAN,
            Self::Special(Some(Infinity::Positive)) => f64::INFINITY,
            Self::Special(Some(Infinity::Negative)) => f64::NEG_INFINITY,
        }
    }
}

fn read_number<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    StoredNumber::deserialize(d).map(StoredNumber::value)
}

fn read_numbers<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<f64>, D::Error> {
    Ok(Vec::<StoredNumber>::deserialize(d)?.into_iter().map(StoredNumber::value).collect())
}

/// Parameters of an analysis, keyed by name.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ParamSet(pub BTreeMap<String, ParamValue>);

impl ParamSet {
    /// Empty set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets a value.
    pub fn set(&mut self, key: &str, value: ParamValue) {
        self.0.insert(key.to_string(), value);
    }

    /// Builder-style setter.
    #[must_use]
    pub fn with(mut self, key: &str, value: ParamValue) -> Self {
        self.set(key, value);
        self
    }

    /// Sets a boolean.
    pub fn set_bool(&mut self, key: &str, v: bool) {
        self.set(key, ParamValue::Bool(v));
    }

    /// Sets a number.
    pub fn set_f64(&mut self, key: &str, v: f64) {
        self.set(key, ParamValue::Number(v));
    }

    /// Sets a text / choice.
    pub fn set_str(&mut self, key: &str, v: &str) {
        self.set(key, ParamValue::Text(v.to_string()));
    }

    /// Raw value.
    pub fn get(&self, key: &str) -> Option<&ParamValue> {
        self.0.get(key)
    }

    /// Boolean (with default).
    pub fn bool(&self, key: &str, default: bool) -> bool {
        match self.0.get(key) {
            Some(ParamValue::Bool(b)) => *b,
            Some(ParamValue::Number(v)) => *v != 0.0,
            _ => default,
        }
    }

    /// Number (with default).
    pub fn f64(&self, key: &str, default: f64) -> f64 {
        match self.0.get(key) {
            Some(ParamValue::Number(v)) => *v,
            Some(ParamValue::Text(s)) => crate::table::parse_number(s).unwrap_or(default),
            _ => default,
        }
    }

    /// Non-negative integer (with default).
    pub fn usize(&self, key: &str, default: usize) -> usize {
        let v = self.f64(key, default as f64);
        if v.is_finite() && v >= 0.0 { v.round() as usize } else { default }
    }

    /// Text / choice identifier (with default).
    pub fn str<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        match self.0.get(key) {
            Some(ParamValue::Text(s)) => s,
            _ => default,
        }
    }

    /// List of numbers (empty when missing).
    pub fn numbers(&self, key: &str) -> Vec<f64> {
        match self.0.get(key) {
            Some(ParamValue::Numbers(v)) => v.clone(),
            Some(ParamValue::Number(v)) => vec![*v],
            _ => Vec::new(),
        }
    }

    /// List of texts (empty when missing).
    pub fn texts(&self, key: &str) -> Vec<String> {
        match self.0.get(key) {
            Some(ParamValue::Texts(v)) => v.clone(),
            Some(ParamValue::Text(s)) => vec![s.clone()],
            _ => Vec::new(),
        }
    }

    /// Merges `other` over `self` (values of `other` win).
    #[must_use]
    pub fn merged(&self, other: &ParamSet) -> ParamSet {
        let mut out = self.clone();
        for (k, v) in &other.0 {
            out.0.insert(k.clone(), v.clone());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_access_and_json() {
        let mut p = ParamSet::new();
        p.set_bool("paired", true);
        p.set_f64("alpha", 0.05);
        p.set_str("test", "welch");
        p.set_str("constraints", "");
        p.set_str("id", "001");
        p.set("levels", ParamValue::Texts(vec!["01".into(), "02".into()]));
        p.set("bounds", ParamValue::Numbers(vec![f64::NEG_INFINITY, f64::INFINITY]));
        assert!(p.bool("paired", false));
        assert_eq!(p.f64("alpha", 0.0), 0.05);
        assert_eq!(p.str("test", "x"), "welch");
        assert_eq!(p.usize("missing", 3), 3);
        let json = serde_json::to_string(&p).unwrap();
        let back: ParamSet = serde_json::from_str(&json).unwrap();
        assert_eq!(back, p);
    }
}
