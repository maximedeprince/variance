//! Serialization of numbers that may be missing or infinite.
//!
//! JSON has no NaN or infinity: `serde_json` writes them as `null`, then refuses `null` for
//! an `f64` when reading, so a project holding a single undefined statistic (a standard
//! deviation of one value, a P value of a degenerate test…) could be saved but never opened
//! again. Fields that may hold such values use these helpers with `#[serde(with = …)]`:
//! NaN is written `null`, infinities `"inf"` and `"-inf"`, and all three are read back
//! (finite numbers are written as usual, so files stay readable by any JSON tool).

use serde::de::{self, Deserializer, SeqAccess, Visitor};
use serde::ser::{SerializeSeq, SerializeTuple, Serializer};
use std::fmt;

/// Writes a number: NaN as `null`, infinities as strings.
fn write<S: Serializer>(v: f64, s: S) -> Result<S::Ok, S::Error> {
    if v.is_finite() {
        s.serialize_f64(v)
    } else if v.is_nan() {
        s.serialize_none()
    } else if v > 0.0 {
        s.serialize_str("inf")
    } else {
        s.serialize_str("-inf")
    }
}

/// Reads a number written by [`write`], or a plain JSON number.
struct NumberVisitor;

impl<'de> Visitor<'de> for NumberVisitor {
    type Value = f64;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a number, null, \"inf\" or \"-inf\"")
    }

    fn visit_f64<E: de::Error>(self, v: f64) -> Result<f64, E> {
        Ok(v)
    }

    fn visit_i64<E: de::Error>(self, v: i64) -> Result<f64, E> {
        Ok(v as f64)
    }

    fn visit_u64<E: de::Error>(self, v: u64) -> Result<f64, E> {
        Ok(v as f64)
    }

    fn visit_none<E: de::Error>(self) -> Result<f64, E> {
        Ok(f64::NAN)
    }

    fn visit_unit<E: de::Error>(self) -> Result<f64, E> {
        Ok(f64::NAN)
    }

    fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<f64, D::Error> {
        d.deserialize_any(NumberVisitor)
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<f64, E> {
        match v.trim().to_ascii_lowercase().as_str() {
            "inf" | "+inf" | "infinity" => Ok(f64::INFINITY),
            "-inf" | "-infinity" => Ok(f64::NEG_INFINITY),
            "nan" | "" => Ok(f64::NAN),
            other => other.parse().map_err(|_| E::invalid_value(de::Unexpected::Str(v), &self)),
        }
    }
}

/// Reads a number written by [`write`], or a plain JSON number.
fn read<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
    d.deserialize_any(NumberVisitor)
}

/// One number.
pub mod f64 {
    use super::{Deserializer, Serializer, f64, read, write};

    /// Writes a number (NaN as `null`, infinities as strings).
    ///
    /// # Errors
    ///
    /// Returns the error of the serializer `s`.
    pub fn serialize<S: Serializer>(v: &f64, s: S) -> Result<S::Ok, S::Error> {
        write(*v, s)
    }

    /// Reads a number written by [`serialize`] (or a plain JSON number).
    ///
    /// # Errors
    ///
    /// Returns an error when the value is neither a number, `null`, nor a string naming an
    /// infinity.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<f64, D::Error> {
        read(d)
    }
}

/// Wrapper giving a number the rules above inside sequences.
struct Num(f64);

impl serde::Serialize for Num {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        write(self.0, s)
    }
}

impl<'de> serde::Deserialize<'de> for Num {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Num, D::Error> {
        read(d).map(Num)
    }
}

/// A list of numbers.
pub mod vec {
    use super::{Deserializer, Num, SeqAccess, SerializeSeq, Serializer, Visitor, f64, fmt};

    /// Writes the numbers.
    ///
    /// # Errors
    ///
    /// Returns the error of the serializer `s`.
    pub fn serialize<S: Serializer>(v: &[f64], s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(Some(v.len()))?;
        for x in v {
            seq.serialize_element(&Num(*x))?;
        }
        seq.end()
    }

