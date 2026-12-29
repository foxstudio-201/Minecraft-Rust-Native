use crate::{assets::Reference, world::*};
use serde_json::Value;
use std::{collections::BTreeMap, path::Path};
pub fn hardness(name: &str) -> Option<(f32, bool)> {
    if let Some(id) = terrain_id(name) {
        return match terrain_extra(id).unwrap() {
            "tuff" => Some((1.5, false)),
            "calcite" => Some((0.75, false)),
            "cinnabar" => Some((1.5, false)),
            "coarse_dirt" => Some((0.5, true)),
            "mud" => Some((0.5, true)),
            "mycelium" => Some((0.600000024, true)),
            "packed_ice" => Some((0.5, true)),
            "podzol" => Some((0.5, true)),
            "red_sand" => Some((0.5, true)),
            "snow_block" => Some((0.200000003, false)),
            "sulfur" => Some((1.5, false)),
            "terracotta" => Some((1.25, false)),
            "orange_terracotta" => Some((1.25, false)),
            "yellow_terracotta" => Some((1.25, false)),
            "brown_terracotta" => Some((1.25, false)),
            "red_terracotta" => Some((1.25, false)),
            "white_terracotta" => Some((1.25, false)),
            "light_gray_terracotta" => Some((1.25, false)),
            _ => None,
        };
    }
    match name.strip_prefix("minecraft:").unwrap_or(name) {
        "big_dripleaf" | "big_dripleaf_stem" => Some((0.1, true)),
        "cactus" => Some((0.4, true)),
        "cocoa" => Some((0.2, true)),
        "cactus_flower" | "dead_bush" | "short_dry_grass" | "tall_dry_grass" => Some((0., true)),
        "sugar_cane" | "small_dripleaf" | "hanging_roots" | "spore_blossom" | "cave_vines"
        | "cave_vines_plant" => Some((0., true)),
        "rooted_dirt" => Some((0.5, true)),
        "moss_block" | "pale_moss_block" | "moss_carpet" | "pale_moss_carpet" => Some((0.1, true)),
        "azalea" | "flowering_azalea" => Some((0., true)),
        "ice" | "frosted_ice" | "brittle_ice" => Some((0.5, true)),
        "snow" => Some((0.1, false)),
        "glow_lichen" => Some((0.2, true)),
        "dripstone_block" => Some((1.5, false)),
        "pointed_dripstone" => Some((1.5, true)),
        "ice_crystal" => Some((1.5, true)),
        "clay" => Some((0.6, true)),
        "magma_block" => Some((0.5, false)),
        "emerald_ore" => Some((3., false)),
        "deepslate_emerald_ore" => Some((4.5, false)),
        "grass_block" => Some((0.600000024f32, true)),
        "dirt" => Some((0.500000000f32, true)),
        "stone" => Some((1.50000000f32, false)),
        "oak_log"
        | "birch_log"
        | "spruce_log"
        | "acacia_log"
        | "jungle_log"
        | "stripped_jungle_log"
        | "jungle_wood"
        | "stripped_jungle_wood" => Some((2.00000000f32, true)),
        "oak_leaves"
        | "birch_leaves"
        | "spruce_leaves"
        | "acacia_leaves"
        | "jungle_leaves"
        | "azalea_leaves"
        | "flowering_azalea_leaves" => Some((0.200000003f32, true)),
        "vine" => Some((0.2, true)),
        "brown_mushroom" | "red_mushroom" => Some((0., true)),
        "sand" => Some((0.500000000f32, true)),
        "oak_planks" => Some((2.00000000f32, true)),
        "bedrock" => Some((-1.00000000f32, true)),
        "oak_slab" => Some((2.00000000f32, true)),
        "oak_stairs" => Some((2.00000000f32, true)),
        "oak_fence" => Some((2.00000000f32, true)),
        "short_grass" | "tall_grass" | "fern" | "large_fern" => Some((0.00000000f32, true)),
        "oak_sapling" | "birch_sapling" | "spruce_sapling" | "acacia_sapling"
        | "jungle_sapling" => Some((0., true)),
        "wheat" => Some((0., true)),
        "farmland" => Some((0.6, true)),
        "furnace" => Some((3.5, false)),
        "dandelion" | "poppy" | "lilac" | "rose_bush" | "peony" | "lily_of_the_valley"
        | "allium" | "azure_bluet" | "red_tulip" | "orange_tulip" | "white_tulip"
        | "pink_tulip" | "oxeye_daisy" | "cornflower" => Some((0.00000000f32, true)),
        "cobblestone" => Some((2.00000000f32, false)),
        "mossy_cobblestone" => Some((2.00000000f32, false)),
        "granite" => Some((1.50000000f32, false)),
        "polished_granite" => Some((1.50000000f32, false)),
        "diorite" => Some((1.50000000f32, false)),
        "polished_diorite" => Some((1.50000000f32, false)),
        "andesite" => Some((1.50000000f32, false)),
        "polished_andesite" => Some((1.50000000f32, false)),
        "sandstone" => Some((0.800000012f32, false)),
        "red_sandstone" => Some((0.800000012f32, false)),
        "bricks" => Some((2.00000000f32, false)),
        "stone_bricks" => Some((1.50000000f32, false)),
        "mossy_stone_bricks" => Some((1.50000000f32, false)),
        "cracked_stone_bricks" => Some((1.50000000f32, false)),
        "chiseled_stone_bricks" => Some((1.50000000f32, false)),
        "spruce_planks" => Some((2.00000000f32, true)),
        "birch_planks" => Some((2.00000000f32, true)),
        "jungle_planks" => Some((2.00000000f32, true)),
        "acacia_planks" => Some((2.00000000f32, true)),
        "dark_oak_planks" => Some((2.00000000f32, true)),
        "mangrove_planks" => Some((2.00000000f32, true)),
        "cherry_planks" => Some((2.00000000f32, true)),
        "bamboo_planks" => Some((2.00000000f32, true)),
        "pale_oak_planks" => Some((2.00000000f32, true)),
        "obsidian" => Some((50.0000000f32, false)),
        "coal_block" => Some((5.00000000f32, false)),
        "iron_block" => Some((5.00000000f32, false)),
        "glowstone" => Some((0.300000012f32, true)),
        "deepslate" => Some((3.00000000f32, false)),
        "gravel" => Some((0.600000024f32, true)),
        "copper_ore" => Some((3.00000000f32, false)),
        "deepslate_copper_ore" => Some((4.5, false)),
        "powder_snow" => Some((0.25, true)),
        "coal_ore" => Some((3., false)),
        "deepslate_coal_ore" => Some((4.5, false)),
        "iron_ore" => Some((3., false)),
        "deepslate_iron_ore" => Some((4.5, false)),
        "redstone_block" => Some((5., false)),
        "gold_ore" | "redstone_ore" | "diamond_ore" | "lapis_ore" => Some((3., false)),
        "deepslate_gold_ore"
        | "deepslate_redstone_ore"
        | "deepslate_diamond_ore"
        | "deepslate_lapis_ore" => Some((4.5, false)),
        "raw_iron_block" => Some((5., false)),
        "raw_copper_block" => Some((5.00000000f32, false)),
        "basalt" => Some((1.25000000f32, false)),
        "soul_soil" => Some((0.500000000f32, true)),
        "blue_ice" => Some((2.79999995f32, true)),
        "crafting_table" => Some((2.50000000f32, true)),
        "cobbled_deepslate" => Some((3.5, false)),
        _ => None,
    }
}
pub fn progress(name: &str, ground: bool, eye_water: bool) -> Option<f32> {
    let (hardness, correct) = hardness(name)?;
    if hardness == -1. {
        return Some(0.);
    }
    let mut speed = 1f32;
    if eye_water {
        speed *= 0.2;
    }
    if !ground {
        speed /= 5.;
    }
    Some(speed / hardness / if correct { 30. } else { 100. })
}
pub fn consume_placement(count: u8, success: bool) -> u8 {
    if success {
        count.saturating_sub(1)
    } else {
        count
    }
}
// Original loot tables read from installed JAR, deterministic hand context only; unsupported random/effect branches remain explicit.
pub struct Loot {
    copper: bool,
    leaf: bool,
    birch_leaf: bool,
    spruce_leaf: bool,
    acacia_leaf: bool,
    jungle_leaf: bool,
    cocoa: bool,
    azalea_leaf: bool,
    tall_grass: bool,
    fern: bool,
    large_fern: bool,
    decorator: bool,
    forest_flower: bool,
    cave_vines: bool,
    spore_blossom: bool,
    hanging_roots: bool,
    dripleaf: bool,
    sugar_cane: bool,
    cactus: bool,
    cracking_ice: bool,
    dry_vegetation: bool,
    wheat: bool,
    random: std::collections::BTreeSet<NativeId>,
    by_state: BTreeMap<NativeId, Option<Vec<ItemStack>>>,
    by_tool: BTreeMap<NativeId, Option<Vec<ItemStack>>>,
    by_stone: BTreeMap<NativeId, Option<Vec<ItemStack>>>,
    by_shovel: BTreeMap<NativeId, Option<Vec<ItemStack>>>,
}
fn cond(v: &Value, block: NativeId) -> Option<bool> {
    if v.is_null() {
        return Some(true);
    }
    if let Some(s) = v.as_str() {
        return match s {
            "minecraft:tool/can_silk_touch" | "minecraft:tool/can_shear" => Some(false),
            _ => None,
        };
    }
    if let Some(arr) = v.as_array() {
        let mut result = true;
        for c in arr {
            result &= cond(c, block)?;
        }
        return Some(result);
    }
    match v["type"].as_str()? {
        "minecraft:survives_explosion" => Some(true),
        "minecraft:entity_properties"
            if v["entity"] == "this"
                && v["predicate"].as_object().is_some_and(|p| p.is_empty()) =>
        {
            Some(true)
        }
        "minecraft:match_block" => {
            let state = crate::palette::game_state(block);
            let name = v["blocks"].as_str()?;
            if state.name != name {
                return Some(false);
            }
            for (k, val) in v["state"].as_object()? {
                if state.properties.get(k).map(String::as_str) != val.as_str() {
                    return Some(false);
                }
            }
            Some(true)
        }
        "minecraft:inverted" => Some(!cond(&v["term"], block)?),
        _ => None,
    }
}
fn entry(v: &Value, b: NativeId) -> Option<(bool, Vec<ItemStack>)> {
    if !cond(&v["condition"], b)? {
        return Some((false, vec![]));
    }
    match v["type"].as_str()? {
        "minecraft:alternatives" => {
            for child in v["children"].as_array()? {
                let (ok, loot) = entry(child, b)?;
                if ok {
                    return Some((true, loot));
                }
            }
            Some((false, vec![]))
        }
        "minecraft:item" => {
            let id = crate::craft::item_id(v["name"].as_str()?)?;
            let mut count = 1;
            if let Some(mods) = v.get("modifier") {
                let mods = if let Some(a) = mods.as_array() {
                    a.iter().collect::<Vec<_>>()
                } else {
                    vec![mods]
                };
                for m in mods {
                    if cond(&m["condition"], b)? {
                        match m["type"].as_str()? {
                            "minecraft:set_count" => count = m["count"].as_u64()? as u8,
                            "minecraft:explosion_decay" => {}
                            // The source furnace copies only custom_name from block entity;
                            // native furnaces have no custom-name component, so this is identity.
                            "minecraft:copy_components"
                                if furnace(b)
                                    && m["source"] == "block_entity"
                                    && m["include"].as_array().is_some_and(|a| {
                                        a.len() == 1 && a[0] == "minecraft:custom_name"
                                    }) => {}
                            "minecraft:apply_bonus"
                                if matches!(
                                    b,
                                    COAL_ORE | DEEPSLATE_COAL_ORE | IRON_ORE | DEEPSLATE_IRON_ORE
                                ) && m["enchantment"] == "minecraft:fortune"
                                    && m["formula"] == "minecraft:ore_drops" => {}
                            _ => return None,
                        }
                    }
                }
            }
            Some((true, vec![ItemStack::new(id, count)]))
        }
        _ => None,
    }
}
pub fn random_key(b: NativeId) -> Option<&'static str> {
    if crate::dry_vegetation::is(b) {
        return match b {
            crate::dry_vegetation::DEAD => Some("minecraft:blocks/dead_bush"),
            crate::dry_vegetation::SHORT => Some("minecraft:blocks/short_dry_grass"),
            crate::dry_vegetation::TALL => Some("minecraft:blocks/tall_dry_grass"),
            _ => None,
        };
    }
    match b {
        LEAVES => Some("minecraft:blocks/oak_leaves"),
        crate::birch_tree::LEAF_END => Some("minecraft:blocks/birch_leaves"),
        crate::spruce_tree::LEAF_END => Some("minecraft:blocks/spruce_leaves"),
        crate::acacia_tree::LEAF_END => Some("minecraft:blocks/acacia_leaves"),
        crate::jungle_tree::LEAF_END => Some("minecraft:blocks/jungle_leaves"),
        crate::azalea_leaf::END => Some("minecraft:blocks/azalea_leaves"),
        crate::azalea_leaf::FLOWER_END => Some("minecraft:blocks/flowering_azalea_leaves"),
        WHEAT_END => Some("minecraft:blocks/wheat"),
        GRAVEL => Some("minecraft:blocks/gravel"),
        DEEPSLATE_COPPER_ORE => Some("minecraft:blocks/deepslate_copper_ore"),
        GOLD_ORE => Some("minecraft:blocks/gold_ore"),
        DEEPSLATE_GOLD_ORE => Some("minecraft:blocks/deepslate_gold_ore"),
        REDSTONE_ORE => Some("minecraft:blocks/redstone_ore"),
        DEEPSLATE_REDSTONE_ORE => Some("minecraft:blocks/deepslate_redstone_ore"),
        DIAMOND_ORE => Some("minecraft:blocks/diamond_ore"),
        DEEPSLATE_DIAMOND_ORE => Some("minecraft:blocks/deepslate_diamond_ore"),
        LAPIS_ORE => Some("minecraft:blocks/lapis_ore"),
        DEEPSLATE_LAPIS_ORE => Some("minecraft:blocks/deepslate_lapis_ore"),
        EMERALD_ORE => Some("minecraft:blocks/emerald_ore"),
        DEEPSLATE_EMERALD_ORE => Some("minecraft:blocks/deepslate_emerald_ore"),
        GLOWSTONE => Some("minecraft:blocks/glowstone"),
        SHORT_GRASS => Some("minecraft:blocks/short_grass"),
        crate::tall_grass::LOWER => Some("minecraft:blocks/tall_grass"),
        crate::fern::LOWER => Some("minecraft:blocks/large_fern"),
        crate::fern::FERN => Some("minecraft:blocks/fern"),
        _ => None,
    }
}
pub fn random_roll(b: NativeId, rng: &mut crate::worldgen::Xoroshiro) -> ItemStack {
    if crate::dry_vegetation::is(b) {
        return crate::dry_vegetation::loot(b, false, false, rng).unwrap_or(ItemStack::EMPTY);
    }
    match b {
        DEEPSLATE_COPPER_ORE => ItemStack::new(RAW_COPPER, (rng.next_int(4) + 2) as u8),
        GOLD_ORE | DEEPSLATE_GOLD_ORE => ItemStack::new(RAW_GOLD, 1),
        EMERALD_ORE | DEEPSLATE_EMERALD_ORE => ItemStack::new(EMERALD, 1),
        REDSTONE_ORE | DEEPSLATE_REDSTONE_ORE => {
            let count = 4 + rng.next_int(2);
            rng.next_int(1);
            ItemStack::new(REDSTONE_DUST, count as u8)
        }
        DIAMOND_ORE | DEEPSLATE_DIAMOND_ORE => ItemStack::new(DIAMOND, 1),
        LAPIS_ORE | DEEPSLATE_LAPIS_ORE => {
            ItemStack::new(LAPIS_LAZULI, (4 + rng.next_int(6)) as u8)
        }
        GRAVEL => ItemStack::new(
            if rng.next_float() < 0.1 {
                FLINT
            } else {
                GRAVEL
            },
            1,
        ),
        GLOWSTONE => {
            let n = rng.next_int(3) + 2;
            rng.next_int(1);
            ItemStack::new(GLOWSTONE_DUST, n as u8)
        }
        crate::tall_grass::LOWER
        | crate::tall_grass::UPPER
        | crate::fern::LOWER
        | crate::fern::UPPER => {
            if rng.next_float() < 0.125 {
                ItemStack::new(WHEAT_SEEDS, 1)
            } else {
                ItemStack::EMPTY
            }
        }
        SHORT_GRASS | crate::fern::FERN => {
            if rng.next_float() < 0.125 {
                rng.next_int(1);
                ItemStack::new(WHEAT_SEEDS, 1)
            } else {
                ItemStack::EMPTY
            }
        }
        _ => ItemStack::EMPTY,
    }
}
pub fn leaf_roll(rng: &mut crate::worldgen::Xoroshiro) -> Vec<ItemStack> {
    let mut items = vec![];
    if rng.next_float() < 0.05 {
        items.push(ItemStack::new(OAK_SAPLING_ITEM, 1));
    }
    if rng.next_float() < 0.02 {
        items.push(ItemStack::new(STICK, (rng.next_int(2) + 1) as u8));
    }
    if rng.next_float() < 0.005 {
        items.push(ItemStack::new(APPLE, 1));
    }
    items
}
fn leaf_schema(r: &mut Reference) -> Option<bool> {
    let v: Value = serde_json::from_slice(
        &r.read("data/minecraft/loot_table/blocks/oak_leaves.json")
            .ok()?,
    )
    .ok()?;
    let p = v["pools"].as_array()?;
    if p.len() != 3
        || v["random_sequence"] != "minecraft:blocks/oak_leaves"
        || p.iter()
            .any(|p| p["rolls"] != 1 || p["entries"].as_array().is_none_or(|e| e.len() != 1))
    {
        return Some(false);
    }
    let a = &p[0]["entries"][0];
    let b = &p[1]["entries"][0];
    let c = &p[2]["entries"][0];
    let m = &b["modifier"][0];
    Some(
        a["type"] == "minecraft:alternatives"
            && a["children"].as_array()?.len() == 2
            && a["children"][0]["condition"]["type"] == "minecraft:any_of"
            && a["children"][0]["condition"]["terms"]
                == serde_json::json!(["minecraft:tool/can_shear", "minecraft:tool/can_silk_touch"])
            && a["children"][1]["name"] == "minecraft:oak_sapling"
            && a["children"][1]["condition"]["terms"][1]["chances"][0] == 0.05
            && p[1]["condition"]["type"] == "minecraft:inverted"
            && p[2]["condition"] == p[1]["condition"]
            && b["name"] == "minecraft:stick"
            && b["condition"]["chances"][0] == 0.02
            && m["type"] == "minecraft:set_count"
            && m["count"]["min"] == 1
            && m["count"]["max"] == 2
            && c["name"] == "minecraft:apple"
            && c["condition"]["terms"][1]["chances"][0] == 0.005,
    )
}
fn random_schema(r: &mut Reference, b: NativeId) -> Option<bool> {
    let key = random_key(b)?;
    let v: Value = serde_json::from_slice(
        &r.read(&format!(
            "data/minecraft/loot_table/{}.json",
            key.strip_prefix("minecraft:")?
        ))
        .ok()?,
    )
    .ok()?;
    let p = &v["pools"][0];
    let a = &p["entries"][0];
    let x = &a["children"][1];
    let m = &x["modifier"];
    let valid = v["random_sequence"] == key
        && v["pools"].as_array()?.len() == 1
        && p["entries"].as_array()?.len() == 1
        && p["rolls"] == 1
        && a["type"] == "minecraft:alternatives"
        && a["children"].as_array()?.len() == 2;
    Some(
        valid
            && match b {
                GRAVEL => {
                    a["children"][0]["condition"] == "minecraft:tool/can_silk_touch"
                        && x["type"] == "minecraft:alternatives"
                        && x["condition"]["type"] == "minecraft:survives_explosion"
                        && x["children"].as_array()?.len() == 2
                        && x["children"][0]["name"] == "minecraft:flint"
                        && x["children"][0]["condition"]["type"] == "minecraft:table_bonus"
                        && x["children"][0]["condition"]["chances"][0] == 0.1
                        && x["children"][1]["name"] == "minecraft:gravel"
                }
                b if deep_ore_name(b).is_some() => {
                    let (item, count, formula) = match b {
                        GOLD_ORE | DEEPSLATE_GOLD_ORE => ("raw_gold", None, "minecraft:ore_drops"),
                        REDSTONE_ORE | DEEPSLATE_REDSTONE_ORE => {
                            ("redstone", Some((4, 5)), "minecraft:uniform_bonus_count")
                        }
                        EMERALD_ORE | DEEPSLATE_EMERALD_ORE => {
                            ("emerald", None, "minecraft:ore_drops")
                        }
                        DIAMOND_ORE | DEEPSLATE_DIAMOND_ORE => {
                            ("diamond", None, "minecraft:ore_drops")
                        }
                        LAPIS_ORE | DEEPSLATE_LAPIS_ORE => {
                            ("lapis_lazuli", Some((4, 9)), "minecraft:ore_drops")
                        }
                        _ => unreachable!(),
                    };
                    let i = usize::from(count.is_some());
                    a["children"][0]["condition"] == "minecraft:tool/can_silk_touch"
                        && a["children"][0]["name"]
                            == format!("minecraft:{}", deep_ore_name(b).unwrap())
                        && x["name"] == format!("minecraft:{item}")
                        && m.as_array()?.len() == i + 2
                        && count.is_none_or(|(lo, hi)| {
                            m[0]["type"] == "minecraft:set_count"
                                && m[0]["count"]["type"] == "minecraft:uniform"
                                && m[0]["count"]["min"] == lo
                                && m[0]["count"]["max"] == hi
                        })
                        && m[i]["type"] == "minecraft:apply_bonus"
                        && m[i]["enchantment"] == "minecraft:fortune"
                        && m[i]["formula"] == formula
                        && (formula != "minecraft:uniform_bonus_count"
                            || m[i]["parameters"]["bonusMultiplier"] == 1)
                        && m[i + 1]["type"] == "minecraft:explosion_decay"
                }
                DEEPSLATE_COPPER_ORE => {
                    a["children"][0]["condition"] == "minecraft:tool/can_silk_touch"
                        && x["name"] == "minecraft:raw_copper"
                        && m.as_array()?.len() == 3
                        && m[0]["type"] == "minecraft:set_count"
                        && m[0]["count"]["type"] == "minecraft:uniform"
                        && m[0]["count"]["min"] == 2
                        && m[0]["count"]["max"] == 5
                        && m[1]["type"] == "minecraft:apply_bonus"
                        && m[1]["enchantment"] == "minecraft:fortune"
                        && m[1]["formula"] == "minecraft:ore_drops"
                        && m[2]["type"] == "minecraft:explosion_decay"
                }
                GLOWSTONE => {
                    a["children"][0]["condition"] == "minecraft:tool/can_silk_touch"
                        && x["name"] == "minecraft:glowstone_dust"
                        && m.as_array()?.len() == 4
                        && m[0]["type"] == "minecraft:set_count"
                        && m[0]["count"]["type"] == "minecraft:uniform"
                        && m[0]["count"]["min"] == 2
                        && m[0]["count"]["max"] == 4
                        && m[1]["type"] == "minecraft:apply_bonus"
                        && m[1]["formula"] == "minecraft:uniform_bonus_count"
                        && m[1]["parameters"]["bonusMultiplier"] == 1
                        && m[2]["type"] == "minecraft:limit_count"
                        && m[2]["limit"]["max"] == 4
                        && m[3]["type"] == "minecraft:explosion_decay"
                }
                SHORT_GRASS => {
                    a["children"][0]["condition"] == "minecraft:tool/can_shear"
                        && a["children"][0]["name"] == "minecraft:short_grass"
                        && x["name"] == "minecraft:wheat_seeds"
                        && x["condition"]["type"] == "minecraft:random_chance"
                        && x["condition"]["chance"] == 0.125
                        && m.as_array()?.len() == 2
                        && m[0]["type"] == "minecraft:apply_bonus"
                        && m[0]["formula"] == "minecraft:uniform_bonus_count"
                        && m[0]["parameters"]["bonusMultiplier"] == 2
                        && m[1]["type"] == "minecraft:explosion_decay"
                }
                _ => false,
            },
    )
}
impl Loot {
    pub fn load(r: &mut Reference) -> Self {
        let mut by_state = BTreeMap::new();
        let mut by_tool = BTreeMap::new();
        let mut by_stone = BTreeMap::new();
        let mut by_shovel = BTreeMap::new();
        for b in (1..=MAX_STATE)
            .chain([crate::dripstone::BLOCK, crate::redstone_power::BLOCK])
            .chain(crate::pointed::START..=crate::pointed::END)
            .chain(crate::snowy::STATES)
            .chain([crate::ice_block::BLOCK, crate::oak_sapling::POPPY])
            .chain(crate::birch_tree::LOG_X..=crate::birch_tree::LOG_Z)
            .chain([crate::birch_tree::SAPLING_0, crate::birch_tree::SAPLING_1])
            .chain(crate::spruce_tree::LOG_X..=crate::spruce_tree::LOG_Z)
            .chain([crate::spruce_tree::SAPLING_0, crate::spruce_tree::SAPLING_1])
            .chain(crate::acacia_tree::LOG_X..=crate::acacia_tree::LOG_Z)
            .chain([crate::acacia_tree::SAPLING_0, crate::acacia_tree::SAPLING_1])
            .chain(crate::jungle_tree::log_ids())
            .chain([crate::jungle_tree::SAPLING_0, crate::jungle_tree::SAPLING_1])
            .chain(crate::moss::BLOCKS)
            .chain(crate::moss_veg::BLOCKS)
            .chain(crate::pale_carpet::START..=crate::pale_carpet::END)
        {
            if b == crate::ice_block::BLOCK {
                by_state.insert(b, Some(vec![]));
                by_tool.insert(b, Some(vec![]));
                by_stone.insert(b, Some(vec![]));
                by_shovel.insert(b, Some(vec![]));
                continue;
            }
            let name = &crate::palette::game_state(b).name;
            let Some((hard, correct)) = hardness(name) else {
                continue;
            };
            let tool_correct = crate::tool::profile(name).is_some_and(|p| p.1);
            let stone_correct = crate::tool::profile_for(STONE_PICKAXE, name).is_some_and(|p| p.1);
            let shovel_correct = crate::tool::profile_for(WOODEN_SHOVEL, name).is_some_and(|p| p.1);
            if hard < 0. || (!correct && !tool_correct && !stone_correct && !shovel_correct) {
                by_state.insert(b, Some(vec![]));
                by_tool.insert(b, Some(vec![]));
                by_stone.insert(b, Some(vec![]));
                by_shovel.insert(b, Some(vec![]));
                continue;
            }
            let result = (|| {
                let name = name.strip_prefix("minecraft:")?;
                let data: Value = serde_json::from_slice(
                    &r.read(&format!("data/minecraft/loot_table/blocks/{name}.json"))
                        .ok()?,
                )
                .ok()?;
                let mut drops = vec![];
                if name == "powder_snow"
                    && data.get("pools").is_none()
                    && data["random_sequence"] == "minecraft:blocks/powder_snow"
                {
                    return Some(drops);
                }
                for pool in data["pools"].as_array()? {
                    if !cond(&pool["condition"], b)? {
                        continue;
                    }
                    if pool["rolls"].as_u64() != Some(1) {
                        return None;
                    }
                    let entries = pool["entries"].as_array()?;
                    if entries.len() != 1 {
                        return None;
                    }
                    let (_, mut items) = entry(&entries[0], b)?;
                    drops.append(&mut items);
                }
                Some(drops)
            })();
            by_state.insert(
                b,
                if correct {
                    result.clone()
                } else {
                    Some(vec![])
                },
            );
            by_tool.insert(
                b,
                if tool_correct {
                    result.clone()
                } else {
                    Some(vec![])
                },
            );
            by_shovel.insert(
                b,
                if shovel_correct {
                    result.clone()
                } else {
                    Some(vec![])
                },
            );
            by_stone.insert(b, if stone_correct { result } else { Some(vec![]) });
        }
        let copper = (|| -> Option<bool> {
            let v: Value = serde_json::from_slice(
                &r.read("data/minecraft/loot_table/blocks/copper_ore.json")
                    .ok()?,
            )
            .ok()?;
            let p = &v["pools"][0];
            let a = &p["entries"][0];
            let c = &a["children"][1];
            let m = &c["modifier"];
            Some(
                v["random_sequence"] == "minecraft:blocks/copper_ore"
                    && v["pools"].as_array()?.len() == 1
                    && p["rolls"] == 1
                    && p["entries"].as_array()?.len() == 1
                    && a["type"] == "minecraft:alternatives"
                    && a["children"].as_array()?.len() == 2
                    && a["children"][0]["condition"] == "minecraft:tool/can_silk_touch"
                    && c["name"] == "minecraft:raw_copper"
                    && m.as_array()?.len() == 3
                    && m[0]["type"] == "minecraft:set_count"
                    && m[0]["count"]["type"] == "minecraft:uniform"
                    && m[0]["count"]["min"] == 2
                    && m[0]["count"]["max"] == 5
                    && m[1]["type"] == "minecraft:apply_bonus"
                    && m[1]["enchantment"] == "minecraft:fortune"
                    && m[1]["formula"] == "minecraft:ore_drops"
                    && m[2]["type"] == "minecraft:explosion_decay",
            )
        })()
        .unwrap_or(false);
        let random = [GRAVEL, GLOWSTONE, SHORT_GRASS, DEEPSLATE_COPPER_ORE]
            .into_iter()
            .chain(GOLD_ORE..=DEEPSLATE_LAPIS_ORE)
            .chain([EMERALD_ORE, DEEPSLATE_EMERALD_ORE])
            .filter(|&b| random_schema(r, b) == Some(true))
            .collect();
        Self {
            leaf: leaf_schema(r) == Some(true),
            birch_leaf: crate::birch_tree::leaf_loot_schema(r),
            spruce_leaf: crate::spruce_tree::leaf_loot_schema(r),
            acacia_leaf: crate::acacia_tree::leaf_loot_schema(r),
            jungle_leaf: crate::jungle_tree::leaf_loot_schema(r),
            cocoa: crate::cocoa::verify_loot(r),
            azalea_leaf: crate::azalea_leaf::verify_loot(r).is_ok(),
            tall_grass: crate::tall_grass::source_loot(r),
            fern: crate::fern::source_small_loot(r),
            large_fern: crate::fern::source_loot(r),
            decorator: crate::decorators::source_loot(r),
            forest_flower: crate::forest_flower::source_loot(r),
            cave_vines: crate::cave_vines::verify_loot(r),
            spore_blossom: crate::spore_blossom::verify_loot(r),
            hanging_roots: crate::hanging_roots::verify_loot(r),
            dripleaf: crate::dripleaf_runtime::verify(r),
            sugar_cane: crate::sugar_cane::verify(r),
            cactus: crate::cactus::verify_loot(r),
            cracking_ice: crate::cracking_ice::verify_loot(r),
            dry_vegetation: crate::dry_vegetation::verify_loot(r),
            wheat: crate::farm::wheat_schema(r) == Some(true),
            copper,
            random,
            by_state,
            by_tool,
            by_stone,
            by_shovel,
        }
    }
    pub fn verify_leaf(&self, path: &Path) -> Result<String, String> {
        if !self.leaf {
            return Err("Unsupported leaf schema".into());
        }
        let mut prev = None;
        let mut rng = None;
        let mut n = 0;
        let mut multi = 0;
        for l in std::fs::read_to_string(path)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let p = l.split_whitespace().collect::<Vec<_>>();
            let seed = p[0].parse::<i64>().map_err(|e| e.to_string())?;
            if prev != Some(seed) {
                prev = Some(seed);
                rng = Some(crate::worldgen::Xoroshiro::keyed_sequence(
                    seed as u64,
                    "minecraft:blocks/oak_leaves",
                ));
            }
            let a = leaf_roll(rng.as_mut().unwrap());
            if a.len() > 1 {
                multi += 1;
            }
            for (i, id) in [OAK_SAPLING_ITEM, STICK, APPLE].into_iter().enumerate() {
                let count = a.iter().find(|s| s.id == id).map(|s| s.count).unwrap_or(0);
                if p[2 + i].parse::<u8>().ok() != Some(count) || p[2 + i] != p[5 + i] {
                    return Err(format!("Leaf mismatch {l}"));
                }
            }
            n += 1;
        }
        if n != 3072 || multi != 2 {
            return Err(format!("Incomplete leaf oracle {n}/{multi}"));
        }
        Ok(format!(
            "source_leaf_cases={n}\nsource_leaf_multi_pool={multi}\nsource_leaf_mismatches=0\n"
        ))
    }
    pub fn verify_random(&self, path: &Path) -> Result<String, String> {
        if ![GRAVEL, GLOWSTONE, SHORT_GRASS, DEEPSLATE_COPPER_ORE]
            .into_iter()
            .all(|b| self.random.contains(&b))
            || self.random.len() != 14
            || !(GOLD_ORE..=DEEPSLATE_LAPIS_ORE).all(|b| self.random.contains(&b))
            || ![EMERALD_ORE, DEEPSLATE_EMERALD_ORE]
                .into_iter()
                .all(|b| self.random.contains(&b))
        {
            return Err(format!(
                "Unsupported random source schemas {:?}",
                self.random
            ));
        }
        let mut prev = None;
        let mut rng = None;
        let mut total = 0;
        for l in std::fs::read_to_string(path)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let p = l.split_whitespace().collect::<Vec<_>>();
            let b = crate::craft::item_id(&format!("minecraft:{}", p[0]))
                .ok_or("Unknown random block")?;
            let seed = p[1].parse::<i64>().map_err(|e| e.to_string())?;
            if prev != Some((b, seed)) {
                prev = Some((b, seed));
                rng = Some(crate::worldgen::Xoroshiro::keyed_sequence(
                    seed as u64,
                    random_key(b).ok_or("Missing key")?,
                ));
            }
            let a = random_roll(b, rng.as_mut().unwrap());
            let want = if p[3] == "air" {
                ItemStack::EMPTY
            } else {
                ItemStack::new(
                    crate::craft::item_id(&format!("minecraft:{}", p[3]))
                        .ok_or("Unmapped random item")?,
                    p[4].parse().map_err(|_| "count")?,
                )
            };
            if a != want || p[3] != p[5] || p[4] != p[6] {
                return Err(format!("Random loot mismatch {l} {a:?}"));
            }
            total += 1;
        }
        if total != 2304 {
            return Err("Incomplete random loot source".into());
        }
        Ok(format!(
            "source_random_loot_cases={total}\nsource_random_mismatches=0\n"
        ))
    }
    pub fn verify_copper(&self, path: &Path) -> Result<String, String> {
        if !self.copper {
            return Err("Unsupported copper loot source".into());
        }
        let mut total = 0;
        let mut rng = None;
        let mut seed = None;
        for l in std::fs::read_to_string(path)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let p = l.split_whitespace().collect::<Vec<_>>();
            let sd = p[0].parse::<i64>().map_err(|e| e.to_string())?;
            if seed != Some(sd) {
                seed = Some(sd);
                rng = Some(crate::worldgen::Xoroshiro::keyed_sequence(
                    sd as u64,
                    "minecraft:blocks/copper_ore",
                ));
            }
            let n = rng.as_mut().ok_or("Missing sequence")?.next_int(4) + 2;
            if p[2].parse::<u32>().ok() != Some(n) || p[3].parse::<u32>().ok() != Some(n) {
                return Err(format!("Copper mismatch at {l}: {n}"));
            }
            total += 1;
        }
        if total != 768 {
            return Err("Missing copper reference cases".into());
        }
        Ok(format!(
            "source_copper_loot_cases={total}\nsource_copper_mismatches=0\n"
        ))
    }
    pub fn verify_deep_copper(&self, path: &Path) -> Result<String, String> {
        if !self.random.contains(&DEEPSLATE_COPPER_ORE) {
            return Err("Missing source deep copper loot schema".into());
        }
        let (mut rows, mut prev, mut rng) = (0, None, None);
        for l in std::fs::read_to_string(path)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let v = l.split_whitespace().collect::<Vec<_>>();
            let seed = v[0].parse::<i64>().map_err(|e| e.to_string())?;
            if prev != Some(seed) {
                prev = Some(seed);
                rng = Some(crate::worldgen::Xoroshiro::keyed_sequence(
                    seed as u64,
                    random_key(DEEPSLATE_COPPER_ORE).unwrap(),
                ));
            }
            let got = random_roll(DEEPSLATE_COPPER_ORE, rng.as_mut().unwrap()).count as u32;
            if v[2].parse::<u32>().ok() != Some(got) || v[3].parse::<u32>().ok() != Some(got) {
                return Err(format!("Deep copper loot mismatch {l}"));
            }
            rows += 1;
        }
        if rows != 768 {
            return Err("Incomplete source deep copper loot".into());
        }
        Ok(format!(
            "source_deep_copper_loot_cases={rows}\nsource_deep_copper_loot_mismatches=0\n"
        ))
    }
    pub fn tool_drops_for(&self, b: NativeId, id: NativeId) -> Option<&[ItemStack]> {
        let b = crate::wet_fence_stairs::with_water(b, false).unwrap_or(b);
        if let Some(p) = crate::lichen::profile(b) {
            return Some(if id == crate::lichen::SHEARS {
                crate::lichen::loot(p.mask)
            } else {
                &[]
            });
        }
        if crate::cracking_ice::is(b) {
            return self.drops(b);
        }
        if crate::pointed::profile(b).is_some() || b == crate::ice_block::BLOCK {
            return self.drops(b);
        }
        if id == crate::lichen::SHEARS {
            return if matches!(
                b,
                crate::dripstone::BLOCK
                    | crate::redstone_power::BLOCK
                    | IRON_ORE
                    | DIAMOND_ORE
                    | DEEPSLATE_DIAMOND_ORE
            ) {
                Some(&[])
            } else {
                None
            };
        } // unverified source shears behavior on non-lichen is not silently replaced
        if shovel(id) {
            return self.by_shovel.get(&b)?.as_deref();
        }
        if id == WOODEN_HOE {
            return self.drops(b);
        }
        if matches!(id, STONE_PICKAXE | IRON_PICKAXE) {
            self.by_stone.get(&b)?.as_deref()
        } else {
            self.by_tool.get(&b)?.as_deref()
        }
    }
    pub fn drops(&self, b: NativeId) -> Option<&[ItemStack]> {
        if crate::cracking_ice::is(b) {
            return self.cracking_ice.then_some(&[][..]);
        }
        let b = crate::wet_fence_stairs::with_water(b, false).unwrap_or(b);
        if crate::lichen::is_lichen(b) {
            return Some(&[]);
        }
        self.by_state.get(&b)?.as_deref()
    }
    pub fn verify(&self, path: &Path) -> Result<String, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let (mut mining, mut loot, mut place, mut errors) = (0, 0, 0, 0);
        for l in text.lines() {
            let p = l.split('\t').collect::<Vec<_>>();
            let n = |i: usize| -> Result<f32, String> {
                if p[i] == "Infinity" {
                    Ok(f32::INFINITY)
                } else {
                    p[i].parse::<f32>().map_err(|e| e.to_string())
                }
            };
            match p[0] {
                "H" => errors += (n(1)? != 0.2) as usize,
                "M" => {
                    mining += 1;
                    errors += (hardness(p[1]) != Some((n(4)?, p[5] == "true"))
                        || progress(p[1], p[2] == "true", p[3] == "true") != Some(n(6)?))
                        as usize;
                }
                "D" => {
                    loot += 1;
                    let id = if p[1] == "oak_slab_double" {
                        SLAB_DOUBLE
                    } else {
                        let name = format!("minecraft:{}", p[1]);
                        (1..=MAX_STATE)
                            .find(|&b| crate::palette::game_state(b).name == name)
                            .ok_or("Unknown source block")?
                    };
                    let mut want = vec![];
                    for val in &p[2..] {
                        let (a, b) = val.rsplit_once(':').ok_or("Bad loot")?;
                        want.push(ItemStack::new(
                            crate::craft::item_id(a).ok_or("Unmapped drop")?,
                            b.parse().map_err(|_| "Invalid count")?,
                        ));
                    }
                    errors += (self.drops(id) != Some(&want)) as usize;
                }
                "P" => {
                    place += 1;
                    errors +=
                        (consume_placement(n(3)? as u8, p[5] == "true") != n(4)? as u8) as usize;
                }
                _ => return Err("Unknown mining fixture".into()),
            }
        }
        if mining != 196 || loot != 46 || place != 64 || errors != 0 {
            return Err(format!(
                "Mining oracle {mining}/{loot}/{place}, errors={errors}"
            ));
        }
        Ok(format!(
            "source_hand_mining_cases={mining}\nsource_deterministic_loot_cases={loot}\nsource_placement_count_cases={place}\nsource_mining_mismatches={errors}\n"
        ))
    }
}

