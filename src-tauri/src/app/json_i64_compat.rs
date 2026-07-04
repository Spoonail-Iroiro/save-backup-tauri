use serde::{Deserialize, Deserializer, Serializer};

pub fn serialize<S: Serializer>(val: &i64, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(val)
}

pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
    let s = String::deserialize(deserializer)?;
    let rtn: i64 = s.parse().map_err(serde::de::Error::custom)?;
    Ok(rtn)
}