    /// Reads the numbers.
    ///
    /// # Errors
    ///
    /// Returns an error when the value is not a sequence of such numbers.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<f64>, D::Error> {
        struct V;
        impl<'de> Visitor<'de> for V {
            type Value = Vec<f64>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a list of numbers")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Vec<f64>, A::Error> {
                let mut out = Vec::with_capacity(a.size_hint().unwrap_or(0));
                while let Some(Num(x)) = a.next_element()? {
                    out.push(x);
                }
                Ok(out)
            }
        }
        d.deserialize_seq(V)
    }
}

/// A list of (x, y) points.
pub mod pairs {
    use super::{
        Deserializer, Num, SeqAccess, SerializeSeq, SerializeTuple, Serializer, Visitor, de, f64,
        fmt,
    };

    /// A point `(x, y)` read with the rules above.
    struct Pair(f64, f64);

    impl serde::Serialize for Pair {
        fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            let mut t = s.serialize_tuple(2)?;
            t.serialize_element(&Num(self.0))?;
            t.serialize_element(&Num(self.1))?;
            t.end()
        }
    }

    impl<'de> serde::Deserialize<'de> for Pair {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Pair, D::Error> {
            struct V;
            impl<'de> Visitor<'de> for V {
                type Value = Pair;
                fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.write_str("a pair of numbers")
                }
                fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Pair, A::Error> {
                    let Num(x) =
                        a.next_element()?.ok_or_else(|| de::Error::invalid_length(0, &self))?;
                    let Num(y) =
                        a.next_element()?.ok_or_else(|| de::Error::invalid_length(1, &self))?;
                    Ok(Pair(x, y))
                }
            }
            d.deserialize_tuple(2, V)
        }
    }

    /// Writes the points.
    ///
    /// # Errors
    ///
    /// Returns the error of the serializer `s`.
    pub fn serialize<S: Serializer>(v: &[(f64, f64)], s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(Some(v.len()))?;
        for (x, y) in v {
            seq.serialize_element(&Pair(*x, *y))?;
        }
        seq.end()
    }

    /// Reads the points.
    ///
    /// # Errors
    ///
    /// Returns an error when the value is not a sequence of pairs of such numbers.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<(f64, f64)>, D::Error> {
        let v: Vec<Pair> = serde::Deserialize::deserialize(d)?;
        Ok(v.into_iter().map(|Pair(x, y)| (x, y)).collect())
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Serialize, Deserialize)]
    struct S {
        #[serde(with = "super::f64")]
        a: f64,
        #[serde(with = "super::f64")]
        b: f64,
        #[serde(with = "super::f64")]
        c: f64,
        #[serde(with = "super::vec")]
        v: Vec<f64>,
        #[serde(with = "super::pairs")]
        p: Vec<(f64, f64)>,
    }

    #[test]
    fn missing_and_infinite_numbers_survive_json() {
        let s = S {
            a: f64::NAN,
            b: f64::INFINITY,
            c: 1.5,
            v: vec![1.0, f64::NAN, f64::NEG_INFINITY],
            p: vec![(0.0, f64::NAN), (2.0, 3.0)],
        };
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(
            json,
            r#"{"a":null,"b":"inf","c":1.5,"v":[1.0,null,"-inf"],"p":[[0.0,null],[2.0,3.0]]}"#
        );
        let back: S = serde_json::from_str(&json).unwrap();
        assert!(back.a.is_nan());
        assert_eq!(back.b, f64::INFINITY);
        assert_eq!(back.c, 1.5);
        assert!(back.v[1].is_nan() && back.v[2] == f64::NEG_INFINITY);
        assert!(back.p[0].1.is_nan() && back.p[1] == (2.0, 3.0));
        // Integers and plain numbers written by other tools are read too.
        let other: S =
            serde_json::from_str(r#"{"a":1,"b":2.5,"c":-3,"v":[4],"p":[[1,2]]}"#).unwrap();
        assert_eq!((other.a, other.b, other.c), (1.0, 2.5, -3.0));
    }
}