/// Survival breaking state, from MultiPlayerGameMode start/continue/abort.
/// The source held-item components are currently identical for the project's basic items.
/// Unsupported loot tables or item render models refuse the live action instead of deleting resources.
#[derive(Default)]
pub struct Controller {
    pub target: Option<(Pos, NativeId, NativeId)>,
    pub amount: f32,
    pub delay: u8,
}
impl Controller {
    pub fn abort(&mut self) {
        self.target = None;
        self.amount = 0.;
    }
    pub fn stage(&self) -> Option<(Pos, u8)> {
        self.target
            .filter(|_| self.amount > 0.)
            .map(|(p, _, _)| (p, (self.amount * 10.) as u8))
    }
    pub fn tick(&mut self, w: &mut World, p: &mut Player, held: bool, loot: &Loot) -> bool {
        if !held || p.health <= 0. {
            self.abort();
            return false;
        }
        if self.delay > 0 {
            self.delay -= 1;
            return false;
        }
        let Some(hit) = w.hit(p.eye(), p.direction(), 4.5) else {
            self.abort();
            return false;
        };
        let pos = hit.block;
        w.activate_redstone(pos);
        let state = w.get(pos.0, pos.1, pos.2);
        let name = &crate::palette::game_state(state).name;
        let selected = p.inventory_stack(27 + p.selected);
        let Some(speed) = (if tool_item(selected.id) {
            crate::tool::progress_for(selected.id, name, p.grounded, p.eye_water)
        } else {
            progress(name, p.grounded, p.eye_water)
        }) else {
            self.abort();
            return false;
        };
        let cocoa = crate::cocoa::Cocoa::decode(state);
        if cocoa.is_some() && !loot.cocoa {
            self.abort();
            return false;
        }
        let dry = crate::dry_vegetation::is(state);
        if dry && !loot.dry_vegetation {
            self.abort();
            return false;
        }
        let cactus = crate::cactus::is(state);
        if cactus && !loot.cactus {
            self.abort();
            return false;
        }
        let cane = crate::sugar_cane::is(state);
        if cane && !loot.sugar_cane {
            self.abort();
            return false;
        }
        let dripleaf = crate::dripleaf_runtime::is(state);
        if dripleaf && !loot.dripleaf {
            self.abort();
            return false;
        }
        let roots = crate::hanging_roots::is_root(state) || state == crate::hanging_roots::DIRT;
        if roots && !loot.hanging_roots {
            self.abort();
            return false;
        }
        let spore = state == crate::spore_blossom::BLOCK;
        if spore && !loot.spore_blossom {
            self.abort();
            return false;
        }
        let vine = crate::cave_vines::decode(state).is_some();
        if vine && !loot.cave_vines {
            self.abort();
            return false;
        }
        let flower = crate::forest_flower::is_flower(state);
        if flower && !loot.forest_flower {
            self.abort();
            return false;
        }
        let tall = crate::tall_grass::is_tall(state);
        let large_fern = crate::fern::is_large(state);
        let fern = state == crate::fern::FERN;
        if tall && !loot.tall_grass || large_fern && !loot.large_fern || fern && !loot.fern {
            self.abort();
            return false;
        }
        let copper = loot.copper
            && name == "minecraft:copper_ore"
            && matches!(selected.id, STONE_PICKAXE | IRON_PICKAXE);
        let leaf = if crate::azalea_leaf::species(state).is_some() {
            loot.azalea_leaf
        } else if crate::jungle_tree::profile(state).is_some() {
            loot.jungle_leaf
        } else if crate::acacia_tree::profile(state).is_some() {
            loot.acacia_leaf
        } else if crate::spruce_tree::leaf_profile(state).is_some() {
            loot.spruce_leaf
        } else if crate::birch_tree::leaf_profile(state).is_some() {
            loot.birch_leaf
        } else {
            loot.leaf && crate::oak_leaves::is_leaf(state)
        };
        let decorator = crate::decorators::is_decorator(state);
        if decorator && !loot.decorator {
            self.abort();
            return false;
        }
        let wheat = loot.wheat && wheat(state);
        let canonical_state = redstone_unlit(state);
        let correct_deep = deep_ore_name(state).is_some()
            && crate::tool::player_profile_for(selected.id, name).is_some_and(|p| p.1);
        if correct_deep && !loot.random.contains(&canonical_state) {
            self.abort();
            return false;
        }
        let short_sheared = state == SHORT_GRASS && selected.id == crate::lichen::SHEARS;
        if short_sheared && !loot.random.contains(&SHORT_GRASS) {
            self.abort();
            return false;
        }
        let random = !short_sheared
            && loot.random.contains(&canonical_state)
            && (if deep_ore_name(state).is_some() {
                correct_deep
            } else {
                state != DEEPSLATE_COPPER_ORE || matches!(selected.id, STONE_PICKAXE | IRON_PICKAXE)
            });
        let Some(items) = (if cocoa.is_some()
            || dry
            || cactus
            || cane
            || dripleaf
            || roots
            || spore
            || vine
            || flower
            || tall
            || large_fern
            || fern
            || copper
            || random
            || leaf
            || wheat
            || decorator
            || short_sheared
        {
            Some(&[][..])
        } else if tool_item(selected.id) {
            loot.tool_drops_for(state, selected.id)
        } else {
            loot.drops(state)
        }) else {
            self.abort();
            return false;
        };
        if items
            .iter()
            .any(|item| !crate::drops::supported_item(item.id))
        {
            self.abort();
            return false;
        }
        let identity = (pos, state, p.hotbar[p.selected]);
        if self.target != Some(identity) {
            self.abort();
            self.target = Some(identity);
            if speed < 1. {
                return false;
            }
        } else {
            self.amount += speed;
            if self.amount < 1. {
                return false;
            }
        }
        let items = items.to_vec();
        let tall_items = if flower {
            crate::forest_flower::loot(state)
        } else if tall {
            crate::tall_grass::drop_for_pair(w, pos, state, selected.id == crate::lichen::SHEARS)
        } else if large_fern {
            crate::fern::drop_for_pair(w, pos, state, selected.id == crate::lichen::SHEARS)
        } else if fern {
            crate::fern::small_drop(w, selected.id == crate::lichen::SHEARS)
        } else {
            ItemStack::EMPTY
        };
        let ice_out = if state == crate::ice_block::BLOCK
            || crate::cracking_ice::kind(state) == Some(crate::cracking_ice::FROSTED)
        {
            match crate::ice_block::break_result(w, pos) {
                Ok(x) => Some(x),
                Err(e) => {
                    eprintln!("{e}");
                    self.abort();
                    return false;
                }
            }
        } else {
            None
        };
        let done = w.set(
            pos,
            if let Some(b) = ice_out {
                b
            } else if crate::wet_fence_stairs::is_wet(state)
                || wet_slab(state)
                || crystal_state(state).is_some_and(|(_, wet)| wet)
                || crate::lichen::profile(state).is_some_and(|p| p.wet)
                || crate::pointed::profile(state).is_some_and(|p| p.wet)
                || crate::oak_leaves::profile(state).is_some_and(|p| p.wet)
                || crate::hanging_roots::wet(state)
                || crate::dripleaf_runtime::wet(state)
            {
                WATER_START
            } else {
                AIR
            },
        );
        if done {
            if short_sheared {
                w.spawn_drop(pos, ItemStack::new(SHORT_GRASS, 1));
            }
            if let Some(s) = cocoa {
                w.spawn_fluid_block_drop(pos, ItemStack::new(crate::cocoa::BEANS, s.beans()));
            }
            if dry {
                let drop = crate::dry_vegetation::runtime_loot(
                    w,
                    state,
                    selected.id == crate::lichen::SHEARS,
                );
                if state == crate::dry_vegetation::DEAD || drop.id != AIR {
                    w.spawn_dry_source_drop(pos, drop);
                }
            }
            if cactus {
                w.spawn_drop(pos, ItemStack::new(crate::cactus::item(state), 1));
            }
            if cane {
                w.spawn_drop(pos, ItemStack::new(crate::sugar_cane::ITEM, 1));
            }
            if dripleaf {
                let drop =
                    crate::dripleaf_runtime::loot(state, selected.id == crate::lichen::SHEARS);
                if drop.id != AIR {
                    w.spawn_drop(pos, drop);
                }
            }
            if roots {
                let drop = if state == crate::hanging_roots::DIRT {
                    ItemStack::new(state, 1)
                } else {
                    crate::hanging_roots::loot(state, selected.id == crate::lichen::SHEARS)
                };
                if drop.id != AIR {
                    w.spawn_drop(pos, drop);
                }
            }
            if spore {
                w.spawn_drop(pos, ItemStack::new(crate::spore_blossom::ITEM, 1));
            }
            if vine {
                let drop = crate::cave_vines::loot(state);
                if drop.id != AIR {
                    w.spawn_drop(pos, drop);
                }
            }
            if tall_items.id != AIR {
                w.spawn_drop(pos, tall_items);
            }
            if decorator {
                let drop = crate::decorators::drop(state, selected.id == crate::lichen::SHEARS);
                if drop.id != AIR {
                    w.spawn_drop(pos, drop);
                }
            }
            if tool_item(selected.id) {
                p.set_inventory_stack(
                    27 + p.selected,
                    crate::tool::after_mining_for_block(selected, state, hardness(name).unwrap().0),
                );
            }
            if wheat {
                for item in w.wheat_loot(state) {
                    w.spawn_drop(pos, item);
                }
            }
            if leaf && selected.id == crate::lichen::SHEARS {
                w.spawn_drop(
                    pos,
                    ItemStack::new(
                        crate::oak_leaves::species(state).expect("Correct leaf item species"),
                        1,
                    ),
                );
            } else if leaf {
                for item in w.leaf_loot_for(state) {
                    w.spawn_drop(pos, item);
                }
            }
            if random {
                let item = w.random_loot(state);
                if item.id != AIR {
                    w.spawn_drop(pos, item);
                }
            }
            if copper {
                let count = w.next_copper();
                w.spawn_drop(pos, ItemStack::new(RAW_COPPER, count));
            }
            for item in items {
                if crate::wet_fence_stairs::is_wet(state) {
                    w.spawn_fluid_block_drop(pos, item)
                } else {
                    w.spawn_drop(pos, item)
                }
            }
            if self.amount >= 1. {
                self.delay = 5;
            }
        }
        self.abort();
        done
    }
}

