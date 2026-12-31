use serde::de::value::MapAccessDeserializer;
use serde::de::{Error, MapAccess, Unexpected, Visitor};
use serde::{Deserialize, Deserializer};

use super::Like;
use crate::spec::Ease;

/// The shape of a hand at one time: the fingers below `bone`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hand {
    pub t: f64,
    pub bone: String,
    pub shape: Shape,
    /// How far from the base pose to the shape, 0 to 1. All of it when
    /// absent.
    pub amount: Option<f64>,
    /// Finger bones this is for, with those below them. All when absent.
    #[serde(default)]
    pub only: Vec<String>,
    #[serde(default)]
    pub ease: Ease,
}

/// Always one the model has itself: no fingers are made up.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum Shape {
    /// As in the base.
    #[default]
    Base,
    /// The straightest fingers of all its sequences.
    Open,
    /// The most bent ones.
    Fist,
    Like(Like),
}

impl<'de> Deserialize<'de> for Shape {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        from.deserialize_any(Either)
    }
}

/// By hand, as an untagged enum would swallow which field is wrong.
struct Either;

impl<'de> Visitor<'de> for Either {
    type Value = Shape;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("\"open\", \"fist\", \"base\" or {\"sequence\": \"reload\", \"frame\": 35}")
    }

    fn visit_str<E: Error>(self, name: &str) -> Result<Shape, E> {
        match name {
            "base" => Ok(Shape::Base),
            "open" => Ok(Shape::Open),
            "fist" => Ok(Shape::Fist),
            _ => Err(E::invalid_value(Unexpected::Str(name), &self)),
        }
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Shape, A::Error> {
        Like::deserialize(MapAccessDeserializer::new(map)).map(Shape::Like)
    }
}
