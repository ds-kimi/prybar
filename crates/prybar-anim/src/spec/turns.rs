use serde::de::value::{MapAccessDeserializer, SeqAccessDeserializer};
use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use super::Turn;

/// One turn, or a list of them done one after the other. By hand, as an
/// untagged enum would swallow which field is wrong.
pub fn turns<'de, D: Deserializer<'de>>(from: D) -> Result<Vec<Turn>, D::Error> {
    from.deserialize_any(OneOrMany)
}

struct OneOrMany;

impl<'de> Visitor<'de> for OneOrMany {
    type Value = Vec<Turn>;

    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("{\"axis\": \"x\", \"deg\": 20} or a list of those")
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Vec<Turn>, A::Error> {
        Turn::deserialize(MapAccessDeserializer::new(map)).map(|t| vec![t])
    }

    fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Vec<Turn>, A::Error> {
        Vec::deserialize(SeqAccessDeserializer::new(seq))
    }
}
