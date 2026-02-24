use crate::data_dragon::models::Champion;
use crate::data_dragon::models::common::{ImageSpec, Number};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct Item {
    #[serde(rename = "type")]
    _type: String,
    version: String,
    basic: ItemSpec,
    data: HashMap<String, ItemSpec>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemSpec {
    name: String,
    rune: Option<RuneSpec>,
    gold: GoldSpec,
    group: Option<String>,
    description: String,
    colloq: String,
    plaintext: String,
    consumed: Option<bool>,
    stacks: Option<Number>,
    depth: Option<Number>,
    consume_on_full: Option<bool>,
    from: Option<Vec<String>>,
    into: Option<Vec<String>>,
    special_recipe: Option<Number>,
    in_store: Option<bool>,
    hide_from_all: Option<bool>,
    required_champion: Option<String>,
    required_ally: Option<String>,
    stats: ItemStats,
    tags: Vec<String>,
    maps: HashMap<String, bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RuneSpec {
    #[serde(rename = "isrune")]
    is_rune: bool,
    tier: Number,
    #[serde(rename = "type")]
    _type: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GoldSpec {
    base: Number,
    total: Number,
    sell: Number,
    purchasable: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ItemStats {
    // this sucked
    #[serde(rename = "FlatHPPoolMod")]
    flat_hp_pool_mod: Option<Number>,
    #[serde(rename = "rFlatHPModPerLevel")]
    r_flat_hp_mod_per_level: Option<Number>,
    #[serde(rename = "FlatMPPoolMod")]
    flat_mp_pool_mod: Option<Number>,
    #[serde(rename = "rFlatMPModPerLevel")]
    r_flat_mp_mod_per_level: Option<Number>,
    #[serde(rename = "PercentHPPoolMod")]
    percent_hp_pool_mod: Option<Number>,
    #[serde(rename = "PercentMPPoolMod")]
    percent_mp_pool_mod: Option<Number>,
    #[serde(rename = "FlatHPRegenMod")]
    flat_hp_regen_mod: Option<Number>,
    #[serde(rename = "rFlatHPRegenModPerLevel")]
    r_flat_hp_regen_mod_per_level: Option<Number>,
    #[serde(rename = "PercentHPRegenMod")]
    percent_hp_regen_mod: Option<Number>,
    #[serde(rename = "FlatMPRegenMod")]
    flat_mp_regen_mod: Option<Number>,
    #[serde(rename = "rFlatMPRegenModPerLevel")]
    r_flat_mp_regen_mod_per_level: Option<Number>,
    #[serde(rename = "PercentMPRegenMod")]
    percent_mp_regen_mod: Option<Number>,
    #[serde(rename = "FlatArmorMod")]
    flat_armor_mod: Option<Number>,
    #[serde(rename = "rFlatArmorModPerLevel")]
    r_flat_armor_mod_per_level: Option<Number>,
    #[serde(rename = "PercentArmorMod")]
    percent_armor_mod: Option<Number>,
    #[serde(rename = "rFlatArmorPenetrationMod")]
    r_flat_armor_penetration_mod: Option<Number>,
    #[serde(rename = "rFlatArmorPenetrationModPerLevel")]
    r_flat_armor_penetration_mod_per_level: Option<Number>,
    #[serde(rename = "rPercentArmorPenetrationMod")]
    r_percent_armor_penetration_mod: Option<Number>,
    #[serde(rename = "rPercentArmorPenetrationModPerLevel")]
    r_percent_armor_penetration_mod_per_level: Option<Number>,
    #[serde(rename = "FlatPhysicalDamageMod")]
    flat_physical_damage_mod: Option<Number>,
    #[serde(rename = "rFlatPhysicalDamageModPerLevel")]
    r_flat_physical_damage_mod_per_level: Option<Number>,
    #[serde(rename = "PercentPhysicalDamageMod")]
    percent_physical_damage_mod: Option<Number>,
    #[serde(rename = "FlatMagicDamageMod")]
    flat_magic_damage_mod: Option<Number>,
    #[serde(rename = "rFlatMagicDamageModPerLevel")]
    r_flat_magic_damage_mod_per_level: Option<Number>,
    #[serde(rename = "PercentMagicDamageMod")]
    percent_magic_damage_mod: Option<Number>,
    #[serde(rename = "FlatMovementSpeedMod")]
    flat_movement_speed_mod: Option<Number>,
    #[serde(rename = "rFlatMovementSpeedModPerLevel")]
    r_flat_movement_speed_mod_per_level: Option<Number>,
    #[serde(rename = "PercentMovementSpeedMod")]
    percent_movement_speed_mod: Option<Number>,
    #[serde(rename = "rPercentMovementSpeedModPerLevel")]
    r_percent_movement_speed_mod_per_level: Option<Number>,
    #[serde(rename = "FlatAttackSpeedMod")]
    flat_attack_speed_mod: Option<Number>,
    #[serde(rename = "PercentAttackSpeedMod")]
    percent_attack_speed_mod: Option<Number>,
    #[serde(rename = "rPercentAttackSpeedModPerLevel")]
    r_percent_attack_speed_mod_per_level: Option<Number>,
    #[serde(rename = "rFlatDodgeMod")]
    r_flat_dodge_mod: Option<Number>,
    #[serde(rename = "rFlatDodgeModPerLevel")]
    r_flat_dodge_mod_per_level: Option<Number>,
    #[serde(rename = "PercentDodgeMod")]
    percent_dodge_mod: Option<Number>,
    #[serde(rename = "FlatCritChanceMod")]
    flat_crit_chance_mod: Option<Number>,
    #[serde(rename = "rFlatCritChanceModPerLevel")]
    r_flat_crit_chance_mod_per_level: Option<Number>,
    #[serde(rename = "PercentCritChanceMod")]
    percent_crit_chance_mod: Option<Number>,
    #[serde(rename = "FlatCritDamageMod")]
    flat_crit_damage_mod: Option<Number>,
    #[serde(rename = "rFlatCritDamageModPerLevel")]
    r_flat_crit_damage_mod_per_level: Option<Number>,
    #[serde(rename = "PercentCritDamageMod")]
    percent_crit_damage_mod: Option<Number>,
    #[serde(rename = "FlatBlockMod")]
    flat_block_mod: Option<Number>,
    #[serde(rename = "PercentBlockMod")]
    percent_block_mod: Option<Number>,
    #[serde(rename = "FlatSpellBlockMod")]
    flat_spell_block_mod: Option<Number>,
    #[serde(rename = "rFlatSpellBlockModPerLevel")]
    r_flat_spell_block_mod_per_level: Option<Number>,
    #[serde(rename = "PercentSpellBlockMod")]
    percent_spell_block_mod: Option<Number>,
    #[serde(rename = "FlatEXPBonus")]
    flat_exp_bonus: Option<Number>,
    #[serde(rename = "PercentEXPBonus")]
    percent_exp_bonus: Option<Number>,
    #[serde(rename = "rPercentCooldownMod")]
    r_percent_cooldown_mod: Option<Number>,
    #[serde(rename = "rPercentCooldownModPerLevel")]
    r_percent_cooldown_mod_per_level: Option<Number>,
    #[serde(rename = "rFlatTimeDeadMod")]
    r_flat_time_dead_mod: Option<Number>,
    #[serde(rename = "rFlatTimeDeadModPerLevel")]
    r_flat_time_dead_mod_per_level: Option<Number>,
    #[serde(rename = "rPercentTimeDeadMod")]
    r_percent_time_dead_mod: Option<Number>,
    #[serde(rename = "rPercentTimeDeadModPerLevel")]
    r_percent_time_dead_mod_per_level: Option<Number>,
    #[serde(rename = "rFlatGoldPer10Mod")]
    r_flat_gold_per_10_mod: Option<Number>,
    #[serde(rename = "rFlatMagicPenetrationMod")]
    r_flat_magic_penetration_mod: Option<Number>,
    #[serde(rename = "rFlatMagicPenetrationModPerLevel")]
    r_flat_magic_penetration_mod_per_level: Option<Number>,
    #[serde(rename = "rPercentMagicPenetrationMod")]
    r_percent_magic_penetration_mod: Option<Number>,
    #[serde(rename = "rPercentMagicPenetrationModPerLevel")]
    r_percent_magic_penetration_mod_per_level: Option<Number>,
    #[serde(rename = "FlatEnergyRegenMod")]
    flat_energy_regen_mod: Option<Number>,
    #[serde(rename = "rFlatEnergyRegenModPerLevel")]
    flat_energy_regen_mod_per_level: Option<Number>,
    #[serde(rename = "FlatEnergyPoolMod")]
    flat_energy_pool_mod: Option<Number>,
    #[serde(rename = "rFlatEnergyModPerLevel")]
    flat_energy_pool_mod_per_level: Option<Number>,
    #[serde(rename = "PercentLifeStealMod")]
    percent_life_steal_mod: Option<Number>,
    #[serde(rename = "PercentSpellVampMod")]
    percent_spell_vamp_mod: Option<Number>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;

    #[test]
    fn marshal_reference() {
        let item_handle = File::open("src/testdata/_item_reference.json").unwrap();
        let item: Item = serde_json::from_reader(item_handle).unwrap();
        println!("{:?}", item)
    }
}
