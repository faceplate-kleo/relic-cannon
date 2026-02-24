use crate::data_dragon::models::common::{ImageSpec, Number};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct Champion {
    #[serde(rename = "type")]
    _type: String,
    format: String,
    version: String,
    #[serde(flatten)]
    data: ChampDataWrapper,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChampDataWrapper {
    data: HashMap<String, ChampData>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub struct ChampData {
    id: String,
    key: String,
    name: String,
    title: String,
    image: ImageSpec,
    skins: Vec<Skin>,
    lore: String,
    blurb: String,
    #[serde(rename = "allytips")]
    ally_tips: Vec<String>,
    #[serde(rename = "enemytips")]
    enemy_tips: Vec<String>,
    tags: Vec<String>,
    #[serde(rename = "partype")]
    par_type: String,
    info: ChampInfo,
    stats: ChampStats,
    spells: Vec<Spell>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Skin {
    id: String,
    num: Number,
    name: String,
    chromas: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChampInfo {
    attack: Number,
    defense: Number,
    magic: Number,
    difficulty: Number,
}

// Holy Moses I hate how they did the field names

#[derive(Debug, Serialize, Deserialize)]
pub struct ChampStats {
    hp: Number,
    #[serde(rename = "hpperlevel")]
    hp_per_level: Number,
    mp: Number,
    #[serde(rename = "mpperlevel")]
    mp_per_level: Number,
    #[serde(rename = "movespeed")]
    move_speed: Number,
    armor: Number,
    #[serde(rename = "armorperlevel")]
    armor_per_level: Number,
    #[serde(rename = "spellblock")]
    spell_block: Number,
    #[serde(rename = "spellblockperlevel")]
    spell_block_per_level: Number,
    #[serde(rename = "attackrange")]
    attack_range: Number,
    #[serde(rename = "hpregen")]
    hp_regen: Number,
    #[serde(rename = "hpregenperlevel")]
    hp_regen_per_level: Number,
    #[serde(rename = "mpregen")]
    mp_regen: Number,
    #[serde(rename = "mpregenperlevel")]
    mp_regen_per_level: Number,
    crit: Number,
    #[serde(rename = "critperlevel")]
    crit_per_level: Number,
    #[serde(rename = "attackdamage")]
    attack_damage: Number,
    #[serde(rename = "attackdamageperlevel")]
    attack_damage_per_level: Number,
    #[serde(rename = "attackspeed")]
    attack_speed: Number,
    #[serde(rename = "attackspeedperlevel")]
    attack_speed_per_level: Number,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Spell {
    id: String,
    name: String,
    description: String,
    tooltip: String,
    #[serde(rename = "maxrank")]
    max_rank: Number,
    cooldown: Vec<Number>,
    cooldown_burn: String,
    cost: Vec<Number>,
    cost_burn: String,
    #[serde(rename = "datavalues")]
    data_values: DataValues,
    effect: Vec<Option<Vec<Number>>>, // what the fuck is that
    effect_burn: Vec<Option<String>>,
    vars: Vec<String>, // maybe?
    cost_type: String,
    #[serde(rename = "maxammo")]
    max_ammo: String,
    range: Vec<Number>,
    range_burn: String,
    image: ImageSpec,
    resource: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LevelTip {
    label: Vec<String>,
    effect: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DataValues {} // ?

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    #[test]
    fn marshal_reference() {
        let senna_handle = File::open("src/testdata/_senna_reference.json").unwrap();
        let senna: Champion = serde_json::from_reader(senna_handle).unwrap();
        println!("{:?}", senna)
    }
}
