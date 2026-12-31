use glam::DVec3;
use serde::de::{Error, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

/// `"x"`, `"-z"`, or any direction as `[x, y, z]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Axis(pub DVec3);

impl<'de> Deserialize<'de> for Axis {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        from.deserialize_any(Either)
    }
}

struct Either;

impl<'de> Visitor<'de> for Either {
    type Value = Axis;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("an axis: \"x\", \"y\", \"z\", \"-x\", \"-y\", \"-z\" or [x, y, z]")
    }

    fn visit_str<E: Error>(self, name: &str) -> Result<Axis, E> {
        let (sign, letter) = match name.strip_prefix('-') {
            Some(rest) => (-1.0, rest),
            None => (1.0, name.strip_prefix('+').unwrap_or(name)),
        };
        let axis = match letter {
            "x" | "X" => DVec3::X,
            "y" | "Y" => DVec3::Y,
            "z" | "Z" => DVec3::Z,
            _ => return Err(E::invalid_value(serde::de::Unexpected::Str(name), &self)),
        };
        Ok(Axis(axis * sign))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Axis, A::Error> {
        let list = serde::de::value::SeqAccessDeserializer::new(seq);
        Ok(Axis(DVec3::from_array(<[f64; 3]>::deserialize(list)?)))
    }
}