/// Source SheetedDecalTextureGenerator: local axis projection (textureScale=1).
/// Integral rotations remove floating noise from the source 90/180-degree quaternion transforms.
pub fn crack_uv(n: [i32; 3], p: [f32; 3]) -> [f32; 2] {
    let [x, y, z] = p;
    match n {
        [1, 0, 0] => [z, -y],
        [-1, 0, 0] => [-z, -y],
        [0, 1, 0] => [x, z],
        [0, -1, 0] => [x, -z],
        [0, 0, 1] => [x, -y],
        [0, 0, -1] => [-x, -y],
        _ => [0., 0.],
    }
}
pub fn verify_crack_uv(path: &Path) -> Result<String, String> {
    let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut rows, mut max_error) = (0, 0f32);
    for line in source.lines() {
        let row = line.split_whitespace().collect::<Vec<_>>();
        if row.len() != 8 {
            return Err("Invalid crack oracle row".into());
        }
        let n = |i: usize| row[i].parse::<i32>().map_err(|e| e.to_string());
        let v = |i: usize| row[i].parse::<f32>().map_err(|e| e.to_string());
        let actual = crack_uv([n(0)?, n(1)?, n(2)?], [v(3)?, v(4)?, v(5)?]);
        for i in 0..2 {
            max_error = max_error.max((actual[i] - v(6 + i)?).abs())
        }
        rows += 1;
    }
    if rows != 750 || max_error > 1e-6 {
        return Err(format!("Source UV mismatch {rows} {max_error}"));
    }
    Ok(format!(
        "source_sheeted_decal_uv={rows}\nmax_uv_error={max_error}\nsource_crack_uv_mismatches=0\n"
    ))
}

