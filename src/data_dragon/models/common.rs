use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Number {
    Int(u16),
    Float(f32),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImageSpec {
    full: String,
    sprite: String,
    group: String,
    x: Number,
    y: Number,
    w: Number,
    h: Number,
}
