use serde::de::{Error as _, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use super::Ease;

const NAMES: &[&str] = &["linear", "in", "out", "inout", "hold", "snap"];

impl<'de> Deserialize<'de> for Ease {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        from.deserialize_any(Either)
    }
}

/// By hand, as an untagged enum would not say which names there are.
struct Either;

impl<'de> Visitor<'de> for Either {
    type Value = Ease;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("an ease: \"inout\", or a curve as [x1, y1, x2, y2]")
    }

    fn visit_str<E: serde::de::Error>(self, name: &str) -> Result<Ease, E> {
        Ok(match name {
            "linear" => Ease::Linear,
            "in" => Ease::In,
            "out" => Ease::Out,
            "inout" => Ease::InOut,
            "hold" => Ease::Hold,
            "snap" => Ease::Snap,
            _ => return Err(E::unknown_variant(name, NAMES)),
        })
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Ease, A::Error> {
        let mut c = [0.0; 4];
        for (i, n) in c.iter_mut().enumerate() {
            let next = seq.next_element()?;
            *n = next.ok_or_else(|| A::Error::invalid_length(i, &self))?;
        }
        match seq.next_element::<serde::de::IgnoredAny>()? {
            Some(_) => Err(A::Error::invalid_length(5, &self)),
            None => Ok(Ease::Curve(c)),
        }
    }
}