impl Loot {
    pub fn verify_coal_ore(&self, path: &Path) -> Result<String, String> {
        let (mut hard, mut rows, mut seeds) = (0, 0, 0);
        for l in std::fs::read_to_string(path)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let v = l.split_whitespace().collect::<Vec<_>>();
            let id = v[1].parse::<NativeId>().map_err(|e| e.to_string())?;
            let name = &crate::palette::game_state(id).name;
            match v[0] {
                "H" => {
                    let expected = (v[2].parse::<f32>().unwrap(), v[3] != "true");
                    if hardness(name) != Some(expected)
                        || crate::tool::profile_for(WOODEN_PICKAXE, name)
                            != Some((v[4].parse().unwrap(), v[5] == "true"))
                        || crate::tool::profile_for(STONE_PICKAXE, name)
                            != Some((v[6].parse().unwrap(), v[7] == "true"))
                    {
                        return Err(format!("coal hardness {l}"));
                    }
                    hard += 1;
                }
                "I" => {
                    if crate::drops::cluster_seed_for_check(id) != Some(v[2].parse().unwrap()) {
                        return Err(format!("coal seed {l}"));
                    }
                    seeds += 1;
                }
                "L" => {
                    let want = [ItemStack::new(COAL, v[4].parse().unwrap())];
                    if self.tool_drops_for(id, WOODEN_PICKAXE) != Some(&want)
                        || self.tool_drops_for(id, STONE_PICKAXE) != Some(&want)
                        || self.drops(id) != Some(&[])
                    {
                        return Err(format!("coal loot {l}"));
                    }
                    rows += 1;
                }
                _ => return Err("unknown coal fixture".into()),
            }
        }
        if (hard, rows, seeds) != (2, 1536, 2) {
            return Err("coal count".into());
        }
        Ok(format!(
            "source_coal_ore_profiles={hard}\nsource_coal_ore_loot_cases={rows}\nsource_coal_ore_item_seeds={seeds}\nsource_coal_ore_mismatches=0\n"
        ))
    }
    pub fn verify_iron_ore(&self, path: &Path) -> Result<String, String> {
        let (mut hard, mut rows, mut seeds) = (0, 0, 0);
        for l in std::fs::read_to_string(path)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let v = l.split_whitespace().collect::<Vec<_>>();
            let id = v[1].parse::<NativeId>().map_err(|e| e.to_string())?;
            let name = &crate::palette::game_state(id).name;
            match v[0] {
                "H" => {
                    let expected = (v[2].parse::<f32>().unwrap(), v[3] != "true");
                    if hardness(name) != Some(expected)
                        || crate::tool::profile_for(WOODEN_PICKAXE, name)
                            != Some((v[4].parse().unwrap(), v[5] == "true"))
                        || crate::tool::profile_for(STONE_PICKAXE, name)
                            != Some((v[6].parse().unwrap(), v[7] == "true"))
                    {
                        return Err(format!("coal hardness {l}"));
                    }
                    hard += 1;
                }
                "I" => {
                    if crate::drops::cluster_seed_for_check(id) != Some(v[2].parse().unwrap()) {
                        return Err(format!("coal seed {l}"));
                    }
                    seeds += 1;
                }
                "L" => {
                    let want = [ItemStack::new(
                        if id == RAW_IRON_BLOCK {
                            RAW_IRON_BLOCK
                        } else {
                            RAW_IRON
                        },
                        v[4].parse().unwrap(),
                    )];
                    if self.tool_drops_for(id, WOODEN_PICKAXE) != Some(&[])
                        || self.tool_drops_for(id, STONE_PICKAXE) != Some(&want)
                        || self.drops(id) != Some(&[])
                    {
                        return Err(format!("coal loot {l}"));
                    }
                    rows += 1;
                }
                _ => return Err("unknown coal fixture".into()),
            }
        }
        if (hard, rows, seeds) != (3, 2304, 3) {
            return Err("coal count".into());
        }
        Ok(format!(
            "source_iron_ore_profiles={hard}\nsource_iron_ore_loot_cases={rows}\nsource_iron_ore_item_seeds={seeds}\nsource_iron_ore_mismatches=0\n"
        ))
    }
}
impl Loot {
    pub fn verify_deep_ores(&self, dir: &Path) -> Result<String, String> {
        let mut hard = 0;
        let mut rows = 0;
        let mut seeds = 0;
        let mut rngs = std::collections::BTreeMap::new();
        for l in std::fs::read_to_string(dir.join("source-deep-ore-mining.tsv"))
            .map_err(|e| e.to_string())?
            .lines()
        {
            let v = l.split_whitespace().collect::<Vec<_>>();
            let id = v[1].parse::<NativeId>().map_err(|e| e.to_string())?;
            let name = &crate::palette::game_state(id).name;
            if !self.random.contains(&id) {
                return Err(format!("Unsupported original ore loot {name}"));
            }
            match v[0] {
                "H" => {
                    let h = (v[2].parse::<f32>().unwrap(), v[3] == "false");
                    if hardness(name) != Some(h)
                        || crate::tool::profile(name)
                            != Some((v[4].parse().unwrap(), v[5] == "true"))
                        || crate::tool::profile_for(STONE_PICKAXE, name)
                            != Some((v[6].parse().unwrap(), v[7] == "true"))
                        || crate::tool::profile_for(IRON_PICKAXE, name)
                            != Some((v[8].parse().unwrap(), v[9] == "true"))
                        || v[10] != "0"
                    {
                        return Err(format!("Source ore mining profile {l}"));
                    }
                    hard += 1;
                }
                "L" => {
                    let seed = v[2].parse::<i64>().unwrap() as u64;
                    let rng = rngs.entry((id, seed)).or_insert_with(|| {
                        crate::worldgen::Xoroshiro::keyed_sequence(seed, random_key(id).unwrap())
                    });
                    let got = random_roll(id, rng);
                    let expect = ItemStack::new(
                        crate::craft::item_id(&format!("minecraft:{}", v[4]))
                            .ok_or("Unknown source deep ore item")?,
                        v[5].parse().unwrap(),
                    );
                    if got != expect {
                        return Err(format!(
                            "Source ore loot {l}: got {got:?}, expected {expect:?}"
                        ));
                    }
                    rows += 1;
                }
                "I" => {
                    if crate::drops::cluster_seed_for_check(id) != Some(v[2].parse().unwrap()) {
                        return Err(format!("Source ore seed {l}"));
                    }
                    seeds += 1;
                }
                _ => return Err("Unknown source deep ore row".into()),
            }
        }
        if (hard, rows, seeds) != (8, 6144, 8) {
            return Err(format!("Incomplete ore reference: {hard}/{rows}/{seeds}"));
        }
        Ok(format!(
            "source_deep_ore_tool_profiles={hard}\nsource_deep_ore_loot_cases={rows}\nsource_deep_ore_item_seeds={seeds}\nsource_deep_ore_mining_mismatches=0\n"
        ))
    }
}
#[test]
fn original_deep_ore_mining_if_supplied() {
    let Ok(dir) = std::env::var("XYO_DEEP_MINING_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut reference = Reference::open(&jar, None, &[]).unwrap();
    let loot = Loot::load(&mut reference);
    println!("{}", loot.verify_deep_ores(&dir).unwrap());
    let flat = crate::flat::load(&mut reference).unwrap();
    println!("{}", crate::flat::verify(&dir, &flat).unwrap());
    // The actual mining path checks harvest tier before the independent random sequence.
    let mut world = World::new_flat(
        2641,
        crate::world::FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let mut p = world.spawn();
    p.x = 0.5;
    p.y = 1.;
    p.z = 3.5;
    p.yaw = 0.;
    p.pitch = 0.;
    p.motion_position = None;
    p.selected = 0;
    for i in 0..37 {
        p.set_inventory_stack(i, ItemStack::EMPTY);
    }
    for (block, tool, item, range) in [
        (DIAMOND_ORE, STONE_PICKAXE, AIR, (0, 0)),
        (DIAMOND_ORE, IRON_PICKAXE, DIAMOND, (1, 1)),
        (DEEPSLATE_GOLD_ORE, IRON_PICKAXE, RAW_GOLD, (1, 1)),
        (REDSTONE_ORE, STONE_PICKAXE, AIR, (0, 0)),
        (REDSTONE_ORE, IRON_PICKAXE, REDSTONE_DUST, (4, 5)),
        (DEEPSLATE_LAPIS_ORE, STONE_PICKAXE, LAPIS_LAZULI, (4, 9)),
    ] {
        assert!(world.set((0, 2, 0), block));
        p.set_inventory_stack(27, ItemStack::new(tool, 1));
        let n = world.drops.len();
        let mut c = Controller::default();
        for _ in 0..1000 {
            if c.tick(&mut world, &mut p, true, &loot) {
                break;
            }
        }
        assert_eq!(world.get(0, 2, 0), AIR, "native ore mining state {block}");
        assert_eq!(p.inventory_stack(27).damage, 1);
        if item == AIR {
            assert_eq!(world.drops.len(), n)
        } else {
            let stack = world.drops.last().unwrap().stack;
            assert_eq!(stack.id, item);
            assert!((range.0..=range.1).contains(&stack.count));
        }
    }
    let path = std::env::temp_dir().join(format!("xyocraft-deep-ore-{}.xyo", std::process::id()));
    world.save(&path, &p).unwrap();
    let (restored, _) = World::restore(&path).unwrap();
    assert_eq!(world.drops.len(), restored.drops.len());
    std::fs::remove_file(path).unwrap();
}
#[test]
fn source_underground_mining_when_supplied() {
    let Ok(dir) = std::env::var("XYO_UNDERGROUND_MINING_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut source = Reference::open(&jar, None, &[]).unwrap();
    let loot = Loot::load(&mut source);
    let text = std::fs::read_to_string(dir.join("UndergroundMiningOracle.tsv")).unwrap();
    let mut lines = text.lines();
    let mut totals = [0; 4];
    let mut rngs = std::collections::BTreeMap::new();
    while let Some(l) = lines.next() {
        let v = l.split_whitespace().collect::<Vec<_>>();
        let b = v[1].parse::<NativeId>().unwrap();

        let name = &crate::palette::game_state(b).name;
        match v[0] {
            "H" => {
                let correct = v[3] == "false";
                assert_eq!(
                    hardness(name),
                    Some((v[2].parse().unwrap(), correct)),
                    "{l}"
                );
                for (tool, i) in [(WOODEN_PICKAXE, 4), (STONE_PICKAXE, 6), (IRON_PICKAXE, 8)] {
                    assert_eq!(
                        crate::tool::profile_for(tool, name),
                        Some((v[i].parse().unwrap(), correct || v[i + 1] == "true")),
                        "{l}"
                    )
                }
                if b == MAGMA_BLOCK {
                    assert_eq!(v[10], "3")
                } else {
                    assert_eq!(v[10], "0")
                };
                totals[0] += 1;
            }
            "T" => {
                let tool = [AIR, WOODEN_PICKAXE, STONE_PICKAXE, IRON_PICKAXE]
                    [v[2].parse::<usize>().unwrap()];
                let count = v[4].parse::<usize>().unwrap();
                let mut expected = Vec::new();
                for _ in 0..count {
                    let d = lines.next().unwrap().split_whitespace().collect::<Vec<_>>();
                    assert_eq!(d[0], "D");
                    expected.push(ItemStack::new(
                        crate::craft::item_id(&format!("minecraft:{}", d[1])).unwrap(),
                        d[2].parse().unwrap(),
                    ));
                }
                let result = if matches!(b, EMERALD_ORE | DEEPSLATE_EMERALD_ORE)
                    && tool == IRON_PICKAXE
                {
                    let mut rng =
                        crate::worldgen::Xoroshiro::keyed_sequence(2641, random_key(b).unwrap());
                    vec![random_roll(b, &mut rng)]
                } else if tool == AIR {
                    loot.drops(b).unwrap().to_vec()
                } else {
                    loot.tool_drops_for(b, tool).unwrap().to_vec()
                };
                assert_eq!(result, expected, "{l}");
                totals[1] += 1;
            }
            "L" => {
                let expected = ItemStack::new(
                    crate::craft::item_id(&format!("minecraft:{}", v[4])).unwrap(),
                    v[5].parse().unwrap(),
                );
                let got = if matches!(b, EMERALD_ORE | DEEPSLATE_EMERALD_ORE) {
                    let seed = v[2].parse::<i64>().unwrap() as u64;
                    let r = rngs.entry((b, seed)).or_insert_with(|| {
                        crate::worldgen::Xoroshiro::keyed_sequence(seed, random_key(b).unwrap())
                    });
                    random_roll(b, r)
                } else {
                    assert_eq!(loot.tool_drops_for(b, IRON_PICKAXE).unwrap().len(), 1);
                    loot.tool_drops_for(b, IRON_PICKAXE).unwrap()[0]
                };
                assert_eq!(got, expected, "{l}");
                totals[2] += 1;
            }
            "I" => {
                assert_eq!(
                    crate::drops::cluster_seed_for_check(b),
                    Some(v[2].parse().unwrap())
                );
                totals[3] += 1;
            }
            _ => panic!("Unknown source row {l}"),
        }
    }
    assert_eq!(totals, [4, 16, 3072, 4]);
    let recipes = crate::craft::Recipes::load(&mut source).unwrap();
    assert_eq!(
        recipes.result(&[ItemStack::new(CLAY_BALL, 1); 4]),
        ItemStack::new(CLAY, 1)
    );
    assert_eq!(
        recipes.result(&[
            ItemStack::new(CLAY_BALL, 1),
            ItemStack::new(CLAY_BALL, 1),
            ItemStack::new(CLAY_BALL, 1),
            ItemStack::EMPTY
        ]),
        ItemStack::EMPTY
    );
    let flat = crate::flat::load(&mut source).unwrap();
    println!("{}", crate::flat::verify(&dir, &flat).unwrap());
    let mut world = World::new_flat(
        2641,
        crate::world::FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let mut craft_player = world.spawn();
    craft_player.crafting = [ItemStack::new(CLAY_BALL, 1); 4];
    craft_player.carried = ItemStack::EMPTY;
    assert!(recipes.take(&mut craft_player));
    assert_eq!(craft_player.carried, ItemStack::new(CLAY, 1));
    assert_eq!(craft_player.crafting, [ItemStack::EMPTY; 4]);
    let mut p = world.spawn();
    p.x = 0.5;
    p.y = 1.;
    p.z = 3.5;
    p.yaw = 0.;
    p.pitch = 0.;
    p.motion_position = None;
    p.selected = 0;
    for i in 0..37 {
        p.set_inventory_stack(i, ItemStack::EMPTY);
    }
    for (b, tool, expected, n) in [
        (CLAY, AIR, CLAY_BALL, 4),
        (MAGMA_BLOCK, AIR, AIR, 0),
        (MAGMA_BLOCK, WOODEN_PICKAXE, MAGMA_BLOCK, 1),
        (EMERALD_ORE, STONE_PICKAXE, AIR, 0),
        (EMERALD_ORE, IRON_PICKAXE, EMERALD, 1),
        (DEEPSLATE_EMERALD_ORE, IRON_PICKAXE, EMERALD, 1),
    ] {
        assert!(world.set((0, 2, 0), b));
        p.set_inventory_stack(27, ItemStack::new(tool, 1));
        let drops = world.drops.len();
        let mut c = Controller::default();
        for _ in 0..1000 {
            if c.tick(&mut world, &mut p, true, &loot) {
                break;
            }
        }
        assert_eq!(world.get(0, 2, 0), AIR, "Live new block {b}");
        if tool != AIR {
            assert_eq!(p.inventory_stack(27).damage, 1)
        }
        if expected == AIR {
            assert_eq!(drops, world.drops.len())
        } else {
            assert_eq!(world.drops.len(), drops + 1);
            assert_eq!(
                world.drops.last().unwrap().stack,
                ItemStack::new(expected, n)
            );
        }
    }
    let file = std::env::temp_dir().join(format!(
        "xyocraft-underground-mining-{}.xyo",
        std::process::id()
    ));
    world.save(&file, &p).unwrap();
    let (mut w, mut reopened) = World::restore(&file).unwrap();
    assert_eq!(w.drops.len(), world.drops.len());
    for _ in 0..30 {
        w.tick_drops(&mut reopened);
    }
    // Source fixture drops remain valid after save/reopen regardless of pickup range.
    assert!(
        w.drops
            .iter()
            .all(|d| crate::drops::supported_item(d.stack.id))
    );
    std::fs::remove_file(file).unwrap();
    println!(
        "source_underground_mining_profiles={} tool_eligibility={} loot_cases={} block_item_seeds={} actual_controller_cases=6 drop_save_reopen=true",
        totals[0], totals[1], totals[2], totals[3]
    );
}

use crate::world::NativeId;
