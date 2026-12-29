use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io;
use std::path::Path;

pub type NativeId = u32;
pub const CHUNK: i32 = 16;
pub const HEIGHT: i32 = 64;
pub const AIR: NativeId = 0;
pub const GRASS: NativeId = 1;
pub const DIRT: NativeId = 2;
pub const STONE: NativeId = 3;
pub const LOG: NativeId = 4;
pub const LEAVES: NativeId = 5;
pub const SAND: NativeId = 6;
pub const PLANK: NativeId = 7;
pub const BEDROCK: NativeId = 8;
pub const SLAB_BOTTOM: NativeId = 9;
pub const SLAB_TOP: NativeId = 10;
pub const SLAB_DOUBLE: NativeId = 11;
pub const STAIR_START: NativeId = 12;
pub const STAIR_END: NativeId = 19;
pub const FENCE: NativeId = 20;
pub const SHORT_GRASS: NativeId = 21;
pub const DANDELION: NativeId = 22;
pub const LOG_X: NativeId = 23;
pub const LOG_Z: NativeId = 24;
pub const EXTRA_CUBE_START: NativeId = 25;
pub const GLOWSTONE: NativeId = 52;
pub const DEEPSLATE: NativeId = 53;
pub const GRAVEL: NativeId = 54;
pub const COPPER_ORE: NativeId = 55;
pub const RAW_COPPER_BLOCK: NativeId = 56;
pub const EXTRA_CUBES: [&str; 32] = [
    "cobblestone",
    "mossy_cobblestone",
    "granite",
    "polished_granite",
    "diorite",
    "polished_diorite",
    "andesite",
    "polished_andesite",
    "sandstone",
    "red_sandstone",
    "bricks",
    "stone_bricks",
    "mossy_stone_bricks",
    "cracked_stone_bricks",
    "chiseled_stone_bricks",
    "spruce_planks",
    "birch_planks",
    "jungle_planks",
    "acacia_planks",
    "dark_oak_planks",
    "mangrove_planks",
    "cherry_planks",
    "bamboo_planks",
    "pale_oak_planks",
    "obsidian",
    "coal_block",
    "iron_block",
    "glowstone",
    "deepslate",
    "gravel",
    "copper_ore",
    "raw_copper_block",
];
pub const MAX_BLOCK: NativeId = EXTRA_CUBE_START + EXTRA_CUBES.len() as NativeId - 1;
/// Native pure fluid state IDs are not item IDs. Keep the original solid IDs stable.
pub const WATER_START: NativeId = 57;
pub const LAVA_START: NativeId = 73;
pub const BASALT: NativeId = 89;
pub const SOUL_SOIL: NativeId = 90;
pub const BLUE_ICE: NativeId = 91;
pub const SLAB_WET_BOTTOM: NativeId = 92;
pub const SLAB_WET_TOP: NativeId = 93;
pub const CRAFTING_TABLE: NativeId = 94;
pub const COBBLED_DEEPSLATE: NativeId = 95;
pub const SAPLING_STAGE0: NativeId = 96;
pub const SAPLING_STAGE1: NativeId = 97;
pub const FARMLAND_START: NativeId = 98;
pub const FARMLAND_END: NativeId = 105;
pub const WHEAT_START: NativeId = 106;
pub const WHEAT_END: NativeId = 113;
pub const FURNACE_START: NativeId = 114;
pub const FURNACE_END: NativeId = 121;
pub const COAL_ORE: NativeId = 122;
pub const DEEPSLATE_COAL_ORE: NativeId = 123;
pub const IRON_ORE: NativeId = 124;
pub const DEEPSLATE_IRON_ORE: NativeId = 125;
pub const RAW_IRON_BLOCK: NativeId = 126;
pub const TERRAIN_START: NativeId = 127;
pub const TERRAIN_END: NativeId = 144;
pub const MUD: NativeId = 131;
pub const PACKED_ICE: NativeId = 133;
pub const RED_SAND: NativeId = 135;
pub const DEEPSLATE_COPPER_ORE: NativeId = 145;
pub const POWDER_SNOW: NativeId = 146;
pub const GOLD_ORE: NativeId = 147;
pub const DEEPSLATE_GOLD_ORE: NativeId = 148;
pub const REDSTONE_ORE: NativeId = 149;
pub const DEEPSLATE_REDSTONE_ORE: NativeId = 150;
pub const DIAMOND_ORE: NativeId = 151;
pub const DEEPSLATE_DIAMOND_ORE: NativeId = 152;
pub const LAPIS_ORE: NativeId = 153;
pub const DEEPSLATE_LAPIS_ORE: NativeId = 154;
pub const REDSTONE_ORE_LIT: NativeId = 155;
pub const DEEPSLATE_REDSTONE_ORE_LIT: NativeId = 156;
pub const CLAY: NativeId = 157;
pub const MAGMA_BLOCK: NativeId = 158;
pub const EMERALD_ORE: NativeId = 159;
pub const DEEPSLATE_EMERALD_ORE: NativeId = 160;
pub const SNOW_START: NativeId = 161;
pub const SNOW_END: NativeId = 168;
pub const CRYSTAL_START: NativeId = 169;
pub const CRYSTAL_END: NativeId = 180;
pub const MAX_STATE: NativeId = 180;
pub fn block_valid(b: NativeId) -> bool {
    crate::wet_fence_stairs::is_wet(b)
        || b <= MAX_STATE
        || crate::lichen::is_lichen(b)
        || b == crate::dripstone::BLOCK
        || crate::pointed::profile(b).is_some()
        || crate::snowy::STATES.contains(&b)
        || b == crate::ice_block::BLOCK
        || crate::tall_grass::is_tall(b)
        || crate::fern::is_fern(b)
        || crate::forest_flower::is_flower(b)
        || crate::oak_leaves::is_leaf(b)
        || crate::decorators::is_decorator(b)
        || crate::hive::profile(b).is_some()
        || b == crate::oak_sapling::POPPY
        || crate::birch_tree::is_playable(b)
        || crate::spruce_tree::is_playable(b)
        || crate::acacia_tree::is_playable(b)
        || crate::jungle_tree::is_playable(b)
        || crate::cocoa::Cocoa::decode(b).is_some()
        || crate::forest_flower::is_flower(b)
        || crate::moss::is_moss(b)
        || crate::moss_veg::is_vegetation(b)
        || crate::pale_carpet::decode(b).is_some()
        || crate::cave_vines::decode(b).is_some()
        || b == crate::spore_blossom::BLOCK
        || crate::hanging_roots::is_root(b)
        || b == crate::hanging_roots::DIRT
        || crate::dripleaf_runtime::is(b)
        || b == crate::redstone_power::BLOCK
        || crate::sugar_cane::is(b)
        || crate::cactus::is(b)
        || crate::cracking_ice::is(b)
        || crate::dry_vegetation::is(b)
}
pub fn playable_block_ids() -> impl Iterator<Item = NativeId> {
    (0..=MAX_STATE)
        .chain([crate::wet_fence_stairs::FENCE_WET])
        .chain(crate::wet_fence_stairs::STAIRS_WET)
        .chain(
            (crate::source_catalog::BLOCK_BASE + crate::lichen::RAW_START)
                ..=(crate::source_catalog::BLOCK_BASE + crate::lichen::RAW_END),
        )
        .chain([crate::dripstone::BLOCK])
        .chain(crate::pointed::START..=crate::pointed::END)
        .chain(crate::snowy::STATES)
        .chain([
            crate::ice_block::BLOCK,
            crate::tall_grass::LOWER,
            crate::tall_grass::UPPER,
            crate::fern::FERN,
            crate::fern::LOWER,
            crate::fern::UPPER,
        ])
        .chain(crate::oak_leaves::START..crate::oak_leaves::END)
        .chain([crate::decorators::BROWN, crate::decorators::RED])
        .chain(crate::decorators::VINE_START..=crate::decorators::VINE_END)
        .chain(crate::hive::START..=crate::hive::END)
        .chain([crate::oak_sapling::POPPY])
        .chain(crate::birch_tree::LOG_X..=crate::birch_tree::LOG_Z)
        .chain(crate::birch_tree::LEAF_START..=crate::birch_tree::LEAF_END)
        .chain([crate::birch_tree::SAPLING_0, crate::birch_tree::SAPLING_1])
        .chain(crate::spruce_tree::LOG_X..=crate::spruce_tree::LOG_Z)
        .chain(crate::spruce_tree::LEAF_START..=crate::spruce_tree::LEAF_END)
        .chain([crate::spruce_tree::SAPLING_0, crate::spruce_tree::SAPLING_1])
        .chain(crate::acacia_tree::LOG_X..=crate::acacia_tree::LOG_Z)
        .chain(crate::acacia_tree::LEAF_START..=crate::acacia_tree::LEAF_END)
        .chain([crate::acacia_tree::SAPLING_0, crate::acacia_tree::SAPLING_1])
        .chain(crate::jungle_tree::log_ids())
        .chain(crate::jungle_tree::LEAF_START..=crate::jungle_tree::LEAF_END)
        .chain([crate::jungle_tree::SAPLING_0, crate::jungle_tree::SAPLING_1])
        .chain(crate::cocoa::START..=crate::cocoa::END)
        .chain(crate::forest_flower::STATES)
        .chain(crate::moss::BLOCKS)
        .chain(crate::moss_veg::BLOCKS)
        .chain(crate::pale_carpet::START..=crate::pale_carpet::END)
        .chain(crate::cave_vines::START..=crate::cave_vines::END)
        .chain([
            crate::spore_blossom::BLOCK,
            crate::hanging_roots::WET,
            crate::hanging_roots::DRY,
            crate::hanging_roots::DIRT,
        ])
        .chain(crate::big_dripleaf::HEAD..=crate::small_dripleaf::END)
        .chain(crate::sugar_cane::START..=crate::sugar_cane::END)
        .chain(crate::cactus::START..=crate::cactus::FLOWER)
        .chain(crate::cracking_ice::FROSTED..=crate::cracking_ice::END)
        .chain(crate::dry_vegetation::BLOCKS)
        .chain([crate::redstone_power::BLOCK])
        .chain(crate::azalea_leaf::START..=crate::azalea_leaf::FLOWER_END)
}
pub const CRYSTAL_FACING: [&str; 6] = ["north", "east", "south", "west", "up", "down"];
pub fn snow_layer(b: NativeId) -> Option<u8> {
    (SNOW_START..=SNOW_END)
        .contains(&b)
        .then(|| (b - SNOW_START + 1) as u8)
}
pub fn crystal_id(f: usize, wet: bool) -> NativeId {
    CRYSTAL_START + (f as NativeId) * 2 + NativeId::from(wet)
}
pub fn crystal_state(b: NativeId) -> Option<(usize, bool)> {
    (CRYSTAL_START..=CRYSTAL_END).contains(&b).then(|| {
        (
            ((b - CRYSTAL_START) / 2) as usize,
            (b - CRYSTAL_START) % 2 != 0,
        )
    })
}
pub fn ice_decor_state(b: NativeId) -> bool {
    snow_layer(b).is_some() || crystal_state(b).is_some()
}
pub fn crystal_box(f: usize) -> Box3 {
    match f {
        0 => ([0.1875, 0.1875, 0.5625], [0.8125, 0.8125, 1.]),
        1 => ([0., 0.1875, 0.1875], [0.4375, 0.8125, 0.8125]),
        2 => ([0.1875, 0.1875, 0.], [0.8125, 0.8125, 0.4375]),
        3 => ([0.5625, 0.1875, 0.1875], [1., 0.8125, 0.8125]),
        4 => ([0.1875, 0., 0.1875], [0.8125, 0.4375, 0.8125]),
        5 => ([0.1875, 0.5625, 0.1875], [0.8125, 1., 0.8125]),
        _ => unreachable!(),
    }
}
pub fn remaining_name(b: NativeId) -> Option<&'static str> {
    match b {
        CLAY => Some("clay"),
        MAGMA_BLOCK => Some("magma_block"),
        EMERALD_ORE => Some("emerald_ore"),
        DEEPSLATE_EMERALD_ORE => Some("deepslate_emerald_ore"),
        _ => None,
    }
}
pub fn redstone_unlit(b: NativeId) -> NativeId {
    match b {
        REDSTONE_ORE_LIT => REDSTONE_ORE,
        DEEPSLATE_REDSTONE_ORE_LIT => DEEPSLATE_REDSTONE_ORE,
        _ => b,
    }
}
pub fn redstone_lit(b: NativeId) -> bool {
    matches!(b, REDSTONE_ORE_LIT | DEEPSLATE_REDSTONE_ORE_LIT)
}
pub fn redstone_state(b: NativeId) -> bool {
    matches!(redstone_unlit(b), REDSTONE_ORE | DEEPSLATE_REDSTONE_ORE)
}
pub fn redstone_emission(b: NativeId) -> u8 {
    if redstone_lit(b) { 9 } else { 0 }
}

pub fn deep_ore_name(b: NativeId) -> Option<&'static str> {
    let b = redstone_unlit(b);
    if b == EMERALD_ORE {
        return Some("emerald_ore");
    }
    if b == DEEPSLATE_EMERALD_ORE {
        return Some("deepslate_emerald_ore");
    }
    (GOLD_ORE..=DEEPSLATE_LAPIS_ORE).contains(&b).then(|| {
        [
            "gold_ore",
            "deepslate_gold_ore",
            "redstone_ore",
            "deepslate_redstone_ore",
            "diamond_ore",
            "deepslate_diamond_ore",
            "lapis_ore",
            "deepslate_lapis_ore",
        ][(b - GOLD_ORE) as usize]
    })
}
pub const TERRAIN_MATERIALS: [&str; 18] = [
    "tuff",
    "calcite",
    "cinnabar",
    "coarse_dirt",
    "mud",
    "mycelium",
    "packed_ice",
    "podzol",
    "red_sand",
    "snow_block",
    "sulfur",
    "terracotta",
    "orange_terracotta",
    "yellow_terracotta",
    "brown_terracotta",
    "red_terracotta",
    "white_terracotta",
    "light_gray_terracotta",
];
pub fn terrain_extra(b: NativeId) -> Option<&'static str> {
    (TERRAIN_START..=TERRAIN_END)
        .contains(&b)
        .then(|| TERRAIN_MATERIALS[(b - TERRAIN_START) as usize])
}
pub fn terrain_id(name: &str) -> Option<NativeId> {
    TERRAIN_MATERIALS
        .iter()
        .position(|n| *n == name.strip_prefix("minecraft:").unwrap_or(name))
        .map(|i| TERRAIN_START + i as NativeId)
}
pub fn block_friction(b: NativeId) -> f32 {
    match b {
        BLUE_ICE => 0.989,
        PACKED_ICE | crate::ice_block::BLOCK => 0.98,
        b if crate::cracking_ice::is(b) => 0.98,
        _ => 0.6,
    }
}

pub fn wet_slab(b: NativeId) -> bool {
    matches!(b, SLAB_WET_BOTTOM | SLAB_WET_TOP)
}
pub fn dry_slab(b: NativeId) -> NativeId {
    match b {
        SLAB_WET_BOTTOM => SLAB_BOTTOM,
        SLAB_WET_TOP => SLAB_TOP,
        _ => b,
    }
}
pub fn slab_shape(b: NativeId) -> u8 {
    match dry_slab(b) {
        SLAB_BOTTOM => 1,
        SLAB_TOP => 2,
        _ => 0,
    }
}
pub fn contained_fluid(b: NativeId) -> Option<(crate::fluid::FluidKind, u8)> {
    if wet_slab(b)
        || crate::wet_fence_stairs::is_wet(b)
        || crystal_state(b).is_some_and(|(_, wet)| wet)
        || crate::lichen::profile(b).is_some_and(|p| p.wet)
        || crate::pointed::profile(b).is_some_and(|p| p.wet)
        || crate::oak_leaves::profile(b).is_some_and(|p| p.wet)
        || crate::hanging_roots::wet(b)
        || crate::dripleaf_runtime::wet(b)
    {
        Some((crate::fluid::FluidKind::Water, 0))
    } else {
        fluid_state(b)
    }
}
pub fn fluid_state(b: NativeId) -> Option<(crate::fluid::FluidKind, u8)> {
    use crate::fluid::FluidKind;
    match b {
        57..=72 => Some((FluidKind::Water, (b - WATER_START) as u8)),
        73..=88 => Some((FluidKind::Lava, (b - LAVA_START) as u8)),
        _ => None,
    }
}
pub fn fluid_id(k: crate::fluid::FluidKind, level: u8) -> NativeId {
    assert!(level <= 15);
    match k {
        crate::fluid::FluidKind::Water => WATER_START + level as NativeId,
        crate::fluid::FluidKind::Lava => LAVA_START + level as NativeId,
    }
}
pub fn extra_cube(b: NativeId) -> Option<&'static str> {
    if (EXTRA_CUBE_START..=MAX_BLOCK).contains(&b) {
        Some(EXTRA_CUBES[(b - EXTRA_CUBE_START) as usize])
    } else {
        None
    }
}
pub fn furnace(b: NativeId) -> bool {
    (FURNACE_START..=FURNACE_END).contains(&b)
}
pub fn furnace_id(f: usize, lit: bool) -> NativeId {
    FURNACE_START + (f * 2) as NativeId + NativeId::from(lit)
}
pub fn generic_cube_key(b: NativeId) -> Option<String> {
    if let Some(key) = crate::dry_vegetation::model_key(b) {
        return Some(key.into());
    }
    if b == crate::cracking_ice::BRITTLE_ITEM {
        return generic_cube_key(crate::cracking_ice::BRITTLE);
    }
    if let Some(k) = crate::cracking_ice::kind(b) {
        return Some(format!(
            "cube/{}/age={}",
            if k == crate::cracking_ice::FROSTED {
                "frosted_ice"
            } else {
                "brittle_ice"
            },
            b - k
        ));
    }
    if crate::cactus::is_cactus(b) || b == crate::cactus::ITEM {
        return Some("cube/cactus".into());
    }
    if b == crate::cactus::FLOWER || b == crate::cactus::FLOWER_ITEM {
        return Some("cube/cactus_flower".into());
    }
    if crate::sugar_cane::is(b) {
        return Some("cube/sugar_cane".into());
    }
    if b == crate::redstone_power::BLOCK {
        return Some("cube/redstone_block".into());
    }
    if crate::dripleaf_runtime::is(b) {
        return Some(format!("cube/dripleaf/{b}"));
    }
    if b == crate::small_dripleaf::ITEM {
        return Some(format!(
            "cube/dripleaf/{}",
            crate::small_dripleaf::Small {
                facing: 0,
                upper: true,
                wet: false
            }
            .encode()
        ));
    }
    if b == crate::big_dripleaf::ITEM {
        return Some(format!(
            "cube/dripleaf/{}",
            crate::big_dripleaf::Big {
                facing: 0,
                tilt: Some(crate::big_dripleaf::Tilt::None),
                wet: false
            }
            .encode()
        ));
    }

    if crate::hanging_roots::is_root(b) || b == crate::hanging_roots::ITEM {
        return Some("cube/hanging_roots".into());
    }
    if b == crate::hanging_roots::DIRT {
        return Some("cube/rooted_dirt".into());
    }
    if let Some(flower) = crate::azalea_leaf::species(b) {
        return Some(if flower {
            "cube/flowering_azalea_leaves".into()
        } else {
            "cube/azalea_leaves".into()
        });
    }
    if b == crate::spore_blossom::BLOCK || b == crate::spore_blossom::ITEM {
        return Some("cube/spore_blossom".into());
    }
    if b == crate::pale_carpet::START {
        return crate::pale_carpet::model_key(b);
    }
    if let Some(n) = crate::moss_veg::name(b) {
        return Some(format!("cube/{n}"));
    }
    if let Some(n) = crate::moss::name(b) {
        return Some(format!("cube/{n}"));
    }
    if crate::cocoa::Cocoa::decode(b).is_some() {
        return Some(format!("cube/cocoa/{b}"));
    }
    if crate::jungle_tree::profile(b).is_some() {
        return Some("cube/jungle_leaves".into());
    }
    if let Some((_, name, axis)) = crate::jungle_tree::log_variant(b) {
        return Some(format!("cube/{name}/axis={}", ["x", "y", "z"][axis]));
    }
    if crate::acacia_tree::profile(b).is_some() {
        return Some("cube/acacia_leaves".into());
    }
    if crate::acacia_tree::log(b) {
        return Some(format!(
            "cube/acacia_log/axis={}",
            ["x", "y", "z"][(b - crate::acacia_tree::LOG_X) as usize]
        ));
    }
    if crate::spruce_tree::leaf_profile(b).is_some() {
        return Some("cube/spruce_leaves".into());
    }
    if crate::spruce_tree::log(b) {
        return Some(format!(
            "cube/spruce_log/axis={}",
            ["x", "y", "z"][(b - crate::spruce_tree::LOG_X) as usize]
        ));
    }
    if crate::birch_tree::leaf_profile(b).is_some() {
        return Some("cube/birch_leaves".into());
    }
    if crate::birch_tree::log(b) {
        return Some(format!(
            "cube/birch_log/axis={}",
            ["x", "y", "z"][(b - crate::birch_tree::LOG_X) as usize]
        ));
    }
    match b {
        crate::ice_block::BLOCK | crate::ice_block::ITEM => Some("cube/ice".into()),
        crate::dripstone::BLOCK | crate::dripstone::ITEM => Some("cube/dripstone_block".into()),
        crate::snowy::GRASS_SNOWY => Some("cube/grass_block/snowy=true".into()),
        crate::snowy::PODZOL_SNOWY => Some("cube/podzol/snowy=true".into()),
        crate::snowy::MYCELIUM_SNOWY => Some("cube/mycelium/snowy=true".into()),
        LOG_X => Some("cube/oak_log/axis=x".into()),
        LOG_Z => Some("cube/oak_log/axis=z".into()),
        DEEPSLATE => Some("cube/deepslate/axis=y".into()),
        BASALT => Some("cube/basalt/axis=y".into()),
        SOUL_SOIL => Some("cube/soul_soil".into()),
        BLUE_ICE => Some("cube/blue_ice".into()),
        CRAFTING_TABLE => Some("cube/crafting_table".into()),
        COBBLED_DEEPSLATE => Some("cube/cobbled_deepslate".into()),
        COAL_ORE => Some("cube/coal_ore".into()),
        DEEPSLATE_COAL_ORE => Some("cube/deepslate_coal_ore".into()),
        IRON_ORE => Some("cube/iron_ore".into()),
        DEEPSLATE_IRON_ORE => Some("cube/deepslate_iron_ore".into()),
        RAW_IRON_BLOCK => Some("cube/raw_iron_block".into()),
        DEEPSLATE_COPPER_ORE => Some("cube/deepslate_copper_ore".into()),
        POWDER_SNOW => Some("cube/powder_snow".into()),
        b if deep_ore_name(b).is_some() => Some(format!("cube/{}", deep_ore_name(b).unwrap())),
        b if remaining_name(b).is_some() => Some(format!("cube/{}", remaining_name(b).unwrap())),
        b if furnace(b) => Some(format!(
            "furnace/{}/{}",
            FACING[((b - FURNACE_START) / 2) as usize],
            (b - FURNACE_START) % 2 == 1
        )),
        _ => extra_cube(b)
            .or_else(|| terrain_extra(b))
            .map(|n| format!("cube/{n}")),
    }
}
pub const BUCKET: NativeId = 200;
pub const WATER_BUCKET: NativeId = 201;
pub const LAVA_BUCKET: NativeId = 202;
pub const APPLE: NativeId = 203;
pub const BREAD: NativeId = 204;
pub const COOKED_BEEF: NativeId = 205;
pub const STICK: NativeId = 206;
pub const WOODEN_PICKAXE: NativeId = 207;
pub const STONE_PICKAXE: NativeId = 208;
pub const RAW_COPPER: NativeId = 209;
pub const FLINT: NativeId = 210;
pub const GLOWSTONE_DUST: NativeId = 211;
pub const WHEAT_SEEDS: NativeId = 212;
pub const OAK_SAPLING_ITEM: NativeId = 213;
pub const WOODEN_HOE: NativeId = 214;
pub const WHEAT_ITEM: NativeId = 215;
pub const COPPER_INGOT: NativeId = 216;
pub const COAL: NativeId = 217;
pub const CHARCOAL: NativeId = 218;
pub const RAW_IRON: NativeId = 219;
pub const IRON_INGOT: NativeId = 220;
pub const IRON_PICKAXE: NativeId = 221;
pub const POWDER_SNOW_BUCKET: NativeId = 222;
pub const RAW_GOLD: NativeId = 223;
pub const REDSTONE_DUST: NativeId = 224;
pub const DIAMOND: NativeId = 225;
pub const LAPIS_LAZULI: NativeId = 226;
pub const CLAY_BALL: NativeId = 227;
pub const EMERALD: NativeId = 228;
pub const ICE_CRYSTAL_ITEM: NativeId = 229;
pub const SNOWBALL: NativeId = 230;
pub const WOODEN_SHOVEL: NativeId = 231;
pub const STONE_SHOVEL: NativeId = 232;
pub const IRON_SHOVEL: NativeId = 233;
pub const GOLDEN_SHOVEL: NativeId = 234;
pub const DIAMOND_SHOVEL: NativeId = 235;
pub const NETHERITE_SHOVEL: NativeId = 236;
pub fn shovel(id: NativeId) -> bool {
    (WOODEN_SHOVEL..=NETHERITE_SHOVEL).contains(&id)
}
pub fn tool_item(id: NativeId) -> bool {
    shovel(id)
        || id == crate::lichen::SHEARS
        || matches!(
            id,
            WOODEN_PICKAXE | STONE_PICKAXE | WOODEN_HOE | IRON_PICKAXE
        )
}
pub fn max_damage(id: NativeId) -> u16 {
    match id {
        WOODEN_PICKAXE | WOODEN_HOE | WOODEN_SHOVEL => 59,
        STONE_PICKAXE | STONE_SHOVEL => 131,
        IRON_PICKAXE | IRON_SHOVEL => 250,
        GOLDEN_SHOVEL => 32,
        DIAMOND_SHOVEL => 1561,
        NETHERITE_SHOVEL => 2031,
        crate::lichen::SHEARS => 238,
        _ => 0,
    }
}
pub fn food_item(b: NativeId) -> bool {
    matches!(
        b,
        APPLE | BREAD | COOKED_BEEF | crate::cave_vines::BERRY_ITEM
    )
}
pub fn bucket_item(b: NativeId) -> bool {
    matches!(b, BUCKET | WATER_BUCKET | LAVA_BUCKET | POWDER_SNOW_BUCKET)
}
pub const CATALOG: [NativeId; 188] = [
    GRASS,
    DIRT,
    STONE,
    LOG,
    LEAVES,
    SAND,
    PLANK,
    BEDROCK,
    SLAB_BOTTOM,
    STAIR_START,
    FENCE,
    SHORT_GRASS,
    DANDELION,
    25,
    26,
    27,
    28,
    29,
    30,
    31,
    32,
    33,
    34,
    35,
    36,
    37,
    38,
    39,
    40,
    41,
    42,
    43,
    44,
    45,
    46,
    47,
    48,
    49,
    50,
    51,
    52,
    DEEPSLATE,
    GRAVEL,
    COPPER_ORE,
    RAW_COPPER_BLOCK,
    BUCKET,
    WATER_BUCKET,
    LAVA_BUCKET,
    APPLE,
    BREAD,
    COOKED_BEEF,
    STICK,
    CRAFTING_TABLE,
    BASALT,
    SOUL_SOIL,
    BLUE_ICE,
    WOODEN_PICKAXE,
    COBBLED_DEEPSLATE,
    STONE_PICKAXE,
    RAW_COPPER,
    FLINT,
    GLOWSTONE_DUST,
    WHEAT_SEEDS,
    OAK_SAPLING_ITEM,
    WOODEN_HOE,
    WHEAT_ITEM,
    COPPER_INGOT,
    COAL,
    CHARCOAL,
    COAL_ORE,
    DEEPSLATE_COAL_ORE,
    IRON_ORE,
    DEEPSLATE_IRON_ORE,
    RAW_IRON_BLOCK,
    127,
    128,
    129,
    130,
    131,
    132,
    133,
    134,
    135,
    136,
    137,
    138,
    139,
    140,
    141,
    142,
    143,
    144,
    DEEPSLATE_COPPER_ORE,
    RAW_IRON,
    IRON_INGOT,
    IRON_PICKAXE,
    FURNACE_START,
    POWDER_SNOW_BUCKET,
    GOLD_ORE,
    DEEPSLATE_GOLD_ORE,
    REDSTONE_ORE,
    DEEPSLATE_REDSTONE_ORE,
    DIAMOND_ORE,
    DEEPSLATE_DIAMOND_ORE,
    LAPIS_ORE,
    DEEPSLATE_LAPIS_ORE,
    RAW_GOLD,
    REDSTONE_DUST,
    DIAMOND,
    LAPIS_LAZULI,
    CLAY,
    MAGMA_BLOCK,
    EMERALD_ORE,
    DEEPSLATE_EMERALD_ORE,
    CLAY_BALL,
    EMERALD,
    ICE_CRYSTAL_ITEM,
    SNOW_START,
    SNOWBALL,
    WOODEN_SHOVEL,
    STONE_SHOVEL,
    IRON_SHOVEL,
    GOLDEN_SHOVEL,
    DIAMOND_SHOVEL,
    NETHERITE_SHOVEL,
    crate::lichen::LICHEN_ITEM,
    crate::lichen::SHEARS,
    crate::lichen_interactions::BONE_MEAL,
    crate::dripstone::ITEM,
    crate::pointed::ITEM,
    crate::ice_block::ITEM,
    crate::tall_grass::ITEM,
    crate::fern::FERN_ITEM,
    crate::fern::ITEM,
    crate::decorators::VINE_ITEM,
    crate::decorators::BROWN_ITEM,
    crate::decorators::RED_ITEM,
    crate::oak_sapling::POPPY_ITEM,
    crate::birch_tree::LOG_Y,
    crate::birch_tree::LEAF_END,
    crate::birch_tree::SAPLING_ITEM,
    crate::spruce_tree::LOG_Y,
    crate::spruce_tree::LEAF_END,
    crate::spruce_tree::SAPLING_ITEM,
    crate::acacia_tree::LOG_Y,
    crate::acacia_tree::LEAF_END,
    crate::acacia_tree::SAPLING_ITEM,
    crate::jungle_tree::LOG_Y,
    crate::jungle_tree::LOG_BASES[1] + 1,
    crate::jungle_tree::LOG_BASES[2] + 1,
    crate::jungle_tree::LOG_BASES[3] + 1,
    crate::jungle_tree::LEAF_END,
    crate::jungle_tree::SAPLING_ITEM,
    crate::cocoa::BEANS,
    crate::forest_flower::LILAC_ITEM,
    crate::forest_flower::ROSE_ITEM,
    crate::forest_flower::PEONY_ITEM,
    crate::forest_flower::LILY_ITEM,
    crate::forest_flower::ALLIUM_ITEM,
    crate::forest_flower::AZURE_BLUET_ITEM,
    crate::forest_flower::RED_TULIP_ITEM,
    crate::forest_flower::ORANGE_TULIP_ITEM,
    crate::forest_flower::WHITE_TULIP_ITEM,
    crate::forest_flower::PINK_TULIP_ITEM,
    crate::forest_flower::OXEYE_DAISY_ITEM,
    crate::forest_flower::CORNFLOWER_ITEM,
    crate::moss::BLOCKS[0],
    crate::moss::BLOCKS[1],
    crate::moss_veg::CARPET,
    crate::moss_veg::AZALEA,
    crate::moss_veg::FLOWERING,
    crate::pale_carpet::START,
    crate::cave_vines::BERRY_ITEM,
    crate::spore_blossom::ITEM,
    crate::azalea_leaf::END,
    crate::azalea_leaf::FLOWER_END,
    crate::hanging_roots::ITEM,
    crate::hanging_roots::DIRT,
    crate::small_dripleaf::ITEM,
    crate::big_dripleaf::ITEM,
    crate::redstone_power::BLOCK,
    crate::sugar_cane::ITEM,
    crate::cactus::ITEM,
    crate::cactus::FLOWER_ITEM,
    crate::cracking_ice::BRITTLE_ITEM,
    crate::dry_vegetation::DEAD_ITEM,
    crate::dry_vegetation::SHORT_ITEM,
    crate::dry_vegetation::TALL_ITEM,
];
pub fn creative_max_row() -> usize {
    CATALOG.len().div_ceil(9).saturating_sub(5)
}
pub fn sapling(b: NativeId) -> bool {
    matches!(b, SAPLING_STAGE0 | SAPLING_STAGE1)
        || crate::birch_sapling::is_sapling(b)
        || crate::spruce_tree::is_sapling(b)
        || crate::acacia_tree::is_sapling(b)
        || crate::jungle_tree::is_sapling(b)
}
pub fn sapling_soil(b: NativeId) -> bool {
    crate::grass_gen::supports_short_grass(b)
}
pub fn farmland(b: NativeId) -> bool {
    (FARMLAND_START..=FARMLAND_END).contains(&b)
}
pub fn wheat(b: NativeId) -> bool {
    (WHEAT_START..=WHEAT_END).contains(&b)
}
pub fn plant(b: NativeId) -> bool {
    if crate::dry_vegetation::is(b) {
        return true;
    }
    b == SHORT_GRASS
        || b == DANDELION
        || b == crate::oak_sapling::POPPY
        || sapling(b)
        || wheat(b)
        || crate::tall_grass::is_tall(b)
        || crate::fern::is_fern(b)
        || crate::forest_flower::is_flower(b)
        || crate::sugar_cane::is(b)
        || crate::cactus::is(b)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemStack {
    pub id: NativeId,
    pub count: u8,
    pub damage: u16,
}
impl ItemStack {
    pub const EMPTY: Self = Self {
        id: AIR,
        count: 0,
        damage: 0,
    };
    pub fn new(id: NativeId, count: u8) -> Self {
        if id == AIR || count == 0 {
            Self::EMPTY
        } else {
            Self {
                id,
                count: count.min(max_stack(id)),
                damage: 0,
            }
        }
    }
    pub fn with_damage(mut self, damage: u16) -> Self {
        self.damage = if tool_item(self.id) {
            damage.min(max_damage(self.id) - 1)
        } else {
            0
        };
        self
    }
    pub fn with_count(self, count: u8) -> Self {
        Self::new(self.id, count).with_damage(self.damage)
    }
    pub fn same_item(self, b: Self) -> bool {
        self.id == b.id && self.damage == b.damage
    }
}
pub fn max_stack(id: NativeId) -> u8 {
    match id {
        AIR => 0,
        BUCKET | SNOWBALL => 16,
        b if shovel(b) || b == crate::lichen::SHEARS => 1,
        WATER_BUCKET | LAVA_BUCKET | POWDER_SNOW_BUCKET | WOODEN_PICKAXE | STONE_PICKAXE
        | WOODEN_HOE | IRON_PICKAXE => 1,
        _ => 64,
    }
}
pub fn pickup_stack(a: ItemStack, b: ItemStack, right: bool) -> (ItemStack, ItemStack) {
    if a.id == AIR && b.id == AIR {
        return (a, b);
    }
    if b.id == AIR {
        let take = if right { (a.count + 1) / 2 } else { a.count };
        return (a.with_count(a.count - take), a.with_count(take));
    }
    if a.id == AIR {
        let put = if right { 1 } else { b.count };
        return (b.with_count(put), b.with_count(b.count - put));
    }
    if a.same_item(b) {
        let put = (if right { 1 } else { b.count }).min(max_stack(a.id) - a.count);
        return (a.with_count(a.count + put), b.with_count(b.count - put));
    }
    (b, a)
}
pub fn item_valid(b: NativeId) -> bool {
    b == AIR || CATALOG.contains(&b)
}
pub const DIRECTIONS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
pub const FACING: [&str; 4] = ["north", "east", "south", "west"];
pub const SHAPES: [&str; 5] = [
    "straight",
    "inner_left",
    "inner_right",
    "outer_left",
    "outer_right",
];
pub fn stair_state(b: NativeId) -> Option<(usize, bool)> {
    if let Some(s) = crate::wet_fence_stairs::stair(b) {
        return Some(s);
    }
    if (STAIR_START..=STAIR_END).contains(&b) {
        let n = (b - STAIR_START) as usize;
        Some((n % 4, n >= 4))
    } else {
        None
    }
}
pub fn stair_id(facing: usize, top: bool) -> NativeId {
    STAIR_START + facing as NativeId + if top { 4 } else { 0 }
}
pub fn stair_mask(f: usize, top: bool, shape: usize) -> u8 {
    let mut mask = 0;
    let left = (f + 3) % 4;
    let right = (f + 1) % 4;
    for x in 0..2 {
        for z in 0..2 {
            let high = |d| match d {
                0 => z == 0,
                1 => x == 1,
                2 => z == 1,
                _ => x == 0,
            };
            let raised = match shape {
                1 => high(f) || high(left),
                2 => high(f) || high(right),
                3 => high(f) && high(left),
                4 => high(f) && high(right),
                _ => high(f),
            };
            for y in 0..2 {
                if y == top as usize || raised {
                    mask |= 1 << (x + 2 * z + 4 * y);
                }
            }
        }
    }
    mask
}
pub type Box3 = ([f32; 3], [f32; 3]);
pub const HOTBAR: [NativeId; 9] = [
    GRASS,
    DIRT,
    STONE,
    LOG,
    LEAVES,
    SAND,
    PLANK,
    SLAB_BOTTOM,
    STAIR_START,
];
pub fn slab_model(b: NativeId) -> Option<&'static str> {
    match b {
        SLAB_BOTTOM | SLAB_WET_BOTTOM => Some("oak_slab/bottom"),
        SLAB_TOP | SLAB_WET_TOP => Some("oak_slab/top"),
        SLAB_DOUBLE => Some("oak_slab/double"),
        _ => None,
    }
}
pub fn bounds(b: NativeId) -> Option<([f32; 3], [f32; 3])> {
    if let Some(c) = crate::cocoa::Cocoa::decode(b) {
        return Some(c.shape());
    }
    if crate::dry_vegetation::is(b) {
        return crate::dry_vegetation::selection(b);
    }
    if crate::cactus::is(b) {
        return crate::cactus::selection(b);
    }
    if crate::sugar_cane::is(b) {
        return Some(crate::sugar_cane::selection());
    }
    if b == crate::redstone_power::BLOCK {
        return Some(([0.; 3], [1.; 3]));
    }
    if crate::small_dripleaf::Small::decode(b).is_some() {
        return Some(crate::small_dripleaf::selection());
    }
    if let Some(s) = crate::big_dripleaf::Big::decode(b) {
        let boxes = s.shapes().0;
        let mut a = boxes[0];
        for b in boxes {
            for i in 0..3 {
                a.0[i] = a.0[i].min(b.0[i]);
                a.1[i] = a.1[i].max(b.1[i]);
            }
        }
        return Some(a);
    }

    match b {
        crate::spore_blossom::BLOCK => Some(crate::spore_blossom::selection()),
        crate::hanging_roots::DRY | crate::hanging_roots::WET => {
            Some(crate::hanging_roots::selection())
        }
        crate::hanging_roots::DIRT => Some(([0.; 3], [1.; 3])),
        crate::moss_veg::CARPET => Some(([0.; 3], [1., 0.0625, 1.])),
        AIR => None,
        b if fluid_state(b).is_some() => None,
        b if farmland(b) => Some(([0.; 3], [1., 0.9375, 1.])),
        b if snow_layer(b).is_some() => {
            Some(([0.; 3], [1., snow_layer(b).unwrap() as f32 / 8., 1.]))
        }
        b if crate::pointed::profile(b).is_some() => Some(crate::pointed::shape_offset(
            crate::pointed::profile(b).unwrap(),
            [0.; 3],
        )),
        b if crystal_state(b).is_some() => Some(crystal_box(crystal_state(b).unwrap().0)),
        SLAB_BOTTOM | SLAB_WET_BOTTOM => Some(([0.; 3], [1., 0.5, 1.])),
        SLAB_TOP | SLAB_WET_TOP => Some(([0., 0.5, 0.], [1.; 3])),
        _ => Some(([0.; 3], [1.; 3])),
    }
}
pub fn occludes(b: NativeId, face: usize, range: (f32, f32)) -> bool {
    if crate::cocoa::Cocoa::decode(b).is_some() {
        return false;
    }
    if b == crate::spore_blossom::BLOCK
        || crate::hanging_roots::is_root(b)
        || crate::dripleaf_runtime::is(b)
        || crate::sugar_cane::is(b)
        || crate::cactus::is(b)
    {
        return false;
    }
    if crate::cave_vines::decode(b).is_some() {
        return false;
    }
    if crate::pale_carpet::decode(b).is_some() {
        return false;
    }
    if matches!(b, crate::moss_veg::AZALEA | crate::moss_veg::FLOWERING) {
        return false;
    }
    if b == crate::moss_veg::CARPET {
        return match face {
            2 => false,
            3 => true,
            _ => range.1 <= 0.0625,
        };
    }
    if b == AIR
        || fluid_state(b).is_some()
        || crate::oak_leaves::is_leaf(b)
        || crate::decorators::is_decorator(b)
        || b == POWDER_SNOW
        || b == crate::ice_block::BLOCK
        || crate::cracking_ice::is(b)
        || crate::dry_vegetation::is(b)
        || crystal_state(b).is_some()
        || crate::lichen::is_lichen(b)
        || crate::pointed::profile(b).is_some()
        || crate::wet_fence_stairs::is_fence(b)
        || plant(b)
        || stair_state(b).is_some()
    {
        return false;
    }
    match b {
        b if snow_layer(b).is_some() => match face {
            2 => snow_layer(b) == Some(8),
            3 => true,
            _ => range.1 <= snow_layer(b).unwrap() as f32 / 8.,
        },
        b if farmland(b) => match face {
            2 => false,
            3 => true,
            _ => range.1 <= 0.9375,
        },
        SLAB_BOTTOM | SLAB_WET_BOTTOM => match face {
            2 => false,
            3 => true,
            _ => range.1 <= 0.5,
        },
        SLAB_TOP | SLAB_WET_TOP => match face {
            2 => true,
            3 => false,
            _ => range.0 >= 0.5,
        },
        _ => true,
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub block: Pos,
    pub face: Pos,
    pub local_y: f32,
}

pub type Key = (i32, i32);
pub type Pos = (i32, i32, i32);
#[derive(Clone)]
pub struct Chunk {
    sections: Vec<crate::palette::Section>,
    frozen_counts: Vec<u16>,
    min_y: i32,
}
impl Chunk {
    fn new(min_y: i32, max_y: i32) -> Self {
        Self {
            min_y,
            frozen_counts: vec![0; ((max_y - min_y) / 16) as usize],
            sections: (0..(max_y - min_y) / 16)
                .map(|_| crate::palette::Section::new(crate::palette::game_state(AIR)))
                .collect(),
        }
    }
    fn index(x: i32, y: i32, z: i32) -> usize {
        ((y.rem_euclid(16) * CHUNK + z) * CHUNK + x) as usize
    }
    fn get(&self, x: i32, y: i32, z: i32) -> NativeId {
        self.sections[y.div_euclid(16).wrapping_sub(self.min_y.div_euclid(16)) as usize]
            .projected(Self::index(x, y, z))
            .expect("Playable state projection invariant")
    }
    fn set(&mut self, x: i32, y: i32, z: i32, b: NativeId) {
        let sec = y.div_euclid(16).wrapping_sub(self.min_y.div_euclid(16)) as usize;
        let index = Self::index(x, y, z);
        let tickable = |b| {
            b == crate::ice_block::BLOCK
                || snow_layer(b).is_some()
                || crate::cocoa::Cocoa::decode(b).is_some_and(|s| s.age < 2)
        };
        let was = self.frozen_counts[sec] != 0
            && self.sections[sec].projected(index).is_some_and(tickable);
        let now = tickable(b);
        if was && !now {
            self.frozen_counts[sec] -= 1;
        } else if !was && now {
            self.frozen_counts[sec] += 1;
        }
        self.sections[sec]
            .set(index, crate::palette::game_state(b))
            .expect("Known state palette invariant");
    }
    // Iterates actual stored fluid states, including unedited source-generated terrain.
    // Whole nonfluid palette sections are skipped; no synthetic ocean data.
    pub fn fluid_positions(&self, key: Key) -> Vec<(Pos, crate::fluid::FluidKind, u8)> {
        let mut out = Vec::new();
        for (sy, section) in self.sections.iter().enumerate() {
            if !section.palette.iter().any(|s| {
                crate::palette::native_projection(s)
                    .and_then(contained_fluid)
                    .is_some()
            }) {
                continue;
            }
            for i in 0..4096 {
                if let Some((kind, level)) = section.projected(i).and_then(contained_fluid) {
                    let x = (i % 16) as i32 + key.0 * 16;
                    let z = ((i / 16) % 16) as i32 + key.1 * 16;
                    let y = self.min_y + sy as i32 * 16 + (i / 256) as i32;
                    out.push(((x, y, z), kind, level));
                }
            }
        }
        out
    }
    pub fn palette_stats(&self) -> (usize, usize) {
        (
            self.sections.iter().map(|s| s.palette.len()).sum(),
            self.sections.iter().map(|s| s.packed_bytes()).sum(),
        )
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlayerPose {
    #[default]
    Standing,
    Crouching,
    Swimming,
}
impl PlayerPose {
    pub fn height(self) -> f32 {
        match self {
            Self::Standing => 1.8,
            Self::Crouching => 1.5,
            Self::Swimming => 0.6,
        }
    }
    pub fn eye(self) -> f32 {
        match self {
            Self::Standing => 1.62,
            Self::Crouching => 1.27,
            Self::Swimming => 0.4,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Standing => "STANDING",
            Self::Crouching => "CROUCHING",
            Self::Swimming => "SWIMMING",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "STANDING" => Some(Self::Standing),
            "CROUCHING" => Some(Self::Crouching),
            "SWIMMING" => Some(Self::Swimming),
            _ => None,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    pub death_view: crate::death_camera::DeathView,
    pub death_camera_previous_position: Option<[f64; 3]>,
    pub fire_ticks: i16,
    pub extinguish_sound_cooldown: i32,
    pub water_effect_random: Option<crate::weather::LegacyWeatherRng>,
    pub water_entry: crate::water_motion_effects::EntryTracker,
    pub void_damage: crate::void_source::IsolatedVoidCooldown,
    pub death_cause: crate::death_rule::Cause,
    pub motion_position: Option<[f64; 3]>,
    pub motion_velocity: Option<[f64; 3]>,
    pub jump_delay: u8,
    pub fall_distance: f64,
    pub health: f32,
    pub food: u8,
    pub saturation: f32,
    pub exhaustion: f32,
    pub food_timer: u8,
    pub air: i16,
    pub eye_water: bool,
    pub pose: PlayerPose,
    pub swimming: bool,
    pub snow: crate::powder::SnowState,
    pub camera_eye_override: Option<f32>,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub vy: f32,
    pub grounded: bool,
    pub selected: usize,
    pub hotbar: [NativeId; 9],
    pub hotbar_counts: [u8; 9],
    pub hotbar_damage: [u16; 9],
    pub backpack: [ItemStack; 27],
    pub carried: ItemStack,
    pub offhand: ItemStack,
    pub crafting: [ItemStack; 4],
    pub table_crafting: [ItemStack; 9],
}
impl Player {
    pub fn inventory_stack(&self, index: usize) -> ItemStack {
        if index >= 42 {
            return self.table_crafting[index - 42];
        }
        if index >= 37 {
            return self.crafting[index - 37];
        }
        if index == 36 {
            return self.offhand;
        }
        if index < 27 {
            self.backpack[index]
        } else {
            let i = index - 27;
            ItemStack::new(self.hotbar[i], self.hotbar_counts[i]).with_damage(self.hotbar_damage[i])
        }
    }
    pub fn set_inventory_stack(&mut self, index: usize, stack: ItemStack) {
        if index >= 42 {
            self.table_crafting[index - 42] = stack;
            return;
        }
        if index >= 37 {
            self.crafting[index - 37] = stack;
            return;
        }
        if index == 36 {
            self.offhand = stack;
            return;
        }
        if index < 27 {
            self.backpack[index] = stack;
        } else {
            let i = index - 27;
            self.hotbar[i] = stack.id;
            self.hotbar_counts[i] = stack.count;
            self.hotbar_damage[i] = stack.damage;
        }
    }
    pub fn filled_bucket_destination(&self) -> Option<usize> {
        if self.hotbar_counts[self.selected] <= 1 {
            return Some(27 + self.selected);
        }
        (27..36)
            .chain(0..27)
            .find(|&i| self.inventory_stack(i).id == AIR)
    }
    pub fn exchange_bucket(&mut self, filled: NativeId, destination: usize) {
        let selected = 27 + self.selected;
        if destination == selected {
            self.set_inventory_stack(selected, ItemStack::new(filled, 1));
        } else {
            let current = self.inventory_stack(selected);
            self.set_inventory_stack(selected, ItemStack::new(current.id, current.count - 1));
            self.set_inventory_stack(destination, ItemStack::new(filled, 1));
        }
    }
    pub fn inventory_pickup(&mut self, index: usize, right: bool) {
        let slot = self.inventory_stack(index);
        let (a, b) = pickup_stack(slot, self.carried, right);
        self.set_inventory_stack(index, a);
        self.carried = b;
    }
    pub fn inventory_swap(&mut self, index: usize, target: usize) {
        if index == target {
            return;
        }
        let a = self.inventory_stack(index);
        let b = self.inventory_stack(target);
        self.set_inventory_stack(index, b);
        self.set_inventory_stack(target, a);
    }
    pub fn quick_move(&mut self, index: usize) {
        let mut source = self.inventory_stack(index);
        if source.id == AIR {
            return;
        }
        let range = if index < 27 {
            27..36
        } else if index < 36 {
            0..27
        } else {
            0..36
        };
        for i in range.clone() {
            let slot = self.inventory_stack(i);
            if slot.same_item(source) {
                let (a, b) = pickup_stack(slot, source, false);
                self.set_inventory_stack(i, a);
                source = b;
                if source.id == AIR {
                    break;
                }
            }
        }
        if source.id != AIR {
            for i in range {
                if self.inventory_stack(i).id == AIR {
                    self.set_inventory_stack(i, source);
                    source = ItemStack::EMPTY;
                    break;
                }
            }
        }
        self.set_inventory_stack(index, source);
    }
    pub fn return_carried(&mut self) {
        if self.carried.id == AIR {
            return;
        }
        // First merge into compatible stacks; then fill empty slots. Keep any remainder persisted until ground drop entities exist.
        let selected = 27 + self.selected;
        for i in std::iter::once(selected).chain(27..36).chain(0..27) {
            let a = self.inventory_stack(i);
            if a.same_item(self.carried) {
                let (a, b) = pickup_stack(a, self.carried, false);
                self.set_inventory_stack(i, a);
                self.carried = b;
                if b.id == AIR {
                    return;
                }
            }
        }
        for i in (27..36).chain(0..27) {
            if self.inventory_stack(i).id == AIR {
                self.set_inventory_stack(i, self.carried);
                self.carried = ItemStack::EMPTY;
                return;
            }
        }
    }
    pub fn return_crafting(&mut self) {
        self.return_carried();
        if self.carried.id != AIR {
            return;
        }
        for i in 0..4 {
            self.carried = self.crafting[i];
            self.crafting[i] = ItemStack::EMPTY;
            self.return_carried();
            if self.carried.id != AIR {
                self.crafting[i] = self.carried;
                self.carried = ItemStack::EMPTY;
                return;
            }
        }
        for i in 0..9 {
            self.carried = self.table_crafting[i];
            self.table_crafting[i] = ItemStack::EMPTY;
            self.return_carried();
            if self.carried.id != AIR {
                self.table_crafting[i] = self.carried;
                self.carried = ItemStack::EMPTY;
                return;
            }
        }
    }
    pub fn physical_position(&self) -> [f64; 3] {
        self.motion_position
            .filter(|p| p[0] as f32 == self.x && p[1] as f32 == self.y && p[2] as f32 == self.z)
            .unwrap_or([self.x as f64, self.y as f64, self.z as f64])
    }

    // Original Camera.alignWithEntity interpolates old/current double foot position
    // then adds the f32 eye height. Grounded standing death keeps its source 1.62.
    // Previous position is transient and resets to current on restored saves.
    pub fn death_camera_eye(&self, partial: f32) -> [f64; 3] {
        let now = self.physical_position();
        let old = self.death_camera_previous_position.unwrap_or(now);
        let t = partial.clamp(0., 1.) as f64;
        let mut pos = std::array::from_fn(|i| old[i] + t * (now[i] - old[i]));
        pos[1] += self.camera_eye_override.unwrap_or(self.pose.eye()) as f64;
        pos
    }
    pub fn eye(&self) -> [f32; 3] {
        [
            self.x,
            self.y + self.camera_eye_override.unwrap_or(self.pose.eye()),
            self.z,
        ]
    }
    pub fn direction(&self) -> [f32; 3] {
        if self.pitch.abs() == 90.0 {
            return [0., self.pitch.signum(), 0.];
        }
        let (s, c) = self.yaw.to_radians().sin_cos();
        let (v, h) = self.pitch.to_radians().sin_cos();
        [s * h, v, -c * h]
    }
}
pub struct World {
    // Runtime identity only; never serialized or used by terrain RNG.
    pub instance_id: u64,
    pub seed: u64,
    pub clock: crate::clock::Clock,
    gameplay_light_tick: Option<i64>,
    pub weather: crate::weather::Weather,
    pub weather_rng: crate::weather::LegacyWeatherRng,
    pub revision: u64,
    pub region_revision: u64,
    pub flat: Option<FlatSpec>,
    source: Option<std::cell::RefCell<Box<crate::worldgen::SourceTerrain>>>,
    pub chunks: HashMap<Key, Chunk>,
    pub dirty: HashSet<Key>,
    pub edits: BTreeMap<Pos, NativeId>,
    pub drops: Vec<crate::drops::DropEntity>,
    pub snowballs: Vec<crate::snowball::Snowball>,
    drop_sequence: u64,
    pub(crate) death_rule: Option<crate::death_rule::DeathRule>,
    copper_rng: Option<crate::worldgen::Xoroshiro>,
    random_loot: BTreeMap<NativeId, crate::worldgen::Xoroshiro>,
    pub farm_random: Option<crate::farm::FarmRandom>,
    pub falling: crate::falling::Falling,
    pub leaf_queue: crate::oak_leaves::Queue,
    cracking_ice_neighbor_stack: Vec<(Pos, NativeId, usize)>,
    cracking_ice_neighbor_active: bool,
    pub generated_hives: crate::hive::Store,
    pub furnaces: BTreeMap<Pos, crate::furnace::Furnace>,
    pub(crate) water_queue: crate::fluid::WaterQueue,
    pub(crate) lava_queue: crate::fluid::WaterQueue,
    mixed_fluid: crate::fluid_scheduler::MixedFluidTicks,
    // Actual original LevelChunkTicks pending SavedTick list while the chunk is unregistered.
    parked_fluid: BTreeMap<crate::fluid_scheduler::ChunkKey, Vec<crate::fluid_scheduler::Saved>>,
    mixed_fluid_sequence: i64,
    mixed_fluid_revisions: (u64, u64),
    pub(crate) fast_lava: bool,
    pub water_tick: u64,
    pub water_running: bool,
    pub water_deferred: u64,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlatSpec {
    pub min: i32,
    pub height: i32,
    pub layers: Vec<NativeId>,
}
impl FlatSpec {
    pub fn source(r: &mut crate::assets::Reference) -> Result<Self, String> {
        let dim: serde_json::Value =
            serde_json::from_slice(&r.read("data/minecraft/dimension_type/overworld.json")?)
                .map_err(|e| e.to_string())?;
        let preset: serde_json::Value =
            serde_json::from_slice(&r.read("data/minecraft/worldgen/world_preset/flat.json")?)
                .map_err(|e| e.to_string())?;
        let min = dim["min_y"].as_i64().ok_or("Source min_y")? as i32;
        let height = dim["height"].as_i64().ok_or("Source height")? as i32;
        let g = &preset["dimensions"]["minecraft:overworld"]["generator"];
        if g["type"] != "minecraft:flat"
            || g["settings"]["features"] != false
            || g["settings"]["lakes"] != false
        {
            return Err("Unsupported source flat settings".into());
        }
        let mut layers = Vec::new();
        for entry in g["settings"]["layers"].as_array().ok_or("Source layers")? {
            let n = entry["height"].as_u64().ok_or("Source layer height")? as usize;
            let b = match entry["block"].as_str() {
                Some("minecraft:bedrock") => BEDROCK,
                Some("minecraft:dirt") => DIRT,
                Some("minecraft:grass_block") => GRASS,
                _ => return Err("Unsupported source flat state".into()),
            };
            if n == 0 || n > 384 || layers.len() + n > 384 {
                return Err("Invalid flat layer".into());
            }
            layers.extend(std::iter::repeat_n(b, n));
        }
        let s = Self {
            min,
            height,
            layers,
        };
        if !s.valid() {
            return Err("Invalid source flat dimensions".into());
        }
        Ok(s)
    }
    fn valid(&self) -> bool {
        self.min == -64
            && self.height == 384
            && !self.layers.is_empty()
            && self.layers.len() <= 384
            && self.layers.iter().all(|b| *b <= MAX_BLOCK)
    }
    fn base(&self, y: i32) -> NativeId {
        if y < self.min || y >= self.min + self.height {
            AIR
        } else {
            self.layers
                .get((y - self.min) as usize)
                .copied()
                .unwrap_or(AIR)
        }
    }
    fn encode(&self) -> String {
        format!(
            "flat {} {} {}",
            self.min,
            self.height,
            self.layers
                .iter()
                .map(NativeId::to_string)
                .collect::<Vec<_>>()
                .join(",")
        )
    }
    fn decode(s: &str) -> Option<Self> {
        let mut p = s.split_whitespace();
        if p.next()? != "flat" {
            return None;
        }
        let min = p.next()?.parse().ok()?;
        let height = p.next()?.parse().ok()?;
        let layers = p
            .next()?
            .split(',')
            .map(str::parse::<NativeId>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        let out = Self {
            min,
            height,
            layers,
        };
        if p.next().is_some() || !out.valid() {
            None
        } else {
            Some(out)
        }
    }
}
fn hash(seed: u64, x: i32, z: i32) -> u64 {
    let mut v = seed
        ^ (x as i64 as u64).wrapping_mul(0x94d049bb133111eb)
        ^ (z as i64 as u64).wrapping_mul(0x9e3779b97f4a7c15);
    v ^= v >> 30;
    v = v.wrapping_mul(0xbf58476d1ce4e5b9);
    v ^= v >> 27;
    v = v.wrapping_mul(0x94d049bb133111eb);
    v ^ (v >> 31)
}
fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}
fn noise(seed: u64, x: i32, z: i32, scale: i32) -> f32 {
    let (a, b) = (x.div_euclid(scale), z.div_euclid(scale));
    let (u, v) = (
        smooth(x.rem_euclid(scale) as f32 / scale as f32),
        smooth(z.rem_euclid(scale) as f32 / scale as f32),
    );
    let h = |x, z| ((hash(seed, x, z) >> 40) as f32) / 16_777_215.0;
    let p = h(a, b) * (1.0 - u) + h(a + 1, b) * u;
    let q = h(a, b + 1) * (1.0 - u) + h(a + 1, b + 1) * u;
    p * (1.0 - v) + q * v
}
pub fn altitude(seed: u64, x: i32, z: i32) -> i32 {
    (15.0
        + 14.0 * noise(seed, x, z, 38)
        + 6.0 * noise(seed ^ 91, x, z, 13)
        + 3.0 * noise(seed ^ 189, x, z, 5))
    .round() as i32
}
fn tree(seed: u64, x: i32, z: i32) -> Option<(i32, i32, i32, i32)> {
    let h = hash(seed ^ 0x773335, x, z);
    if h % 4 != 0 {
        return None;
    }
    let px = x * 8 + 2 + ((h >> 8) % 4) as i32;
    let pz = z * 8 + 2 + ((h >> 12) % 4) as i32;
    let py = altitude(seed, px, pz);
    if py < 20 {
        return None;
    }
    Some((px, py, pz, 4 + ((h >> 17) % 3) as i32))
}
pub fn generated(seed: u64, x: i32, y: i32, z: i32) -> NativeId {
    if y < 0 {
        return BEDROCK;
    }
    if y >= HEIGHT {
        return AIR;
    }
    let h = altitude(seed, x, z);
    if y == 0 {
        return BEDROCK;
    }
    if y <= h {
        if h < 20 && y >= h - 2 {
            return SAND;
        }
        return if y == h {
            GRASS
        } else if y >= h - 3 {
            DIRT
        } else {
            STONE
        };
    }
    if y > h + 12 {
        return AIR;
    }
    let cellx = x.div_euclid(8);
    let cellz = z.div_euclid(8);
    for gx in cellx - 1..=cellx + 1 {
        for gz in cellz - 1..=cellz + 1 {
            if let Some((tx, ty, tz, th)) = tree(seed, gx, gz) {
                let dx = (x - tx).abs();
                let dz = (z - tz).abs();
                let ly = y - (ty + th);
                if dx == 0 && dz == 0 && y > ty && y <= ty + th {
                    return LOG;
                }
                if (-2..=1).contains(&ly)
                    && dx <= 2
                    && dz <= 2
                    && (ly < 1 || dx + dz <= 2)
                    && !(dx == 2 && dz == 2 && ly == 1)
                {
                    return LEAVES;
                }
            }
        }
    }
    AIR
}
impl World {
    pub fn new(seed: u64) -> Self {
        static NEXT_WORLD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let instance_id = NEXT_WORLD.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Self {
            seed,
            clock: Default::default(),
            gameplay_light_tick: None,
            weather: Default::default(),
            weather_rng: crate::weather::LegacyWeatherRng::seeded(seed),
            instance_id,
            revision: 0,
            region_revision: 0,
            flat: None,
            source: None,
            chunks: HashMap::new(),
            dirty: HashSet::new(),
            edits: BTreeMap::new(),
            drops: vec![],
            snowballs: vec![],
            drop_sequence: 0,
            death_rule: None,
            copper_rng: None,
            random_loot: BTreeMap::new(),
            farm_random: None,
            falling: crate::falling::Falling::default(),
            leaf_queue: Default::default(),
            cracking_ice_neighbor_stack: Vec::new(),
            cracking_ice_neighbor_active: false,
            generated_hives: Default::default(),
            furnaces: BTreeMap::new(),
            water_queue: crate::fluid::WaterQueue::new(),
            lava_queue: crate::fluid::WaterQueue::new(),
            mixed_fluid: Default::default(),
            parked_fluid: Default::default(),
            mixed_fluid_sequence: 0,
            mixed_fluid_revisions: (0, 0),
            fast_lava: false,
            water_tick: 0,
            water_running: false,
            water_deferred: 0,
        }
    }
    pub fn new_flat(seed: u64, spec: FlatSpec) -> Self {
        let mut w = Self::new(seed);
        w.flat = Some(spec);
        w
    }
    pub fn new_source(terrain: crate::worldgen::SourceTerrain) -> Self {
        let mut w = Self::new_flat(
            terrain.seed(),
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![STONE],
            },
        );
        // Keep the complete source generator on the heap; repeated save/restore must not stack several source worlds.
        w.source = Some(std::cell::RefCell::new(Box::new(terrain)));
        w
    }
    pub fn has_source_terrain(&self) -> bool {
        self.source.is_some()
    }
    pub fn source_generator_marker(&self) -> Option<&'static str> {
        self.source.as_ref().map(|s| s.borrow().generator_marker())
    }
    pub fn client_generation_digest(&self) -> Option<String> {
        use sha2::{Digest, Sha256};
        self.source.as_ref().map(|s| {
            format!(
                "{:x}",
                Sha256::digest(s.borrow().encode_decoration().as_bytes())
            )
        })
    }
    pub fn source_error(&self) -> Option<String> {
        self.source.as_ref().and_then(|s| s.borrow().error.clone())
    }
    pub fn source_biome(&self, x: i32, y: i32, z: i32) -> Option<String> {
        Some(self.source.as_ref()?.borrow_mut().biome(x, y, z))
    }
    pub fn visual_biome(&self, x: i32, y: i32, z: i32) -> Option<String> {
        Some(self.source.as_ref()?.borrow_mut().visual_biome(x, y, z))
    }
    pub fn tick_environment(&mut self) {
        self.gameplay_light_tick = Some(self.clock.total);
        self.clock.tick();
        self.weather.tick(true, true, &mut self.weather_rng);
    }
    pub fn min_y(&self) -> i32 {
        self.flat.as_ref().map_or(0, |s| s.min)
    }
    pub fn max_y(&self) -> i32 {
        self.flat.as_ref().map_or(HEIGHT, |s| s.min + s.height)
    }
    pub fn mesh_min_y(&self) -> i32 {
        if self.flat.is_some() { self.min_y() } else { 1 }
    }
    fn base(&self, x: i32, y: i32, z: i32) -> NativeId {
        if let Some(source) = &self.source {
            return source.borrow_mut().block(x, y, z).unwrap_or(AIR);
        }
        self.flat
            .as_ref()
            .map_or_else(|| generated(self.seed, x, y, z), |s| s.base(y))
    }
    pub fn key(x: i32, z: i32) -> Key {
        (x.div_euclid(CHUNK), z.div_euclid(CHUNK))
    }
    pub fn flush_source_tree_runtime(&mut self) {
        if let Some(source) = &self.source {
            let (requests, states, hives) = source.borrow_mut().drain_tree_runtime();
            for (p, b) in states {
                if !self.edits.contains_key(&p) {
                    self.leaf_queue.track(p, b);
                }
            }
            for (p, b) in requests {
                if crate::falling::gravity_block(b) {
                    self.falling.schedule(p, b);
                } else if self.edits.get(&p).is_none_or(|id| {
                    if b == crate::farmland_neighbor::KIND {
                        farmland(*id)
                    } else {
                        crate::oak_leaves::is_leaf(*id)
                    }
                }) {
                    self.leaf_queue.schedule_for(p, b);
                }
            }
            for (p, h) in hives {
                if !self.edits.contains_key(&p) {
                    assert!(self.generated_hives.insert(&h));
                }
            }
        }
    }
    pub fn load_chunk(&mut self, k: Key) {
        if self.chunks.contains_key(&k) {
            self.flush_source_tree_runtime();
            return;
        }
        let source_cells = if let Some(source) = &self.source {
            match source.borrow_mut().chunk(k) {
                Ok(c) => Some(c),
                Err(_) => return,
            }
        } else {
            None
        };
        let mut c = Chunk::new(self.min_y(), self.max_y());
        for z in 0..CHUNK {
            for x in 0..CHUNK {
                for y in self.min_y()..self.max_y() {
                    let (px, pz) = (k.0 * CHUNK + x, k.1 * CHUNK + z);
                    let b = self.edits.get(&(px, y, pz)).copied().unwrap_or_else(|| {
                        source_cells.as_ref().map_or_else(
                            || self.base(px, y, pz),
                            |c| c[((x * 16 + z) * 384 + y + 64) as usize],
                        )
                    });
                    c.set(x, y, z, b);
                }
            }
        }
        self.flush_source_tree_runtime();
        self.chunks.insert(k, c);
        self.reenter_fluid_container(k);
        self.region_revision = self.region_revision.wrapping_add(1);
        // A copied client region changes its border when a neighbor arrives.
        for dx in -1..=1 {
            for dz in -1..=1 {
                let q = (k.0 + dx, k.1 + dz);
                if self.chunks.contains_key(&q) {
                    self.dirty.insert(q);
                }
            }
        }
    }
    pub fn stream(&mut self, x: f32, z: f32, radius: i32) {
        let k = Self::key(x.floor() as i32, z.floor() as i32);
        for a in k.0 - radius..=k.0 + radius {
            for b in k.1 - radius..=k.1 + radius {
                self.load_chunk((a, b));
                if self.source_error().is_some() {
                    return;
                }
            }
        }
        self.flush_source_tree_runtime();
        self.process_ready_source_postprocessing(k, radius);
        let old_count = self.chunks.len();
        // Real Native eviction, not merely an inactive registered scheduler predicate.
        let mut evicted = self
            .chunks
            .keys()
            .copied()
            .filter(|&(a, b)| (a - k.0).abs() > radius + 1 || (b - k.1).abs() > radius + 1)
            .collect::<Vec<_>>();
        evicted.sort();
        for key in evicted {
            self.park_fluid_container(key);
            self.chunks.remove(&key);
        }

        if self.chunks.len() != old_count {
            self.region_revision = self.region_revision.wrapping_add(1);
        }
        self.dirty.retain(|k| self.chunks.contains_key(k));
    }
    fn process_ready_source_postprocessing(&mut self, center: Key, radius: i32) {
        let enabled = self
            .source
            .as_ref()
            .is_some_and(|s| s.borrow().postprocessing_enabled());
        if !enabled {
            return;
        }
        for x in center.0 - radius..=center.0 + radius {
            for z in center.1 - radius..=center.1 + radius {
                let k = (x, z);
                if !(-1..=1)
                    .all(|dx| (-1..=1).all(|dz| self.chunks.contains_key(&(x + dx, z + dz))))
                {
                    continue;
                }
                let positions = {
                    let mut source = self.source.as_ref().unwrap().borrow_mut();
                    if source.post_processed(k) {
                        continue;
                    }
                    match source.source_postprocessing(k) {
                        Ok(v) => v,
                        Err(e) => {
                            source.error = Some(e);
                            return;
                        }
                    }
                };
                let ticks = self
                    .source
                    .as_ref()
                    .unwrap()
                    .borrow()
                    .source_spring_ticks(k);
                if !ticks.is_empty() {
                    self.begin_water_clock();
                }
                for (p, b, d) in ticks {
                    if b == WATER_START {
                        self.schedule_fluid_delay(p, crate::fluid::FluidKind::Water, d as u64);
                    } else if b == LAVA_START {
                        self.schedule_fluid_delay(p, crate::fluid::FluidKind::Lava, d as u64);
                    }
                }
                // The official LevelChunk.postProcessGeneration calls fluid.tick immediately,
                // rather than scheduling its first event at +5/+30 ticks.
                if !positions.is_empty() {
                    self.begin_water_clock();
                }
                for pos in positions {
                    let p = (pos[0], pos[1], pos[2]);
                    if let Some(l) = crate::lichen::profile(self.get(p.0, p.1, p.2)) {
                        if l.wet {
                            self.process_fluid_event(crate::fluid::FluidKind::Water, p);
                        }
                        let mut mask = l.mask;
                        for (i, (x, y, z)) in crate::lichen::DIRS.into_iter().enumerate() {
                            if mask & (1 << i) != 0
                                && crate::lichen::support_face(self, (p.0 + x, p.1 + y, p.2 + z), i)
                                    == Some(false)
                            {
                                mask &= !(1 << i)
                            }
                        }
                        if mask != l.mask || mask == 0 {
                            self.set(
                                p,
                                if mask == 0 {
                                    if l.wet { WATER_START } else { AIR }
                                } else {
                                    crate::lichen::state(mask, l.wet)
                                },
                            );
                        }
                        if l.wet
                            && crate::lichen::profile(self.get(p.0, p.1, p.2))
                                .is_some_and(|x| x.wet)
                        {
                            self.schedule_fluid(p, crate::fluid::FluidKind::Water);
                        }
                        continue;
                    }
                    if let Some((kind, _)) = contained_fluid(self.get(p.0, p.1, p.2)) {
                        self.process_fluid_event(kind, p);
                        if kind == crate::fluid::FluidKind::Lava {
                            self.react_lava_at(p);
                        }
                    } else {
                        // Source BlockColumn may mark blocks replaced by later decoration.
                        // Preserve nonfluid source state until equivalent neighbour-shape function exists.
                        self.water_deferred += 1;
                        if (std::env::var_os("XYO_MIXED_FLUID_ONLY_QA").is_some()
                            || std::env::var_os("XYO_FLUID_UNLOAD_ONLY_QA").is_some())
                        {
                            let state = self.get(p.0, p.1, p.2);
                            eprintln!(
                                "MIXED_DEFER\tpostprocess_nonfluid\t{}\t{}\t{}\t{}\t{}",
                                p.0, p.1, p.2, state, self.water_deferred
                            );
                        }
                    }
                }
                if self.source_error().is_some() {
                    return;
                }
                self.source
                    .as_ref()
                    .unwrap()
                    .borrow_mut()
                    .mark_post_processed(k);
            }
        }
    }
    pub fn source_post_processed_count(&self) -> usize {
        self.source
            .as_ref()
            .map_or(0, |s| s.borrow().post_processed_count())
    }
    pub fn client_render_get(&self, x: i32, y: i32, z: i32) -> NativeId {
        if self.source.is_none() {
            return self.get(x, y, z);
        }
        if y < self.min_y() || y >= self.max_y() {
            return AIR;
        }
        self.chunks
            .get(&Self::key(x, z))
            .map_or(AIR, |c| c.get(x.rem_euclid(CHUNK), y, z.rem_euclid(CHUNK)))
    }
    pub fn get(&self, x: i32, y: i32, z: i32) -> NativeId {
        if y < self.min_y() || y >= self.max_y() {
            return self.base(x, y, z);
        }
        if let Some(c) = self.chunks.get(&Self::key(x, z)) {
            return c.get(x.rem_euclid(CHUNK), y, z.rem_euclid(CHUNK));
        }
        self.edits
            .get(&(x, y, z))
            .copied()
            .unwrap_or_else(|| self.base(x, y, z))
    }
    pub fn fertilize_oak_sapling(&mut self, p: Pos) -> bool {
        // Original Jungle BoneMealItem also uses the shared Level LegacyRandomSource.
        if crate::jungle_tree::is_sapling(self.get(p.0,p.1,p.2)){
            let Ok(spec)=crate::jungle_sapling::installed() else {return false;};
            let mut rng=crate::farm::FarmRandom{selector:0,random:self.weather_rng.state};
            let (accepted,plan)=spec.bonemeal(p,&mut rng,&|q:Pos|self.get(q.0,q.1,q.2),self.min_y(),self.max_y());
            self.weather_rng.state=rng.random;
            if let Some(cells)=plan{let _=self.apply_oak_feature(cells,None);}
            return accepted;
        }
        // Original acacia BoneMealItem uses the shared Level LegacyRandomSource.
        // Existing oak/birch/spruce routes retain their prior scope, not changed here.
        if crate::acacia_tree::is_sapling(self.get(p.0, p.1, p.2)) {
            let Ok(spec) = crate::acacia_sapling::installed() else {
                return false;
            };
            let mut rng = crate::farm::FarmRandom {
                selector: 0,
                random: self.weather_rng.state,
            };
            let (accepted, plan) = spec.bonemeal(
                p,
                &mut rng,
                &|q: Pos| self.get(q.0, q.1, q.2),
                self.min_y(),
                self.max_y(),
            );
            self.weather_rng.state = rng.random;
            if let Some((cells, hive)) = plan {
                let _ = self.apply_oak_feature(cells, hive);
            }
            return accepted;
        }
        let mut rng = self
            .farm_random
            .unwrap_or_else(|| crate::farm::FarmRandom::new(self.seed));
        let base = |q: Pos| self.get(q.0, q.1, q.2);
        let (ok, plan) = if crate::spruce_tree::is_sapling(base(p)) {
            let Ok(spec) = crate::spruce_tree::installed_sapling() else {
                return false;
            };
            let (ok, plan) = spec.bonemeal(p, &mut rng, &base, self.min_y(), self.max_y());
            (ok, plan.map(|cells| (cells, None)))
        } else if crate::birch_sapling::is_sapling(base(p)) {
            let Ok(spec) = crate::birch_sapling::installed() else {
                return false;
            };
            spec.bonemeal(p, &mut rng, &base, self.min_y(), self.max_y())
        } else {
            let Ok(spec) = crate::oak_sapling::installed() else {
                return false;
            };
            spec.bonemeal(p, &mut rng, &base, self.min_y(), self.max_y())
        };
        self.farm_random = Some(rng);
        if let Some((cells, hive)) = plan {
            if !self.apply_oak_feature(cells, hive) {
                return false;
            }
        }
        ok
    }
    pub fn apply_azalea_feature(
        &mut self,
        cells: std::collections::BTreeMap<Pos, NativeId>,
        water: Vec<Pos>,
    ) -> bool {
        if !self.apply_oak_feature(cells, None) {
            return false;
        }
        if !water.is_empty() {
            if !self.water_running {
                self.begin_water_clock();
            }
            for p in water {
                self.schedule_fluid(p, crate::fluid::FluidKind::Water);
            }
        }
        true
    }
    pub fn apply_oak_feature(
        &mut self,
        cells: std::collections::BTreeMap<Pos, NativeId>,
        hive: Option<crate::oak_tree::HivePlan>,
    ) -> bool {
        if cells.iter().any(|(&p, &b)| {
            p.1 < self.min_y()
                || p.1 >= self.max_y()
                || !block_valid(b)
                || self.generated_hives.nests.contains_key(&p)
        }) {
            return false;
        }
        if let Some(ref h) = hive {
            if crate::hive::Hive::generated(h).is_none()
                || cells.get(&h.pos) != Some(&crate::hive::NEST_SOUTH_EMPTY)
            {
                return false;
            }
        }
        let tree = cells
            .iter()
            .filter(|(_, b)| **b != AIR)
            .map(|(&p, &b)| (p, b))
            .collect::<std::collections::BTreeMap<_, _>>();
        let requests = crate::oak_tree::source_tree_edge_tick_requests(&tree, &|p: Pos| {
            cells
                .get(&p)
                .copied()
                .unwrap_or_else(|| self.get(p.0, p.1, p.2))
        });
        for (&(x, y, z), &b) in &cells {
            let p = (x, y, z);
            if self.get(x, y, z) == b {
                continue;
            }
            self.leaf_queue.track(p, b);
            self.revision = self.revision.wrapping_add(1);
            if b == self.base(x, y, z) {
                self.edits.remove(&p);
            } else {
                self.edits.insert(p, b);
            }
            let k = Self::key(x, z);
            if let Some(c) = self.chunks.get_mut(&k) {
                c.set(x.rem_euclid(CHUNK), y, z.rem_euclid(CHUNK), b);
            }
            self.dirty.insert(k);
            for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                self.dirty.insert(Self::key(x + dx, z + dz));
            }
        }
        for (p, b) in requests {
            if crate::falling::gravity_block(b) {
                self.falling.schedule(p, b);
            } else {
                self.leaf_queue.schedule_for(p, b);
            }
        }
        if let Some(h) = hive {
            assert!(self.generated_hives.insert(&h));
        }
        true
    }
    // CrackingIceBlock.slightlyMelt writes age with source flags2 (no neighbor
    // notification); actual Frosted onPlace still schedules its own delay.
    pub(crate) fn set_cracking_ice_age_state(&mut self, p: Pos, b: NativeId) -> bool {
        let (x, y, z) = p;
        let old = self.get(x, y, z);
        let k = crate::cracking_ice::kind(old);
        if k.is_none()
            || k != crate::cracking_ice::kind(b)
            || b != old + 1
            || !((self.min_y() + 1)..self.max_y()).contains(&y)
        {
            return false;
        }
        self.leaf_queue.track(p, b);
        self.revision = self.revision.wrapping_add(1);
        if b == self.base(x, y, z) {
            self.edits.remove(&p);
        } else {
            self.edits.insert(p, b);
        }
        let key = Self::key(x, z);
        if let Some(c) = self.chunks.get_mut(&key) {
            c.set(x.rem_euclid(CHUNK), y, z.rem_euclid(CHUNK), b);
        }
        self.dirty.insert(key);
        for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            self.dirty.insert(Self::key(x + dx, z + dz));
        }
        crate::cracking_ice::on_place(self, p, b);
        true
    }
    pub fn set(&mut self, p: Pos, b: NativeId) -> bool {
        self.set_with_fluid_schedule(p, b, true)
    }
    fn set_with_fluid_schedule(&mut self, p: Pos, b: NativeId, auto_own_fluid: bool) -> bool {
        let (x, y, z) = p;
        if !((self.min_y() + 1)..self.max_y()).contains(&y)
            || !block_valid(b)
            || self.get(x, y, z) == b
        {
            return false;
        }
        let old = self.get(x, y, z);
        if self.generated_hives.nests.contains_key(&p) && crate::hive::profile(b).is_none() {
            return false;
        }
        self.leaf_queue.track(p, b);
        self.revision = self.revision.wrapping_add(1);
        if furnace(b) && !furnace(old) {
            self.furnaces.insert(p, crate::furnace::Furnace::default());
        } else if furnace(old) && !furnace(b) {
            if let Some(f) = self.furnaces.remove(&p) {
                for stack in f.slots {
                    if stack.id != AIR {
                        self.spawn_drop(p, stack);
                    }
                }
            }
        }
        if b == self.base(x, y, z) {
            self.edits.remove(&p);
        } else {
            self.edits.insert(p, b);
        }
        let k = Self::key(x, z);
        if let Some(c) = self.chunks.get_mut(&k) {
            c.set(x.rem_euclid(CHUNK), y, z.rem_euclid(CHUNK), b);
        }
        self.dirty.insert(k);
        for (dx, dz) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
            self.dirty.insert(Self::key(x + dx, z + dz));
        }
        crate::cracking_ice::on_place(self, p, b);
        // Original LiquidBlock.onPlace checks horizontal Blue Ice for all water levels.
        // Existing fluid queue is not cancelled; only the source block changes.
        let brittle_converted = self.react_brittle_at(p);
        self.notify_cracking_ice_neighbors(p, old);
        if brittle_converted {
            return true;
        }
        // LiquidBlock.onPlace and neighborChanged: source-ordered lava contact reaction.
        if fluid_state(b).is_some_and(|(k, _)| k == crate::fluid::FluidKind::Lava) {
            if self.react_lava_at(p) {
                return true;
            }
        }
        self.notify_water_change(p, b, auto_own_fluid);
        // Leaves use BlockBehaviour.UPDATE_SHAPE_ORDER: west,east,north,south,down,up.
        // Keep the prior unrelated snow/fluids/decorator order unchanged.
        for (dx, dy, dz) in [
            (-1, 0, 0),
            (1, 0, 0),
            (0, 0, -1),
            (0, 0, 1),
            (0, -1, 0),
            (0, 1, 0),
        ] {
            let v = (x + dx, y + dy, z + dz);
            let id = self.get(v.0, v.1, v.2);
            if crate::cave_vines::kind(id).is_some() && (dy == -1 || dy == 1) {
                self.update_cave_vine_neighbor(v, id, if dy == -1 { "up" } else { "down" });
            } else if dy == -1
                && farmland(id)
                && crate::farmland_neighbor::schedule_for_neighbor(id, self.get(x, y, z), true)
                    .expect("Original farmland neighbor profile")
            {
                self.leaf_queue.schedule_for(v, id);
            } else if let Some(leaf) = crate::oak_leaves::profile(id) {
                if crate::oak_leaves::needs_tick(leaf, crate::oak_leaves::neighbor_distance(b)) {
                    self.leaf_queue.schedule_for(v, id);
                }
                if leaf.wet {
                    self.schedule_fluid(v, crate::fluid::FluidKind::Water);
                }
            }
        }
        // Source updateShape checks snow or crystal on changed neighboring state.
        for (dx, dy, dz) in crate::ice_placement::DIRS {
            let v = (x + dx, y + dy, z + dz);
            let id = self.get(v.0, v.1, v.2);
            if let Some(drop) = crate::tall_grass::neighbor(self, v, id, p) {
                let stack = if drop {
                    crate::tall_grass::drop_for_pair(self, v, id, false)
                } else {
                    ItemStack::EMPTY
                };
                if self.set(v, AIR) && stack.id != AIR {
                    self.spawn_drop(v, stack);
                }
            }
            if let Some(drop) = crate::fern::neighbor(self, v, id, p) {
                let stack = if drop {
                    crate::fern::drop_for_pair(self, v, id, false)
                } else {
                    ItemStack::EMPTY
                };
                if self.set(v, AIR) && stack.id != AIR {
                    self.spawn_drop(v, stack);
                }
            }

            if let Some(next) = crate::pale_carpet::neighbor(self, v, id) {
                if self.set(v, next)
                    && next == AIR
                    && crate::pale_carpet::decode(id).is_some_and(|s| s.bottom)
                {
                    self.spawn_drop(v, ItemStack::new(crate::pale_carpet::START, 1));
                }
            }
            if crate::dry_vegetation::is(id) {
                crate::dry_vegetation::neighbor(self, v, id);
            }
            if crate::sugar_cane::is(id) {
                crate::sugar_cane::neighbor(self, v, id);
            }
            if crate::cocoa::Cocoa::decode(id).is_some() {
                crate::cocoa::neighbor(self, v, id, p);
            }
            if crate::cactus::is(id) {
                crate::cactus::neighbor(self, v, id);
            }
            if crate::dripleaf_runtime::is(id) {
                crate::dripleaf_runtime::neighbor(self, v, id, p);
            }
            if crate::hanging_roots::is_root(id) {
                if let Ok((next, tick)) =
                    crate::hanging_roots::update(id, self.get(v.0, v.1 + 1, v.2), dy == -1)
                {
                    if next == AIR {
                        self.set(
                            v,
                            if crate::hanging_roots::wet(id) {
                                WATER_START
                            } else {
                                AIR
                            },
                        );
                    } else if tick {
                        self.schedule_fluid(v, crate::fluid::FluidKind::Water);
                    }
                }
            }
            if crate::spore_blossom::lost_support(self, id, v, p) && self.set(v, AIR) {
                self.spawn_drop(v, ItemStack::new(crate::spore_blossom::ITEM, 1));
            }
            if crate::moss_veg::lost_support(self, v, id, p) && self.set(v, AIR) {
                self.spawn_drop(v, ItemStack::new(id, 1));
            }
            if let Some(drop) = crate::forest_flower::neighbor(self, v, id, p) {
                let stack = if drop {
                    crate::forest_flower::loot(id)
                } else {
                    ItemStack::EMPTY
                };
                if self.set(v, AIR) && stack.id != AIR {
                    self.spawn_drop(v, stack);
                }
            }
            if let Some(next) = crate::decorators::update(self, v, id, p) {
                let drop = crate::decorators::drop(id, false);
                if self.set(v, next) && next == AIR && drop.id != AIR {
                    self.spawn_drop(v, drop);
                }
            }
            if let Some(next) = crate::ice_placement::update_neighbor(self, v, id, p) {
                self.set(v, next);
            }
            if let Some(next) = crate::snowy::neighbor(self, v, id, p) {
                self.set(v, next);
            }
            if let Some(next) = crate::lichen::neighbor(self, v, id, p) {
                self.set(v, next);
            }
            if let Some(s) = crate::pointed::profile(id) {
                if s.up || !self.falling.has_pointed_pending(v) {
                    match crate::pointed::neighbor(self, v, id, p) {
                        crate::pointed::Update::None => {}
                        crate::pointed::Update::State(next) => {
                            self.set(v, next);
                        }
                        crate::pointed::Update::LostSupport { delay } => {
                            self.falling.schedule_pointed(v, id, delay)
                        }
                    }
                }
            }
        }
        let above = self.get(x, y + 1, z);
        if plant(above)
            && !crate::tall_grass::is_tall(above)
            && !crate::fern::is_large(above)
            && !crate::forest_flower::is_flower(above)
            && !crate::sugar_cane::is(above)
            && !crate::dry_vegetation::is(above)
            && !crate::cactus::is(above)
            && !(if matches!(above, SHORT_GRASS | crate::fern::FERN) {
                crate::grass_gen::supports_short_grass(b)
            } else if wheat(above) {
                farmland(b)
            } else {
                sapling_soil(b)
            })
        {
            if self.set((x, y + 1, z), AIR) {
                if above == crate::fern::FERN {
                    let stack = crate::fern::small_drop(self, false);
                    if stack.id != AIR {
                        self.spawn_drop((x, y + 1, z), stack);
                    }
                } else if crate::jungle_tree::is_sapling(above) {
                    self.spawn_fluid_block_drop((x,y+1,z),ItemStack::new(crate::jungle_tree::SAPLING_ITEM,1));
                } else if sapling(above) {
                    self.spawn_drop(
                        (x, y + 1, z),
                        ItemStack::new(
                            if crate::acacia_tree::is_sapling(above) {
                                crate::acacia_tree::SAPLING_ITEM
                            } else if crate::spruce_tree::is_sapling(above) {
                                crate::spruce_tree::SAPLING_ITEM
                            } else if crate::birch_sapling::is_sapling(above) {
                                crate::birch_tree::SAPLING_ITEM
                            } else {
                                OAK_SAPLING_ITEM
                            },
                            1,
                        ),
                    );
                } else if above == DANDELION || above == crate::oak_sapling::POPPY {
                    self.spawn_drop(
                        (x, y + 1, z),
                        ItemStack::new(
                            if above == DANDELION {
                                DANDELION
                            } else {
                                crate::oak_sapling::POPPY_ITEM
                            },
                            1,
                        ),
                    );
                } else if wheat(above) {
                    for item in self.wheat_loot(above) {
                        self.spawn_drop((x, y + 1, z), item);
                    }
                }
            }
        }

        for q in [
            p,
            (x + 1, y, z),
            (x - 1, y, z),
            (x, y + 1, z),
            (x, y - 1, z),
            (x, y, z + 1),
            (x, y, z - 1),
        ] {
            let id = self.get(q.0, q.1, q.2);
            if crate::falling::gravity_block(id)
                && crate::falling::free(self.get(q.0, q.1 - 1, q.2))
            {
                self.falling.schedule(q, id);
            }
        }
        true
    }
    fn pure_water_blue_contact(&self, p: Pos) -> bool {
        fluid_state(self.get(p.0, p.1, p.2))
            .is_some_and(|(k, _)| k == crate::fluid::FluidKind::Water)
            && DIRECTIONS
                .iter()
                .any(|&(dx, dz)| self.get(p.0 + dx, p.1, p.2 + dz) == BLUE_ICE)
    }
    fn react_brittle_at(&mut self, p: Pos) -> bool {
        self.pure_water_blue_contact(p) && self.set(p, crate::cracking_ice::BRITTLE)
    }
    fn notify_cracking_ice_neighbors(&mut self, p: Pos, old: NativeId) {
        // Native explicit stack prevents long source ice-removal chains overflowing
        // the original 1MiB release stack. Source NeighborUpdater order is W,E,D,U,N,S.
        const DIRS: [Pos; 6] = [
            (-1, 0, 0),
            (1, 0, 0),
            (0, -1, 0),
            (0, 1, 0),
            (0, 0, -1),
            (0, 0, 1),
        ];
        let frost_removed = crate::cracking_ice::kind(old) == Some(crate::cracking_ice::FROSTED)
            && crate::cracking_ice::kind(self.get(p.0, p.1, p.2))
                != Some(crate::cracking_ice::FROSTED);
        if !frost_removed
            && !DIRS
                .iter()
                .any(|&(x, y, z)| self.pure_water_blue_contact((p.0 + x, p.1 + y, p.2 + z)))
        {
            return;
        }
        self.cracking_ice_neighbor_stack.push((
            p,
            if frost_removed {
                crate::cracking_ice::FROSTED
            } else {
                AIR
            },
            0,
        ));
        if self.cracking_ice_neighbor_active {
            return;
        }
        self.cracking_ice_neighbor_active = true;
        while let Some(&(center, kind, index)) = self.cracking_ice_neighbor_stack.last() {
            if index == DIRS.len() {
                self.cracking_ice_neighbor_stack.pop();
                continue;
            }
            self.cracking_ice_neighbor_stack.last_mut().unwrap().2 += 1;
            let (x, y, z) = DIRS[index];
            let v = (center.0 + x, center.1 + y, center.2 + z);
            if kind == crate::cracking_ice::FROSTED
                && crate::cracking_ice::kind(self.get(v.0, v.1, v.2))
                    == Some(crate::cracking_ice::FROSTED)
            {
                let count = crate::cracking_ice::MELT_DIRECTIONS
                    .iter()
                    .filter(|&&(x, y, z)| {
                        crate::cracking_ice::kind(self.get(v.0 + x, v.1 + y, v.2 + z))
                            == Some(crate::cracking_ice::FROSTED)
                    })
                    .count();
                if crate::cracking_ice::frost_neighbor_should_melt(kind, count) {
                    self.set(v, WATER_START);
                }
            }
            self.react_brittle_at(v);
        }
        self.cracking_ice_neighbor_active = false;
    }
    fn react_lava_at(&mut self, p: Pos) -> bool {
        if !fluid_state(self.get(p.0, p.1, p.2))
            .is_some_and(|(k, _)| k == crate::fluid::FluidKind::Lava)
        {
            return false;
        }
        let b = self.get(p.0, p.1, p.2);
        let adj = [
            (0, 1, 0),
            (0, 0, -1),
            (0, 0, 1),
            (-1, 0, 0),
            (1, 0, 0),
            (0, -1, 0),
        ]
        .map(|(x, y, z)| self.get(p.0 + x, p.1 + y, p.2 + z));
        if let Some(rock) = crate::fluid::contact_reaction(b, adj) {
            self.set(p, rock)
        } else {
            false
        }
    }
    pub(crate) fn schedule_fluid(&mut self, p: Pos, k: crate::fluid::FluidKind) {
        let (d, _) = crate::fluid::delay_and_drop(k, self.fast_lava);
        self.schedule_fluid_delay(p, k, d as u64);
    }
    fn fluid_revisions(&self) -> (u64, u64) {
        (self.water_queue.revision, self.lava_queue.revision)
    }
    // Old saves and explicit diagnostic mirror resets have no mixed chronology.
    // Preserve known local sequence, water then lava, never invent a historical cross-kind order.
    fn legacy_fluid_core(&self) -> Result<(crate::fluid_scheduler::MixedFluidTicks, i64), String> {
        use crate::{
            fluid::FluidKind,
            fluid_scheduler::{MixedFluidTicks, Priority, Tick, chunk_key},
        };
        let mut core = MixedFluidTicks::default();
        let mut next = 0i64;
        for (kind, q) in [
            (FluidKind::Water, &self.water_queue),
            (FluidKind::Lava, &self.lava_queue),
        ] {
            let mut rows = q
                .pending
                .iter()
                .map(|(&(d, s), &p)| (s, d, p))
                .collect::<Vec<_>>();
            rows.sort_by_key(|x| x.0);
            for (_, d, p) in rows {
                let due = i64::try_from(d).map_err(|_| "Fluid due outside source signed range")?;
                core.ensure_container(chunk_key(p));
                assert!(core.schedule(Tick {
                    kind,
                    pos: p,
                    due,
                    priority: Priority::Normal,
                    order: next
                }));
                next += 1;
            }
        }
        Ok((core, next))
    }
    fn sync_mixed_fluid(&mut self) {
        if self.mixed_fluid_revisions != self.fluid_revisions() {
            let (core, next) = self.legacy_fluid_core().expect("Validated fluid due range");
            self.mixed_fluid = core;
            self.parked_fluid.clear();
            self.mixed_fluid_sequence = next;
            self.mixed_fluid_revisions = self.fluid_revisions();
        }
    }
    fn park_fluid_container(&mut self, key: Key) {
        use crate::fluid_scheduler::pack_chunk;
        self.sync_mixed_fluid();
        let key = pack_chunk(key.0, key.1);
        if let Some(queue) = self.mixed_fluid.remove_container(key) {
            let now = i64::try_from(self.water_tick).expect("Fluid clock source range");
            let saved = queue.pack(now);
            if !saved.is_empty() {
                assert!(self.parked_fluid.insert(key, saved).is_none());
            }
        }
    }
    fn reenter_fluid_container(&mut self, key: Key) {
        use crate::fluid_scheduler::{ChunkTicks, pack_chunk};
        self.sync_mixed_fluid();
        let key = pack_chunk(key.0, key.1);
        let Some(rows) = self.parked_fluid.remove(&key) else {
            return;
        };
        let now = i64::try_from(self.water_tick).expect("Fluid clock source range");
        let container =
            ChunkTicks::unpack(&rows, now).expect("Validated original parked source list");
        for t in container.drain_order() {
            let due = u64::try_from(t.due).expect("Validated source due");
            let q = if t.kind == crate::fluid::FluidKind::Water {
                &mut self.water_queue
            } else {
                &mut self.lava_queue
            };
            assert!(q.retime_pos(t.pos, due));
        }
        // Original LevelTicks rejects schedules while this known container is unregistered.
        assert!(
            self.mixed_fluid.remove_container(key).is_none(),
            "Parked source identity cannot also be registered"
        );
        assert!(self.mixed_fluid.add_container(key, container));
        self.mixed_fluid_revisions = self.fluid_revisions();
    }
    fn packed_fluid_save(
        &self,
    ) -> io::Result<(
        BTreeMap<u64, Vec<crate::fluid_scheduler::Saved>>,
        BTreeMap<(bool, Pos), u64>,
    )> {
        use crate::fluid_scheduler::Saved;
        let invalid = || {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "Mixed fluid source save mismatch/range",
            )
        };
        let now = i64::try_from(self.water_tick).map_err(|_| invalid())?;
        let legacy;
        let current = self.mixed_fluid_revisions == self.fluid_revisions();
        let core = if current {
            &self.mixed_fluid
        } else {
            legacy = self.legacy_fluid_core().map_err(|_| invalid())?.0;
            &legacy
        };
        let mut lists = if current {
            self.parked_fluid.clone()
        } else {
            BTreeMap::new()
        };
        for key in core.keys() {
            if lists.contains_key(&key) {
                return Err(invalid());
            }
            let mut rows = core.drain_order(key).unwrap();
            rows.sort_by_key(|t| t.order);
            for t in rows {
                let delay = i32::try_from(t.due.checked_sub(now).ok_or_else(invalid)?)
                    .map_err(|_| invalid())?;
                let q = if t.kind == crate::fluid::FluidKind::Water {
                    &self.water_queue
                } else {
                    &self.lava_queue
                };
                if q.pending_key(t.pos).map(|x| x.0) != Some(t.due as u64) {
                    return Err(invalid());
                }
                lists.entry(key).or_default().push(Saved {
                    kind: t.kind,
                    pos: t.pos,
                    delay,
                    priority: t.priority,
                });
            }
        }
        let mut due = BTreeMap::new();
        for rows in lists.values() {
            for t in rows {
                let lava = t.kind == crate::fluid::FluidKind::Lava;
                let q = if lava {
                    &self.lava_queue
                } else {
                    &self.water_queue
                };
                if q.pending_key(t.pos).is_none() {
                    return Err(invalid());
                }
                let time = now
                    .checked_add(t.delay as i64)
                    .and_then(|t| u64::try_from(t).ok())
                    .ok_or_else(invalid)?;
                if due.insert((lava, t.pos), time).is_some() {
                    return Err(invalid());
                }
            }
        }
        if due.len() != self.pending_water_ticks() {
            return Err(invalid());
        }
        Ok((lists, due))
    }
    pub(crate) fn schedule_fluid_at(
        &mut self,
        p: Pos,
        k: crate::fluid::FluidKind,
        due: u64,
        priority: crate::fluid_scheduler::Priority,
    ) {
        use crate::fluid_scheduler::{Tick, chunk_key};
        self.sync_mixed_fluid();
        let order = self.mixed_fluid_sequence;
        self.mixed_fluid_sequence = order.checked_add(1).expect("Fluid sequence overflow");
        let key = chunk_key(p);
        if self.parked_fluid.contains_key(&key) && !self.chunks.contains_key(&Self::key(p.0, p.2)) {
            return;
        }
        let mirror = if k == crate::fluid::FluidKind::Water {
            &self.water_queue
        } else {
            &self.lava_queue
        };
        if mirror.positions.contains(&p) {
            return;
        }
        self.mixed_fluid.ensure_container(chunk_key(p));
        let accepted = self.mixed_fluid.schedule(Tick {
            kind: k,
            pos: p,
            due: i64::try_from(due).expect("Fluid due outside source signed range"),
            priority,
            order,
        });
        let q = if k == crate::fluid::FluidKind::Water {
            &mut self.water_queue
        } else {
            &mut self.lava_queue
        };
        assert_eq!(accepted, !q.positions.contains(&p));
        if accepted {
            q.schedule(p, due);
        }
        self.mixed_fluid_revisions = self.fluid_revisions();
    }
    fn schedule_fluid_delay(&mut self, p: Pos, k: crate::fluid::FluidKind, delay: u64) {
        self.schedule_fluid_at(
            p,
            k,
            self.water_tick + delay,
            crate::fluid_scheduler::Priority::Normal,
        );
    }
    fn drain_fluid_mirrors(&mut self, due: &[crate::fluid_scheduler::Tick]) {
        for t in due {
            let q = if t.kind == crate::fluid::FluidKind::Water {
                &mut self.water_queue
            } else {
                &mut self.lava_queue
            };
            assert_eq!(q.remove_pos(t.pos).map(|v| v.0), Some(t.due as u64));
            self.mixed_fluid
                .prune_empty(crate::fluid_scheduler::chunk_key(t.pos));
        }
        self.mixed_fluid_revisions = self.fluid_revisions();
    }
    #[cfg(test)]
    fn collect_mixed_fluid(
        &mut self,
        budget: usize,
        active: impl Fn(crate::fluid_scheduler::ChunkKey) -> bool,
    ) -> Vec<crate::fluid_scheduler::Tick> {
        self.sync_mixed_fluid();
        let due = self.mixed_fluid.collect(
            i64::try_from(self.water_tick).expect("Fluid clock outside source signed range"),
            budget,
            active,
        );
        self.drain_fluid_mirrors(&due);
        due
    }
    fn notify_water_change(&mut self, p: Pos, b: NativeId, auto_own_fluid: bool) {
        if self.water_running && auto_own_fluid {
            if let Some((k, _)) = contained_fluid(b) {
                self.schedule_fluid(p, k);
            }
        }
        // Original NeighborUpdater order. LiquidBlock.neighborChanged checks
        // reaction first, then queues the still-existing fluid. Do not enqueue
        // a new stale lava tick merely because it is about to become obsidian;
        // any genuinely preexisting old pending event is left intact.
        for (dx, dy, dz) in [
            (-1, 0, 0),
            (1, 0, 0),
            (0, -1, 0),
            (0, 1, 0),
            (0, 0, -1),
            (0, 0, 1),
        ] {
            let q = (p.0 + dx, p.1 + dy, p.2 + dz);
            if self.react_lava_at(q) {
                continue;
            }
            if self.water_running {
                if let Some((k, _)) = contained_fluid(self.get(q.0, q.1, q.2)) {
                    if !(k == crate::fluid::FluidKind::Water && self.pure_water_blue_contact(q)) {
                        self.schedule_fluid(q, k);
                    }
                }
            }
        }
    }
    pub fn begin_water_clock(&mut self) {
        if self.water_running {
            return;
        }
        self.water_running = true;
        let fluids: Vec<_> = self
            .edits
            .iter()
            .filter_map(|(&p, &b)| contained_fluid(b).map(|(k, _)| (p, k)))
            .collect();
        for (p, k) in fluids {
            self.schedule_fluid(p, k);
        }
    }
    pub fn pending_water_ticks(&self) -> usize {
        self.water_queue.pending.len() + self.lava_queue.pending.len()
    }
    /// Process active scheduled source-fluid events; unsupported converted block states are counted only at the actual attempted target.
    pub fn advance_water_tick(&mut self) -> Vec<Pos> {
        if !self.water_running {
            if !self.edits.values().any(|&b| contained_fluid(b).is_some()) {
                return Vec::new();
            }
            self.begin_water_clock();
        }
        self.water_tick += 1;
        self.dispatch_mixed_fluid_current(None, |_, _| {})
    }
    // The game and source diagnostics share the same current-time scheduler dispatch. The
    // optional inactive registered key and observer are only supplied by the explicit QA path.
    pub(crate) fn dispatch_mixed_fluid_current(
        &mut self,
        inactive: Option<Key>,
        mut observe: impl FnMut(&World, crate::fluid_scheduler::Tick),
    ) -> Vec<Pos> {
        self.sync_mixed_fluid();
        let chunks = &self.chunks;
        let selected = self.mixed_fluid.collect(
            i64::try_from(self.water_tick).expect("Fluid clock outside source signed range"),
            crate::fluid_scheduler::SOURCE_SERVER_FLUID_BUDGET,
            |key| {
                let k = (key as u32 as i32, (key >> 32) as u32 as i32);
                chunks.contains_key(&k) && inactive != Some(k)
            },
        );
        self.drain_fluid_mirrors(&selected);
        let mut due = Vec::with_capacity(selected.len());
        for event in selected {
            observe(self, event);
            due.push(event.pos);
            self.process_fluid_event(event.kind, event.pos);
        }
        due
    }
    pub(crate) fn registered_fluid_count(&self) -> usize {
        self.mixed_fluid.count()
    }
    pub(crate) fn fluid_scheduler_chunk(&self, key: Key) -> Vec<crate::fluid_scheduler::Tick> {
        self.mixed_fluid
            .drain_order(crate::fluid_scheduler::pack_chunk(key.0, key.1))
            .unwrap_or_default()
    }
    pub(crate) fn fluid_parked_chunk(&self, key: Key) -> Option<&[crate::fluid_scheduler::Saved]> {
        self.parked_fluid
            .get(&crate::fluid_scheduler::pack_chunk(key.0, key.1))
            .map(Vec::as_slice)
    }
    pub(crate) fn process_fluid_event(&mut self, kind: crate::fluid::FluidKind, p: Pos) {
        // Source FlowingFluid examines only queried wall/target/height/slope
        // states. A distant supported plant or partial block must not defer
        // the entire event. Keep exact Level side effects in the adapter.
        let fast_lava = self.fast_lava;
        crate::fluid_runtime::tick(
            self,
            p,
            kind,
            kind == crate::fluid::FluidKind::Water,
            fast_lava,
        );
    }

    /// Original fresh Survival player starts with empty inventory. The existing spawn() remains the explicit
    /// demonstration/QA initializer, and restored players are never passed through this constructor.
    pub fn spawn_survival(&self) -> Player {
        let mut p = self.spawn();
        p.hotbar = [AIR; 9];
        p.hotbar_counts = [0; 9];
        p.hotbar_damage = [0; 9];
        p.selected = 0;
        p.backpack = [ItemStack::EMPTY; 27];
        p.carried = ItemStack::EMPTY;
        p.offhand = ItemStack::EMPTY;
        p.crafting = [ItemStack::EMPTY; 4];
        p.table_crafting = [ItemStack::EMPTY; 9];
        p
    }
    pub fn spawn(&self) -> Player {
        for r in 0i32..24 {
            for x in -r..=r {
                for z in -r..=r {
                    if self.source.is_some() && x.abs().max(z.abs()) != r {
                        continue;
                    }
                    let h = if self.source.is_some() {
                        let top = (self.min_y()..self.max_y())
                            .rev()
                            .find(|&y| self.get(x, y, z) != AIR)
                            .unwrap_or(self.min_y());
                        if fluid_state(self.get(x, top, z)).is_some() {
                            continue;
                        }
                        top
                    } else {
                        self.flat.as_ref().map_or_else(
                            || altitude(self.seed, x, z),
                            |s| s.min + s.layers.len() as i32 - 1,
                        )
                    };
                    if self.get(x, h + 1, z) == AIR && self.get(x, h + 2, z) == AIR {
                        return Player {
                            death_view: crate::death_camera::DeathView::default(),
                            death_camera_previous_position: None,
                            death_cause: crate::death_rule::Cause::Unknown,
                            fire_ticks: 0,
                            extinguish_sound_cooldown: 0,
                            water_effect_random: None,
                            water_entry: Default::default(),
                            void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                            motion_position: None,
                            motion_velocity: None,
                            jump_delay: 0,
                            fall_distance: 0.,
                            health: 20.,
                            food: 20,
                            air: 300,
                            saturation: 5.,
                            exhaustion: 0.,
                            food_timer: 0,
                            eye_water: false,
                            pose: PlayerPose::Standing,
                            swimming: false,
                            snow: Default::default(),
                            camera_eye_override: None,
                            x: x as f32 + 0.5,
                            y: h as f32 + 1.001,
                            z: z as f32 + 0.5,
                            yaw: 25.0,
                            pitch: -10.0,
                            vy: 0.0,
                            grounded: true,
                            selected: 0,
                            hotbar: HOTBAR,
                            hotbar_counts: [1; 9],
                            hotbar_damage: [0; 9],
                            backpack: [crate::world::ItemStack::EMPTY; 27],
                            carried: crate::world::ItemStack::EMPTY,
                            offhand: crate::world::ItemStack::EMPTY,
                            crafting: [crate::world::ItemStack::EMPTY; 4],
                            table_crafting: [crate::world::ItemStack::EMPTY; 9],
                        };
                    }
                }
            }
        }
        Player {
            death_view: crate::death_camera::DeathView::default(),
            death_camera_previous_position: None,
            death_cause: crate::death_rule::Cause::Unknown,
            fire_ticks: 0,
            extinguish_sound_cooldown: 0,
            water_effect_random: None,
            water_entry: Default::default(),
            void_damage: crate::void_source::IsolatedVoidCooldown::default(),
            motion_position: None,
            motion_velocity: None,
            jump_delay: 0,
            fall_distance: 0.,
            health: 20.,
            food: 20,
            air: 300,
            saturation: 5.,
            exhaustion: 0.,
            food_timer: 0,
            eye_water: false,
            pose: PlayerPose::Standing,
            swimming: false,
            snow: Default::default(),
            camera_eye_override: None,
            x: 0.5,
            y: if self.source.is_some() {
                (self.min_y()..self.max_y())
                    .rev()
                    .find(|&y| self.get(0, y, 0) != AIR)
                    .unwrap_or(self.min_y()) as f32
                    + 2.
            } else {
                45.
            },
            z: 0.5,
            yaw: 25.0,
            pitch: -10.0,
            vy: 0.0,
            grounded: false,
            selected: 0,
            hotbar: HOTBAR,
            hotbar_counts: [1; 9],
            hotbar_damage: [0; 9],
            backpack: [crate::world::ItemStack::EMPTY; 27],
            carried: crate::world::ItemStack::EMPTY,
            offhand: crate::world::ItemStack::EMPTY,
            crafting: [crate::world::ItemStack::EMPTY; 4],
            table_crafting: [crate::world::ItemStack::EMPTY; 9],
        }
    }
    pub fn stair_shape(&self, p: Pos, f: usize, top: bool) -> usize {
        self.stair_shape_query(p, f, top, |q| self.get(q.0, q.1, q.2))
    }
    pub fn client_stair_shape(&self, p: Pos, f: usize, top: bool) -> usize {
        self.stair_shape_query(p, f, top, |q| self.client_render_get(q.0, q.1, q.2))
    }
    fn stair_shape_query(
        &self,
        p: Pos,
        f: usize,
        top: bool,
        read: impl Fn(Pos) -> NativeId + Copy,
    ) -> usize {
        let adjacent = |d: usize| {
            let (x, z) = DIRECTIONS[d];
            stair_state(read((p.0 + x, p.1, p.2 + z)))
        };
        let clear = |d: usize| adjacent(d) != Some((f, top));
        if let Some((other, half)) = adjacent(f) {
            if half == top && other % 2 != f % 2 && clear((other + 2) % 4) {
                return if other == (f + 3) % 4 { 3 } else { 4 };
            }
        }
        if let Some((other, half)) = adjacent((f + 2) % 4) {
            if half == top && other % 2 != f % 2 && clear(other) {
                return if other == (f + 3) % 4 { 1 } else { 2 };
            }
        }
        0
    }
    pub fn fence_mask(&self, p: Pos) -> u8 {
        self.fence_mask_query(p, |q| self.get(q.0, q.1, q.2))
    }
    pub fn client_fence_mask(&self, p: Pos) -> u8 {
        self.fence_mask_query(p, |q| self.client_render_get(q.0, q.1, q.2))
    }
    fn fence_mask_query(&self, p: Pos, read: impl Fn(Pos) -> NativeId + Copy) -> u8 {
        let mut mask = 0;
        for (i, (dx, dz)) in DIRECTIONS.iter().enumerate() {
            let q = (p.0 + dx, p.1, p.2 + dz);
            let b = read(q);
            let connect = crate::wet_fence_stairs::is_fence(b)
                || (b != AIR
                    && fluid_state(b).is_none()
                    && !crate::oak_leaves::is_leaf(b)
                    && !plant(b)
                    && b != crate::spore_blossom::BLOCK
                    && !crate::hanging_roots::is_root(b)
                    && !crate::dripleaf_runtime::is(b)
                    && !crate::sugar_cane::is(b)
                    && crate::cave_vines::decode(b).is_none()
                    && !crate::lichen::is_lichen(b)
                    && crate::pointed::profile(b).is_none()
                    && slab_shape(b) == 0
                    && (stair_state(b).is_none() || {
                        let m = self.occupied_mask_query(q, read);
                        let side = [0xcc, 0x55, 0x33, 0xaa][i];
                        m & side == side
                    }));
            if connect {
                mask |= 1 << i;
            }
        }
        mask
    }
    pub fn model_key(&self, p: Pos, b: NativeId) -> Option<String> {
        self.model_key_query(p, b, false)
    }
    pub fn client_model_key(&self, p: Pos, b: NativeId) -> Option<String> {
        self.model_key_query(p, b, true)
    }
    fn model_key_query(&self, p: Pos, b: NativeId, client: bool) -> Option<String> {
        if let Some(k) = crate::cave_vines::model_key(b) {
            return Some(k);
        }
        if let Some(k) = crate::pale_carpet::model_key(b) {
            return Some(k);
        }

        if crate::oak_leaves::is_leaf(b) {
            return Some(format!("leaf/{b}"));
        }
        if let Some(key) = crate::tall_grass::model_key(b)
            .or_else(|| crate::fern::model_key(b))
            .or_else(|| crate::decorators::model(b))
            .or_else(|| crate::hive::model(b))
            .or_else(|| crate::forest_flower::model_key(b))
        {
            return Some(key);
        }
        if let Some(l) = crate::lichen::profile(b) {
            return Some(format!("glow_lichen/{}", l.mask));
        }
        if let Some(s) = crate::pointed::profile(b) {
            return Some(crate::pointed::key(s));
        }
        if let Some(k) = generic_cube_key(b) {
            return Some(k);
        }
        match b {
            b if snow_layer(b).is_some() => {
                return Some(format!("snow/{}", snow_layer(b).unwrap()));
            }
            b if crystal_state(b).is_some() => {
                let (f, _) = crystal_state(b).unwrap();
                return Some(format!("ice_crystal/{}", CRYSTAL_FACING[f]));
            }
            b if crate::wet_fence_stairs::is_fence(b) => {
                return Some(format!(
                    "oak_fence/{}",
                    if client {
                        self.client_fence_mask(p)
                    } else {
                        self.fence_mask(p)
                    }
                ));
            }
            SHORT_GRASS => return Some("short_grass".into()),
            DANDELION => return Some("dandelion".into()),
            b if b == crate::oak_sapling::POPPY => return Some("poppy".into()),
            SAPLING_STAGE0 | SAPLING_STAGE1 => return Some("oak_sapling".into()),
            crate::birch_tree::SAPLING_0 | crate::birch_tree::SAPLING_1 => {
                return Some("birch_sapling".into());
            }
            crate::jungle_tree::SAPLING_0 | crate::jungle_tree::SAPLING_1 => {
                return Some("jungle_sapling".into());
            }
            crate::acacia_tree::SAPLING_0 | crate::acacia_tree::SAPLING_1 => {
                return Some("acacia_sapling".into());
            }
            crate::spruce_tree::SAPLING_0 | crate::spruce_tree::SAPLING_1 => {
                return Some("spruce_sapling".into());
            }
            b if farmland(b) => return Some(format!("farmland/{}", b - FARMLAND_START)),
            b if wheat(b) => return Some(format!("wheat/{}", b - WHEAT_START)),
            _ => {}
        }
        if let Some((f, top)) = stair_state(b) {
            Some(format!(
                "oak_stairs/{}/{}/{}",
                FACING[f],
                if top { "top" } else { "bottom" },
                SHAPES[if client {
                    self.client_stair_shape(p, f, top)
                } else {
                    self.stair_shape(p, f, top)
                }]
            ))
        } else {
            slab_model(b).map(str::to_owned)
        }
    }
    pub fn occupied_mask(&self, p: Pos) -> u8 {
        self.occupied_mask_query(p, |q| self.get(q.0, q.1, q.2))
    }
    pub fn client_occupied_mask(&self, p: Pos) -> u8 {
        self.occupied_mask_query(p, |q| self.client_render_get(q.0, q.1, q.2))
    }
    fn occupied_mask_query(&self, p: Pos, read: impl Fn(Pos) -> NativeId + Copy) -> u8 {
        let b = read(p);
        if crate::lichen::is_lichen(b)
            || crate::pointed::profile(b).is_some()
            || crate::decorators::is_decorator(b)
        {
            return 0;
        }
        if let Some((f, top)) = stair_state(b) {
            stair_mask(f, top, self.stair_shape_query(p, f, top, read))
        } else {
            match b {
                AIR => 0,
                b if fluid_state(b).is_some() => 0,
                SLAB_BOTTOM | SLAB_WET_BOTTOM => 0x0f,
                SLAB_TOP | SLAB_WET_TOP => 0xf0,
                _ => 0xff,
            }
        }
    }
    pub fn boxes(&self, p: Pos) -> [Option<Box3>; 8] {
        self.boxes_query(p, |q| self.get(q.0, q.1, q.2))
    }
    fn boxes_query(&self, p: Pos, read: impl Fn(Pos) -> NativeId + Copy) -> [Option<Box3>; 8] {
        let b = read(p);
        if crate::dry_vegetation::is(b) {
            let mut out = [None; 8];
            out[0] = crate::dry_vegetation::selection(b);
            return out;
        }
        if crate::cactus::is(b) {
            let mut out = [None; 8];
            out[0] = crate::cactus::selection(b);
            return out;
        }
        if crate::sugar_cane::is(b) {
            let mut out = [None; 8];
            out[0] = Some(crate::sugar_cane::selection());
            return out;
        }
        if crate::small_dripleaf::Small::decode(b).is_some() {
            let mut out = [None; 8];
            out[0] = Some(crate::small_dripleaf::selection());
            return out;
        }
        if let Some(s) = crate::big_dripleaf::Big::decode(b) {
            let mut out = [None; 8];
            for (i, b) in s.shapes().0.into_iter().enumerate() {
                out[i] = Some(b);
            }
            return out;
        }
        if crate::hanging_roots::is_root(b) {
            let mut out = [None; 8];
            out[0] = Some(crate::hanging_roots::selection());
            return out;
        }
        if b == crate::spore_blossom::BLOCK {
            let mut out = [None; 8];
            out[0] = Some(crate::spore_blossom::selection());
            return out;
        }
        if crate::cave_vines::decode(b).is_some() {
            let mut out = [None; 8];
            out[0] = Some(crate::cave_vines::selection());
            return out;
        }
        if let Some(s) = crate::pale_carpet::decode(b) {
            return crate::pale_carpet::selection(s);
        }
        if let Some(shape) = crate::moss_veg::boxes(b) {
            return shape;
        }
        if let Some(shape) = crate::decorators::boxes(b) {
            return shape;
        }
        if let Some(l) = crate::lichen::profile(b) {
            return l.boxes;
        }
        if let Some(s) = crate::pointed::profile(b) {
            let mut out = [None; 8];
            out[0] = Some(crate::pointed::shape(s, p));
            return out;
        }
        let mut out = [None; 8];
        if crate::wet_fence_stairs::is_fence(b) {
            let m = self.fence_mask_query(p, read);
            out[0] = Some(([0.375, 0., 0.375], [0.625, 1., 0.625]));
            for (i, (a, b)) in [
                ([0.375, 0., 0.], [0.625, 1., 0.375]),
                ([0.625, 0., 0.375], [1., 1., 0.625]),
                ([0.375, 0., 0.625], [0.625, 1., 1.]),
                ([0., 0., 0.375], [0.375, 1., 0.625]),
            ]
            .into_iter()
            .enumerate()
            {
                if m & (1 << i) != 0 {
                    out[i + 1] = Some((a, b));
                }
            }
            return out;
        }
        if plant(b) {
            out[0] = Some(if crate::forest_flower::is_flower(b) {
                crate::forest_flower::shape(b, p)
            } else if crate::tall_grass::is_tall(b) || crate::fern::is_large(b) {
                ([0.; 3], [1.; 3])
            } else if matches!(b, SHORT_GRASS | crate::fern::FERN) {
                ([0.125, 0., 0.125], [0.875, 0.8125, 0.875])
            } else if wheat(b) {
                ([0.; 3], [1., (b - WHEAT_START + 1) as f32 / 8., 1.])
            } else if sapling(b) {
                ([0.125, 0., 0.125], [0.875, 0.75, 0.875])
            } else {
                crate::oak_sapling::flower_shape(p)
            });
            return out;
        }
        if stair_state(b).is_none() {
            out[0] = bounds(b);
            return out;
        }
        let mask = self.occupied_mask_query(p, read);
        for i in 0..8 {
            if mask & (1 << i) != 0 {
                let x = (i % 2) as f32 * 0.5;
                let z = ((i / 2) % 2) as f32 * 0.5;
                let y = (i / 4) as f32 * 0.5;
                out[i] = Some(([x, y, z], [x + 0.5, y + 0.5, z + 0.5]));
            }
        }
        out
    }
    pub fn collision_boxes(&self, p: Pos) -> [Option<Box3>; 8] {
        self.collision_boxes_query(p, |q| self.get(q.0, q.1, q.2))
    }
    pub fn client_collision_boxes(&self, p: Pos) -> [Option<Box3>; 8] {
        self.collision_boxes_query(p, |q| self.client_render_get(q.0, q.1, q.2))
    }
    fn collision_boxes_query(
        &self,
        p: Pos,
        read: impl Fn(Pos) -> NativeId + Copy,
    ) -> [Option<Box3>; 8] {
        let b = read(p);
        if crate::dry_vegetation::is(b) {
            return [None; 8];
        }
        if crate::cactus::is(b) {
            let mut out = [None; 8];
            out[0] = crate::cactus::collision(b);
            return out;
        }
        if crate::sugar_cane::is(b) {
            return [None; 8];
        }
        if crate::small_dripleaf::Small::decode(b).is_some() {
            return [None; 8];
        }
        if let Some(s) = crate::big_dripleaf::Big::decode(b) {
            let mut out = [None; 8];
            for (i, b) in s.shapes().1.into_iter().enumerate() {
                out[i] = Some(b);
            }
            return out;
        }
        if b == crate::spore_blossom::BLOCK || crate::hanging_roots::is_root(b) {
            return [None; 8];
        }
        if crate::cave_vines::decode(b).is_some() {
            return [None; 8];
        }
        // Original no-entity collision context: mud is 14/16 high, powder snow empty.
        // Entity-specific powder snow collision remains in collision::groups_snow.
        if b == POWDER_SNOW {
            return [None; 8];
        }
        if b == MUD {
            let mut out = [None; 8];
            out[0] = Some(([0.; 3], [1., 0.875, 1.]));
            return out;
        }
        if let Some(s) = crate::pale_carpet::decode(b) {
            return crate::pale_carpet::collision(s);
        }
        if plant(b) || crate::lichen::is_lichen(b) || crate::decorators::is_decorator(b) {
            return [None; 8];
        }
        if let Some(n) = snow_layer(b) {
            let mut out = [None; 8];
            if n > 1 {
                out[0] = Some(([0.; 3], [1., (n - 1) as f32 / 8., 1.]))
            }
            out
        } else {
            self.boxes_query(p, read)
        }
    }
    pub fn solid_body(&self, x: f32, y: f32, z: f32) -> bool {
        for bx in ((x - 0.3).floor() as i32)..=((x + 0.3).floor() as i32) {
            for by in ((y - 0.5).floor() as i32)..=((y + 1.8 - 0.001).floor() as i32) {
                for bz in ((z - 0.3).floor() as i32)..=((z + 0.3).floor() as i32) {
                    let block = self.get(bx, by, bz);
                    if plant(block) || block == POWDER_SNOW {
                        continue;
                    }
                    for (a, mut b) in self.collision_boxes((bx, by, bz)).into_iter().flatten() {
                        if crate::wet_fence_stairs::is_fence(block) {
                            b[1] = 1.5;
                        } else if block == MUD {
                            b[1] = 0.875;
                        }
                        if x + 0.3 > bx as f32 + a[0]
                            && x - 0.3 < bx as f32 + b[0]
                            && y + 1.8 - 0.001 > by as f32 + a[1]
                            && y < by as f32 + b[1]
                            && z + 0.3 > bz as f32 + a[2]
                            && z - 0.3 < bz as f32 + b[2]
                        {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }
    pub fn step(&self, p: &mut Player, forward: f32, side: f32, jump: bool, sprint: bool, dt: f32) {
        let (s, c) = p.yaw.to_radians().sin_cos();
        let norm = (forward * forward + side * side).sqrt().max(1.0);
        let speed = if sprint { 5.6 } else { 4.2 };
        let dx = (forward * s + side * c) * speed * dt / norm;
        let dz = (-forward * c + side * s) * speed * dt / norm;
        if jump && p.grounded {
            p.vy = 8.1;
            p.grounded = false;
        }
        p.vy = (p.vy - 22.0 * dt).max(-30.0);
        let dy = p.vy * dt;
        let intended = [dx as f64, dy as f64, dz as f64];
        let pos = p.physical_position();
        let movement = crate::collision::resolve(
            self,
            crate::collision::Bounds::player(pos[0], pos[1], pos[2]),
            intended,
            p.grounded,
            0.6,
        );
        let precise = std::array::from_fn(|i| pos[i] + movement[i]);
        p.motion_position = Some(precise);
        p.x = precise[0] as f32;
        p.y = precise[1] as f32;
        p.z = precise[2] as f32;
        p.grounded = dy < 0. && movement[1] != intended[1];
        if movement[1] != intended[1] {
            p.vy = 0.;
        }
        if p.y < self.min_y() as f32 - 5.0 {
            *p = self.spawn();
        }
    }
    /// Source standing/walking/sprinting air travel simulation at the original 20Hz.
    pub fn travel_tick(&self, p: &mut Player, forward: f32, side: f32, jump: bool, sprint: bool) {
        self.travel_tick_controls(p, forward, side, jump, sprint, false, true);
    }
    /// Actual authored movement path including grounded block step effects.
    pub fn gameplay_travel_tick(
        &mut self,
        p: &mut Player,
        forward: f32,
        side: f32,
        jump: bool,
        sprint: bool,
        shift: bool,
        authoritative: bool,
    ) -> bool {
        self.travel_tick_controls(p, forward, side, jump, sprint, shift, authoritative);
        self.redstone_step(p)
    }
    pub fn gameplay_travel_tick_with_weather(
        &mut self,
        p: &mut Player,
        forward: f32,
        side: f32,
        jump: bool,
        sprint: bool,
        shift: bool,
        authoritative: bool,
        weather: Option<(
            &crate::precipitation_tick::Runtime,
            &crate::lightblocks::LocalBlockLight,
        )>,
    ) -> Result<(bool, crate::fluid_survival::FluidTickEffects), String> {
        let effects = self.travel_tick_controls_with_weather(
            p,
            forward,
            side,
            jump,
            sprint,
            shift,
            authoritative,
            true,
            weather,
        )?;
        Ok((self.redstone_step(p), effects))
    }
    pub fn travel_tick_controls(
        &self,
        p: &mut Player,
        forward: f32,
        side: f32,
        jump: bool,
        sprint: bool,
        shift: bool,
        authoritative: bool,
    ) {
        self.travel_tick_controls_with_regen(
            p,
            forward,
            side,
            jump,
            sprint,
            shift,
            authoritative,
            true,
        );
    }
    pub fn travel_tick_controls_with_regen(
        &self,
        p: &mut Player,
        forward: f32,
        side: f32,
        jump: bool,
        sprint: bool,
        shift: bool,
        authoritative: bool,
        regen: bool,
    ) {
        self.travel_tick_controls_with_weather(
            p,
            forward,
            side,
            jump,
            sprint,
            shift,
            authoritative,
            regen,
            None,
        )
        .expect("No-rain compatibility travel route");
    }
    pub fn travel_tick_controls_with_weather(
        &self,
        p: &mut Player,
        forward: f32,
        side: f32,
        jump: bool,
        sprint: bool,
        shift: bool,
        authoritative: bool,
        regen: bool,
        weather: Option<(
            &crate::precipitation_tick::Runtime,
            &crate::lightblocks::LocalBlockLight,
        )>,
    ) -> Result<crate::fluid_survival::FluidTickEffects, String> {
        let mut fluid_effects = crate::fluid_survival::FluidTickEffects::default();
        if p.health <= 0. {
            return Ok(fluid_effects);
        }
        let sprint = sprint && p.food > 6;
        let pos = p.physical_position();
        if authoritative {
            let prior_hurt = p.void_damage.hurt;
            let hit = p
                .void_damage
                .observe_server_tick(self.min_y(), pos[1], &mut p.health);
            if hit {
                p.death_view.hurt_duration = 10;
                p.death_view.hurt_dir = 0.;
            }
            if hit || prior_hurt > 0 {
                p.death_view.hurt_time = p.void_damage.hurt as u8;
            }
            if hit && p.health <= 0. {
                p.death_cause = crate::death_rule::Cause::Void;
                p.death_view.death_time = 1;
                p.death_camera_previous_position = Some(pos);
            }
        }
        // Source LivingEntity.aiStep isImmobile zeros movement axes and jump on the same lethal pre-tick.
        let (forward, side, jump) = if p.health <= 0. {
            (0., 0., false)
        } else {
            (forward, side, jump)
        };
        let mut state = crate::travel::Travel {
            pos,
            velocity: p.motion_velocity.unwrap_or([0.; 3]),
            grounded: p.grounded,
            pose: p.pose,
            swimming: p.swimming,
            fall_distance: p.fall_distance,
            snow: p.snow,
        };
        let pre = crate::travel::immersion_pose(self, pos, state.velocity, p.pose);
        // Original base fluid update dispatch precedes current application; initial wet construction is silent.
        if let Some(event) = p.water_entry.update(
            crate::water_motion_effects::WaterActor::Player,
            pos,
            state.velocity,
            pre,
            p.water_effect_random
                .get_or_insert_with(crate::wet_effects::independent_effect_rng),
        ) {
            fluid_effects.water_entries.push(event);
        }
        p.water_entry.finish_first_tick();
        p.eye_water = pre.eye_water;

        state.swimming = crate::travel::swim_transition(self, pos, pre, p.swimming, sprint);
        let slow =
            p.pose == PlayerPose::Crouching || (p.pose == PlayerPose::Swimming && !pre.water);
        let input = crate::travel::keyboard_input(forward, side, slow);
        p.jump_delay = p.jump_delay.saturating_sub(1);
        if !jump {
            p.jump_delay = 0;
        }
        let fire = jump && p.grounded && p.jump_delay == 0;
        let threshold = if p.grounded && p.pose.eye() as f64 >= 0.4 {
            0.4
        } else {
            0.
        };
        let (wet, movement_velocity) = crate::travel::fluid_or_air_with_motion(
            self,
            &mut state,
            (p.yaw + 180.).rem_euclid(360.),
            input,
            sprint,
            jump,
            fire,
            authoritative,
            p.pitch,
            shift,
        );
        if fire && !(wet.water_height > threshold || wet.lava_height > threshold) {
            p.jump_delay = 10;
            p.exhaustion = (p.exhaustion + crate::travel::jump_exhaustion(sprint)).min(40.);
        }
        let after = crate::travel::immersion_pose(self, state.pos, state.velocity, state.pose);
        let displacement = std::array::from_fn(|i| state.pos[i] - pos[i]);
        let on = crate::water_motion_effects::on_block(self, state.pos, state.pose, state.grounded);
        let climb =
            crate::decorators::vine(on).is_some() || crate::cave_vines::decode(on).is_some();
        let can_step =
            !state.swimming && (state.grounded || climb || (shift && displacement[1] == 0.));
        let stroke = p.water_entry.stroke.observe(
            state.pos,
            displacement,
            movement_velocity,
            !state.grounded || !shift,
            on == AIR,
            climb,
            can_step,
            wet.water,
            on == STONE,
            p.water_effect_random.as_mut().unwrap(),
        );
        if let Some(cue) = stroke.water {
            fluid_effects.swim_cues.push(cue);
        }
        if let Some(cue) = stroke.wet_stone {
            fluid_effects.swim_cues.push(cue);
        }
        let multiplier = if wet.water || after.water {
            0.
        } else if wet.lava || after.lava {
            0.5
        } else {
            1.
        };
        if state.grounded {
            let distance = crate::travel::accumulate_fall(
                p.fall_distance,
                state.pos[1] - pos[1],
                false,
                multiplier,
            );
            let below = self.get(
                state.pos[0].floor() as i32,
                (state.pos[1] - 1e-5).floor() as i32,
                state.pos[2].floor() as i32,
            );
            if below != POWDER_SNOW {
                let hp = p.health;
                p.health =
                    (p.health - crate::travel::fall_damage(distance, 1.).max(0) as f32).max(0.);
                if hp > 0. && p.health <= 0. {
                    p.death_cause = crate::death_rule::Cause::ordinary_fall(distance);
                    p.death_view.mark_lethal_fall();
                    p.death_camera_previous_position = Some(pos);
                }
            }
        }
        p.fall_distance = crate::travel::accumulate_fall(
            p.fall_distance,
            state.pos[1] - pos[1],
            state.grounded,
            multiplier,
        );
        // ServerPlayer doTick observes the resolved movement position, before
        // movement-inside lava/water effects. Client-only prediction keeps air
        // presentation without invoking a second server damage path.
        if authoritative {
            let events = crate::fluid_survival::base_tick(p, after, pos);
            fluid_effects.drown_events = events
                .iter()
                .filter(|a| a.kind == crate::fluid_survival::Kind::Drown)
                .count();
            fluid_effects.attempts.extend(events);
        } else {
            p.eye_water = after.eye_water;
            p.air = crate::travel::air_tick(p.air, after.eye_water).0;
        }
        state.snow.clock = state.snow.clock.wrapping_add(1);
        let snow_steps = crate::powder::contact_steps(
            self,
            pos,
            state.pos,
            state.pose,
            p.fall_distance,
            state.snow.walks,
            shift,
        );
        state.snow.inside = snow_steps > 0;
        if state.snow.inside
            && self.get(
                state.pos[0].floor() as i32,
                state.pos[1].floor() as i32,
                state.pos[2].floor() as i32,
            ) == POWDER_SNOW
        {
            state.snow.stuck = true;
            p.fall_distance = 0.;
        }
        state.snow.frozen =
            crate::powder::freeze_steps(state.snow.frozen, snow_steps, !state.snow.walks);
        let hp = p.health;
        p.health = (p.health
            - crate::powder::freeze_damage(state.snow.frozen, state.snow.clock, !state.snow.walks))
        .max(0.);
        if hp > 0. && p.health <= 0. {
            p.death_cause = crate::death_rule::Cause::Freeze;
        }
        p.snow = state.snow;
        if authoritative {
            let d = [
                state.pos[0] - pos[0],
                state.pos[1] - pos[1],
                state.pos[2] - pos[2],
            ];
            let outcome = crate::fluid_survival::apply_movement_with_rain(
                self,
                p,
                pos,
                state.pos,
                state.pose,
                d[0].abs() < d[2].abs(),
                || match weather {
                    Some((runtime, light)) => {
                        runtime.entity_in_rain(self, light, state.pos, state.pose)
                    }
                    None => Ok(false),
                },
            )?;
            fluid_effects.extinguished = outcome.extinguished;
            fluid_effects.extinguish_cue = outcome.extinguish_cue;
            fluid_effects.attempts.extend(outcome.attempts);
            if p.health > 0. {
                crate::cactus::apply_player_contact(
                    self,
                    p,
                    pos,
                    state.pos,
                    d[0].abs() < d[2].abs(),
                );
            }
        }
        state.pose = crate::travel::choose_pose(self, state.pos, state.pose, state.swimming, shift);
        p.motion_position = Some(state.pos);
        p.motion_velocity = Some(state.velocity);
        p.x = state.pos[0] as f32;
        p.y = state.pos[1] as f32;
        p.z = state.pos[2] as f32;
        p.vy = state.velocity[1] as f32;
        p.grounded = state.grounded;
        p.pose = state.pose;
        p.swimming = state.swimming;
        let moved = [
            state.pos[0] - pos[0],
            state.pos[1] - pos[1],
            state.pos[2] - pos[2],
        ];
        p.exhaustion = (p.exhaustion
            + crate::travel::movement_exhaustion(
                moved,
                state.swimming,
                after.eye_water,
                after.water,
                state.grounded,
                sprint,
            ))
        .min(40.);
        let mut food = crate::travel::FoodState {
            food: p.food,
            saturation: p.saturation,
            exhaustion: p.exhaustion,
            timer: p.food_timer,
            health: p.health,
        };
        food.tick_with_regen("NORMAL", regen);
        p.food = food.food;
        p.saturation = food.saturation;
        p.exhaustion = food.exhaustion;
        p.food_timer = food.timer;
        let hp = p.health;
        p.health = food.health;
        if hp > 0. && p.health <= 0. {
            p.death_cause = crate::death_rule::Cause::Starve;
        }
        // Source Entity.checkBelowWorld pre-movement no teleport.
        Ok(fluid_effects)
    }
    // Actual original LivingEntity.aiStep suppresses dead player input but still
    // travels on the authoritative client. ServerPlayer.die does not use the
    // generic Player.die rebound. This tick never re-enters death/drop processing.
    pub fn tick_dead_player(&self, p: &mut Player) {
        assert!(p.health <= 0.);
        p.extinguish_sound_cooldown = p.extinguish_sound_cooldown.wrapping_sub(1);
        p.death_view.tick_dead();
        let pos = p.physical_position();
        p.death_camera_previous_position = Some(pos);
        if p.death_cause == crate::death_rule::Cause::Void
            || crate::void_source::IsolatedVoidDamage::below(self.min_y(), pos[1])
        {
            assert!(
                !p.void_damage
                    .observe_server_tick(self.min_y(), pos[1], &mut p.health)
            );
        } else if matches!(
            p.death_cause,
            crate::death_rule::Cause::Lava
                | crate::death_rule::Cause::OnFire
                | crate::death_rule::Cause::Drown
        ) {
            assert!(
                !p.void_damage
                    .observe_server_tick(self.min_y(), pos[1], &mut p.health)
            );
            p.death_view.hurt_time = p.void_damage.hurt as u8;
        }
        let mut state = crate::travel::Travel {
            pos,
            velocity: p.motion_velocity.unwrap_or([0.; 3]),
            grounded: p.grounded,
            pose: p.pose,
            swimming: p.swimming,
            fall_distance: p.fall_distance,
            snow: p.snow,
        };
        let pre = crate::travel::immersion_pose(self, pos, state.velocity, p.pose);
        state.swimming = crate::travel::swim_transition(self, pos, pre, p.swimming, false);
        let _ = crate::travel::fluid_or_air(
            self,
            &mut state,
            (p.yaw + 180.).rem_euclid(360.),
            [0.; 2],
            false,
            false,
            false,
            true,
            p.pitch,
            false,
        );
        state.pose = crate::travel::choose_pose(self, state.pos, state.pose, state.swimming, false);
        p.motion_position = Some(state.pos);
        p.motion_velocity = Some(state.velocity);
        p.x = state.pos[0] as f32;
        p.y = state.pos[1] as f32;
        p.z = state.pos[2] as f32;
        p.vy = state.velocity[1] as f32;
        p.grounded = state.grounded;
        p.pose = state.pose;
        p.swimming = state.swimming;
        p.eye_water =
            crate::travel::immersion_pose(self, state.pos, state.velocity, state.pose).eye_water;
    }
    pub fn respawn(&self, p: &mut Player) {
        let items = p.hotbar;
        let counts = p.hotbar_counts;
        let damage = p.hotbar_damage;
        let backpack = p.backpack;
        let carried = p.carried;
        let offhand = p.offhand;
        let crafting = p.crafting;
        let table_crafting = p.table_crafting;
        let selected = p.selected;
        *p = self.spawn();
        p.hotbar = items;
        p.hotbar_counts = counts;
        p.hotbar_damage = damage;
        p.backpack = backpack;
        p.carried = carried;
        p.offhand = offhand;
        p.crafting = crafting;
        p.table_crafting = table_crafting;
        p.selected = selected;
    }
    pub fn ray(&self, origin: [f32; 3], dir: [f32; 3], distance: f32) -> Option<(Pos, Pos)> {
        self.hit(origin, dir, distance).map(|h| {
            (
                h.block,
                (
                    h.block.0 + h.face.0,
                    h.block.1 + h.face.1,
                    h.block.2 + h.face.2,
                ),
            )
        })
    }
    pub fn hit(&self, origin: [f32; 3], dir: [f32; 3], distance: f32) -> Option<Hit> {
        self.hit_with_sources(origin, dir, distance, false)
    }
    pub fn hit_with_sources(
        &self,
        origin: [f32; 3],
        dir: [f32; 3],
        distance: f32,
        sources: bool,
    ) -> Option<Hit> {
        self.hit_with_sources_precise(
            origin.map(f64::from),
            dir.map(f64::from),
            f64::from(distance),
            sources,
        )
    }
    // Original VoxelShape.clip tests a point .001 along the full ray before
    // AABB entrance faces. Apply this inside case to fluid-cell independent
    // block shapes and eligible SOURCE_ONLY fluid shape only. The ordinary
    // exterior selection and traversal remain unchanged.
    fn hit_with_sources_precise(
        &self,
        precise_origin: [f64; 3],
        precise_dir: [f64; 3],
        precise_distance: f64,
        sources: bool,
    ) -> Option<Hit> {
        let origin = precise_origin.map(|v| v as f32);
        let dir = precise_dir.map(|v| v as f32);
        let distance = precise_distance as f32;
        let mut pos = (
            precise_origin[0].floor() as i32,
            precise_origin[1].floor() as i32,
            precise_origin[2].floor() as i32,
        );
        let origin = origin;
        let d = dir;
        let mut tmax = [0.0; 3];
        let mut delta = [0.0; 3];
        let mut step = [0; 3];
        for a in 0..3 {
            if d[a] > 0.0 {
                step[a] = 1;
                delta[a] = 1.0 / d[a];
                tmax[a] = (origin[a].floor() + 1.0 - origin[a]) * delta[a];
            } else if d[a] < 0.0 {
                step[a] = -1;
                delta[a] = -1.0 / d[a];
                tmax[a] = (origin[a] - origin[a].floor()) * delta[a];
            } else {
                delta[a] = f32::INFINITY;
                tmax[a] = f32::INFINITY;
            }
        }
        loop {
            let mut best: Option<(f32, Hit)> = None;
            let mut shapes = self.boxes(pos);
            if sources {
                if let Some((kind, 0)) = contained_fluid(self.get(pos.0, pos.1, pos.2)) {
                    let top = if contained_fluid(self.get(pos.0, pos.1 + 1, pos.2))
                        .is_some_and(|(k, _)| k == kind)
                    {
                        1.
                    } else {
                        crate::fluid::own_height(0)
                    };
                    shapes[7] = Some(([0.; 3], [1., top, 1.]));
                }
            }
            if contained_fluid(self.get(pos.0, pos.1, pos.2)).is_some() {
                let delta = precise_dir.map(|d| d * precise_distance);
                if delta.iter().map(|d| d * d).sum::<f64>() >= 1.0e-7 {
                    let probe = std::array::from_fn::<_, 3, _>(|i| {
                        precise_origin[i] + delta[i] * 0.001 - [pos.0, pos.1, pos.2][i] as f64
                    });
                    // Block/eligible-fluid occupancy is a half-open discrete source shape.
                    // If both include the probe their source hit location and face coincide.
                    if shapes.iter().flatten().any(|(a, b)| {
                        (0..3).all(|i| probe[i] >= f64::from(a[i]) && probe[i] < f64::from(b[i]))
                    }) {
                        // Original Direction enum order DOWN,UP,NORTH,SOUTH,WEST,EAST.
                        // Strict comparison retains the first equal dominant component.
                        let mut score = f64::NEG_INFINITY;
                        let mut face = (0, 1, 0);
                        for (v, f) in [
                            (-delta[1], (0, 1, 0)),
                            (delta[1], (0, -1, 0)),
                            (-delta[2], (0, 0, 1)),
                            (delta[2], (0, 0, -1)),
                            (-delta[0], (1, 0, 0)),
                            (delta[0], (-1, 0, 0)),
                        ] {
                            if v > score {
                                score = v;
                                face = f;
                            }
                        }
                        return Some(Hit {
                            block: pos,
                            face,
                            local_y: probe[1] as f32,
                        });
                    }
                }
            }
            for (a, b) in shapes.into_iter().flatten() {
                let p = [pos.0 as f32, pos.1 as f32, pos.2 as f32];
                let mut near = -f32::INFINITY;
                let mut far = f32::INFINITY;
                let mut normal = [0; 3];
                for i in 0..3 {
                    let lo = p[i] + a[i];
                    let hi = p[i] + b[i];
                    if d[i].abs() < 1e-7 {
                        if origin[i] < lo || origin[i] > hi {
                            far = -f32::INFINITY;
                            break;
                        }
                        continue;
                    }
                    let n = (lo - origin[i]) / d[i];
                    let f = (hi - origin[i]) / d[i];
                    if n.min(f) > near {
                        near = n.min(f);
                        normal = [0; 3];
                        normal[i] = if d[i] > 0. { -1 } else { 1 };
                    }
                    far = far.min(n.max(f));
                }
                if near >= 0. && near <= far && near <= distance {
                    if best.is_none_or(|(t, _)| near < t) {
                        best = Some((
                            near,
                            Hit {
                                block: pos,
                                face: (normal[0], normal[1], normal[2]),
                                local_y: origin[1] + d[1] * near - p[1],
                            },
                        ));
                    }
                }
            }
            if let Some((_, hit)) = best {
                return Some(hit);
            }
            let axis = if tmax[0] < tmax[1] && tmax[0] < tmax[2] {
                0
            } else if tmax[1] < tmax[2] {
                1
            } else {
                2
            };
            if tmax[axis] > distance {
                return None;
            }
            match axis {
                0 => pos.0 += step[0],
                1 => pos.1 += step[1],
                _ => pos.2 += step[2],
            }
            tmax[axis] += delta[axis];
        }
    }
    /// Single-item bucket interaction using source-only fluid ray for an empty bucket, solid ray for filled buckets.
    /// Stack quantities, creative infinite materials, other waterlogged containers and sound effects are not yet implemented.
    pub fn crafting_table_target(&self, p: &Player) -> Option<Pos> {
        let hit = self.hit(p.eye(), p.direction(), 4.5)?;
        (self.get(hit.block.0, hit.block.1, hit.block.2) == CRAFTING_TABLE).then_some(hit.block)
    }
    pub fn crafting_table_valid(&self, p: &Player, pos: Pos) -> bool {
        if self.get(pos.0, pos.1, pos.2) != CRAFTING_TABLE {
            return false;
        }
        let e = p.eye();
        let mut d = 0.;
        for i in 0..3 {
            let q = [pos.0, pos.1, pos.2][i] as f64;
            let x = e[i] as f64;
            let delta = (q - x).max(x - (q + 1.)).max(0.);
            d += delta * delta;
        }
        d < 8.5 * 8.5
    }
    pub fn furnace_target(&self, p: &Player) -> Option<Pos> {
        let hit = self.hit(p.eye(), p.direction(), 4.5)?;
        furnace(self.get(hit.block.0, hit.block.1, hit.block.2)).then_some(hit.block)
    }
    pub fn furnace_valid(&self, p: &Player, pos: Pos) -> bool {
        if !furnace(self.get(pos.0, pos.1, pos.2)) {
            return false;
        }
        let e = p.eye();
        let mut d = 0.;
        for i in 0..3 {
            let q = [pos.0, pos.1, pos.2][i] as f64;
            let x = e[i] as f64;
            let delta = (q - x).max(x - (q + 1.)).max(0.);
            d += delta * delta;
        }
        d < 8.5 * 8.5
    }
    pub fn activate_redstone(&mut self, p: Pos) -> bool {
        let b = self.get(p.0, p.1, p.2);
        match b {
            REDSTONE_ORE => self.set(p, REDSTONE_ORE_LIT),
            DEEPSLATE_REDSTONE_ORE => self.set(p, DEEPSLATE_REDSTONE_ORE_LIT),
            _ => false,
        }
    }
    pub fn redstone_step(&mut self, p: &Player) -> bool {
        if !p.grounded || p.pose == PlayerPose::Crouching {
            return false;
        }
        let pos = p.physical_position();
        self.activate_redstone((
            pos[0].floor() as i32,
            (pos[1] - 0.2).floor() as i32,
            pos[2].floor() as i32,
        ))
    }
    pub fn interact_item(&mut self, p: &mut Player, place: bool) -> bool {
        let item = p.hotbar[p.selected];
        if !place {
            return self.interact(p, false);
        }
        let mut lit_changed = false;
        if p.pose != PlayerPose::Crouching || item == AIR {
            if let Some(h) = self.hit(p.eye(), p.direction(), 4.5) {
                let b = self.get(h.block.0, h.block.1, h.block.2);
                if let Some(next) =
                    crate::cave_vines::decode(b).and_then(crate::cave_vines::harvest)
                {
                    if self.set(h.block, crate::cave_vines::encode(next)) {
                        self.spawn_drop(h.block, ItemStack::new(crate::cave_vines::BERRY_ITEM, 1));
                        return true;
                    }
                }
            }
        }
        if item == crate::cave_vines::BERRY_ITEM {
            let stack = p.inventory_stack(27 + p.selected);
            if stack.count == 0 {
                return false;
            }
            if let Some(h) = self.hit(p.eye(), p.direction(), 4.5) {
                if self.place_cave_vine(h.block, h.face) {
                    p.set_inventory_stack(27 + p.selected, stack.with_count(stack.count - 1));
                    return true;
                }
            }
            return false;
        }
        if p.pose != PlayerPose::Crouching || item == AIR {
            if let Some(h) = self.hit(p.eye(), p.direction(), 4.5) {
                if redstone_state(self.get(h.block.0, h.block.1, h.block.2)) {
                    lit_changed = self.activate_redstone(h.block);
                    // Source useItemOn returns SUCCESS for non-BlockItem; valid block
                    // placement passes through to normal right-click placement.
                    if item == AIR
                        || item >= 200
                            && item != crate::pale_carpet::START
                            && !crate::moss_veg::is_vegetation(item)
                            && !crate::moss::is_moss(item)
                            && !crate::forest_flower::item(item)
                            && !matches!(
                                item,
                                crate::birch_tree::LOG_Y
                                    | crate::birch_tree::LEAF_END
                                    | crate::birch_tree::SAPLING_ITEM
                                    | crate::spruce_tree::LOG_Y
                                    | crate::spruce_tree::LEAF_END
                                    | crate::azalea_leaf::END
                                    | crate::azalea_leaf::FLOWER_END
                                    | crate::spruce_tree::SAPLING_ITEM
                                    | crate::acacia_tree::LOG_Y
                                    | crate::acacia_tree::LEAF_END
                                    | crate::acacia_tree::SAPLING_ITEM
                                    | crate::jungle_tree::LOG_Y
                                    | crate::jungle_tree::LEAF_END
                                    | crate::jungle_tree::SAPLING_ITEM
                                    | crate::cocoa::BEANS
                                    | OAK_SAPLING_ITEM
                                    | ICE_CRYSTAL_ITEM
                                    | crate::lichen::LICHEN_ITEM
                                    | crate::dripstone::ITEM
                                    | crate::pointed::ITEM
                                    | crate::ice_block::ITEM
                                    | crate::cracking_ice::BRITTLE_ITEM
                                    | crate::tall_grass::ITEM
                                    | crate::fern::FERN_ITEM
                                    | crate::fern::ITEM
                                    | crate::decorators::VINE_ITEM
                                    | crate::decorators::BROWN_ITEM
                                    | crate::decorators::RED_ITEM
                                    | crate::oak_sapling::POPPY_ITEM
                            )
                    {
                        return true;
                    }
                }
            }
        }
        if matches!(item, WOODEN_HOE | WHEAT_SEEDS) {
            let stack = p.inventory_stack(27 + p.selected);
            if stack.id == AIR {
                return false;
            }
            let Some(h) = self.hit(p.eye(), p.direction(), 4.5) else {
                return false;
            };
            let b = self.get(h.block.0, h.block.1, h.block.2);
            let above = (h.block.0, h.block.1 + 1, h.block.2);
            let a = self.get(above.0, above.1, above.2);
            if item == WOODEN_HOE {
                if !crate::farm::can_till(b, a, h.face.1) {
                    return false;
                }
                if !self.set(h.block, if b == 130 { DIRT } else { FARMLAND_START }) {
                    return false;
                }
                p.set_inventory_stack(27 + p.selected, crate::tool::after_mining(stack, 1.));
                return true;
            }
            let target =
                if b == SHORT_GRASS && farmland(self.get(h.block.0, h.block.1 - 1, h.block.2)) {
                    h.block
                } else {
                    if !crate::farm::can_plant(b, a, h.face.1) {
                        return false;
                    }
                    above
                };
            if !self.set(target, WHEAT_START) {
                return false;
            }
            p.set_inventory_stack(27 + p.selected, stack.with_count(stack.count - 1));
            return true;
        }
        if item == SNOWBALL {
            if p.hotbar_counts[p.selected] == 0 {
                return false;
            }
            let stack = p.inventory_stack(27 + p.selected);
            self.snowballs.push(crate::snowball::spawn_from_player(
                p,
                crate::snowball::unique_seed(),
            ));
            p.set_inventory_stack(27 + p.selected, stack.with_count(stack.count - 1));
            return true;
        }
        if item == crate::lichen_interactions::BONE_MEAL {
            let stack = p.inventory_stack(27 + p.selected);
            if stack.id == AIR || stack.count == 0 {
                return false;
            }
            let Some(h) = self.hit(p.eye(), p.direction(), 4.5) else {
                return false;
            };
            let target = self.get(h.block.0, h.block.1, h.block.2);
            if let Some(state) = crate::cocoa::Cocoa::decode(target) {
                let Some(next) = state.meal() else {
                    return false;
                };
                if !self.set(h.block, next.encode()) {
                    return false;
                }
            } else if crate::dry_vegetation::is(target) {
                if !crate::dry_vegetation::fertilize(self, h.block) {
                    return false;
                }
            } else if crate::forest_flower::is_tall(target) {
                if !crate::forest_flower::bonemeal(self, h.block, target) {
                    return false;
                }
            } else if sapling(target) {
                if !self.fertilize_oak_sapling(h.block) {
                    return false;
                }
            } else if crate::azalea_tree::is_bush(target) {
                if !crate::azalea_tree::fertilize(self, h.block) {
                    return false;
                }
            } else if crate::dripleaf_runtime::is(target) {
                if !crate::dripleaf_runtime::fertilize(self, h.block) {
                    return false;
                }
            } else if target == crate::hanging_roots::DIRT {
                if !crate::hanging_roots::fertilize(self, h.block) {
                    return false;
                }
            } else if crate::moss::is_moss(target) {
                if !crate::moss_feature::fertilize(self, h.block) {
                    return false;
                }
            } else if crate::cave_vines::decode(target).is_some() {
                let Some(next) =
                    crate::cave_vines::decode(target).and_then(crate::cave_vines::bonemeal)
                else {
                    return false;
                };
                if !self.set(h.block, crate::cave_vines::encode(next)) {
                    return false;
                }
            } else if crate::pale_carpet::decode(target).is_some() {
                if !crate::pale_carpet::fertilize(self, h.block) {
                    return false;
                }
            } else if !crate::lichen_interactions::fertilize(
                self,
                h.block,
                crate::snowball::unique_seed(),
            ) {
                return false;
            }
            p.set_inventory_stack(27 + p.selected, stack.with_count(stack.count - 1));
            return true;
        }
        if item == crate::cracking_ice::BRITTLE_ITEM {
            let Some(h) = self.hit(p.eye(), p.direction(), 5.) else {
                return lit_changed;
            };
            return crate::cracking_ice::place_brittle_survival(self, p, h.block, h.face)
                || lit_changed;
        }
        if !bucket_item(item) {
            if p.hotbar_counts[p.selected] == 0 {
                return false;
            }
            if !self.interact(p, true) {
                return lit_changed;
            }
            let count = crate::mining::consume_placement(p.hotbar_counts[p.selected], true);
            p.set_inventory_stack(27 + p.selected, ItemStack::new(item, count));
            return true;
        }
        // Original Item.getPlayerPOVHitResult uses a double-precision eye;
        // preserve the source surface and +/-1e-5 boundary distinction.
        let mut eye = p.physical_position();
        eye[1] += f64::from(p.camera_eye_override.unwrap_or(p.pose.eye()));
        let Some(h) =
            self.hit_with_sources_precise(eye, p.direction().map(f64::from), 4.5, item == BUCKET)
        else {
            return false;
        };
        if item == BUCKET {
            let b = self.get(h.block.0, h.block.1, h.block.2);
            if b != POWDER_SNOW {
                let e = crate::manual_bucket::eligibility(crate::fluid_runtime::runtime_block(
                    self, h.block, b,
                ));
                if !e.pickup || !e.source {
                    return false;
                }
            }
            let Some(filled) = crate::fluid::bucket_pickup(b) else {
                return false;
            };
            let destination = p.filled_bucket_destination();
            if self.set(
                h.block,
                if crate::wet_fence_stairs::is_wet(b) {
                    crate::wet_fence_stairs::with_water(b, false).unwrap()
                } else if wet_slab(b) {
                    dry_slab(b)
                } else if let Some((face, true)) = crystal_state(b) {
                    crystal_id(face, false)
                } else if let Some(l) = crate::lichen::profile(b) {
                    crate::lichen_interactions::pickup_water(
                        b,
                        crate::lichen_interactions::support_all(self, h.block, l.mask),
                    )
                    .unwrap_or(b)
                } else if let Some(s) = crate::pointed::profile(b) {
                    crate::pointed::pickup_water(b, crate::pointed::supported(self, h.block, s.up))
                        .unwrap_or(b)
                } else if crate::dripleaf_runtime::is(b) {
                    crate::dripleaf_runtime::with_water(b, false).unwrap()
                } else if crate::hanging_roots::is_root(b) {
                    crate::hanging_roots::DRY
                } else if crate::oak_leaves::is_leaf(b) {
                    crate::oak_leaves::with_water(b, false).unwrap()
                } else {
                    AIR
                },
            ) {
                if let Some(destination) = destination {
                    p.exchange_bucket(filled, destination)
                } else {
                    let before = p.inventory_stack(27 + p.selected);
                    debug_assert!(before.count > 1);
                    p.set_inventory_stack(27 + p.selected, before.with_count(before.count - 1));
                    self.throw_stack(p, ItemStack::new(filled, 1));
                }
                return true;
            }
            return false;
        }
        let adjacent = (
            h.block.0 + h.face.0,
            h.block.1 + h.face.1,
            h.block.2 + h.face.2,
        );
        if item == POWDER_SNOW_BUCKET {
            let old = self.get(adjacent.0, adjacent.1, adjacent.2);
            let Some(target) = crate::fluid::bucket_empty(item, old, false) else {
                return false;
            };
            if target == old || self.set(adjacent, target) {
                p.set_inventory_stack(27 + p.selected, ItemStack::new(BUCKET, 1));
                return true;
            }
            return false;
        }
        let kind = if item == WATER_BUCKET {
            crate::fluid::FluidKind::Water
        } else if item == LAVA_BUCKET {
            crate::fluid::FluidKind::Lava
        } else {
            return false;
        };
        let clicked = crate::fluid_runtime::runtime_block(
            self,
            h.block,
            self.get(h.block.0, h.block.1, h.block.2),
        );
        let selected = if kind == crate::fluid::FluidKind::Water
            && crate::manual_bucket::eligibility(clicked).container
            && p.pose != PlayerPose::Crouching
        {
            h.block
        } else {
            adjacent
        };
        if self.empty_liquid_bucket(selected, kind)
            || (selected != adjacent && self.empty_liquid_bucket(adjacent, kind))
        {
            p.set_inventory_stack(27 + p.selected, ItemStack::new(BUCKET, 1));
            true
        } else {
            false
        }
    }
    fn empty_liquid_bucket(&mut self, q: Pos, kind: crate::fluid::FluidKind) -> bool {
        if q.1 < self.min_y() + 1 || q.1 >= self.max_y() {
            return false;
        }
        let old = self.get(q.0, q.1, q.2);
        let state = crate::fluid_runtime::runtime_block(self, q, old);
        let rule = crate::manual_bucket::eligibility(state);
        if kind == crate::fluid::FluidKind::Water && rule.can_fill(kind) {
            let Some(target) = state.with_source_water() else {
                return false;
            };
            if target != old && self.set_with_fluid_schedule(q, target, false) {
                self.schedule_fluid(q, kind);
            }
            return true;
        }
        if !rule.air && !rule.can_replace(kind) {
            return false;
        }
        if !rule.air && !rule.liquid {
            self.fluid_destroy_loot(q, old);
            let intermediate = contained_fluid(old).map_or(AIR, |(k, l)| fluid_id(k, l));
            if self.get(q.0, q.1, q.2) != intermediate {
                self.set(q, intermediate);
            }
            // Original FallingBlock.updateShape schedules a two-tick check even
            // when the newly notified sand/gravel support is presently stable.
            for (dx, dy, dz) in [
                (-1, 0, 0),
                (1, 0, 0),
                (0, 0, -1),
                (0, 0, 1),
                (0, -1, 0),
                (0, 1, 0),
            ] {
                let p = (q.0 + dx, q.1 + dy, q.2 + dz);
                let b = self.get(p.0, p.1, p.2);
                if crate::falling::gravity_block(b) {
                    self.falling.schedule(p, b);
                }
            }
        }
        let target = fluid_id(kind, 0);
        self.set(q, target) || rule.source
    }
    pub fn interact(&mut self, p: &Player, place: bool) -> bool {
        let Some(h) = self.hit(p.eye(), p.direction(), 5.) else {
            return false;
        };
        if !place {
            let target = self.get(h.block.0, h.block.1, h.block.2);
            if crate::forest_flower::is_flower(target) {
                return crate::forest_flower::creative_remove(self, h.block, target);
            }
            return self.set(
                h.block,
                if crate::wet_fence_stairs::is_wet(target)
                    || wet_slab(self.get(h.block.0, h.block.1, h.block.2))
                    || crystal_state(self.get(h.block.0, h.block.1, h.block.2))
                        .is_some_and(|(_, wet)| wet)
                    || crate::lichen::profile(self.get(h.block.0, h.block.1, h.block.2))
                        .is_some_and(|p| p.wet)
                    || crate::pointed::profile(self.get(h.block.0, h.block.1, h.block.2))
                        .is_some_and(|p| p.wet)
                    || crate::oak_leaves::profile(self.get(h.block.0, h.block.1, h.block.2))
                        .is_some_and(|p| p.wet)
                    || crate::hanging_roots::wet(self.get(h.block.0, h.block.1, h.block.2))
                    || crate::dripleaf_runtime::wet(self.get(h.block.0, h.block.1, h.block.2))
                {
                    WATER_START
                } else {
                    AIR
                },
            );
        }
        let held = p.hotbar[p.selected];
        if held == FENCE || held == STAIR_START {
            return self.place_fence_stair(p, h, held);
        }
        if held == crate::cocoa::BEANS {
            return crate::cocoa::place(self, p, h.block, h.face);
        }
        if crate::dry_vegetation::block(held).is_some() {
            return crate::dry_vegetation::place(self, h.block, h.face, held);
        }
        if held == crate::cactus::ITEM || held == crate::cactus::FLOWER_ITEM {
            return crate::cactus::place(self, p, h.block, h.face, held);
        }
        if held == crate::sugar_cane::ITEM {
            return crate::sugar_cane::place(self, h.block, h.face);
        }
        if held == crate::small_dripleaf::ITEM || held == crate::big_dripleaf::ITEM {
            return crate::dripleaf_runtime::place(
                self,
                p,
                h.block,
                h.face,
                held == crate::small_dripleaf::ITEM,
            );
        }
        if held == crate::hanging_roots::ITEM {
            return crate::hanging_roots::place(self, h.block, h.face);
        }
        if held == crate::spore_blossom::ITEM {
            return crate::spore_blossom::place(self, h.block, h.face);
        }
        if held == crate::cave_vines::BERRY_ITEM {
            return self.place_cave_vine(h.block, h.face);
        }
        if held == AIR
            || bucket_item(held)
            || food_item(held)
            || held == STICK
            || tool_item(held)
            || held == SNOWBALL
            || held == crate::lichen_interactions::BONE_MEAL
        {
            return false;
        }
        if held == crate::pale_carpet::START {
            return crate::pale_carpet::place(self, p, h.block, h.face);
        }
        if crate::moss_veg::is_vegetation(held) {
            return crate::moss_veg::place(self, p, h.block, h.face, held);
        }
        if crate::forest_flower::item(held) {
            return crate::forest_flower::place(self, h.block, h.face, held);
        }
        if crate::decorators::item(held) {
            return crate::decorators::place(self, p, h.block, h.face, held);
        }
        if held == LEAVES
            || held == crate::birch_tree::LEAF_END
            || held == crate::spruce_tree::LEAF_END
            || held == crate::acacia_tree::LEAF_END
            || held == crate::jungle_tree::LEAF_END
            || held == crate::azalea_leaf::END
            || held == crate::azalea_leaf::FLOWER_END
        {
            return crate::oak_leaves::place_species(self, h.block, h.face, held);
        }
        if held == crate::cracking_ice::BRITTLE_ITEM {
            return crate::cracking_ice::place_brittle(self, p, h.block, h.face);
        }
        if held == crate::ice_block::ITEM {
            return crate::ice_block::place(self, p, h.block, h.face);
        }
        if held == crate::tall_grass::ITEM {
            return crate::tall_grass::place(self, h.block, h.face);
        }
        if held == crate::fern::ITEM {
            return crate::fern::place(self, h.block, h.face);
        }
        if held == crate::fern::FERN_ITEM {
            return crate::fern::place_small(self, h.block, h.face);
        }
        if held == crate::dripstone::ITEM {
            return crate::dripstone::place(self, p, h.block, h.face);
        }
        if held == crate::pointed::ITEM {
            return crate::pointed::place(self, p, h.block, h.face);
        }
        if held == crate::lichen::LICHEN_ITEM {
            return crate::lichen::place(self, p, h.block, h.face);
        }
        if matches!(held, SNOW_START | ICE_CRYSTAL_ITEM) {
            let candidate = crate::ice_placement::placement(self, h.block, h.face, held);
            if !candidate.can_place {
                return false;
            }
            if let Some(target) = candidate.block {
                let before = self.get(candidate.p.0, candidate.p.1, candidate.p.2);
                if !self.set(candidate.p, target) {
                    return false;
                }
                if !crate::collision::pose_fits(self, p.physical_position(), p.pose) {
                    self.set(candidate.p, before);
                    return false;
                }
                return true;
            }
            return false;
        }
        let current = self.get(h.block.0, h.block.1, h.block.2);
        let mut neighbor = (
            h.block.0 + h.face.0,
            h.block.1 + h.face.1,
            h.block.2 + h.face.2,
        );
        let mut target = if held == crate::jungle_tree::SAPLING_ITEM {
            crate::jungle_tree::SAPLING_0
        } else if held == crate::acacia_tree::SAPLING_ITEM {
            crate::acacia_tree::SAPLING_0
        } else if held == crate::spruce_tree::SAPLING_ITEM {
            crate::spruce_tree::SAPLING_0
        } else if held == crate::birch_tree::SAPLING_ITEM {
            crate::birch_tree::SAPLING_0
        } else if held == crate::oak_sapling::POPPY_ITEM {
            crate::oak_sapling::POPPY
        } else if held == OAK_SAPLING_ITEM {
            SAPLING_STAGE0
        } else {
            held
        };
        if snow_layer(current) == Some(1) || crate::dry_vegetation::is(current) {
            neighbor = h.block;
        }
        if held == SLAB_BOTTOM {
            let side = h.face.1 == 0;
            let merge = (dry_slab(current) == SLAB_BOTTOM
                && (h.face.1 == 1 || side && h.local_y > 0.5))
                || (dry_slab(current) == SLAB_TOP && (h.face.1 == -1 || side && h.local_y <= 0.5));
            if merge {
                neighbor = h.block;
                target = SLAB_DOUBLE;
            } else {
                let existing = self.get(neighbor.0, neighbor.1, neighbor.2);
                if slab_shape(existing) != 0 {
                    target = SLAB_DOUBLE;
                } else if h.face.1 == -1 || side && h.local_y > 0.5 {
                    target = SLAB_TOP;
                }
            }
        }
        if let Some((base, _, _)) = crate::jungle_tree::log_variant(held) {
            target = base
                + if h.face.0 != 0 {
                    0
                } else if h.face.2 != 0 {
                    2
                } else {
                    1
                };
        }
        if held == crate::acacia_tree::LOG_Y {
            target = if h.face.0 != 0 {
                crate::acacia_tree::LOG_X
            } else if h.face.2 != 0 {
                crate::acacia_tree::LOG_Z
            } else {
                crate::acacia_tree::LOG_Y
            };
        }
        if held == crate::spruce_tree::LOG_Y {
            target = if h.face.0 != 0 {
                crate::spruce_tree::LOG_X
            } else if h.face.2 != 0 {
                crate::spruce_tree::LOG_Z
            } else {
                crate::spruce_tree::LOG_Y
            };
        }
        if held == crate::birch_tree::LOG_Y {
            target = if h.face.0 != 0 {
                crate::birch_tree::LOG_X
            } else if h.face.2 != 0 {
                crate::birch_tree::LOG_Z
            } else {
                crate::birch_tree::LOG_Y
            };
        }
        if held == LOG {
            target = if h.face.0 != 0 {
                LOG_X
            } else if h.face.2 != 0 {
                LOG_Z
            } else {
                LOG
            };
        }
        if held == FURNACE_START {
            let f = ((p.yaw.rem_euclid(360.) / 90. + 0.5).floor() as usize + 2) % 4;
            target = furnace_id(f, false);
        }
        if held == STAIR_START {
            let facing = ((p.yaw.rem_euclid(360.) / 90. + 0.5).floor() as usize) % 4;
            target = stair_id(facing, h.face.1 == -1 || h.face.1 == 0 && h.local_y > 0.5);
        }
        if plant(target)
            && !(if target == SHORT_GRASS {
                crate::grass_gen::supports_short_grass(self.get(
                    neighbor.0,
                    neighbor.1 - 1,
                    neighbor.2,
                ))
            } else {
                sapling_soil(self.get(neighbor.0, neighbor.1 - 1, neighbor.2))
            })
        {
            return false;
        }
        let before = self.get(neighbor.0, neighbor.1, neighbor.2);
        if let Some(wet) = crate::wet_fence_stairs::with_water(target, before == WATER_START) {
            target = wet;
        }
        if held == SLAB_BOTTOM && fluid_state(before).is_some() {
            if before == WATER_START {
                target = if target == SLAB_BOTTOM {
                    SLAB_WET_BOTTOM
                } else {
                    SLAB_WET_TOP
                };
            }
        }
        if before != AIR
            && !crate::dry_vegetation::is(before)
            && snow_layer(before) != Some(1)
            && !(fluid_state(before).is_some()
                && bounds(target) == Some(([0.; 3], [1.; 3]))
                && !plant(target)
                && target != FENCE
                && stair_state(target).is_none())
            && !(held == SLAB_BOTTOM && fluid_state(before).is_some())
            && !(crate::wet_fence_stairs::with_water(target, false).is_some()
                && fluid_state(before).is_some())
            && !(target == SLAB_DOUBLE && (slab_shape(before) != 0))
        {
            return false;
        }
        // Original BlockItem.canPlace rejects an obstructed placement before
        // placeBlock/Level.setBlock (flags11): do not transiently power and
        // reset adjacent tilted dripleaf, consume sound RNG, or notify ticks.
        // Narrow verified full redstone and ordinary stone routes; no broad placement change.
        if (target == crate::redstone_power::BLOCK || target == STONE)
            && !crate::collision::full_block_placement_unobstructed(
                p.physical_position(),
                p.pose,
                neighbor,
            )
        {
            return false;
        }
        if !self.set(
            neighbor,
            crate::snowy::state(target, self.get(neighbor.0, neighbor.1 + 1, neighbor.2)),
        ) {
            return false;
        }
        if !crate::collision::pose_fits(self, p.physical_position(), p.pose) {
            self.set(neighbor, before);
            return false;
        }
        true
    }
    fn place_fence_stair(&mut self, p: &Player, h: Hit, held: NativeId) -> bool {
        let clicked = self.get(h.block.0, h.block.1, h.block.2);
        let q = if snow_layer(clicked) == Some(1) {
            h.block
        } else {
            (
                h.block.0 + h.face.0,
                h.block.1 + h.face.1,
                h.block.2 + h.face.2,
            )
        };
        let old = self.get(q.0, q.1, q.2);
        if old != AIR && snow_layer(old) != Some(1) && fluid_state(old).is_none() {
            return false;
        }
        let desired = if held == FENCE {
            FENCE
        } else {
            let f = ((p.yaw.rem_euclid(360.) / 90. + 0.5).floor() as usize) % 4;
            stair_id(f, h.face.1 == -1 || h.face.1 == 0 && h.local_y > 0.5)
        };
        let target = crate::wet_fence_stairs::with_water(desired, old == WATER_START).unwrap();
        let mut shapes = self
            .collision_boxes_query(q, |v| {
                if v == q {
                    target
                } else {
                    self.get(v.0, v.1, v.2)
                }
            })
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        if crate::wet_fence_stairs::is_fence(target) {
            for shape in &mut shapes {
                shape.1[1] = 1.5;
            }
        }
        if !crate::collision::placement_shapes_unobstructed(
            p.physical_position(),
            p.pose,
            q,
            &shapes,
        ) {
            return false;
        }
        // Source BlockItem placement into pre-existing pure source has no own
        // water tick unless a separate neighbor callback schedules one.
        self.set_with_fluid_schedule(q, target, false)
    }
    pub fn spawn_drop(&mut self, pos: Pos, stack: ItemStack) {
        self.drop_sequence = self.drop_sequence.wrapping_add(1);
        let mut entity = crate::drops::spawn_block(pos, stack, self.drop_sequence, self.seed);
        if matches!(
            stack.id,
            crate::sugar_cane::ITEM | crate::cactus::ITEM | crate::cactus::FLOWER_ITEM
        ) {
            // Original Block.popResource consumes Level.random three nextDouble
            // calls in XYZ order. ItemEntity has a separate RNG; existing
            // independent constructor seed remains Native-specific.
            let offset =
                |rng: &mut crate::weather::LegacyWeatherRng| rng.next_double() * 0.5 - 0.25;
            let x = pos.0 as f64 + 0.5 + offset(&mut self.weather_rng);
            let y = pos.1 as f64 + 0.5 + offset(&mut self.weather_rng) - 0.125;
            let z = pos.2 as f64 + 0.5 + offset(&mut self.weather_rng);
            entity.body.pos = [x, y, z];
            // Match original per-entity LegacyRandomSource draw order, using
            // Native's distinct deterministic seed policy (not source entropy).
            use crate::ore_feature::OreRandom;
            let mut random = crate::farm::FarmRandom::new(
                self.seed ^ self.drop_sequence.wrapping_mul(0x9e3779b97f4a7c15),
            );
            entity.bob = random.next_float() * std::f32::consts::PI * 2.0;
            let _source_yaw = random.next_float() * 360.0;
            entity.body.velocity = [
                random.next_double() * 0.2 - 0.1,
                0.2,
                random.next_double() * 0.2 - 0.1,
            ];
            entity.body.escape_random = random;
        }
        self.drops.push(entity);
    }
    pub(crate) fn spawn_dry_source_drop(&mut self, pos: Pos, stack: ItemStack) {
        let offset = |rng: &mut crate::weather::LegacyWeatherRng| rng.next_double() * 0.5 - 0.25;
        let x = pos.0 as f64 + 0.5 + offset(&mut self.weather_rng);
        let y = pos.1 as f64 + 0.5 + offset(&mut self.weather_rng) - 0.125;
        let z = pos.2 as f64 + 0.5 + offset(&mut self.weather_rng);
        if stack.id == AIR || stack.count == 0 {
            return;
        }
        self.drop_sequence = self.drop_sequence.wrapping_add(1);
        let mut entity = crate::drops::spawn_block(pos, stack, self.drop_sequence, self.seed);
        entity.body.pos = [x, y, z];
        // Match original per-entity LegacyRandomSource draw order, using
        // Native's distinct deterministic seed policy (not source entropy).
        use crate::ore_feature::OreRandom;
        let mut random = crate::farm::FarmRandom::new(
            self.seed ^ self.drop_sequence.wrapping_mul(0x9e3779b97f4a7c15),
        );
        entity.bob = random.next_float() * std::f32::consts::PI * 2.0;
        let _source_yaw = random.next_float() * 360.0;
        entity.body.velocity = [
            random.next_double() * 0.2 - 0.1,
            0.2,
            random.next_double() * 0.2 - 0.1,
        ];
        entity.body.escape_random = random;
        self.drops.push(entity);
    }
    fn spawn_falling_drop(&mut self, b: crate::falling::Body) {
        self.drop_sequence = self.drop_sequence.wrapping_add(1);
        let mut item = crate::drops::spawn_block(
            (b.x, b.y.floor() as i32, b.z),
            ItemStack::new(
                if crate::pointed::profile(b.b).is_some() {
                    crate::pointed::ITEM
                } else {
                    b.b
                },
                1,
            ),
            self.drop_sequence,
            self.seed,
        );
        item.body.pos = crate::falling::drop_position(b);
        self.drops.push(item);
    }
    pub fn wheat_loot(&mut self, b: NativeId) -> Vec<ItemStack> {
        if b != WHEAT_END {
            return vec![ItemStack::new(WHEAT_SEEDS, 1)];
        }
        let seed = self.seed;
        let rng = self.random_loot.entry(WHEAT_END).or_insert_with(|| {
            crate::worldgen::Xoroshiro::keyed_sequence(seed, "minecraft:blocks/wheat")
        });
        crate::farm::wheat_roll(b, rng)
    }
    pub fn leaf_loot_for(&mut self, b: NativeId) -> Vec<ItemStack> {
        if let Some(flower) = crate::azalea_leaf::species(b) {
            let key = if flower {
                crate::azalea_leaf::FLOWER_END
            } else {
                crate::azalea_leaf::END
            };
            let seed = self.seed;
            let sequence = if flower {
                "minecraft:blocks/flowering_azalea_leaves"
            } else {
                "minecraft:blocks/azalea_leaves"
            };
            let rng = self
                .random_loot
                .entry(key)
                .or_insert_with(|| crate::worldgen::Xoroshiro::keyed_sequence(seed, sequence));
            return crate::azalea_leaf::loot_roll(flower, rng);
        }

        if crate::jungle_tree::profile(b).is_some() {
            let seed = self.seed;
            let rng = self
                .random_loot
                .entry(crate::jungle_tree::LEAF_END)
                .or_insert_with(|| {
                    crate::worldgen::Xoroshiro::keyed_sequence(
                        seed,
                        "minecraft:blocks/jungle_leaves",
                    )
                });
            return crate::jungle_tree::loot_roll(rng);
        }
        if crate::acacia_tree::profile(b).is_some() {
            let seed = self.seed;
            let rng = self
                .random_loot
                .entry(crate::acacia_tree::LEAF_END)
                .or_insert_with(|| {
                    crate::worldgen::Xoroshiro::keyed_sequence(
                        seed,
                        "minecraft:blocks/acacia_leaves",
                    )
                });
            return crate::acacia_tree::loot_roll(rng);
        }
        if crate::spruce_tree::leaf_profile(b).is_some() {
            let seed = self.seed;
            let rng = self
                .random_loot
                .entry(crate::spruce_tree::LEAF_END)
                .or_insert_with(|| {
                    crate::worldgen::Xoroshiro::keyed_sequence(
                        seed,
                        "minecraft:blocks/spruce_leaves",
                    )
                });
            return crate::spruce_tree::loot_roll(rng);
        }
        if crate::birch_tree::leaf_profile(b).is_some() {
            let seed = self.seed;
            let rng = self
                .random_loot
                .entry(crate::birch_tree::LEAF_END)
                .or_insert_with(|| {
                    crate::worldgen::Xoroshiro::keyed_sequence(
                        seed,
                        "minecraft:blocks/birch_leaves",
                    )
                });
            return crate::birch_tree::loot_roll(rng);
        }
        self.leaf_loot()
    }
    pub fn leaf_loot(&mut self) -> Vec<ItemStack> {
        let seed = self.seed;
        let rng = self.random_loot.entry(LEAVES).or_insert_with(|| {
            crate::worldgen::Xoroshiro::keyed_sequence(seed, "minecraft:blocks/oak_leaves")
        });
        crate::mining::leaf_roll(rng)
    }
    pub fn random_loot(&mut self, b: NativeId) -> ItemStack {
        let b = if crate::tall_grass::is_tall(b) {
            crate::tall_grass::LOWER
        } else if crate::fern::is_large(b) {
            crate::fern::LOWER
        } else {
            redstone_unlit(b)
        };
        let seed = self.seed;
        let name = crate::mining::random_key(b).expect("unsupported loot");
        let rng = self
            .random_loot
            .entry(b)
            .or_insert_with(|| crate::worldgen::Xoroshiro::keyed_sequence(seed, name));
        crate::mining::random_roll(b, rng)
    }
    pub fn next_copper(&mut self) -> u8 {
        let rng = self.copper_rng.get_or_insert_with(|| {
            crate::worldgen::Xoroshiro::keyed_sequence(self.seed, "minecraft:blocks/copper_ore")
        });
        (rng.next_int(4) + 2) as u8
    }
    pub fn drop_selected(&mut self, p: &mut Player, all: bool) -> bool {
        let slot = 27 + p.selected;
        let selected = p.inventory_stack(slot);
        if p.health <= 0. || selected.id == AIR || !crate::drops::supported_item(selected.id) {
            return false;
        }
        let count = if all { selected.count } else { 1 };
        let stack = selected.with_count(count);
        self.throw_stack(p, stack);
        p.set_inventory_stack(slot, selected.with_count(selected.count - count));
        true
    }
    pub fn throw_stack(&mut self, p: &Player, stack: ItemStack) {
        if stack.id == AIR {
            return;
        }
        self.drop_sequence = self.drop_sequence.wrapping_add(1);
        let [x, y, z] = p.physical_position();
        let mut drop = crate::drops::spawn_block(
            (x.floor() as i32, y.floor() as i32, z.floor() as i32),
            stack,
            self.drop_sequence,
            self.seed,
        );
        drop.body.pos = [x, y + p.pose.eye() as f64 - 0.30000001192092896, z];
        drop.body.velocity =
            crate::flat::throw_velocity(p.yaw, p.pitch, self.seed.wrapping_add(self.drop_sequence));
        drop.body.delay = 40;
        self.drops.push(drop);
    }
    /// Source section random-tick selection, restricted to loaded sections containing native crops/farmland.
    pub fn advance_furnaces(&mut self, recipes: &crate::furnace::Recipes) {
        let mut states = std::mem::take(&mut self.furnaces);
        for (&p, f) in &mut states {
            if !self.chunks.contains_key(&Self::key(p.0, p.2)) {
                continue;
            }
            let b = self.get(p.0, p.1, p.2);
            if !furnace(b) {
                continue;
            }
            f.tick(recipes);
            let next = furnace_id(((b - FURNACE_START) / 2) as usize, f.lit > 0);
            if next != b {
                self.set(p, next);
            }
        }
        self.furnaces = states;
    }
    pub fn has_cracking_ice_pending(&self) -> bool {
        self.leaf_queue.has_kind(crate::cracking_ice::FROSTED)
            || self.leaf_queue.has_kind(crate::cracking_ice::BRITTLE)
    }
    pub fn advance_leaf_tick(&mut self) {
        self.advance_leaf_tick_with_light(None)
            .expect("Original frost scheduled light context")
    }
    pub fn advance_leaf_tick_with_light(
        &mut self,
        light: Option<&crate::lightblocks::LocalBlockLight>,
    ) -> Result<(), String> {
        if self.leaf_queue.is_empty() {
            return Ok(());
        }
        let mut brightness = BTreeMap::new();
        let due = self
            .leaf_queue
            .next_due_kind_positions(crate::cracking_ice::FROSTED);
        let mut dark = None;
        for p in due {
            if !self.chunks.contains_key(&Self::key(p.0, p.2)) {
                continue;
            }
            if crate::cracking_ice::kind(self.get(p.0, p.1, p.2))
                != Some(crate::cracking_ice::FROSTED)
            {
                brightness.insert(p, 0);
                continue;
            }
            let sampler = light.ok_or("Original source frost scheduled raw brightness missing")?;
            let d = if let Some(d) = dark {
                d
            } else {
                let (rain, thunder) = self.weather.sample(1.);
                let v = crate::environment::installed_gameplay_sky()?.darken(
                    0,
                    self.gameplay_light_tick.unwrap_or(self.clock.total),
                    rain,
                    thunder,
                )?;
                dark = Some(v);
                v
            };
            // Preserve due sequence on incomplete native light halo, do not guess
            // brightness or consume source RNG on a deferred callback.
            if let Some(raw) = sampler.raw_brightness(self, p, d)? {
                brightness.insert(p, raw);
            }
        }
        let ready = self.leaf_queue.begin_tick_species_if(|p, k| {
            self.chunks.contains_key(&Self::key(p.0, p.2))
                && (k != crate::cracking_ice::FROSTED || brightness.contains_key(&p))
        });
        for (p, kind) in ready {
            let b = self.get(p.0, p.1, p.2);
            if kind == crate::cracking_ice::FROSTED {
                crate::cracking_ice::scheduled_frost(self, p, brightness[&p]);
                continue;
            }
            if kind == crate::cracking_ice::BRITTLE {
                continue;
            }
            if kind == crate::cactus::START {
                crate::cactus::scheduled(self, p);
                continue;
            }
            if kind == crate::sugar_cane::START {
                crate::sugar_cane::scheduled(self, p);
                continue;
            }
            if kind == crate::big_dripleaf::STEM || kind == crate::big_dripleaf::HEAD {
                crate::dripleaf_runtime::tick(self, p, kind);
                continue;
            }
            if crate::cave_vines::kind(b) == Some(kind) {
                if !crate::cave_vines::support(self.get(p.0, p.1 + 1, p.2))
                    .expect("Original vine support")
                {
                    let drop = crate::cave_vines::loot(b);
                    if self.set(p, AIR) && drop.id != AIR {
                        self.spawn_drop(p, drop);
                    }
                }
                continue;
            }
            if kind == crate::farmland_neighbor::KIND {
                let next = crate::farmland_neighbor::tick(b, self.get(p.0, p.1 + 1, p.2))
                    .expect("Original farmland neighbor profile");
                if next != b {
                    self.set(p, next);
                }
                continue;
            }
            if crate::oak_leaves::species(b) != Some(kind) {
                continue;
            }
            if let Some(s) = crate::oak_leaves::profile(b) {
                let next = crate::oak_leaves::source_distance(
                    s,
                    crate::ice_placement::DIRS.map(|(x, y, z)| {
                        crate::oak_leaves::neighbor_distance(self.get(p.0 + x, p.1 + y, p.2 + z))
                    }),
                );
                self.set(p, crate::oak_leaves::id_for(b, next));
            }
        }
        Ok(())
    }
    pub fn decay_leaf_at(&mut self, p: Pos) -> bool {
        let old = self.get(p.0, p.1, p.2);
        let Some(s) = crate::oak_leaves::profile(old) else {
            return false;
        };
        if !crate::oak_leaves::decaying(s) {
            return false;
        }
        let items = self.leaf_loot_for(old);
        if self.set(p, crate::oak_leaves::removal(s)) {
            for i in items {
                self.spawn_drop(p, i);
            }
            true
        } else {
            false
        }
    }
    pub fn advance_falling_tick(&mut self) {
        if self.falling.pending.is_empty() && self.falling.bodies.is_empty() {
            return;
        }
        self.falling.tick += 1;
        let due = self
            .falling
            .pending
            .iter()
            .filter(|&(&(t, _), &(p, _))| {
                t <= self.falling.tick && self.chunks.contains_key(&Self::key(p.0, p.2))
            })
            .map(|(&k, &v)| (k, v))
            .collect::<Vec<_>>();
        for (k, (p, b)) in due {
            self.falling.pending.remove(&k);
            if crate::pointed::profile(b).is_some() {
                let current = self.get(p.0, p.1, p.2);
                if let Some(s) = crate::pointed::profile(current) {
                    if s.up {
                        if !crate::pointed::supported(self, p, true) {
                            self.set(p, if s.wet { WATER_START } else { AIR });
                            self.spawn_drop(p, ItemStack::new(crate::pointed::ITEM, 1));
                        }
                    } else {
                        let mut q = p;
                        while let Some(mut state) = crate::pointed::profile(self.get(q.0, q.1, q.2))
                        {
                            if state.up {
                                break;
                            }
                            let wet = state.wet;
                            self.set(q, if wet { WATER_START } else { AIR });
                            state.wet = false;
                            self.falling
                                .bodies
                                .push(crate::falling::Body::new(q, crate::pointed::id(state)));
                            if state.thickness <= 1 {
                                break;
                            }
                            q.1 -= 1;
                        }
                    }
                }
                continue;
            }
            if self.get(p.0, p.1, p.2) == b
                && crate::falling::free(self.get(p.0, p.1 - 1, p.2))
                && p.1 >= self.min_y()
            {
                self.set(p, AIR);
                self.falling.bodies.push(crate::falling::Body::new(p, b));
            }
        }
        let bodies = std::mem::take(&mut self.falling.bodies);
        for mut b in bodies {
            if !self.chunks.contains_key(&Self::key(b.x, b.z)) {
                self.falling.bodies.push(b);
                continue;
            }
            let copy = b;
            let landed = b.tick(|a, z| crate::falling::support(self, copy, a, z));
            if landed {
                if crate::pointed::profile(b.b).is_some() {
                    self.spawn_falling_drop(b);
                    continue;
                }
                let p = (b.x, b.y.floor() as i32, b.z);
                if crate::falling::free(self.get(p.0, p.1, p.2))
                    && !crate::falling::free(self.get(p.0, p.1 - 1, p.2))
                {
                    self.set(p, b.b);
                } else {
                    self.spawn_falling_drop(b);
                }
            } else if b.time > 600
                || b.time > 100 && (b.y < self.min_y() as f64 || b.y >= self.max_y() as f64)
            {
                self.spawn_drop(
                    (b.x, b.y.floor() as i32, b.z),
                    ItemStack::new(
                        if crate::pointed::profile(b.b).is_some() {
                            crate::pointed::ITEM
                        } else {
                            b.b
                        },
                        1,
                    ),
                );
            } else {
                self.falling.bodies.push(b);
            }
        }
    }
    pub fn advance_farm_tick(&mut self) -> usize {
        let mut sections = self
            .edits
            .iter()
            .filter(|&(&(x, _, z), &b)| {
                (farmland(b) || wheat(b) || redstone_lit(b))
                    && self.chunks.contains_key(&Self::key(x, z))
            })
            .map(|(&(x, y, z), _)| {
                (
                    x.div_euclid(16) * 16,
                    y.div_euclid(16) * 16,
                    z.div_euclid(16) * 16,
                )
            })
            .collect::<std::collections::BTreeSet<_>>();
        for &(x, y, z) in &self.leaf_queue.tracked {
            if self.chunks.contains_key(&Self::key(x, z))
                && crate::oak_leaves::profile(self.get(x, y, z))
                    .is_some_and(crate::oak_leaves::decaying)
            {
                sections.insert((
                    x.div_euclid(16) * 16,
                    y.div_euclid(16) * 16,
                    z.div_euclid(16) * 16,
                ));
            }
        }
        if sections.is_empty() {
            return 0;
        }
        let mut rng = self
            .farm_random
            .unwrap_or_else(|| crate::farm::FarmRandom::new(self.seed));
        let mut changes = 0;
        for (x, y, z) in sections {
            for _ in 0..3 {
                let p = rng.position(x, y, z);
                if self.leaf_queue.tracked.contains(&p) && self.decay_leaf_at(p) {
                    changes += 1;
                } else if let Some(b) = crate::farm::cell_tick(self, p, &mut rng) {
                    changes += usize::from(self.set(p, b));
                }
            }
        }
        self.farm_random = Some(rng);
        changes
    }

    /// Original per-chunk ordering: precipitation trials before supported randomly-ticking sections.
    /// Current native subset does not claim full server RNG equivalence (other callbacks not yet ported).
    pub fn has_sapling_random_sections(&self) -> bool {
        self.edits.iter().any(|(&(x, _, z), &b)| {
            (sapling(b)
                || crate::cave_vines::decode(b).is_some_and(crate::cave_vines::ticking)
                || crate::sugar_cane::is(b)
                || crate::cactus::is_cactus(b)
                || crate::cocoa::Cocoa::decode(b).is_some_and(|s| s.age < 2))
                && self.chunks.contains_key(&Self::key(x, z))
        })
    }
    fn advance_sapling_with_light(
        &mut self,
        p: Pos,
        rng: &mut crate::farm::FarmRandom,
        light: &crate::lightblocks::LocalBlockLight,
    ) -> Result<Option<bool>, String> {
        let (sky_rain, sky_thunder) = self.weather.sample(1.);
        let dark = crate::environment::installed_gameplay_sky()?.darken(
            0,
            self.gameplay_light_tick.unwrap_or(self.clock.total),
            sky_rain,
            sky_thunder,
        )?;
        let Some(raw) = light.raw_brightness(self, (p.0, p.1 + 1, p.2), dark)? else {
            return Ok(None);
        };
        let base = |p: Pos| self.get(p.0, p.1, p.2);
        let plan = if crate::jungle_tree::is_sapling(base(p)) {
            let mut source_rng=crate::farm::FarmRandom{selector:0,random:self.weather_rng.state};
            let plan=crate::jungle_sapling::installed()?
                .random_growth(p,&mut source_rng,&base,raw,self.min_y(),self.max_y())
                .map(|m|(m,None));
            self.weather_rng.state=source_rng.random;
            plan
        } else if crate::acacia_tree::is_sapling(base(p)) {
            crate::acacia_sapling::installed()?.random_growth(
                p,
                rng,
                &base,
                raw,
                self.min_y(),
                self.max_y(),
            )
        } else if crate::spruce_tree::is_sapling(base(p)) {
            crate::spruce_tree::installed_sapling()?
                .random_growth(p, rng, &base, raw, self.min_y(), self.max_y())
                .map(|cells| (cells, None))
        } else if crate::birch_sapling::is_sapling(base(p)) {
            crate::birch_sapling::installed()?.random_growth(
                p,
                rng,
                &base,
                raw,
                self.min_y(),
                self.max_y(),
            )
        } else {
            crate::oak_sapling::random_growth(
                crate::oak_sapling::installed()?,
                p,
                rng,
                &base,
                raw,
                self.min_y(),
                self.max_y(),
            )
        };
        if let Some((cells, hive)) = plan {
            if !self.apply_oak_feature(cells, hive) {
                return Err("Source random sapling feature rejected its audited state plan".into());
            }
            return Ok(Some(true));
        }
        Ok(Some(false))
    }
    pub fn advance_source_random_tick(
        &mut self,
        precip: &crate::precipitation_tick::Runtime,
        light: &crate::lightblocks::LocalBlockLight,
    ) -> Result<(usize, usize, usize, usize), String> {
        let keys = self
            .chunks
            .keys()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        let mut rng = self
            .farm_random
            .unwrap_or_else(|| crate::farm::FarmRandom::new(self.seed));
        let rain = f64::from(self.weather.rain) > 0.2;
        let (mut freeze, mut snow, mut melt, mut deferred) = (0, 0, 0, 0);
        let mut edited = std::collections::BTreeMap::<Key, std::collections::BTreeSet<i32>>::new();
        for (&(x, y, z), &b) in &self.edits {
            if farmland(b)
                || wheat(b)
                || redstone_lit(b)
                || sapling(b)
                || crate::cave_vines::decode(b).is_some_and(crate::cave_vines::ticking)
                || crate::sugar_cane::is(b)
                || crate::cactus::is_cactus(b)
                || crate::cocoa::Cocoa::decode(b).is_some_and(|s| s.age < 2)
            {
                edited
                    .entry(Self::key(x, z))
                    .or_default()
                    .insert(y.div_euclid(16) * 16);
            }
        }
        for &(x, y, z) in &self.leaf_queue.tracked {
            if crate::oak_leaves::profile(self.get(x, y, z))
                .is_some_and(crate::oak_leaves::decaying)
            {
                edited
                    .entry(Self::key(x, z))
                    .or_default()
                    .insert(y.div_euclid(16) * 16);
            }
        }
        for k in keys {
            let halo = (k.0 - 1..=k.0 + 1)
                .all(|x| (k.1 - 1..=k.1 + 1).all(|z| self.chunks.contains_key(&(x, z))));
            if halo {
                for (x, _, z) in crate::precipitation_tick::selected_columns(&mut rng, k, 3) {
                    match precip.column(
                        self,
                        light,
                        x,
                        z,
                        rain,
                        crate::precipitation_tick::DEFAULT_MAX_SNOW,
                    )? {
                        Some((i, s)) => {
                            freeze += usize::from(i);
                            snow += usize::from(s)
                        }
                        None => deferred += 1,
                    }
                }
            }
            let mut sections = edited.remove(&k).unwrap_or_default();
            if halo {
                if let Some(c) = self.chunks.get(&k) {
                    for (i, &n) in c.frozen_counts.iter().enumerate() {
                        if n != 0 {
                            sections.insert(c.min_y + i as i32 * 16);
                        }
                    }
                }
            }
            for y in sections {
                for _ in 0..3 {
                    let p = rng.position(k.0 * 16, y, k.1 * 16);
                    let state = self.get(p.0, p.1, p.2);
                    if self.leaf_queue.tracked.contains(&p) && self.decay_leaf_at(p) {
                        continue;
                    }
                    if let Some(s) = crate::cocoa::Cocoa::decode(state) {
                        if s.age < 2 {
                            let next = s.random(&mut self.weather_rng);
                            if next != s {
                                self.set(p, next.encode());
                            }
                        }
                        continue;
                    }
                    if crate::cactus::is_cactus(state) {
                        crate::cactus::random_at(self, p, &mut rng);
                        continue;
                    }
                    if crate::sugar_cane::is(state) {
                        crate::sugar_cane::random_at(self, p);
                        continue;
                    }
                    if crate::cave_vines::decode(state).is_some() {
                        self.tick_cave_vine_at(p, &mut rng);
                        continue;
                    }
                    if sapling(state) {
                        match self.advance_sapling_with_light(p, &mut rng, light)? {
                            Some(_) => {}
                            None => deferred += 1,
                        }
                        continue;
                    }
                    if halo && (state == crate::ice_block::BLOCK || snow_layer(state).is_some()) {
                        match light.level(self, p)? {
                            Some(level) => {
                                let next = if state == crate::ice_block::BLOCK
                                    && crate::ice_block::random_melt(level)
                                {
                                    Some(WATER_START)
                                } else if snow_layer(state).is_some()
                                    && crate::snowy::random_melt(level)
                                {
                                    Some(AIR)
                                } else {
                                    None
                                };
                                if let Some(next) = next {
                                    if self.set(p, next) {
                                        melt += 1
                                    }
                                }
                            }
                            None => deferred += 1,
                        }
                    } else if let Some(b) = crate::farm::cell_tick(self, p, &mut rng) {
                        self.set(p, b);
                    }
                }
            }
        }
        self.farm_random = Some(rng);
        Ok((freeze, snow, melt, deferred))
    }
    pub fn has_frozen_random_sections(&self) -> bool {
        self.chunks
            .values()
            .any(|c| c.frozen_counts.iter().any(|&n| n != 0))
    }
    pub fn advance_frozen_random_tick(
        &mut self,
        light: &crate::lightblocks::LocalBlockLight,
    ) -> Result<(usize, usize, usize), String> {
        let mut sections = self
            .edits
            .iter()
            .filter(|&(&(x, _, z), &b)| {
                (farmland(b)
                    || wheat(b)
                    || redstone_lit(b)
                    || sapling(b)
                    || crate::cave_vines::decode(b).is_some_and(crate::cave_vines::ticking)
                    || crate::sugar_cane::is(b)
                    || crate::cactus::is_cactus(b)
                    || crate::cocoa::Cocoa::decode(b).is_some_and(|s| s.age < 2))
                    && self.chunks.contains_key(&Self::key(x, z))
            })
            .map(|(&(x, y, z), _)| {
                (
                    x.div_euclid(16) * 16,
                    y.div_euclid(16) * 16,
                    z.div_euclid(16) * 16,
                )
            })
            .collect::<std::collections::BTreeSet<_>>();
        for &(x, y, z) in &self.leaf_queue.tracked {
            if self.chunks.contains_key(&Self::key(x, z))
                && crate::oak_leaves::profile(self.get(x, y, z))
                    .is_some_and(crate::oak_leaves::decaying)
            {
                sections.insert((
                    x.div_euclid(16) * 16,
                    y.div_euclid(16) * 16,
                    z.div_euclid(16) * 16,
                ));
            }
        }
        for (&k, c) in &self.chunks {
            if !(k.0 - 1..=k.0 + 1)
                .all(|x| (k.1 - 1..=k.1 + 1).all(|z| self.chunks.contains_key(&(x, z))))
            {
                continue;
            }
            for (i, &n) in c.frozen_counts.iter().enumerate() {
                if n != 0 {
                    sections.insert((k.0 * 16, c.min_y + i as i32 * 16, k.1 * 16));
                }
            }
        }
        if sections.is_empty() {
            return Ok((0, 0, 0));
        }
        let mut rng = self
            .farm_random
            .unwrap_or_else(|| crate::farm::FarmRandom::new(self.seed));
        let (mut changes, mut melts, mut deferred) = (0, 0, 0);
        for (x, y, z) in sections {
            for _ in 0..3 {
                let p = rng.position(x, y, z);
                let state = self.get(p.0, p.1, p.2);
                if self.leaf_queue.tracked.contains(&p) && self.decay_leaf_at(p) {
                    changes += 1;
                    continue;
                }
                if let Some(s) = crate::cocoa::Cocoa::decode(state) {
                    if s.age < 2 {
                        let next = s.random(&mut self.weather_rng);
                        if next != s && self.set(p, next.encode()) {
                            changes += 1;
                        }
                    }
                    continue;
                }
                if crate::cactus::is_cactus(state) {
                    changes += usize::from(crate::cactus::random_at(self, p, &mut rng));
                    continue;
                }
                if crate::sugar_cane::is(state) {
                    changes += usize::from(crate::sugar_cane::random_at(self, p));
                    continue;
                }
                if crate::cave_vines::decode(state).is_some() {
                    changes += usize::from(self.tick_cave_vine_at(p, &mut rng));
                    continue;
                }
                if sapling(state) {
                    match self.advance_sapling_with_light(p, &mut rng, light)? {
                        Some(v) => changes += usize::from(v),
                        None => deferred += 1,
                    }
                    continue;
                }
                if state == crate::ice_block::BLOCK || snow_layer(state).is_some() {
                    match light.level(self, p)? {
                        Some(level) => {
                            let next = if state == crate::ice_block::BLOCK
                                && crate::ice_block::random_melt(level)
                            {
                                Some(WATER_START)
                            } else if snow_layer(state).is_some()
                                && crate::snowy::random_melt(level)
                            {
                                Some(AIR)
                            } else {
                                None
                            };
                            if let Some(next) = next {
                                if self.set(p, next) {
                                    changes += 1;
                                    melts += 1
                                }
                            }
                        }
                        None => deferred += 1,
                    }
                } else if let Some(b) = crate::farm::cell_tick(self, p, &mut rng) {
                    changes += usize::from(self.set(p, b));
                }
            }
        }
        self.farm_random = Some(rng);
        Ok((changes, melts, deferred))
    }
    pub fn tick_snowballs(&mut self) {
        let mut bodies = std::mem::take(&mut self.snowballs);
        for ball in &mut bodies {
            ball.tick_world(self);
        }
        bodies.retain(|ball| !ball.removed && ball.pos[1] >= self.min_y() as f64 - 64.);
        self.snowballs = bodies;
    }
    pub fn tick_drops(&mut self, p: &mut Player) {
        self.tick_drops_with_entries(p, &mut Vec::new())
    }
    pub fn tick_drops_with_entries(
        &mut self,
        p: &mut Player,
        entries: &mut Vec<crate::water_motion_effects::EntryEvent>,
    ) {
        self.tick_drops_with_weather(p, entries, None)
            .expect("No-rain compatibility drop route")
    }
    pub fn tick_drops_with_weather(
        &mut self,
        p: &mut Player,
        entries: &mut Vec<crate::water_motion_effects::EntryEvent>,
        weather: Option<(
            &crate::precipitation_tick::Runtime,
            &crate::lightblocks::LocalBlockLight,
        )>,
    ) -> Result<(), String> {
        let mut entities = std::mem::take(&mut self.drops);
        if let Err(e) =
            crate::drops::tick_entities_with_weather(self, &mut entities, entries, weather)
        {
            self.drops = entities;
            return Err(e);
        }
        for mut item in entities {
            if item.health > 0 && item.stack.id != AIR {
                item.stack = crate::drops::try_pickup(item.body, p, item.stack);
            }
            if item.health > 0 && item.stack.id != AIR && item.body.age < 6000 {
                self.drops.push(item);
            }
        }
        Ok(())
    }
    pub fn save(&self, path: &Path, p: &Player) -> io::Result<()> {
        if let Some(e) = self.source_error() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, e));
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let has_extended = self.edits.values().any(|&id| {
            id == POWDER_SNOW || deep_ore_name(id).is_some() || remaining_name(id).is_some()
        }) || !self.furnaces.is_empty()
            || self.falling.active()
            || self.farm_random.is_some()
            || !self.random_loot.is_empty()
            || self.copper_rng.is_some()
            || (0..51)
                .filter(|&i| i != 41)
                .any(|i| p.inventory_stack(i).id >= RAW_COPPER)
            || p.carried.id >= RAW_COPPER
            || self.drops.iter().any(|d| crate::flat::is_flat(d.stack.id));
        let has_tools = has_extended
            || (0..51)
                .filter(|&i| i != 41)
                .any(|i| tool_item(p.inventory_stack(i).id))
            || tool_item(p.carried.id);
        let with_death_cause = p.death_cause != crate::death_rule::Cause::Unknown
            || p.death_view.death_time > 0
            || p.death_view.hurt_time > 0;
        // An explicitly active, cleared initial fluid scheduler is a valid source state even at time zero.
        let explicit_empty_initial_fluid = self.water_running
            && self.water_tick == 0
            && self.water_queue.sequence == 0
            && self.lava_queue.sequence == 0
            && self.water_queue.pending.is_empty()
            && self.lava_queue.pending.is_empty()
            && self.edits.values().any(|&b| contained_fluid(b).is_some());
        let with_mixed_fluid = self.water_running && self.pending_water_ticks() > 0;
        let packed_fluid = if with_mixed_fluid {
            Some(self.packed_fluid_save()?)
        } else {
            None
        };
        let with_player_fire = p.fire_ticks != 0;
        let y = p.physical_position()[1];
        let with_void_state = with_player_fire
            || with_mixed_fluid
            || explicit_empty_initial_fluid
            || p.void_damage.hurt > 0
            || y < self.min_y() as f64 - 5.
            || y > self.max_y() as f64 + 64.;
        let with_source_drop_runtime = with_void_state
            || !self.drops.is_empty()
            || self.death_rule.is_some()
            || with_death_cause;
        let with_farmland = with_source_drop_runtime || self.leaf_queue.has_farmland_pending();
        let with_hive = with_farmland || !self.generated_hives.nests.is_empty();
        let with_leaf = with_hive || self.leaf_queue.active();
        let with_wide = with_leaf
            || self.source.as_ref().is_some_and(|s| {
                matches!(
                    s.borrow().generator_marker(),
                    "overworld_source_lichen_v16"
                        | "overworld_source_large_dripstone_v17"
                        | "overworld_source_dripstone_cluster_v18"
                        | "overworld_source_pointed_dripstone_v19"
                        | "overworld_source_freeze_v20"
                        | "overworld_source_grass_v21"
                        | "overworld_source_tall_grass_v22"
                        | "overworld_source_fern_v23"
                        | "overworld_source_plains_trees_v24"
                        | "overworld_source_birch_trees_v25"
                        | "overworld_source_spruce_trees_v26"
                        | "overworld_source_windswept_trees_v27"
                        | "overworld_source_flower_forest_trees_v28"
                        | "overworld_source_forest_flowers_v29"
                        | "overworld_source_noise_flowers_v30"
                        | "overworld_source_moss_v31"
                        | "overworld_source_ceiling_moss_v32"
                        | "overworld_source_spore_blossom_v33"
                        | "overworld_source_standalone_vines_v34"
                        | "overworld_source_classic_vines_v35"
                        | "overworld_source_rooted_azalea_v36"
                        | "overworld_source_lush_clay_v37"
                        | "overworld_source_sugar_cane_v38"
                        | "overworld_source_cactus_v39"
                        | "overworld_source_dry_vegetation_v40"
                        | "overworld_source_savanna_trees_v41"
                )
            })
            || self
                .edits
                .values()
                .any(|&b| b > MAX_STATE && block_valid(b))
            || (0..51)
                .filter(|&i| i != 41)
                .any(|i| p.inventory_stack(i).id >= crate::source_catalog::ITEM_BASE)
            || p.carried.id >= crate::source_catalog::ITEM_BASE
            || self
                .drops
                .iter()
                .any(|d| d.stack.id >= crate::source_catalog::ITEM_BASE);
        let with_projectiles = with_wide || !self.snowballs.is_empty();
        let with_weather = with_projectiles
            || self.weather != crate::weather::Weather::default()
            || self.weather_rng != crate::weather::LegacyWeatherRng::seeded(self.seed);
        let with_clock = self.clock != crate::clock::Clock::default() || with_weather;
        let with_powder = p.snow.active() || with_clock;
        let has_tools = has_tools || with_powder;
        let has_motion = has_tools
            || !self.drops.is_empty()
            || self.drop_sequence != 0
            || p.motion_velocity.is_some()
            || p.hotbar.iter().any(|&b| food_item(b))
            || p.backpack.iter().any(|s| s.id != AIR)
            || p.carried.id != AIR
            || p.offhand.id != AIR
            || p.crafting.iter().any(|s| s.id != AIR)
            || p.table_crafting.iter().any(|s| s.id != AIR)
            || p.hotbar
                .iter()
                .any(|id| matches!(*id, STICK | CRAFTING_TABLE))
            || self
                .edits
                .values()
                .any(|&b| matches!(b, CRAFTING_TABLE | COBBLED_DEEPSLATE))
            || p.hotbar.iter().any(|&b| b == COBBLED_DEEPSLATE)
            || p.hotbar_counts.iter().any(|&n| n > 1);
        let base_version = if with_mixed_fluid {
            if self.flat.is_some() { 95 } else { 94 }
        } else if explicit_empty_initial_fluid {
            if self.flat.is_some() { 93 } else { 92 }
        } else if with_void_state {
            if self.flat.is_some() { 91 } else { 90 }
        } else if self.death_rule.is_some() || with_death_cause {
            if self.flat.is_some() { 89 } else { 88 }
        } else if with_source_drop_runtime {
            if self.flat.is_some() { 87 } else { 86 }
        } else if with_farmland {
            if self.flat.is_some() { 85 } else { 84 }
        } else if with_hive {
            if self.flat.is_some() { 83 } else { 82 }
        } else if with_leaf {
            if self.flat.is_some() { 81 } else { 80 }
        } else if with_wide {
            if self.flat.is_some() { 79 } else { 78 }
        } else if with_projectiles {
            if self.flat.is_some() { 77 } else { 76 }
        } else if with_weather {
            if self.flat.is_some() { 75 } else { 74 }
        } else if with_clock {
            if self.flat.is_some() { 73 } else { 72 }
        } else if with_powder {
            if self.flat.is_some() { 71 } else { 70 }
        } else if !self.furnaces.is_empty() {
            if self.flat.is_some() { 69 } else { 68 }
        } else if self.falling.active() {
            if self.flat.is_some() { 59 } else { 58 }
        } else if self.farm_random.is_some() {
            if self.flat.is_some() { 57 } else { 56 }
        } else if !self.random_loot.is_empty() {
            if self.flat.is_some() { 55 } else { 54 }
        } else if self.copper_rng.is_some() {
            if self.flat.is_some() { 53 } else { 52 }
        } else if has_extended {
            if self.flat.is_some() { 51 } else { 50 }
        } else if has_tools {
            if self.flat.is_some() { 49 } else { 48 }
        } else if self.drop_sequence != 0 || !self.drops.is_empty() {
            if self.flat.is_some() { 47 } else { 46 }
        } else if has_motion {
            if self.flat.is_some() { 41 } else { 40 }
        } else if self.edits.values().any(|&b| wet_slab(b)) {
            if self.flat.is_some() { 19 } else { 18 }
        } else if p.hotbar.iter().any(|&b| bucket_item(b)) {
            if self.flat.is_some() { 15 } else { 14 }
        } else if self.water_running {
            if self.flat.is_some() { 13 } else { 12 }
        } else {
            match (
                self.flat.is_some(),
                self.edits.values().any(|&b| fluid_state(b).is_some()),
            ) {
                (true, true) => 9,
                (false, true) => 8,
                (true, false) => 7,
                _ => 6,
            }
        };
        // v96/97 wraps exactly one original fluid storage schema (90..95), so
        // adding the signed source Fire tag never changes active/empty or mixed queue semantics.
        let mut s = if with_player_fire {
            format!(
                "XYO_VOXEL_WORLD {}\nfluid_survival_base {}\nseed {}\n",
                if self.flat.is_some() { 97 } else { 96 },
                base_version,
                self.seed
            )
        } else {
            format!("XYO_VOXEL_WORLD {}\nseed {}\n", base_version, self.seed)
        };
        if let Some(rule) = self.death_rule {
            s.push_str(rule.encode().trim_end());
            s.push_str(&format!(
                " {} {} {}\n",
                p.death_cause.token(),
                p.death_view.death_time,
                p.death_view.hurt_time
            ));
        } else if with_death_cause || with_void_state {
            s.push_str(&format!(
                "death_rule none {} {} {}\n",
                p.death_cause.token(),
                p.death_view.death_time,
                p.death_view.hurt_time
            ));
        }
        if with_void_state {
            s.push_str(&format!("void_hurt {}\n", p.void_damage.hurt));
        }
        if with_player_fire {
            s.push_str(&format!("player_fire {}\n", p.fire_ticks));
        }
        if let Some(flat) = self.flat.as_ref() {
            s.push_str(&format!(
                "generator {}\n",
                if let Some(source) = self.source.as_ref() {
                    source.borrow().generator_marker().to_string()
                } else {
                    flat.encode()
                }
            ));
        }
        if let Some(source) = self.source.as_ref() {
            s += &source.borrow().encode_decoration();
        }
        s.push_str(&format!(
            "player {} {} {} {} {} {}\n",
            p.physical_position()[0],
            p.physical_position()[1],
            p.physical_position()[2],
            p.yaw,
            p.pitch,
            p.selected
        ));
        if has_motion {
            let v = p.motion_velocity.unwrap_or([0.; 3]);
            s.push_str(&format!(
                "motion {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}\n",
                v[0],
                v[1],
                v[2],
                p.grounded,
                p.jump_delay,
                p.pose.name(),
                p.swimming,
                p.fall_distance,
                p.health,
                p.food,
                p.air,
                p.eye_water,
                p.saturation,
                p.exhaustion,
                p.food_timer
            ));
        }
        if with_powder {
            s.push_str(&format!(
                "powder {} {} {} {}\n",
                p.snow.frozen, p.snow.stuck, p.snow.inside, p.snow.clock
            ));
        }
        s.push_str(&format!(
            "hotbar {}\n",
            p.hotbar
                .iter()
                .map(NativeId::to_string)
                .collect::<Vec<_>>()
                .join(" ")
        ));
        if has_motion {
            let counts = (0..9).map(|i| p.inventory_stack(27 + i).count);
            s.push_str(&format!(
                "stack_counts {}\n",
                counts.map(|n| n.to_string()).collect::<Vec<_>>().join(" ")
            ));
            s.push_str(&format!(
                "inventory {}\n",
                p.backpack
                    .iter()
                    .map(|s| format!("{}:{}", s.id, s.count))
                    .collect::<Vec<_>>()
                    .join(" ")
            ));
            s.push_str(&format!("carried {} {}\n", p.carried.id, p.carried.count));
            s.push_str(&format!("offhand {} {}\n", p.offhand.id, p.offhand.count));
            s.push_str(&format!(
                "crafting {}\n",
                p.crafting
                    .iter()
                    .map(|s| format!("{}:{}", s.id, s.count))
                    .collect::<Vec<_>>()
                    .join(" ")
            ));
            s.push_str(&format!(
                "table_crafting {}\n",
                p.table_crafting
                    .iter()
                    .map(|s| format!("{}:{}", s.id, s.count))
                    .collect::<Vec<_>>()
                    .join(" ")
            ));
        }
        if has_tools {
            let damages = (0..51)
                .map(|i| {
                    if i == 41 {
                        "0".into()
                    } else {
                        p.inventory_stack(i).damage.to_string()
                    }
                })
                .chain(std::iter::once(p.carried.damage.to_string()))
                .collect::<Vec<_>>();
            s.push_str(&format!("item_damage {}\n", damages.join(" ")));
        }
        if self.water_running
            || has_motion
            || p.hotbar.iter().any(|&b| bucket_item(b))
            || self.edits.values().any(|&b| wet_slab(b))
        {
            s.push_str(&format!(
                "water_clock {} {} {}\n",
                self.water_tick,
                self.water_queue.sequence,
                self.water_queue.pending.len()
            ));
            for (&(due, order), &(x, y, z)) in &self.water_queue.pending {
                let due = packed_fluid
                    .as_ref()
                    .map_or(due, |(_, times)| times[&(false, (x, y, z))]);
                s.push_str(&format!("water_pending {due} {order} {x} {y} {z}\n"));
            }
            s.push_str(&format!(
                "lava_clock {} {} {}\n",
                self.fast_lava,
                self.lava_queue.sequence,
                self.lava_queue.pending.len()
            ));
            for (&(due, order), &(x, y, z)) in &self.lava_queue.pending {
                let due = packed_fluid
                    .as_ref()
                    .map_or(due, |(_, times)| times[&(true, (x, y, z))]);
                s.push_str(&format!("lava_pending {due} {order} {x} {y} {z}\n"));
            }
            if let Some((lists, times)) = &packed_fluid {
                // Same v94/95 format: due in each mirror row is relative to this save time. A parked row keeps its previous packed relative delay; do not age it while absent.
                s.push_str(&format!("mixed_fluid {}\n", times.len()));
                for rows in lists.values() {
                    for t in rows {
                        let (kind, q) = if t.kind == crate::fluid::FluidKind::Water {
                            ("water", &self.water_queue)
                        } else {
                            ("lava", &self.lava_queue)
                        };
                        let (_, local) = q.pending_key(t.pos).ok_or_else(|| {
                            io::Error::new(io::ErrorKind::InvalidData, "Mixed fluid mirror missing")
                        })?;
                        s.push_str(&format!(
                            "mixed_fluid_pending {kind} {local} {}\n",
                            t.priority.source_name()
                        ));
                    }
                }
            }
        }
        if has_tools || self.drop_sequence != 0 || !self.drops.is_empty() {
            s.push_str(&format!(
                "drops {} {}\n",
                self.drop_sequence,
                self.drops.len()
            ));
            for d in &self.drops {
                s.push_str(&d.encode());
                s.push('\n');
            }
        }
        if with_projectiles {
            s.push_str(&format!("snowballs {}\n", self.snowballs.len()));
            for ball in &self.snowballs {
                s.push_str(&ball.encode());
                s.push('\n');
            }
        }
        if with_powder
            || !self.furnaces.is_empty()
            || self.falling.active()
            || self.farm_random.is_some()
            || !self.random_loot.is_empty()
        {
            s.push_str(&format!(
                "loot_rngs {}\n",
                self.random_loot.len() + usize::from(self.copper_rng.is_some())
            ));
            if let Some(rng) = self.copper_rng {
                let [a, b] = rng.words();
                s.push_str(&format!("loot_rng {COPPER_ORE} {a} {b}\n"));
            }
            for (id, rng) in &self.random_loot {
                let [a, b] = rng.words();
                s.push_str(&format!("loot_rng {id} {a} {b}\n"));
            }
        } else if let Some(rng) = self.copper_rng {
            let [a, b] = rng.words();
            s.push_str(&format!("copper_rng {a} {b}\n"));
        }
        if let Some(r) = self.farm_random {
            s.push_str(&format!("farm_random {} {}\n", r.selector, r.random));
        } else if with_powder || self.falling.active() || !self.furnaces.is_empty() {
            s.push_str("farm_random none\n");
        }
        if with_powder || self.falling.active() || !self.furnaces.is_empty() {
            let f = &self.falling;
            s.push_str(&format!(
                "falling {} {} {} {}\n",
                f.tick,
                f.sequence,
                f.pending.len(),
                f.bodies.len()
            ));
            for (&(due, order), &((x, y, z), id)) in &f.pending {
                s.push_str(&format!("fall_pending {due} {order} {x} {y} {z} {id}\n"));
            }
            for b in &f.bodies {
                s.push_str(&format!(
                    "fall_body {} {} {} {} {} {}\n",
                    b.b, b.x, b.z, b.y, b.velocity, b.time
                ));
            }
        }

        if with_powder || !self.furnaces.is_empty() {
            s.push_str(&format!("furnaces {}\n", self.furnaces.len()));
            for (&(x, y, z), f) in &self.furnaces {
                s.push_str(&format!("furnace {x} {y} {z} {}\n", f.encode()));
            }
        }
        if with_clock {
            s.push_str(&self.clock.encode());
        }
        if with_weather {
            s.push_str(&self.weather.encode(self.weather_rng));
        }
        if with_leaf {
            s.push_str(&self.leaf_queue.encode());
        }
        if with_hive {
            s.push_str(&self.generated_hives.encode());
        }
        let mut palette = BTreeMap::new();
        let mut cells = Vec::new();
        for (&p, &b) in &self.edits {
            let state = crate::palette::effective_state(self, p, b);
            let next = palette.len();
            let id = palette
                .entry(crate::registry::key(&state.name, &state.properties))
                .or_insert((state, next))
                .1;
            cells.push((p, id));
        }
        let mut ordered = palette.values().collect::<Vec<_>>();
        ordered.sort_by_key(|(_, i)| *i);
        for (state, i) in ordered {
            s.push_str(&format!("state {i} {}\n", state.json()));
        }
        for ((x, y, z), i) in cells {
            s.push_str(&format!("block {x} {y} {z} {i}\n"));
        }
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, s)?;
        fs::rename(tmp, path)?;
        Ok(())
    }
    pub fn restore(path: &Path) -> io::Result<(Self, Player)> {
        Self::restore_with_source(path, |_| {
            Err("Source terrain world needs its local 26.4.1 reference/cache".into())
        })
    }
    pub fn restore_with_source<F>(path: &Path, open_source: F) -> io::Result<(Self, Player)>
    where
        F: FnOnce(u64) -> Result<crate::worldgen::SourceTerrain, String>,
    {
        let data = fs::read_to_string(path)?;
        let invalid = || io::Error::new(io::ErrorKind::InvalidData, "Invalid native world");
        let mut it = data.lines();
        let actual_header = it.next();
        let with_player_fire = matches!(
            actual_header,
            Some("XYO_VOXEL_WORLD 96") | Some("XYO_VOXEL_WORLD 97")
        );
        let raw_header = if with_player_fire {
            match (actual_header, it.next()) {
                (Some("XYO_VOXEL_WORLD 96"), Some("fluid_survival_base 90")) => {
                    Some("XYO_VOXEL_WORLD 90")
                }
                (Some("XYO_VOXEL_WORLD 96"), Some("fluid_survival_base 92")) => {
                    Some("XYO_VOXEL_WORLD 92")
                }
                (Some("XYO_VOXEL_WORLD 96"), Some("fluid_survival_base 94")) => {
                    Some("XYO_VOXEL_WORLD 94")
                }
                (Some("XYO_VOXEL_WORLD 97"), Some("fluid_survival_base 91")) => {
                    Some("XYO_VOXEL_WORLD 91")
                }
                (Some("XYO_VOXEL_WORLD 97"), Some("fluid_survival_base 93")) => {
                    Some("XYO_VOXEL_WORLD 93")
                }
                (Some("XYO_VOXEL_WORLD 97"), Some("fluid_survival_base 95")) => {
                    Some("XYO_VOXEL_WORLD 95")
                }
                _ => return Err(invalid()),
            }
        } else {
            actual_header
        };
        let explicit_empty_initial_fluid = matches!(
            raw_header,
            Some("XYO_VOXEL_WORLD 92") | Some("XYO_VOXEL_WORLD 93")
        );
        let with_mixed_fluid = matches!(
            raw_header,
            Some("XYO_VOXEL_WORLD 94") | Some("XYO_VOXEL_WORLD 95")
        );
        let with_void_state = with_mixed_fluid
            || explicit_empty_initial_fluid
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 90") | Some("XYO_VOXEL_WORLD 91")
            );
        let with_death_rule = with_void_state
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 88") | Some("XYO_VOXEL_WORLD 89")
            );
        let with_source_drop_runtime = with_death_rule
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 86") | Some("XYO_VOXEL_WORLD 87")
            );
        let with_farmland = with_death_rule
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 84")
                    | Some("XYO_VOXEL_WORLD 85")
                    | Some("XYO_VOXEL_WORLD 86")
                    | Some("XYO_VOXEL_WORLD 87")
            );
        let with_hive = with_farmland
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 82") | Some("XYO_VOXEL_WORLD 83")
            );
        let with_leaf = with_hive
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 80") | Some("XYO_VOXEL_WORLD 81")
            );
        let with_wide = with_leaf
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 78") | Some("XYO_VOXEL_WORLD 79")
            );
        let with_projectiles = with_wide
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 76") | Some("XYO_VOXEL_WORLD 77")
            );
        let with_weather = with_projectiles
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 74") | Some("XYO_VOXEL_WORLD 75")
            );
        let with_clock = with_weather
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 72") | Some("XYO_VOXEL_WORLD 73")
            );
        let with_powder = with_clock
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 70") | Some("XYO_VOXEL_WORLD 71")
            );
        let with_furnaces = with_powder
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 60")
                    | Some("XYO_VOXEL_WORLD 61")
                    | Some("XYO_VOXEL_WORLD 62")
                    | Some("XYO_VOXEL_WORLD 63")
                    | Some("XYO_VOXEL_WORLD 64")
                    | Some("XYO_VOXEL_WORLD 65")
                    | Some("XYO_VOXEL_WORLD 66")
                    | Some("XYO_VOXEL_WORLD 67")
                    | Some("XYO_VOXEL_WORLD 68")
                    | Some("XYO_VOXEL_WORLD 69")
            );
        let with_falling = with_furnaces
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 58") | Some("XYO_VOXEL_WORLD 59")
            );
        let with_farm = with_falling
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 56") | Some("XYO_VOXEL_WORLD 57")
            );
        let with_random = with_farm
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 54") | Some("XYO_VOXEL_WORLD 55")
            );
        let with_copper = matches!(
            raw_header,
            Some("XYO_VOXEL_WORLD 52") | Some("XYO_VOXEL_WORLD 53")
        );
        let with_tools = with_random
            || with_copper
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 48")
                    | Some("XYO_VOXEL_WORLD 49")
                    | Some("XYO_VOXEL_WORLD 50")
                    | Some("XYO_VOXEL_WORLD 51")
            );
        let with_drops = with_tools
            || matches!(
                raw_header,
                Some("XYO_VOXEL_WORLD 42")
                    | Some("XYO_VOXEL_WORLD 43")
                    | Some("XYO_VOXEL_WORLD 44")
                    | Some("XYO_VOXEL_WORLD 45")
                    | Some("XYO_VOXEL_WORLD 46")
                    | Some("XYO_VOXEL_WORLD 47")
            );
        let header = match raw_header {
            Some("XYO_VOXEL_WORLD 42")
            | Some("XYO_VOXEL_WORLD 44")
            | Some("XYO_VOXEL_WORLD 46")
            | Some("XYO_VOXEL_WORLD 48")
            | Some("XYO_VOXEL_WORLD 50")
            | Some("XYO_VOXEL_WORLD 52")
            | Some("XYO_VOXEL_WORLD 54")
            | Some("XYO_VOXEL_WORLD 56")
            | Some("XYO_VOXEL_WORLD 58")
            | Some("XYO_VOXEL_WORLD 60")
            | Some("XYO_VOXEL_WORLD 62")
            | Some("XYO_VOXEL_WORLD 64")
            | Some("XYO_VOXEL_WORLD 66")
            | Some("XYO_VOXEL_WORLD 68")
            | Some("XYO_VOXEL_WORLD 70")
            | Some("XYO_VOXEL_WORLD 72")
            | Some("XYO_VOXEL_WORLD 74")
            | Some("XYO_VOXEL_WORLD 76")
            | Some("XYO_VOXEL_WORLD 78")
            | Some("XYO_VOXEL_WORLD 80")
            | Some("XYO_VOXEL_WORLD 82")
            | Some("XYO_VOXEL_WORLD 84")
            | Some("XYO_VOXEL_WORLD 86")
            | Some("XYO_VOXEL_WORLD 88")
            | Some("XYO_VOXEL_WORLD 90")
            | Some("XYO_VOXEL_WORLD 92")
            | Some("XYO_VOXEL_WORLD 94") => Some("XYO_VOXEL_WORLD 40"),
            Some("XYO_VOXEL_WORLD 43")
            | Some("XYO_VOXEL_WORLD 45")
            | Some("XYO_VOXEL_WORLD 47")
            | Some("XYO_VOXEL_WORLD 49")
            | Some("XYO_VOXEL_WORLD 51")
            | Some("XYO_VOXEL_WORLD 53")
            | Some("XYO_VOXEL_WORLD 55")
            | Some("XYO_VOXEL_WORLD 57")
            | Some("XYO_VOXEL_WORLD 59")
            | Some("XYO_VOXEL_WORLD 61")
            | Some("XYO_VOXEL_WORLD 63")
            | Some("XYO_VOXEL_WORLD 65")
            | Some("XYO_VOXEL_WORLD 67")
            | Some("XYO_VOXEL_WORLD 69")
            | Some("XYO_VOXEL_WORLD 71")
            | Some("XYO_VOXEL_WORLD 73")
            | Some("XYO_VOXEL_WORLD 75")
            | Some("XYO_VOXEL_WORLD 77")
            | Some("XYO_VOXEL_WORLD 79")
            | Some("XYO_VOXEL_WORLD 81")
            | Some("XYO_VOXEL_WORLD 83")
            | Some("XYO_VOXEL_WORLD 85")
            | Some("XYO_VOXEL_WORLD 87")
            | Some("XYO_VOXEL_WORLD 89")
            | Some("XYO_VOXEL_WORLD 91")
            | Some("XYO_VOXEL_WORLD 93")
            | Some("XYO_VOXEL_WORLD 95") => Some("XYO_VOXEL_WORLD 41"),
            _ => raw_header,
        };
        let named = matches!(
            header,
            Some("XYO_VOXEL_WORLD 5")
                | Some("XYO_VOXEL_WORLD 6")
                | Some("XYO_VOXEL_WORLD 7")
                | Some("XYO_VOXEL_WORLD 8")
                | Some("XYO_VOXEL_WORLD 9")
                | Some("XYO_VOXEL_WORLD 10")
                | Some("XYO_VOXEL_WORLD 11")
                | Some("XYO_VOXEL_WORLD 12")
                | Some("XYO_VOXEL_WORLD 13")
                | Some("XYO_VOXEL_WORLD 14")
                | Some("XYO_VOXEL_WORLD 15")
                | Some("XYO_VOXEL_WORLD 16")
                | Some("XYO_VOXEL_WORLD 17")
                | Some("XYO_VOXEL_WORLD 18")
                | Some("XYO_VOXEL_WORLD 19")
                | Some("XYO_VOXEL_WORLD 20")
                | Some("XYO_VOXEL_WORLD 21")
                | Some("XYO_VOXEL_WORLD 22")
                | Some("XYO_VOXEL_WORLD 23")
                | Some("XYO_VOXEL_WORLD 24")
                | Some("XYO_VOXEL_WORLD 25")
                | Some("XYO_VOXEL_WORLD 26")
                | Some("XYO_VOXEL_WORLD 27")
                | Some("XYO_VOXEL_WORLD 28")
                | Some("XYO_VOXEL_WORLD 29")
                | Some("XYO_VOXEL_WORLD 30")
                | Some("XYO_VOXEL_WORLD 31")
                | Some("XYO_VOXEL_WORLD 32")
                | Some("XYO_VOXEL_WORLD 33")
                | Some("XYO_VOXEL_WORLD 34")
                | Some("XYO_VOXEL_WORLD 35")
                | Some("XYO_VOXEL_WORLD 36")
                | Some("XYO_VOXEL_WORLD 37")
                | Some("XYO_VOXEL_WORLD 38")
                | Some("XYO_VOXEL_WORLD 39")
                | Some("XYO_VOXEL_WORLD 40")
                | Some("XYO_VOXEL_WORLD 41")
        );
        let max_id = match header {
            Some("XYO_VOXEL_WORLD 1") => BEDROCK,
            Some("XYO_VOXEL_WORLD 2") => SLAB_DOUBLE,
            Some("XYO_VOXEL_WORLD 3") => STAIR_END,
            Some("XYO_VOXEL_WORLD 4") | Some("XYO_VOXEL_WORLD 5") => DANDELION,
            Some("XYO_VOXEL_WORLD 6") | Some("XYO_VOXEL_WORLD 7") => MAX_BLOCK,
            Some("XYO_VOXEL_WORLD 8")
            | Some("XYO_VOXEL_WORLD 9")
            | Some("XYO_VOXEL_WORLD 10")
            | Some("XYO_VOXEL_WORLD 11")
            | Some("XYO_VOXEL_WORLD 12")
            | Some("XYO_VOXEL_WORLD 13")
            | Some("XYO_VOXEL_WORLD 14")
            | Some("XYO_VOXEL_WORLD 15") => BLUE_ICE,
            Some("XYO_VOXEL_WORLD 16")
            | Some("XYO_VOXEL_WORLD 17")
            | Some("XYO_VOXEL_WORLD 18")
            | Some("XYO_VOXEL_WORLD 19")
            | Some("XYO_VOXEL_WORLD 20")
            | Some("XYO_VOXEL_WORLD 21")
            | Some("XYO_VOXEL_WORLD 22")
            | Some("XYO_VOXEL_WORLD 23")
            | Some("XYO_VOXEL_WORLD 24")
            | Some("XYO_VOXEL_WORLD 25")
            | Some("XYO_VOXEL_WORLD 26")
            | Some("XYO_VOXEL_WORLD 27")
            | Some("XYO_VOXEL_WORLD 28")
            | Some("XYO_VOXEL_WORLD 29")
            | Some("XYO_VOXEL_WORLD 30")
            | Some("XYO_VOXEL_WORLD 31")
            | Some("XYO_VOXEL_WORLD 32")
            | Some("XYO_VOXEL_WORLD 33")
            | Some("XYO_VOXEL_WORLD 34")
            | Some("XYO_VOXEL_WORLD 35")
            | Some("XYO_VOXEL_WORLD 36")
            | Some("XYO_VOXEL_WORLD 37")
            | Some("XYO_VOXEL_WORLD 38")
            | Some("XYO_VOXEL_WORLD 39")
            | Some("XYO_VOXEL_WORLD 40")
            | Some("XYO_VOXEL_WORLD 41") => MAX_STATE,
            _ => return Err(invalid()),
        };
        let seed = it
            .next()
            .ok_or_else(invalid)?
            .strip_prefix("seed ")
            .ok_or_else(invalid)?
            .parse::<u64>()
            .map_err(|_| invalid())?;
        let (death_rule, death_cause, death_view) = if with_death_rule {
            let row = it.next().ok_or_else(invalid)?;
            let fields = row.split_whitespace().collect::<Vec<_>>();
            let (base, dt, ht) =
                if (fields.len() == 9 && fields[0] == "death_rule" && fields[1] != "none")
                    || (fields.len() == 5 && fields[0] == "death_rule" && fields[1] == "none")
                {
                    let (dt, ht) = (
                        fields[fields.len() - 2]
                            .parse::<u32>()
                            .map_err(|_| invalid())?,
                        fields[fields.len() - 1]
                            .parse::<u8>()
                            .map_err(|_| invalid())?,
                    );
                    if dt > i32::MAX as u32 || ht > 10 {
                        return Err(invalid());
                    }
                    (fields[..fields.len() - 2].join(" "), dt, ht)
                } else {
                    (row.to_owned(), 0, 0)
                };
            let fields = base.split_whitespace().collect::<Vec<_>>();
            let (rule, cause) =
                if fields.len() == 3 && fields[0] == "death_rule" && fields[1] == "none" {
                    (
                        None,
                        crate::death_rule::Cause::parse(fields[2]).ok_or_else(invalid)?,
                    )
                } else if fields.len() == 7 {
                    let (head, cause) = base.rsplit_once(' ').ok_or_else(invalid)?;
                    (
                        Some(crate::death_rule::DeathRule::decode(head).ok_or_else(invalid)?),
                        crate::death_rule::Cause::parse(cause).ok_or_else(invalid)?,
                    )
                } else {
                    (
                        Some(crate::death_rule::DeathRule::decode(&base).ok_or_else(invalid)?),
                        crate::death_rule::Cause::Unknown,
                    )
                };
            // Java NBT persists DeathTime and HurtTime; the animation direction/duration are transient.
            (
                rule,
                cause,
                crate::death_camera::DeathView::from_persisted(dt, ht),
            )
        } else {
            (
                None,
                crate::death_rule::Cause::Unknown,
                crate::death_camera::DeathView::default(),
            )
        };
        let void_hurt = if with_void_state {
            let n = it
                .next()
                .ok_or_else(invalid)?
                .strip_prefix("void_hurt ")
                .ok_or_else(invalid)?
                .parse::<u32>()
                .map_err(|_| invalid())?;
            if n > 10 {
                return Err(invalid());
            }
            n
        } else {
            0
        };
        let player_fire = if with_player_fire {
            it.next()
                .ok_or_else(invalid)?
                .strip_prefix("player_fire ")
                .ok_or_else(invalid)?
                .parse::<i16>()
                .map_err(|_| invalid())?
        } else {
            0
        };
        let mut w = if matches!(
            header,
            Some("XYO_VOXEL_WORLD 7")
                | Some("XYO_VOXEL_WORLD 9")
                | Some("XYO_VOXEL_WORLD 11")
                | Some("XYO_VOXEL_WORLD 13")
                | Some("XYO_VOXEL_WORLD 15")
                | Some("XYO_VOXEL_WORLD 17")
                | Some("XYO_VOXEL_WORLD 19")
                | Some("XYO_VOXEL_WORLD 21")
                | Some("XYO_VOXEL_WORLD 23")
                | Some("XYO_VOXEL_WORLD 25")
                | Some("XYO_VOXEL_WORLD 27")
                | Some("XYO_VOXEL_WORLD 29")
                | Some("XYO_VOXEL_WORLD 31")
                | Some("XYO_VOXEL_WORLD 33")
                | Some("XYO_VOXEL_WORLD 35")
                | Some("XYO_VOXEL_WORLD 37")
                | Some("XYO_VOXEL_WORLD 39")
                | Some("XYO_VOXEL_WORLD 41")
        ) {
            let g = it
                .next()
                .ok_or_else(invalid)?
                .strip_prefix("generator ")
                .ok_or_else(invalid)?;
            if matches!(
                g,
                "overworld_source_pre_extensions_v1"
                    | "overworld_source_pre_extensions_iron_v2"
                    | "overworld_source_pre_extensions_ore_v3"
                    | "overworld_source_pre_extensions_ore_v4"
                    | "overworld_source_badlands_ore_v5"
                    | "overworld_source_surface_extensions_ore_v6"
                    | "overworld_source_cave_ore_v7"
                    | "overworld_source_all_carvers_ore_v8"
                    | "overworld_source_all_carvers_ore_post_v9"
                    | "overworld_source_blobs_ore_post_v10"
                    | "overworld_source_deep_ores_post_v11"
                    | "overworld_source_ice_ores_post_v12"
                    | "overworld_source_all_underground_v13"
                    | "overworld_source_springs_v14"
                    | "overworld_source_ice_decor_v15"
                    | "overworld_source_lichen_v16"
                    | "overworld_source_large_dripstone_v17"
                    | "overworld_source_dripstone_cluster_v18"
                    | "overworld_source_pointed_dripstone_v19"
                    | "overworld_source_freeze_v20"
                    | "overworld_source_grass_v21"
                    | "overworld_source_tall_grass_v22"
                    | "overworld_source_fern_v23"
                    | "overworld_source_plains_trees_v24"
                    | "overworld_source_birch_trees_v25"
                    | "overworld_source_spruce_trees_v26"
                    | "overworld_source_windswept_trees_v27"
                    | "overworld_source_flower_forest_trees_v28"
                    | "overworld_source_forest_flowers_v29"
                    | "overworld_source_noise_flowers_v30"
                    | "overworld_source_moss_v31"
                    | "overworld_source_ceiling_moss_v32"
                    | "overworld_source_spore_blossom_v33"
                    | "overworld_source_standalone_vines_v34"
                    | "overworld_source_classic_vines_v35"
                    | "overworld_source_rooted_azalea_v36"
                    | "overworld_source_lush_clay_v37"
                    | "overworld_source_sugar_cane_v38"
                    | "overworld_source_cactus_v39"
                    | "overworld_source_dry_vegetation_v40"
                    | "overworld_source_savanna_trees_v41"
            ) {
                let mut terrain = open_source(seed)
                    .and_then(|t| t.enable_iron(g != "overworld_source_pre_extensions_v1"))
                    .and_then(|t| {
                        t.enable_copper(matches!(
                            g,
                            "overworld_source_pre_extensions_ore_v3"
                                | "overworld_source_pre_extensions_ore_v4"
                                | "overworld_source_badlands_ore_v5"
                                | "overworld_source_surface_extensions_ore_v6"
                                | "overworld_source_cave_ore_v7"
                                | "overworld_source_all_carvers_ore_v8"
                                | "overworld_source_all_carvers_ore_post_v9"
                                | "overworld_source_blobs_ore_post_v10"
                                | "overworld_source_deep_ores_post_v11"
                                | "overworld_source_ice_ores_post_v12"
                                | "overworld_source_all_underground_v13"
                                | "overworld_source_springs_v14"
                                | "overworld_source_ice_decor_v15"
                                | "overworld_source_lichen_v16"
                                | "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ))
                    })
                    .and_then(|t| {
                        t.enable_ordered(matches!(
                            g,
                            "overworld_source_pre_extensions_ore_v4"
                                | "overworld_source_badlands_ore_v5"
                                | "overworld_source_surface_extensions_ore_v6"
                                | "overworld_source_cave_ore_v7"
                                | "overworld_source_all_carvers_ore_v8"
                                | "overworld_source_all_carvers_ore_post_v9"
                                | "overworld_source_blobs_ore_post_v10"
                                | "overworld_source_deep_ores_post_v11"
                                | "overworld_source_ice_ores_post_v12"
                                | "overworld_source_all_underground_v13"
                                | "overworld_source_springs_v14"
                                | "overworld_source_ice_decor_v15"
                                | "overworld_source_lichen_v16"
                                | "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ))
                    })
                    .and_then(|t| {
                        t.enable_badlands(matches!(
                            g,
                            "overworld_source_badlands_ore_v5"
                                | "overworld_source_surface_extensions_ore_v6"
                                | "overworld_source_cave_ore_v7"
                                | "overworld_source_all_carvers_ore_v8"
                                | "overworld_source_all_carvers_ore_post_v9"
                                | "overworld_source_blobs_ore_post_v10"
                                | "overworld_source_deep_ores_post_v11"
                                | "overworld_source_ice_ores_post_v12"
                                | "overworld_source_all_underground_v13"
                                | "overworld_source_springs_v14"
                                | "overworld_source_ice_decor_v15"
                                | "overworld_source_lichen_v16"
                                | "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ))
                    })
                    .and_then(|t| {
                        t.enable_iceberg(matches!(
                            g,
                            "overworld_source_surface_extensions_ore_v6"
                                | "overworld_source_cave_ore_v7"
                                | "overworld_source_all_carvers_ore_v8"
                                | "overworld_source_all_carvers_ore_post_v9"
                                | "overworld_source_blobs_ore_post_v10"
                                | "overworld_source_deep_ores_post_v11"
                                | "overworld_source_ice_ores_post_v12"
                                | "overworld_source_all_underground_v13"
                                | "overworld_source_springs_v14"
                                | "overworld_source_ice_decor_v15"
                                | "overworld_source_lichen_v16"
                                | "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ))
                    })
                    .and_then(|t| {
                        t.enable_caves(matches!(
                            g,
                            "overworld_source_cave_ore_v7"
                                | "overworld_source_all_carvers_ore_v8"
                                | "overworld_source_all_carvers_ore_post_v9"
                                | "overworld_source_blobs_ore_post_v10"
                                | "overworld_source_deep_ores_post_v11"
                                | "overworld_source_ice_ores_post_v12"
                                | "overworld_source_all_underground_v13"
                                | "overworld_source_springs_v14"
                                | "overworld_source_ice_decor_v15"
                                | "overworld_source_lichen_v16"
                                | "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ))
                    })
                    .and_then(|t| {
                        t.enable_canyon(matches!(
                            g,
                            "overworld_source_all_carvers_ore_v8"
                                | "overworld_source_all_carvers_ore_post_v9"
                                | "overworld_source_blobs_ore_post_v10"
                                | "overworld_source_deep_ores_post_v11"
                                | "overworld_source_ice_ores_post_v12"
                                | "overworld_source_all_underground_v13"
                                | "overworld_source_springs_v14"
                                | "overworld_source_ice_decor_v15"
                                | "overworld_source_lichen_v16"
                                | "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ))
                    })
                    .and_then(|t| {
                        t.enable_postprocessing(matches!(
                            g,
                            "overworld_source_all_carvers_ore_post_v9"
                                | "overworld_source_blobs_ore_post_v10"
                                | "overworld_source_deep_ores_post_v11"
                                | "overworld_source_ice_ores_post_v12"
                                | "overworld_source_all_underground_v13"
                                | "overworld_source_springs_v14"
                                | "overworld_source_ice_decor_v15"
                                | "overworld_source_lichen_v16"
                                | "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ))
                    })
                    .and_then(|t| {
                        t.enable_blobs(matches!(
                            g,
                            "overworld_source_blobs_ore_post_v10"
                                | "overworld_source_deep_ores_post_v11"
                                | "overworld_source_ice_ores_post_v12"
                                | "overworld_source_all_underground_v13"
                                | "overworld_source_springs_v14"
                                | "overworld_source_ice_decor_v15"
                                | "overworld_source_lichen_v16"
                                | "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ))
                    })
                    .and_then(|t| {
                        t.enable_deep_ores(matches!(
                            g,
                            "overworld_source_deep_ores_post_v11"
                                | "overworld_source_ice_ores_post_v12"
                                | "overworld_source_all_underground_v13"
                                | "overworld_source_springs_v14"
                                | "overworld_source_ice_decor_v15"
                                | "overworld_source_lichen_v16"
                                | "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ))
                    })
                    .and_then(|t| {
                        t.enable_ice_ores(matches!(
                            g,
                            "overworld_source_ice_ores_post_v12"
                                | "overworld_source_all_underground_v13"
                                | "overworld_source_springs_v14"
                                | "overworld_source_ice_decor_v15"
                                | "overworld_source_lichen_v16"
                                | "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ))
                    })
                    .and_then(|t| {
                        t.enable_remaining(matches!(
                            g,
                            "overworld_source_all_underground_v13"
                                | "overworld_source_springs_v14"
                                | "overworld_source_ice_decor_v15"
                                | "overworld_source_lichen_v16"
                                | "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ))
                    })
                    .and_then(|t| {
                        t.enable_springs(matches!(
                            g,
                            "overworld_source_springs_v14"
                                | "overworld_source_ice_decor_v15"
                                | "overworld_source_lichen_v16"
                                | "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ))
                    })
                    .and_then(|t| {
                        t.enable_ice_decor(matches!(
                            g,
                            "overworld_source_ice_decor_v15"
                                | "overworld_source_lichen_v16"
                                | "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ))
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_lichen_v16"
                                | "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_lichen()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_large_dripstone_v17"
                                | "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_large()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_dripstone_cluster_v18"
                                | "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_cluster()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_pointed_dripstone_v19"
                                | "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_pointed()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_freeze_v20"
                                | "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_freeze()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_grass_v21"
                                | "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_grass()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_tall_grass_v22"
                                | "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_tall_grass()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_fern_v23"
                                | "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_fern_gen()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_plains_trees_v24"
                                | "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_plains_trees()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_birch_trees_v25"
                                | "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_birch_trees()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_spruce_trees_v26"
                                | "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_spruce_trees()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_windswept_trees_v27"
                                | "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_windswept_trees()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_flower_forest_trees_v28"
                                | "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_flower_forest_trees()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_forest_flowers_v29"
                                | "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_forest_flowers()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_noise_flowers_v30"
                                | "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_noise_flowers()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_moss_v31"
                                | "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_moss()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_ceiling_moss_v32"
                                | "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_ceiling_moss()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_spore_blossom_v33"
                                | "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_spore_blossom()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_standalone_vines_v34"
                                | "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_standalone_vines()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_classic_vines_v35"
                                | "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_classic_vines()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_rooted_azalea_v36"
                                | "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_rooted_azalea()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_lush_clay_v37"
                                | "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_lush_clay()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_sugar_cane_v38"
                                | "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_sugar_cane()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_cactus_v39"
                                | "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_cactus()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if matches!(
                            g,
                            "overworld_source_dry_vegetation_v40"
                                | "overworld_source_savanna_trees_v41"
                        ) {
                            t.enable_dry_vegetation()
                        } else {
                            Ok(t)
                        }
                    })
                    .and_then(|t| {
                        if g == "overworld_source_savanna_trees_v41" {
                            t.enable_savanna()
                        } else {
                            Ok(t)
                        }
                    })
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                terrain
                    .decode_decoration(&mut it)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
                Self::new_source(terrain)
            } else {
                Self::new_flat(seed, FlatSpec::decode(g).ok_or_else(invalid)?)
            }
        } else {
            Self::new(seed)
        };
        let mut line = it.next().ok_or_else(invalid)?.split_whitespace();
        if line.next() != Some("player") {
            return Err(invalid());
        }
        let mut vals = [0.0_f64; 5];
        for v in &mut vals {
            *v = line
                .next()
                .ok_or_else(invalid)?
                .parse::<f64>()
                .map_err(|_| invalid())?;
            if !v.is_finite() {
                return Err(invalid());
            }
        }
        let selected = line
            .next()
            .ok_or_else(invalid)?
            .parse::<usize>()
            .map_err(|_| invalid())?;
        if selected >= HOTBAR.len()
            || vals[0].abs() > 30_000_000.0
            || vals[2].abs() > 30_000_000.0
            || (!with_void_state
                && (vals[1] < w.min_y() as f64 - 5.0 || vals[1] > w.max_y() as f64 + 64.0))
            || vals[4].abs() > 90.0
        {
            return Err(invalid());
        }
        if with_void_state {
            vals[1] = crate::void_source::source_loaded_y(vals[1]);
        }
        let (mut motion_velocity, mut grounded, mut jump_delay) = (None, false, 0u8);
        let mut pose = PlayerPose::Standing;
        let mut swimming = false;
        let mut fall_distance = 0f64;
        let mut health = 20f32;
        let mut food = 20u8;
        let mut saturation = 5f32;
        let mut exhaustion = 0f32;
        let mut food_timer = 0u8;
        let mut air = 300i16;
        let mut eye_water = false;
        if matches!(
            header,
            Some("XYO_VOXEL_WORLD 20")
                | Some("XYO_VOXEL_WORLD 21")
                | Some("XYO_VOXEL_WORLD 22")
                | Some("XYO_VOXEL_WORLD 23")
                | Some("XYO_VOXEL_WORLD 24")
                | Some("XYO_VOXEL_WORLD 25")
                | Some("XYO_VOXEL_WORLD 26")
                | Some("XYO_VOXEL_WORLD 27")
                | Some("XYO_VOXEL_WORLD 28")
                | Some("XYO_VOXEL_WORLD 29")
                | Some("XYO_VOXEL_WORLD 30")
                | Some("XYO_VOXEL_WORLD 31")
                | Some("XYO_VOXEL_WORLD 32")
                | Some("XYO_VOXEL_WORLD 33")
                | Some("XYO_VOXEL_WORLD 34")
                | Some("XYO_VOXEL_WORLD 35")
                | Some("XYO_VOXEL_WORLD 36")
                | Some("XYO_VOXEL_WORLD 37")
                | Some("XYO_VOXEL_WORLD 38")
                | Some("XYO_VOXEL_WORLD 39")
                | Some("XYO_VOXEL_WORLD 40")
                | Some("XYO_VOXEL_WORLD 41")
        ) {
            let row = it
                .next()
                .ok_or_else(invalid)?
                .split_whitespace()
                .collect::<Vec<_>>();
            let pose_version = matches!(
                header,
                Some("XYO_VOXEL_WORLD 22")
                    | Some("XYO_VOXEL_WORLD 23")
                    | Some("XYO_VOXEL_WORLD 24")
                    | Some("XYO_VOXEL_WORLD 25")
                    | Some("XYO_VOXEL_WORLD 26")
                    | Some("XYO_VOXEL_WORLD 27")
                    | Some("XYO_VOXEL_WORLD 28")
                    | Some("XYO_VOXEL_WORLD 29")
                    | Some("XYO_VOXEL_WORLD 30")
                    | Some("XYO_VOXEL_WORLD 31")
                    | Some("XYO_VOXEL_WORLD 32")
                    | Some("XYO_VOXEL_WORLD 33")
                    | Some("XYO_VOXEL_WORLD 34")
                    | Some("XYO_VOXEL_WORLD 35")
                    | Some("XYO_VOXEL_WORLD 36")
                    | Some("XYO_VOXEL_WORLD 37")
                    | Some("XYO_VOXEL_WORLD 38")
                    | Some("XYO_VOXEL_WORLD 39")
                    | Some("XYO_VOXEL_WORLD 40")
                    | Some("XYO_VOXEL_WORLD 41")
            );
            let fall_version = matches!(
                header,
                Some("XYO_VOXEL_WORLD 24")
                    | Some("XYO_VOXEL_WORLD 25")
                    | Some("XYO_VOXEL_WORLD 26")
                    | Some("XYO_VOXEL_WORLD 27")
                    | Some("XYO_VOXEL_WORLD 28")
                    | Some("XYO_VOXEL_WORLD 29")
                    | Some("XYO_VOXEL_WORLD 30")
                    | Some("XYO_VOXEL_WORLD 31")
                    | Some("XYO_VOXEL_WORLD 32")
                    | Some("XYO_VOXEL_WORLD 33")
                    | Some("XYO_VOXEL_WORLD 34")
                    | Some("XYO_VOXEL_WORLD 35")
                    | Some("XYO_VOXEL_WORLD 36")
                    | Some("XYO_VOXEL_WORLD 37")
                    | Some("XYO_VOXEL_WORLD 38")
                    | Some("XYO_VOXEL_WORLD 39")
                    | Some("XYO_VOXEL_WORLD 40")
                    | Some("XYO_VOXEL_WORLD 41")
            );
            let health_version = matches!(
                header,
                Some("XYO_VOXEL_WORLD 26")
                    | Some("XYO_VOXEL_WORLD 27")
                    | Some("XYO_VOXEL_WORLD 28")
                    | Some("XYO_VOXEL_WORLD 29")
                    | Some("XYO_VOXEL_WORLD 30")
                    | Some("XYO_VOXEL_WORLD 31")
                    | Some("XYO_VOXEL_WORLD 32")
                    | Some("XYO_VOXEL_WORLD 33")
                    | Some("XYO_VOXEL_WORLD 34")
                    | Some("XYO_VOXEL_WORLD 35")
                    | Some("XYO_VOXEL_WORLD 36")
                    | Some("XYO_VOXEL_WORLD 37")
                    | Some("XYO_VOXEL_WORLD 38")
                    | Some("XYO_VOXEL_WORLD 39")
                    | Some("XYO_VOXEL_WORLD 40")
                    | Some("XYO_VOXEL_WORLD 41")
            );
            let air_version = matches!(
                header,
                Some("XYO_VOXEL_WORLD 28")
                    | Some("XYO_VOXEL_WORLD 29")
                    | Some("XYO_VOXEL_WORLD 30")
                    | Some("XYO_VOXEL_WORLD 31")
                    | Some("XYO_VOXEL_WORLD 32")
                    | Some("XYO_VOXEL_WORLD 33")
                    | Some("XYO_VOXEL_WORLD 34")
                    | Some("XYO_VOXEL_WORLD 35")
                    | Some("XYO_VOXEL_WORLD 36")
                    | Some("XYO_VOXEL_WORLD 37")
                    | Some("XYO_VOXEL_WORLD 38")
                    | Some("XYO_VOXEL_WORLD 39")
                    | Some("XYO_VOXEL_WORLD 40")
                    | Some("XYO_VOXEL_WORLD 41")
            );
            let food_version = matches!(
                header,
                Some("XYO_VOXEL_WORLD 30")
                    | Some("XYO_VOXEL_WORLD 31")
                    | Some("XYO_VOXEL_WORLD 32")
                    | Some("XYO_VOXEL_WORLD 33")
                    | Some("XYO_VOXEL_WORLD 34")
                    | Some("XYO_VOXEL_WORLD 35")
                    | Some("XYO_VOXEL_WORLD 36")
                    | Some("XYO_VOXEL_WORLD 37")
                    | Some("XYO_VOXEL_WORLD 38")
                    | Some("XYO_VOXEL_WORLD 39")
                    | Some("XYO_VOXEL_WORLD 40")
                    | Some("XYO_VOXEL_WORLD 41")
            );
            if row.len()
                != if food_version {
                    16
                } else if air_version {
                    13
                } else if health_version {
                    11
                } else if fall_version {
                    9
                } else if pose_version {
                    8
                } else {
                    6
                }
                || row[0] != "motion"
            {
                return Err(invalid());
            }
            let mut v = [0.; 3];
            for i in 0..3 {
                v[i] = row[i + 1].parse::<f64>().map_err(|_| invalid())?;
                if !v[i].is_finite() || v[i].abs() > 1000. {
                    return Err(invalid());
                }
            }
            motion_velocity = Some(v);
            grounded = row[4].parse().map_err(|_| invalid())?;
            jump_delay = row[5].parse().map_err(|_| invalid())?;
            if jump_delay > 10 {
                return Err(invalid());
            }
            if pose_version {
                pose = PlayerPose::parse(row[6]).ok_or_else(invalid)?;
                swimming = row[7].parse().map_err(|_| invalid())?;
                if fall_version {
                    fall_distance = row[8].parse::<f64>().map_err(|_| invalid())?;
                    if health_version {
                        health = row[9].parse().map_err(|_| invalid())?;
                        food = row[10].parse().map_err(|_| invalid())?;
                        if air_version {
                            air = row[11].parse().map_err(|_| invalid())?;
                            eye_water = row[12].parse().map_err(|_| invalid())?;
                            if food_version {
                                saturation = row[13].parse().map_err(|_| invalid())?;
                                exhaustion = row[14].parse().map_err(|_| invalid())?;
                                food_timer = row[15].parse().map_err(|_| invalid())?;
                                if !saturation.is_finite()
                                    || !(0. ..=20.).contains(&saturation)
                                    || !exhaustion.is_finite()
                                    || !(0. ..=40.).contains(&exhaustion)
                                    || food_timer > 80
                                {
                                    return Err(invalid());
                                }
                            }
                            if !(-19..=300).contains(&air) {
                                return Err(invalid());
                            }
                        }
                        if !health.is_finite() || !(0. ..=20.).contains(&health) || food > 20 {
                            return Err(invalid());
                        }
                    }
                    if !fall_distance.is_finite() || fall_distance < 0. {
                        return Err(invalid());
                    }
                }
            }
        }
        let mut snow = crate::powder::SnowState::default();
        if with_powder {
            let row = it
                .next()
                .ok_or_else(invalid)?
                .split_whitespace()
                .collect::<Vec<_>>();
            if row.len() != 5 || row[0] != "powder" {
                return Err(invalid());
            }
            snow.frozen = row[1].parse().map_err(|_| invalid())?;
            snow.stuck = row[2].parse().map_err(|_| invalid())?;
            snow.inside = row[3].parse().map_err(|_| invalid())?;
            snow.clock = row[4].parse().map_err(|_| invalid())?;
            if snow.frozen > crate::powder::FULL_FREEZE {
                return Err(invalid());
            }
        }
        let mut hotbar = HOTBAR;
        let mut hotbar_counts = [1u8; 9];
        let mut backpack = [ItemStack::EMPTY; 27];
        let mut carried = ItemStack::EMPTY;
        let mut offhand = ItemStack::EMPTY;
        let mut crafting = [ItemStack::EMPTY; 4];
        let mut table_crafting = [ItemStack::EMPTY; 9];
        let table_version = matches!(
            header,
            Some("XYO_VOXEL_WORLD 40") | Some("XYO_VOXEL_WORLD 41")
        );
        let craft_version = matches!(
            header,
            Some("XYO_VOXEL_WORLD 38")
                | Some("XYO_VOXEL_WORLD 39")
                | Some("XYO_VOXEL_WORLD 40")
                | Some("XYO_VOXEL_WORLD 41")
        );
        let offhand_version = matches!(
            header,
            Some("XYO_VOXEL_WORLD 36")
                | Some("XYO_VOXEL_WORLD 37")
                | Some("XYO_VOXEL_WORLD 38")
                | Some("XYO_VOXEL_WORLD 39")
                | Some("XYO_VOXEL_WORLD 40")
                | Some("XYO_VOXEL_WORLD 41")
        );
        let inventory_version = matches!(
            header,
            Some("XYO_VOXEL_WORLD 34")
                | Some("XYO_VOXEL_WORLD 35")
                | Some("XYO_VOXEL_WORLD 36")
                | Some("XYO_VOXEL_WORLD 37")
                | Some("XYO_VOXEL_WORLD 38")
                | Some("XYO_VOXEL_WORLD 39")
                | Some("XYO_VOXEL_WORLD 40")
                | Some("XYO_VOXEL_WORLD 41")
        );
        let stack_version = matches!(
            header,
            Some("XYO_VOXEL_WORLD 32")
                | Some("XYO_VOXEL_WORLD 33")
                | Some("XYO_VOXEL_WORLD 34")
                | Some("XYO_VOXEL_WORLD 35")
                | Some("XYO_VOXEL_WORLD 36")
                | Some("XYO_VOXEL_WORLD 37")
                | Some("XYO_VOXEL_WORLD 38")
                | Some("XYO_VOXEL_WORLD 39")
                | Some("XYO_VOXEL_WORLD 40")
                | Some("XYO_VOXEL_WORLD 41")
        );
        if max_id >= DANDELION {
            let line = it.next().ok_or_else(invalid)?;
            let slots = line
                .strip_prefix("hotbar ")
                .ok_or_else(invalid)?
                .split_whitespace()
                .map(|x| x.parse::<NativeId>().map_err(|_| invalid()))
                .collect::<io::Result<Vec<_>>>()?;
            if slots.len() != 9
                || !slots.iter().all(|b| {
                    item_valid(*b)
                        && (*b <= max_id
                            || ((food_item(*b)
                                || *b == STICK
                                || tool_item(*b)
                                || *b >= RAW_COPPER)
                                && stack_version)
                            || bucket_item(*b)
                                && matches!(
                                    header,
                                    Some("XYO_VOXEL_WORLD 14")
                                        | Some("XYO_VOXEL_WORLD 15")
                                        | Some("XYO_VOXEL_WORLD 16")
                                        | Some("XYO_VOXEL_WORLD 17")
                                        | Some("XYO_VOXEL_WORLD 18")
                                        | Some("XYO_VOXEL_WORLD 19")
                                        | Some("XYO_VOXEL_WORLD 20")
                                        | Some("XYO_VOXEL_WORLD 21")
                                        | Some("XYO_VOXEL_WORLD 22")
                                        | Some("XYO_VOXEL_WORLD 23")
                                        | Some("XYO_VOXEL_WORLD 24")
                                        | Some("XYO_VOXEL_WORLD 25")
                                        | Some("XYO_VOXEL_WORLD 26")
                                        | Some("XYO_VOXEL_WORLD 27")
                                        | Some("XYO_VOXEL_WORLD 28")
                                        | Some("XYO_VOXEL_WORLD 29")
                                        | Some("XYO_VOXEL_WORLD 30")
                                        | Some("XYO_VOXEL_WORLD 31")
                                        | Some("XYO_VOXEL_WORLD 32")
                                        | Some("XYO_VOXEL_WORLD 33")
                                        | Some("XYO_VOXEL_WORLD 34")
                                        | Some("XYO_VOXEL_WORLD 35")
                                        | Some("XYO_VOXEL_WORLD 36")
                                        | Some("XYO_VOXEL_WORLD 37")
                                        | Some("XYO_VOXEL_WORLD 38")
                                        | Some("XYO_VOXEL_WORLD 39")
                                        | Some("XYO_VOXEL_WORLD 40")
                                        | Some("XYO_VOXEL_WORLD 41")
                                ))
                })
            {
                return Err(invalid());
            }
            hotbar.copy_from_slice(&slots);
        }
        if stack_version {
            let slots = it
                .next()
                .ok_or_else(invalid)?
                .strip_prefix("stack_counts ")
                .ok_or_else(invalid)?
                .split_whitespace()
                .map(|n| n.parse::<u8>().map_err(|_| invalid()))
                .collect::<io::Result<Vec<_>>>()?;
            if slots.len() != 9
                || slots.iter().enumerate().any(|(i, &n)| {
                    if hotbar[i] == AIR {
                        n != 0
                    } else if inventory_version {
                        n == 0 || n > max_stack(hotbar[i])
                    } else if food_item(hotbar[i]) {
                        n == 0 || n > 64
                    } else {
                        n != 1
                    }
                })
            {
                return Err(invalid());
            }
            hotbar_counts.copy_from_slice(&slots);
            if inventory_version {
                let parse = |id: &str, count: &str| -> io::Result<ItemStack> {
                    let id = id.parse::<NativeId>().map_err(|_| invalid())?;
                    let count = count.parse::<u8>().map_err(|_| invalid())?;
                    if !item_valid(id)
                        || ItemStack::new(id, count)
                            != (ItemStack {
                                id,
                                count,
                                damage: 0,
                            })
                    {
                        return Err(invalid());
                    }
                    Ok(ItemStack {
                        id,
                        count,
                        damage: 0,
                    })
                };
                let bag = it
                    .next()
                    .ok_or_else(invalid)?
                    .strip_prefix("inventory ")
                    .ok_or_else(invalid)?
                    .split_whitespace()
                    .map(|v| {
                        let (a, b) = v.split_once(':').ok_or_else(invalid)?;
                        parse(a, b)
                    })
                    .collect::<io::Result<Vec<_>>>()?;
                if bag.len() != 27 {
                    return Err(invalid());
                }
                backpack.copy_from_slice(&bag);
                let c = it
                    .next()
                    .ok_or_else(invalid)?
                    .strip_prefix("carried ")
                    .ok_or_else(invalid)?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if c.len() != 2 {
                    return Err(invalid());
                }
                carried = parse(c[0], c[1])?;
                if offhand_version {
                    let c = it
                        .next()
                        .ok_or_else(invalid)?
                        .strip_prefix("offhand ")
                        .ok_or_else(invalid)?
                        .split_whitespace()
                        .collect::<Vec<_>>();
                    if c.len() != 2 {
                        return Err(invalid());
                    }
                    offhand = parse(c[0], c[1])?;
                    if craft_version {
                        let c = it
                            .next()
                            .ok_or_else(invalid)?
                            .strip_prefix("crafting ")
                            .ok_or_else(invalid)?
                            .split_whitespace()
                            .map(|v| {
                                let (a, b) = v.split_once(':').ok_or_else(invalid)?;
                                parse(a, b)
                            })
                            .collect::<io::Result<Vec<_>>>()?;
                        if c.len() != 4 {
                            return Err(invalid());
                        }
                        crafting.copy_from_slice(&c);
                        if table_version {
                            let c = it
                                .next()
                                .ok_or_else(invalid)?
                                .strip_prefix("table_crafting ")
                                .ok_or_else(invalid)?
                                .split_whitespace()
                                .map(|v| {
                                    let (a, b) = v.split_once(':').ok_or_else(invalid)?;
                                    parse(a, b)
                                })
                                .collect::<io::Result<Vec<_>>>()?;
                            if c.len() != 9 {
                                return Err(invalid());
                            }
                            table_crafting.copy_from_slice(&c);
                        }
                    }
                }
            }
        } else {
            for i in 0..9 {
                if hotbar[i] == AIR {
                    hotbar_counts[i] = 0;
                }
            }
        }

        let mut hotbar_damage = [0u16; 9];
        if with_tools {
            let vals = it
                .next()
                .ok_or_else(invalid)?
                .strip_prefix("item_damage ")
                .ok_or_else(invalid)?
                .split_whitespace()
                .map(|v| v.parse::<u16>().map_err(|_| invalid()))
                .collect::<io::Result<Vec<_>>>()?;
            if vals.len() != 52 {
                return Err(invalid());
            }
            for (i, d) in vals.into_iter().enumerate() {
                let stack = match i {
                    0..=26 => backpack[i],
                    27..=35 => ItemStack::new(hotbar[i - 27], hotbar_counts[i - 27]),
                    36 => offhand,
                    37..=40 => crafting[i - 37],
                    41 => ItemStack::EMPTY,
                    42..=50 => table_crafting[i - 42],
                    _ => carried,
                };
                if d != 0 && (!tool_item(stack.id) || d >= max_damage(stack.id)) {
                    return Err(invalid());
                }
                match i {
                    0..=26 => backpack[i] = stack.with_damage(d),
                    27..=35 => hotbar_damage[i - 27] = d,
                    36 => offhand = stack.with_damage(d),
                    37..=40 => crafting[i - 37] = stack.with_damage(d),
                    41 => {}
                    42..=50 => table_crafting[i - 42] = stack.with_damage(d),
                    _ => carried = stack.with_damage(d),
                }
            }
        }
        if matches!(
            header,
            Some("XYO_VOXEL_WORLD 10")
                | Some("XYO_VOXEL_WORLD 11")
                | Some("XYO_VOXEL_WORLD 12")
                | Some("XYO_VOXEL_WORLD 13")
                | Some("XYO_VOXEL_WORLD 14")
                | Some("XYO_VOXEL_WORLD 15")
                | Some("XYO_VOXEL_WORLD 16")
                | Some("XYO_VOXEL_WORLD 17")
                | Some("XYO_VOXEL_WORLD 18")
                | Some("XYO_VOXEL_WORLD 19")
                | Some("XYO_VOXEL_WORLD 20")
                | Some("XYO_VOXEL_WORLD 21")
                | Some("XYO_VOXEL_WORLD 22")
                | Some("XYO_VOXEL_WORLD 23")
                | Some("XYO_VOXEL_WORLD 24")
                | Some("XYO_VOXEL_WORLD 25")
                | Some("XYO_VOXEL_WORLD 26")
                | Some("XYO_VOXEL_WORLD 27")
                | Some("XYO_VOXEL_WORLD 28")
                | Some("XYO_VOXEL_WORLD 29")
                | Some("XYO_VOXEL_WORLD 30")
                | Some("XYO_VOXEL_WORLD 31")
                | Some("XYO_VOXEL_WORLD 32")
                | Some("XYO_VOXEL_WORLD 33")
                | Some("XYO_VOXEL_WORLD 34")
                | Some("XYO_VOXEL_WORLD 35")
                | Some("XYO_VOXEL_WORLD 36")
                | Some("XYO_VOXEL_WORLD 37")
                | Some("XYO_VOXEL_WORLD 38")
                | Some("XYO_VOXEL_WORLD 39")
                | Some("XYO_VOXEL_WORLD 40")
                | Some("XYO_VOXEL_WORLD 41")
        ) {
            let p = it
                .next()
                .ok_or_else(invalid)?
                .split_whitespace()
                .collect::<Vec<_>>();
            if p.len() != 4 || p[0] != "water_clock" {
                return Err(invalid());
            }
            w.water_running = true;
            w.water_tick = p[1].parse().map_err(|_| invalid())?;
            w.water_queue.sequence = p[2].parse().map_err(|_| invalid())?;
            let count = p[3].parse::<usize>().map_err(|_| invalid())?;
            if count > 1_000_000 {
                return Err(invalid());
            }
            for _ in 0..count {
                let q = it
                    .next()
                    .ok_or_else(invalid)?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if q.len() != 6 || q[0] != "water_pending" {
                    return Err(invalid());
                }
                let due = q[1].parse().map_err(|_| invalid())?;
                let order = q[2].parse().map_err(|_| invalid())?;
                let x = q[3].parse::<i32>().map_err(|_| invalid())?;
                let y = q[4].parse::<i32>().map_err(|_| invalid())?;
                let z = q[5].parse::<i32>().map_err(|_| invalid())?;
                if x.unsigned_abs() > 30_000_000
                    || z.unsigned_abs() > 30_000_000
                    || y < w.min_y()
                    || y >= w.max_y()
                    || !w.water_queue.restore_event(due, order, (x, y, z))
                {
                    return Err(invalid());
                }
            }
        }
        if matches!(
            header,
            Some("XYO_VOXEL_WORLD 12")
                | Some("XYO_VOXEL_WORLD 13")
                | Some("XYO_VOXEL_WORLD 14")
                | Some("XYO_VOXEL_WORLD 15")
                | Some("XYO_VOXEL_WORLD 16")
                | Some("XYO_VOXEL_WORLD 17")
                | Some("XYO_VOXEL_WORLD 18")
                | Some("XYO_VOXEL_WORLD 19")
                | Some("XYO_VOXEL_WORLD 20")
                | Some("XYO_VOXEL_WORLD 21")
                | Some("XYO_VOXEL_WORLD 22")
                | Some("XYO_VOXEL_WORLD 23")
                | Some("XYO_VOXEL_WORLD 24")
                | Some("XYO_VOXEL_WORLD 25")
                | Some("XYO_VOXEL_WORLD 26")
                | Some("XYO_VOXEL_WORLD 27")
                | Some("XYO_VOXEL_WORLD 28")
                | Some("XYO_VOXEL_WORLD 29")
                | Some("XYO_VOXEL_WORLD 30")
                | Some("XYO_VOXEL_WORLD 31")
                | Some("XYO_VOXEL_WORLD 32")
                | Some("XYO_VOXEL_WORLD 33")
                | Some("XYO_VOXEL_WORLD 34")
                | Some("XYO_VOXEL_WORLD 35")
                | Some("XYO_VOXEL_WORLD 36")
                | Some("XYO_VOXEL_WORLD 37")
                | Some("XYO_VOXEL_WORLD 38")
                | Some("XYO_VOXEL_WORLD 39")
                | Some("XYO_VOXEL_WORLD 40")
                | Some("XYO_VOXEL_WORLD 41")
        ) {
            let p = it
                .next()
                .ok_or_else(invalid)?
                .split_whitespace()
                .collect::<Vec<_>>();
            if p.len() != 4 || p[0] != "lava_clock" {
                return Err(invalid());
            }
            w.fast_lava = p[1].parse().map_err(|_| invalid())?;
            w.lava_queue.sequence = p[2].parse().map_err(|_| invalid())?;
            let count = p[3].parse::<usize>().map_err(|_| invalid())?;
            if count > 1_000_000 {
                return Err(invalid());
            }
            for _ in 0..count {
                let q = it
                    .next()
                    .ok_or_else(invalid)?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if q.len() != 6 || q[0] != "lava_pending" {
                    return Err(invalid());
                }
                let due = q[1].parse().map_err(|_| invalid())?;
                let order = q[2].parse().map_err(|_| invalid())?;
                let x = q[3].parse::<i32>().map_err(|_| invalid())?;
                let y = q[4].parse::<i32>().map_err(|_| invalid())?;
                let z = q[5].parse::<i32>().map_err(|_| invalid())?;
                if x.unsigned_abs() > 30_000_000
                    || z.unsigned_abs() > 30_000_000
                    || y < w.min_y()
                    || y >= w.max_y()
                    || !w.lava_queue.restore_event(due, order, (x, y, z))
                {
                    return Err(invalid());
                }
            }
        }
        if w.water_tick > i64::MAX as u64
            || w.water_queue
                .pending
                .keys()
                .chain(w.lava_queue.pending.keys())
                .any(|(due, _)| *due > i64::MAX as u64)
        {
            return Err(invalid());
        }
        if with_mixed_fluid {
            use crate::{
                fluid::FluidKind,
                fluid_scheduler::{ChunkTicks, MixedFluidTicks, Priority, Saved, chunk_key},
            };
            let row = it
                .next()
                .ok_or_else(invalid)?
                .split_whitespace()
                .collect::<Vec<_>>();
            if row.len() != 2 || row[0] != "mixed_fluid" {
                return Err(invalid());
            }
            let count = row[1].parse::<usize>().map_err(|_| invalid())?;
            if count == 0 || count != w.pending_water_ticks() {
                return Err(invalid());
            }
            let mut refs = BTreeMap::new();
            for (kind, q) in [(0, &w.water_queue), (1, &w.lava_queue)] {
                for (&(due, local), &p) in &q.pending {
                    refs.insert((kind, local), (due, p));
                }
            }
            let mut by_chunk = BTreeMap::<u64, Vec<Saved>>::new();
            let now = w.water_tick as i64;
            let mut previous_key = None;
            for _ in 0..count {
                let row = it
                    .next()
                    .ok_or_else(invalid)?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if row.len() != 4 || row[0] != "mixed_fluid_pending" {
                    return Err(invalid());
                }
                let (k, kind) = match row[1] {
                    "water" => (0, FluidKind::Water),
                    "lava" => (1, FluidKind::Lava),
                    _ => return Err(invalid()),
                };
                let local = row[2].parse::<u64>().map_err(|_| invalid())?;
                let priority = Priority::parse(row[3]).ok_or_else(invalid)?;
                let (due, pos) = refs.remove(&(k, local)).ok_or_else(invalid)?;
                let key = chunk_key(pos);
                if previous_key.is_some_and(|prev| prev > key) {
                    return Err(invalid());
                }
                previous_key = Some(key);
                let delay = i32::try_from(due as i64 - now).map_err(|_| invalid())?;
                by_chunk.entry(key).or_default().push(Saved {
                    kind,
                    pos,
                    delay,
                    priority,
                });
            }
            if !refs.is_empty() {
                return Err(invalid());
            }
            for rows in by_chunk.values() {
                ChunkTicks::unpack(rows, now).map_err(|_| invalid())?;
            }
            w.parked_fluid = by_chunk;
            w.mixed_fluid = MixedFluidTicks::default();
            w.mixed_fluid_sequence = 0;
            w.mixed_fluid_revisions = w.fluid_revisions();
        } else {
            let (core, next) = w.legacy_fluid_core().map_err(|_| invalid())?;
            let now = w.water_tick as i64;
            for key in core.keys() {
                let ticks = core.drain_order(key).unwrap();
                if ticks.iter().any(|t| i32::try_from(t.due - now).is_err()) {
                    return Err(invalid());
                }
                let rows = core.pack(key, now).unwrap();
                if !rows.is_empty() {
                    w.parked_fluid.insert(key, rows);
                }
            }
            w.mixed_fluid = Default::default();
            w.mixed_fluid_sequence = next;
            w.mixed_fluid_revisions = w.fluid_revisions();
        }
        if with_drops {
            let row = it
                .next()
                .ok_or_else(invalid)?
                .split_whitespace()
                .collect::<Vec<_>>();
            if row.len() != 3 || row[0] != "drops" {
                return Err(invalid());
            }
            w.drop_sequence = row[1].parse().map_err(|_| invalid())?;
            let count: usize = row[2].parse().map_err(|_| invalid())?;
            if count > 100000 {
                return Err(invalid());
            }
            for _ in 0..count {
                w.drops.push(
                    crate::drops::DropEntity::decode(it.next().ok_or_else(invalid)?)
                        .ok_or_else(invalid)?,
                );
            }
            // Original NBT does not persist transient runtime Entity ID or tickCount.
            // New native v86/v87 uses a fresh phase on load; older native saves
            // retain their legacy read policy, with no item/position/wear loss.
            if with_source_drop_runtime {
                crate::drops::reset_reopened_runtime(&mut w.drops);
            }
        }
        if with_projectiles {
            let row = it
                .next()
                .ok_or_else(invalid)?
                .split_whitespace()
                .collect::<Vec<_>>();
            if row.len() != 2 || row[0] != "snowballs" {
                return Err(invalid());
            }
            let count = row[1].parse::<usize>().map_err(|_| invalid())?;
            if count > 100000 {
                return Err(invalid());
            }
            for _ in 0..count {
                w.snowballs.push(
                    crate::snowball::Snowball::decode(it.next().ok_or_else(invalid)?)
                        .ok_or_else(invalid)?,
                );
            }
        }
        if with_random {
            let row = it
                .next()
                .ok_or_else(invalid)?
                .split_whitespace()
                .collect::<Vec<_>>();
            if row.len() != 2 || row[0] != "loot_rngs" {
                return Err(invalid());
            }
            let n = row[1].parse::<usize>().map_err(|_| invalid())?;
            // Bound by every implemented distinct source random sequence, not a stale early-catalog count.
            let allowed = playable_block_ids()
                .filter(|&id| crate::mining::random_key(id).is_some())
                .chain([COPPER_ORE])
                .collect::<std::collections::BTreeSet<_>>();
            if (n == 0 && !with_farm) || n > allowed.len() {
                return Err(invalid());
            }
            for _ in 0..n {
                let row = it
                    .next()
                    .ok_or_else(invalid)?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if row.len() != 4 || row[0] != "loot_rng" {
                    return Err(invalid());
                }
                let id = row[1].parse::<NativeId>().map_err(|_| invalid())?;
                let rng = crate::worldgen::Xoroshiro::from_words(
                    row[2].parse().map_err(|_| invalid())?,
                    row[3].parse().map_err(|_| invalid())?,
                )
                .ok_or_else(invalid)?;
                if id == COPPER_ORE {
                    if w.copper_rng.replace(rng).is_some() {
                        return Err(invalid());
                    }
                } else if crate::mining::random_key(id).is_none()
                    || w.random_loot.insert(id, rng).is_some()
                {
                    return Err(invalid());
                }
            }
        } else if with_copper {
            let row = it
                .next()
                .ok_or_else(invalid)?
                .split_whitespace()
                .collect::<Vec<_>>();
            if row.len() != 3 || row[0] != "copper_rng" {
                return Err(invalid());
            }
            w.copper_rng = Some(
                crate::worldgen::Xoroshiro::from_words(
                    row[1].parse().map_err(|_| invalid())?,
                    row[2].parse().map_err(|_| invalid())?,
                )
                .ok_or_else(invalid)?,
            );
        }
        if with_farm {
            let row = it
                .next()
                .ok_or_else(invalid)?
                .split_whitespace()
                .collect::<Vec<_>>();
            if with_falling && row == ["farm_random", "none"] {
            } else {
                if row.len() != 3 || row[0] != "farm_random" {
                    return Err(invalid());
                }
                let selector = row[1].parse().map_err(|_| invalid())?;
                let random = row[2].parse::<u64>().map_err(|_| invalid())?;
                if random >= 1u64 << 48 {
                    return Err(invalid());
                }
                w.farm_random = Some(crate::farm::FarmRandom { selector, random });
            }
        }
        if with_falling {
            let row = it
                .next()
                .ok_or_else(invalid)?
                .split_whitespace()
                .collect::<Vec<_>>();
            if row.len() != 5 || row[0] != "falling" {
                return Err(invalid());
            }
            w.falling.tick = row[1].parse().map_err(|_| invalid())?;
            w.falling.sequence = row[2].parse().map_err(|_| invalid())?;
            let n = row[3].parse::<usize>().map_err(|_| invalid())?;
            let m = row[4].parse::<usize>().map_err(|_| invalid())?;
            if n > 100000 || m > 100000 {
                return Err(invalid());
            }
            for _ in 0..n {
                let row = it
                    .next()
                    .ok_or_else(invalid)?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if row.len() != 7 || row[0] != "fall_pending" {
                    return Err(invalid());
                }
                let due = row[1].parse().map_err(|_| invalid())?;
                let order = row[2].parse::<u64>().map_err(|_| invalid())?;
                let p = (
                    row[3].parse::<i32>().map_err(|_| invalid())?,
                    row[4].parse::<i32>().map_err(|_| invalid())?,
                    row[5].parse::<i32>().map_err(|_| invalid())?,
                );
                let b = row[6].parse::<NativeId>().map_err(|_| invalid())?;
                if !crate::falling::gravity_block(b) && crate::pointed::profile(b).is_none()
                    || order == 0
                    || order > w.falling.sequence
                    || w.falling.pending.insert((due, order), (p, b)).is_some()
                {
                    return Err(invalid());
                }
            }
            for _ in 0..m {
                let row = it
                    .next()
                    .ok_or_else(invalid)?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if row.len() != 7 || row[0] != "fall_body" {
                    return Err(invalid());
                }
                let b = crate::falling::Body {
                    b: row[1].parse().map_err(|_| invalid())?,
                    x: row[2].parse().map_err(|_| invalid())?,
                    z: row[3].parse().map_err(|_| invalid())?,
                    y: row[4].parse().map_err(|_| invalid())?,
                    velocity: row[5].parse().map_err(|_| invalid())?,
                    time: row[6].parse().map_err(|_| invalid())?,
                };
                if !crate::falling::gravity_block(b.b) && crate::pointed::profile(b.b).is_none()
                    || !b.y.is_finite()
                    || !b.velocity.is_finite()
                    || b.time > 600
                {
                    return Err(invalid());
                }
                w.falling.bodies.push(b);
            }
        }

        if with_furnaces {
            let row = it
                .next()
                .ok_or_else(invalid)?
                .split_whitespace()
                .collect::<Vec<_>>();
            if row.len() != 2 || row[0] != "furnaces" {
                return Err(invalid());
            }
            let n = row[1].parse::<usize>().map_err(|_| invalid())?;
            if (n == 0 && !with_powder) || n > 100000 {
                return Err(invalid());
            }
            for _ in 0..n {
                let row = it
                    .next()
                    .ok_or_else(invalid)?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if !matches!(row.len(), 19 | 22 | 23 | 25 | 28 | 29) || row[0] != "furnace" {
                    return Err(invalid());
                }
                let pos = (
                    row[1].parse().map_err(|_| invalid())?,
                    row[2].parse().map_err(|_| invalid())?,
                    row[3].parse().map_err(|_| invalid())?,
                );
                let f = crate::furnace::Furnace::decode(&row[4..]).ok_or_else(invalid)?;
                if w.furnaces.insert(pos, f).is_some() {
                    return Err(invalid());
                }
            }
        }
        if with_clock {
            w.clock =
                crate::clock::Clock::decode(it.next().ok_or_else(invalid)?).ok_or_else(invalid)?;
        }
        if with_weather {
            (w.weather, w.weather_rng) =
                crate::weather::Weather::decode(it.next().ok_or_else(invalid)?)
                    .ok_or_else(invalid)?;
        }
        if with_leaf {
            let v = it
                .next()
                .ok_or_else(invalid)?
                .split_whitespace()
                .collect::<Vec<_>>();
            if v.len() != 5 || v[0] != "leaf_clock" {
                return Err(invalid());
            }
            w.leaf_queue.tick = v[1].parse().map_err(|_| invalid())?;
            w.leaf_queue.seq = v[2].parse().map_err(|_| invalid())?;
            let pending = v[3].parse::<usize>().map_err(|_| invalid())?;
            let tracked = v[4].parse::<usize>().map_err(|_| invalid())?;
            if pending > 10_000_000 || tracked > 10_000_000 {
                return Err(invalid());
            }
            for _ in 0..pending {
                let v = it
                    .next()
                    .ok_or_else(invalid)?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if !(v.len() == 6 || v.len() == 7) || v[0] != "leaf_tick" {
                    return Err(invalid());
                }
                let p = (
                    v[1].parse::<i32>().map_err(|_| invalid())?,
                    v[2].parse::<i32>().map_err(|_| invalid())?,
                    v[3].parse::<i32>().map_err(|_| invalid())?,
                );
                let due = v[4].parse().map_err(|_| invalid())?;
                let seq = v[5].parse().map_err(|_| invalid())?;
                let kind = if v.len() == 7 {
                    v[6].parse().map_err(|_| invalid())?
                } else {
                    LEAVES
                };
                if kind == crate::farmland_neighbor::KIND && !with_farmland {
                    return Err(invalid());
                }
                if p.0.unsigned_abs() > 30_000_000
                    || p.2.unsigned_abs() > 30_000_000
                    || !(w.min_y()..w.max_y()).contains(&p.1)
                    || !w.leaf_queue.insert_loaded_species(p, due, seq, kind)
                {
                    return Err(invalid());
                }
            }
            for _ in 0..tracked {
                let v = it
                    .next()
                    .ok_or_else(invalid)?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if v.len() != 4 || v[0] != "leaf_random" {
                    return Err(invalid());
                }
                let p = (
                    v[1].parse::<i32>().map_err(|_| invalid())?,
                    v[2].parse::<i32>().map_err(|_| invalid())?,
                    v[3].parse::<i32>().map_err(|_| invalid())?,
                );
                if p.0.unsigned_abs() > 30_000_000
                    || p.2.unsigned_abs() > 30_000_000
                    || !(w.min_y()..w.max_y()).contains(&p.1)
                    || !w.leaf_queue.tracked.insert(p)
                {
                    return Err(invalid());
                }
            }
        }
        if with_hive {
            let v = it
                .next()
                .ok_or_else(invalid)?
                .split_whitespace()
                .collect::<Vec<_>>();
            if v.len() != 2 || v[0] != "generated_hives" {
                return Err(invalid());
            }
            let n = v[1].parse::<usize>().map_err(|_| invalid())?;
            if n > 10_000_000 {
                return Err(invalid());
            }
            let min = w.min_y();
            let max = w.max_y();
            for _ in 0..n {
                w.generated_hives
                    .parse_row(it.next().ok_or_else(invalid)?, min, max)
                    .ok_or_else(invalid)?;
            }
        }
        let mut palette = Vec::new();
        let mut expected = BTreeMap::new();
        let mut seen_block = false;
        for l in it {
            if named {
                if let Some(line) = l.strip_prefix("state ") {
                    if seen_block {
                        return Err(invalid());
                    }
                    let (id, data) = line.split_once(' ').ok_or_else(invalid)?;
                    if id.parse::<usize>().ok() != Some(palette.len()) {
                        return Err(invalid());
                    }
                    let state = crate::palette::State::parse(
                        &serde_json::from_str(data).map_err(|_| invalid())?,
                    )
                    .map_err(|_| invalid())?;
                    let projection =
                        crate::palette::native_projection(&state).ok_or_else(|| {
                            io::Error::new(
                                io::ErrorKind::InvalidData,
                                format!(
                                    "Unimplemented playable block state {}",
                                    crate::registry::key(&state.name, &state.properties)
                                ),
                            )
                        })?;
                    if (projection > max_id && !(with_wide && block_valid(projection)))
                        || palette.iter().any(|(_, s)| s == &state)
                    {
                        return Err(invalid());
                    }
                    palette.push((projection, state));
                    continue;
                }
            }
            seen_block = true;
            let v = l.split_whitespace().collect::<Vec<_>>();
            if v.len() != 5 || v[0] != "block" {
                return Err(invalid());
            }
            let x = v[1].parse::<i32>().map_err(|_| invalid())?;
            let y = v[2].parse::<i32>().map_err(|_| invalid())?;
            let z = v[3].parse::<i32>().map_err(|_| invalid())?;
            let b = if named {
                let (projection, state) = palette
                    .get(v[4].parse::<usize>().map_err(|_| invalid())?)
                    .ok_or_else(invalid)?;
                expected.insert((x, y, z), state.clone());
                *projection
            } else {
                v[4].parse::<NativeId>().map_err(|_| invalid())?
            };
            if !((w.min_y() + 1)..w.max_y()).contains(&y)
                || (b > max_id && !(with_wide && block_valid(b)))
                || x.unsigned_abs() > 30_000_000
                || z.unsigned_abs() > 30_000_000
            {
                return Err(invalid());
            }
            w.edits.insert((x, y, z), b);
        }
        // Validate only recorded generated hive state. Calling get here may generate unseen neighboring origins, mutate pending leaf requests, and advance the restored queue before any exploration.
        for &p in w.generated_hives.nests.keys() {
            let recorded = w.edits.get(&p).copied().or_else(|| {
                w.source
                    .as_ref()
                    .and_then(|s| s.borrow().recorded_decoration_cell(p))
            });
            if recorded.and_then(crate::hive::profile).is_none() {
                return Err(invalid());
            }
        }
        for (p, state) in expected {
            if crate::palette::effective_state(&w, p, w.get(p.0, p.1, p.2)) != state {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Saved derived state disagrees with native world neighbors",
                ));
            }
        }
        if matches!(
            header,
            Some("XYO_VOXEL_WORLD 10") | Some("XYO_VOXEL_WORLD 11")
        ) {
            let lava: Vec<_> = w
                .edits
                .iter()
                .filter_map(|(&p, &b)| {
                    fluid_state(b)
                        .filter(|(k, _)| *k == crate::fluid::FluidKind::Lava)
                        .map(|(k, _)| (p, k))
                })
                .collect();
            for (p, k) in lava {
                w.schedule_fluid(p, k);
            }
        }
        if matches!(
            header,
            Some("XYO_VOXEL_WORLD 16") | Some("XYO_VOXEL_WORLD 17")
        ) {
            let wet: Vec<_> = w
                .edits
                .iter()
                .filter_map(|(&p, &b)| wet_slab(b).then_some(p))
                .collect();
            for p in wet {
                w.schedule_fluid(p, crate::fluid::FluidKind::Water);
            }
        }
        // A save can be written before the first simulation frame. Its empty initial queues
        // must not suppress source fluid scheduling after reopening.
        if explicit_empty_initial_fluid
            && (!w.water_running
                || w.water_tick != 0
                || w.water_queue.sequence != 0
                || w.lava_queue.sequence != 0
                || !w.water_queue.pending.is_empty()
                || !w.lava_queue.pending.is_empty()
                || !w.edits.values().any(|&b| contained_fluid(b).is_some()))
        {
            return Err(invalid());
        }
        if !explicit_empty_initial_fluid
            && w.water_running
            && w.water_tick == 0
            && w.water_queue.sequence == 0
            && w.lava_queue.sequence == 0
        {
            w.water_running = false;
            w.begin_water_clock();
        }
        w.death_rule = death_rule;
        Ok((
            w,
            Player {
                death_view,
                death_camera_previous_position: None,
                death_cause,
                fire_ticks: player_fire,
                extinguish_sound_cooldown: 0,
                water_effect_random: None,
                water_entry: Default::default(),
                void_damage: crate::void_source::IsolatedVoidCooldown::load_hurt_only(void_hurt),
                motion_position: Some([vals[0], vals[1], vals[2]]),
                motion_velocity,
                jump_delay,
                fall_distance,
                health,
                food,
                saturation,
                exhaustion,
                food_timer,
                air,
                // Original fresh loaded entity fluid tracker is empty until its next update.
                eye_water: if with_player_fire { false } else { eye_water },
                pose,
                swimming,
                snow,
                camera_eye_override: None,
                x: vals[0] as f32,
                y: vals[1] as f32,
                z: vals[2] as f32,
                yaw: vals[3] as f32,
                pitch: vals[4] as f32,
                vy: motion_velocity.map_or(0., |v| v[1] as f32),
                grounded,
                selected,
                hotbar,
                hotbar_counts,
                hotbar_damage,
                backpack,
                carried,
                offhand,
                crafting,
                table_crafting,
            },
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negative_chunk_and_determinism() {
        assert_eq!(World::key(-1, -16), (-1, -1));
        let mut w = World::new(263);
        let p = (-1, 20, -17);
        let b = w.get(p.0, p.1, p.2);
        w.load_chunk(World::key(p.0, p.2));
        assert_eq!(w.get(p.0, p.1, p.2), b);
    }
    #[test]
    fn edit_persist_and_raycast() {
        let mut w = World::new(263);
        let p = (15, 60, 0);
        assert!(w.set(p, STONE));
        assert!(w.dirty.contains(&(1, 0)));
        let hit = w.ray([15.5, 60.5, 3.5], [0.0, 0.0, -1.0], 5.0).unwrap();
        assert_eq!(hit, (p, (15, 60, 1)));
        let path = std::env::temp_dir().join(format!("xyocraft2641-{}.world", std::process::id()));
        let mut player = w.spawn();
        player.x = 41.5;
        w.save(&path, &player).unwrap();
        let (restored, loaded) = World::restore(&path).unwrap();
        assert_eq!(restored.get(p.0, p.1, p.2), STONE);
        assert_eq!(loaded.x, 41.5);
        assert!(w.set(p, AIR));
        assert!(!w.edits.contains_key(&p));
        w.save(&path, &player).unwrap();
        assert_eq!(World::restore(&path).unwrap().0.get(p.0, p.1, p.2), AIR);
        let _ = fs::remove_file(path);
    }
    #[test]
    fn pure_fluid_state_persistence_collision_and_block_interaction() {
        use crate::fluid::FluidKind;
        let mut w = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![AIR],
            },
        );
        for (k, start) in [(FluidKind::Water, -16), (FluidKind::Lava, 1)] {
            for l in 0..16 {
                let q = (start + l as i32, 2, 0);
                assert!(w.set(q, fluid_id(k, l)));
                assert!(w.boxes(q).iter().all(Option::is_none));
                assert!(!w.solid_body(q.0 as f32 + 0.5, 2.1, 0.5));
                assert!(!occludes(fluid_id(k, l), 0, (0., 1.)));
                assert_eq!(
                    crate::palette::native_projection(crate::palette::game_state(fluid_id(k, l))),
                    Some(fluid_id(k, l))
                );
            }
        }
        assert!(w.set((-1, 1, 0), STONE));
        assert_eq!(
            w.ray([-0.5, 4.5, 0.5], [0., -1., 0.], 5.).unwrap().0,
            (-1, 1, 0)
        );
        let p = Player {
            death_view: crate::death_camera::DeathView::default(),
            death_camera_previous_position: None,
            death_cause: crate::death_rule::Cause::Unknown,
            fire_ticks: 0,
            extinguish_sound_cooldown: 0,
            water_effect_random: None,
            water_entry: Default::default(),
            void_damage: crate::void_source::IsolatedVoidCooldown::default(),
            motion_position: None,
            motion_velocity: None,
            jump_delay: 0,
            fall_distance: 0.,
            health: 20.,
            food: 20,
            air: 300,
            saturation: 5.,
            exhaustion: 0.,
            food_timer: 0,
            eye_water: false,
            pose: PlayerPose::Standing,
            swimming: false,
            snow: Default::default(),
            camera_eye_override: None,
            x: -0.5,
            y: 4.,
            z: 0.5,
            yaw: 0.,
            pitch: -89.,
            vy: 0.,
            grounded: false,
            selected: 2,
            hotbar: HOTBAR,
            hotbar_counts: [1; 9],
            hotbar_damage: [0; 9],
            backpack: [crate::world::ItemStack::EMPTY; 27],
            carried: crate::world::ItemStack::EMPTY,
            offhand: crate::world::ItemStack::EMPTY,
            crafting: [crate::world::ItemStack::EMPTY; 4],
            table_crafting: [crate::world::ItemStack::EMPTY; 9],
        };
        let path =
            std::env::temp_dir().join(format!("xyocraft-fluid-{}.world", std::process::id()));
        w.stream(0., 0., 1);
        w.save(&path, &p).unwrap();
        assert!(
            fs::read_to_string(&path)
                .unwrap()
                .starts_with("XYO_VOXEL_WORLD 9\n")
        );
        let (mut w, p) = World::restore(&path).unwrap();
        w.stream(0., 0., 1);
        for (k, start) in [(FluidKind::Water, -16), (FluidKind::Lava, 1)] {
            for l in 0..16 {
                assert_eq!(w.get(start + l as i32, 2, 0), fluid_id(k, l));
            }
        }
        assert!(w.interact(&p, true));
        assert_eq!(w.get(-1, 2, 0), STONE);
        assert!(w.interact(&p, false));
        assert_eq!(w.get(-1, 2, 0), AIR);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn waterlogged_slab_fill_pickup_and_persist() {
        let mut w = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![AIR],
            },
        );
        let mut p = Player {
            death_view: crate::death_camera::DeathView::default(),
            death_camera_previous_position: None,
            death_cause: crate::death_rule::Cause::Unknown,
            fire_ticks: 0,
            extinguish_sound_cooldown: 0,
            water_effect_random: None,
            water_entry: Default::default(),
            void_damage: crate::void_source::IsolatedVoidCooldown::default(),
            motion_position: None,
            motion_velocity: None,
            jump_delay: 0,
            fall_distance: 0.,
            health: 20.,
            food: 20,
            air: 300,
            saturation: 5.,
            exhaustion: 0.,
            food_timer: 0,
            eye_water: false,
            pose: PlayerPose::Standing,
            swimming: false,
            snow: Default::default(),
            camera_eye_override: None,
            x: 0.5,
            y: 5.,
            z: 0.5,
            yaw: 0.,
            pitch: -89.,
            vy: 0.,
            grounded: false,
            selected: 0,
            hotbar: HOTBAR,
            hotbar_counts: [1; 9],
            hotbar_damage: [0; 9],
            backpack: [crate::world::ItemStack::EMPTY; 27],
            carried: crate::world::ItemStack::EMPTY,
            offhand: crate::world::ItemStack::EMPTY,
            crafting: [crate::world::ItemStack::EMPTY; 4],
            table_crafting: [crate::world::ItemStack::EMPTY; 9],
        };
        for (b, wet) in [(SLAB_BOTTOM, SLAB_WET_BOTTOM), (SLAB_TOP, SLAB_WET_TOP)] {
            w.set((0, 3, 0), b);
            p.hotbar[0] = WATER_BUCKET;
            assert!(w.interact_item(&mut p, true));
            assert_eq!(w.get(0, 3, 0), wet);
            assert_eq!(p.hotbar[0], BUCKET);
            assert_eq!(bounds(wet), bounds(b));
            assert_eq!(
                crate::palette::game_state(wet)
                    .properties
                    .get("waterlogged")
                    .unwrap(),
                "true"
            );
            assert!(w.interact_item(&mut p, true));
            assert_eq!(w.get(0, 3, 0), b);
            assert_eq!(p.hotbar[0], WATER_BUCKET);
            assert!(w.interact_item(&mut p, true));
        }
        let path =
            std::env::temp_dir().join(format!("xyocraft-slab-water-{}.world", std::process::id()));
        w.save(&path, &p).unwrap();
        assert!(
            fs::read_to_string(&path)
                .unwrap()
                .starts_with("XYO_VOXEL_WORLD 19\n")
        );
        let (mut w, mut p) = World::restore(&path).unwrap();
        assert_eq!(w.get(0, 3, 0), SLAB_WET_TOP);
        assert_eq!(w.pending_water_ticks(), 1);
        assert!(w.interact_item(&mut p, true));
        assert_eq!(w.get(0, 3, 0), SLAB_TOP);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn single_bucket_right_click_ray_save_and_restore() {
        use crate::fluid::FluidKind;
        let mut w = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![AIR],
            },
        );
        let mut p = Player {
            death_view: crate::death_camera::DeathView::default(),
            death_camera_previous_position: None,
            death_cause: crate::death_rule::Cause::Unknown,
            fire_ticks: 0,
            extinguish_sound_cooldown: 0,
            water_effect_random: None,
            water_entry: Default::default(),
            void_damage: crate::void_source::IsolatedVoidCooldown::default(),
            motion_position: None,
            motion_velocity: None,
            jump_delay: 0,
            fall_distance: 0.,
            health: 20.,
            food: 20,
            air: 300,
            saturation: 5.,
            exhaustion: 0.,
            food_timer: 0,
            eye_water: false,
            pose: PlayerPose::Standing,
            swimming: false,
            snow: Default::default(),
            camera_eye_override: None,
            x: 0.5,
            y: 5.,
            z: 0.5,
            yaw: 0.,
            pitch: -89.,
            vy: 0.,
            grounded: false,
            selected: 0,
            hotbar: HOTBAR,
            hotbar_counts: [1; 9],
            hotbar_damage: [0; 9],
            backpack: [crate::world::ItemStack::EMPTY; 27],
            carried: crate::world::ItemStack::EMPTY,
            offhand: crate::world::ItemStack::EMPTY,
            crafting: [crate::world::ItemStack::EMPTY; 4],
            table_crafting: [crate::world::ItemStack::EMPTY; 9],
        };
        p.hotbar[0] = BUCKET;
        w.set((0, 2, 0), STONE);
        w.set((0, 3, 0), fluid_id(FluidKind::Water, 0));
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.hotbar[0], WATER_BUCKET);
        assert_eq!(w.get(0, 3, 0), AIR);
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.hotbar[0], BUCKET);
        assert_eq!(w.get(0, 3, 0), WATER_START);
        w.set((0, 3, 0), WATER_START + 2);
        assert!(!w.interact_item(&mut p, true));
        assert_eq!(p.hotbar[0], BUCKET);
        w.set((0, 3, 0), LAVA_START);
        assert!(w.interact_item(&mut p, true));
        assert_eq!(p.hotbar[0], LAVA_BUCKET);
        assert!(w.interact_item(&mut p, true));
        assert_eq!(w.get(0, 3, 0), LAVA_START);
        p.hotbar[1] = WATER_BUCKET;
        p.hotbar[2] = LAVA_BUCKET;
        let path =
            std::env::temp_dir().join(format!("xyocraft-buckets-{}.world", std::process::id()));
        w.save(&path, &p).unwrap();
        assert!(
            fs::read_to_string(&path)
                .unwrap()
                .starts_with("XYO_VOXEL_WORLD 15\n")
        );
        let (_, loaded) = World::restore(&path).unwrap();
        assert_eq!(&loaded.hotbar[..3], &[BUCKET, WATER_BUCKET, LAVA_BUCKET]);
        fs::remove_file(path).unwrap();
    }
    #[test]
    fn actual_world_fluid_solidification() {
        use crate::fluid::FluidKind;
        let mut w = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![AIR],
            },
        );
        w.set((0, 4, 0), fluid_id(FluidKind::Water, 0));
        w.set((1, 4, 0), fluid_id(FluidKind::Lava, 0));
        assert_eq!(w.get(1, 4, 0), 49);
        w.set((5, 4, 0), fluid_id(FluidKind::Lava, 4));
        w.set((5, 5, 0), fluid_id(FluidKind::Water, 0));
        assert_eq!(w.get(5, 4, 0), 25);
        w.set((10, 3, 0), SOUL_SOIL);
        w.set((11, 4, 0), BLUE_ICE);
        w.set((10, 4, 0), fluid_id(FluidKind::Lava, 0));
        assert_eq!(w.get(10, 4, 0), BASALT);
        assert_eq!(crate::palette::game_state(BASALT).properties["axis"], "y");
        for p in [(30, 2, 0), (29, 3, 0), (31, 3, 0), (30, 3, -1), (30, 3, 1)] {
            w.set(p, STONE);
        }
        w.set((30, 3, 0), fluid_id(FluidKind::Water, 0));
        w.set((30, 4, 0), fluid_id(FluidKind::Lava, 0));
        w.stream(30., 0., 1);
        for _ in 0..30 {
            w.advance_water_tick();
        }
        assert_eq!(w.get(30, 3, 0), STONE);
    }
    #[test]
    fn slab_state_placement_selection_and_collision() {
        let mut w = World::new(2641);
        for x in 0..=2 {
            w.set((x, 46, 0), STONE);
        }
        let mut p = Player {
            death_view: crate::death_camera::DeathView::default(),
            death_camera_previous_position: None,
            death_cause: crate::death_rule::Cause::Unknown,
            fire_ticks: 0,
            extinguish_sound_cooldown: 0,
            water_effect_random: None,
            water_entry: Default::default(),
            void_damage: crate::void_source::IsolatedVoidCooldown::default(),
            motion_position: None,
            motion_velocity: None,
            jump_delay: 0,
            fall_distance: 0.,
            health: 20.,
            food: 20,
            air: 300,
            saturation: 5.,
            exhaustion: 0.,
            food_timer: 0,
            eye_water: false,
            pose: PlayerPose::Standing,
            swimming: false,
            snow: Default::default(),
            camera_eye_override: None,
            x: 0.5,
            y: 46.25 - 1.62,
            z: 4.5,
            yaw: 0.,
            pitch: 0.,
            vy: 0.,
            grounded: false,
            selected: 7,
            hotbar: HOTBAR,
            hotbar_counts: [1; 9],
            hotbar_damage: [0; 9],
            backpack: [crate::world::ItemStack::EMPTY; 27],
            carried: crate::world::ItemStack::EMPTY,
            offhand: crate::world::ItemStack::EMPTY,
            crafting: [crate::world::ItemStack::EMPTY; 4],
            table_crafting: [crate::world::ItemStack::EMPTY; 9],
        };
        assert!(w.interact(&p, true));
        assert_eq!(w.get(0, 46, 1), SLAB_BOTTOM);
        p.x = 1.5;
        p.y = 46.75 - 1.62;
        assert!(w.interact(&p, true));
        assert_eq!(w.get(1, 46, 1), SLAB_TOP);
        p.x = 2.5;
        p.y = 46.25 - 1.62;
        assert!(w.interact(&p, true));
        p.z = 1.5;
        p.y = 48.0;
        p.pitch = -89.;
        assert!(w.interact(&p, true));
        assert_eq!(w.get(2, 46, 1), SLAB_DOUBLE);
        assert_eq!(
            w.ray([0.5, 46.75, 4.5], [0., 0., -1.], 5.).unwrap().0,
            (0, 46, 0)
        );
        assert_eq!(
            w.ray([0.5, 46.25, 4.5], [0., 0., -1.], 5.).unwrap().0,
            (0, 46, 1)
        );
        assert_eq!(
            w.ray([1.5, 46.25, 4.5], [0., 0., -1.], 5.).unwrap().0,
            (1, 46, 0)
        );
        assert!(!w.solid_body(0.5, 46.501, 1.5));
        assert!(w.solid_body(0.5, 46.499, 1.5));
        assert!(w.solid_body(1.5, 46.501, 1.5));
        assert!(!w.solid_body(1.5, 47.001, 1.5));
        let path =
            std::env::temp_dir().join(format!("xyocraft2641-slab-{}.world", std::process::id()));
        w.save(&path, &p).unwrap();
        let (mut restored, _) = World::restore(&path).unwrap();
        assert_eq!(w.edits, restored.edits);
        p.x = 2.5;
        p.z = 4.5;
        p.y = 46.75 - 1.62;
        p.pitch = 0.;
        assert!(restored.interact(&p, false));
        assert_eq!(restored.get(2, 46, 1), AIR);
        fs::write(
            &path,
            "XYO_VOXEL_WORLD 1\nseed 2641\nplayer 0 46 0 0 0 0\nblock 0 46 1 7\n",
        )
        .unwrap();
        assert_eq!(World::restore(&path).unwrap().0.get(0, 46, 1), PLANK);
        let _ = fs::remove_file(path);
    }
    #[test]
    fn stairs_all_facing_halves_and_neighbors() {
        for f in 0..4 {
            for top in [false, true] {
                let mut w = World::new(2641);
                let p = (15, 55, 0);
                let (dx, dz) = DIRECTIONS[f];
                let anchor = (p.0 + dx, p.1, p.2 + dz);
                w.set(anchor, STONE);
                let actor = Player {
                    death_view: crate::death_camera::DeathView::default(),
                    death_camera_previous_position: None,
                    death_cause: crate::death_rule::Cause::Unknown,
                    fire_ticks: 0,
                    extinguish_sound_cooldown: 0,
                    water_effect_random: None,
                    water_entry: Default::default(),
                    void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                    motion_position: None,
                    motion_velocity: None,
                    jump_delay: 0,
                    fall_distance: 0.,
                    health: 20.,
                    food: 20,
                    air: 300,
                    saturation: 5.,
                    exhaustion: 0.,
                    food_timer: 0,
                    eye_water: false,
                    pose: PlayerPose::Standing,
                    swimming: false,
                    snow: Default::default(),
                    camera_eye_override: None,
                    x: p.0 as f32 + 0.5 - 3. * dx as f32,
                    y: p.1 as f32 + if top { 0.75 } else { 0.25 } - 1.62,
                    z: p.2 as f32 + 0.5 - 3. * dz as f32,
                    yaw: f as f32 * 90.,
                    pitch: 0.,
                    vy: 0.,
                    grounded: false,
                    selected: 8,
                    hotbar: HOTBAR,
                    hotbar_counts: [1; 9],
                    hotbar_damage: [0; 9],
                    backpack: [crate::world::ItemStack::EMPTY; 27],
                    carried: crate::world::ItemStack::EMPTY,
                    offhand: crate::world::ItemStack::EMPTY,
                    crafting: [crate::world::ItemStack::EMPTY; 4],
                    table_crafting: [crate::world::ItemStack::EMPTY; 9],
                };
                assert!(w.interact(&actor, true));
                assert_eq!(w.get(p.0, p.1, p.2), stair_id(f, top));
                assert_eq!(w.occupied_mask(p), stair_mask(f, top, 0));
                assert!(w.set(anchor, stair_id((f + 3) % 4, top)));
                assert_eq!(w.stair_shape(p, f, top), 3);
                assert_eq!(w.occupied_mask(p).count_ones(), 5);
                w.set(anchor, stair_id((f + 1) % 4, top));
                assert_eq!(w.stair_shape(p, f, top), 4);
                w.set(anchor, AIR);
                let rear = (p.0 - dx, p.1, p.2 - dz);
                w.set(rear, stair_id((f + 3) % 4, top));
                assert_eq!(w.stair_shape(p, f, top), 1);
                assert_eq!(w.occupied_mask(p).count_ones(), 7);
                w.set(rear, stair_id((f + 1) % 4, top));
                assert_eq!(w.stair_shape(p, f, top), 2);
                w.set(rear, stair_id((f + 1) % 4, !top));
                assert_eq!(w.stair_shape(p, f, top), 0);
                assert!(w.dirty.contains(&World::key(p.0, p.2)));
            }
        }
        let mut w = World::new(2641);
        w.set((0, 55, 0), stair_id(0, false));
        assert!(w.ray([0.5, 55.75, 1.5], [0., 0., -1.], 0.9).is_none());
        assert_eq!(
            w.ray([0.5, 55.75, 1.5], [0., 0., -1.], 2.).unwrap().0,
            (0, 55, 0)
        );
        assert!(!w.solid_body(0.5, 55.501, 0.9));
        assert!(w.solid_body(0.5, 55.501, 0.1));
        let path =
            std::env::temp_dir().join(format!("xyocraft2641-stairs-{}.world", std::process::id()));
        w.set((0, 55, -1), stair_id(3, false));
        w.save(&path, &w.spawn()).unwrap();
        let (r, _) = World::restore(&path).unwrap();
        assert_eq!(r.edits, w.edits);
        assert_eq!(r.stair_shape((0, 55, 0), 0, false), 3);
        let _ = fs::remove_file(path);
    }
    #[test]
    fn fence_and_plant_gameplay_inventory_persistence() {
        let mut w = World::new(2641);
        let mut p = w.spawn();
        p.hotbar[0] = FENCE;
        p.hotbar[1] = SHORT_GRASS;
        p.hotbar[2] = DANDELION;
        p.selected = 0;
        w.set((15, 55, 0), STONE);
        p.x = 15.5;
        p.y = 55.5 - 1.62;
        p.z = 4.5;
        p.yaw = 0.;
        p.pitch = 0.;
        assert!(w.interact(&p, true));
        assert_eq!(w.get(15, 55, 1), FENCE);
        assert_eq!(w.fence_mask((15, 55, 1)), 1);
        w.set((16, 55, 1), FENCE);
        assert_eq!(w.fence_mask((15, 55, 1)), 3);
        assert_eq!(w.fence_mask((16, 55, 1)), 8);
        assert!(w.dirty.contains(&(1, 0)));
        assert!(w.solid_body(15.5, 56.25, 1.5));
        assert!(!w.solid_body(15.5, 56.501, 1.5));
        assert!(w.ray([15.1, 55.5, 3.], [0., 0., -1.], 1.9).is_none());
        w.set((16, 55, 1), AIR);
        assert_eq!(w.fence_mask((15, 55, 1)), 1);
        w.set((17, 54, 1), DIRT);
        p.selected = 1;
        p.x = 17.5;
        p.z = 1.5;
        p.y = 57.;
        p.pitch = -89.;
        assert!(w.interact(&p, true));
        assert_eq!(w.get(17, 55, 1), SHORT_GRASS);
        assert!(!w.solid_body(17.5, 55.01, 1.5));
        let path = std::env::temp_dir().join(format!(
            "xyocraft2641-inventory-{}.world",
            std::process::id()
        ));
        w.save(&path, &p).unwrap();
        let (mut r, player) = World::restore(&path).unwrap();
        assert_eq!(p.hotbar, player.hotbar);
        assert_eq!(p.selected, player.selected);
        assert_eq!(w.edits, r.edits);
        r.set((17, 54, 1), AIR);
        assert_eq!(r.get(17, 55, 1), AIR);
        let _ = fs::remove_file(path);
    }
    #[test]
    fn named_save_rejects_unsupported_state_without_rewriting() {
        let state = crate::palette::State::new(
            "minecraft:oak_slab",
            [
                ("type".into(), "double".into()),
                ("waterlogged".into(), "true".into()),
            ]
            .into(),
        )
        .unwrap();
        let path =
            std::env::temp_dir().join(format!("xyocraft2641-unknown-{}.world", std::process::id()));
        let data = format!(
            "XYO_VOXEL_WORLD 5\nseed 2641\nplayer 0 46 0 0 0 0\nhotbar 1 2 3 4 5 6 7 9 12\nstate 0 {}\nblock 0 46 0 0\n",
            state.json()
        );
        fs::write(&path, &data).unwrap();
        let result = World::restore(&path);
        assert!(result.is_err());
        assert!(
            result
                .err()
                .unwrap()
                .to_string()
                .contains("Unimplemented playable block state")
        );
        assert_eq!(fs::read_to_string(&path).unwrap(), data);
        let _ = fs::remove_file(path);
    }
    #[test]
    fn source_cube_catalog_and_log_axis_placement() {
        let mut w = World::new(2641);
        let mut p = w.spawn();
        p.y = 55.5 - 1.62;
        p.x = 3.5;
        p.z = 0.5;
        p.yaw = 270.;
        p.pitch = 0.;
        p.hotbar[0] = LOG;
        p.selected = 0;
        w.set((0, 55, 0), STONE);
        assert!(w.interact(&p, true));
        assert_eq!(w.get(1, 55, 0), LOG_X);
        p.x = 0.5;
        p.z = 3.5;
        p.yaw = 0.;
        assert!(w.interact(&p, true));
        assert_eq!(w.get(0, 55, 1), LOG_Z);
        p.z = 0.5;
        p.y = 58.;
        p.pitch = -89.;
        assert!(w.interact(&p, true));
        assert_eq!(w.get(0, 56, 0), LOG);
        for (i, b) in (EXTRA_CUBE_START..=MAX_BLOCK).enumerate() {
            assert!(item_valid(b));
            assert_eq!(
                crate::palette::gameplay(crate::palette::game_state(b)),
                Some(b)
            );
            w.set((i as i32, 55, 4), b);
        }
        let path =
            std::env::temp_dir().join(format!("xyocraft2641-cubes-{}.world", std::process::id()));
        p.hotbar[1] = MAX_BLOCK;
        w.save(&path, &p).unwrap();
        let (r, player) = World::restore(&path).unwrap();
        assert_eq!(w.edits, r.edits);
        assert_eq!(p.hotbar, player.hotbar);
        let _ = fs::remove_file(path);
    }
    #[test]
    fn source_sweep_player_walks_onto_slab_but_not_full_wall() {
        let mut w = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![AIR],
            },
        );
        for x in -2..=5 {
            for z in -2..=2 {
                w.set((x, 0, z), STONE);
            }
        }
        w.set((1, 1, 0), SLAB_BOTTOM);
        w.set((2, 1, 0), STONE);
        w.set((2, 2, 0), STONE);
        let mut p = Player {
            death_view: crate::death_camera::DeathView::default(),
            death_camera_previous_position: None,
            death_cause: crate::death_rule::Cause::Unknown,
            fire_ticks: 0,
            extinguish_sound_cooldown: 0,
            water_effect_random: None,
            water_entry: Default::default(),
            void_damage: crate::void_source::IsolatedVoidCooldown::default(),
            motion_position: None,
            motion_velocity: None,
            jump_delay: 0,
            fall_distance: 0.,
            health: 20.,
            food: 20,
            air: 300,
            saturation: 5.,
            exhaustion: 0.,
            food_timer: 0,
            eye_water: false,
            pose: PlayerPose::Standing,
            swimming: false,
            snow: Default::default(),
            camera_eye_override: None,
            x: 0.5,
            y: 1.,
            z: 0.5,
            yaw: 90.,
            pitch: 0.,
            vy: 0.,
            grounded: true,
            selected: 0,
            hotbar: HOTBAR,
            hotbar_counts: [1; 9],
            hotbar_damage: [0; 9],
            backpack: [crate::world::ItemStack::EMPTY; 27],
            carried: crate::world::ItemStack::EMPTY,
            offhand: crate::world::ItemStack::EMPTY,
            crafting: [crate::world::ItemStack::EMPTY; 4],
            table_crafting: [crate::world::ItemStack::EMPTY; 9],
        };
        for _ in 0..50 {
            w.step(&mut p, 1., 0., false, false, 0.016);
        }
        assert!((p.x - 1.7).abs() < 1e-5, "{:?}", p);
        assert!((p.y - 1.5).abs() < 1e-5, "{:?}", p);
        assert!(p.grounded);
    }
    #[test]
    fn gravity_and_collision() {
        let w = World::new(263);
        let mut p = w.spawn();
        let base = p.y;
        p.y += 3.0;
        for _ in 0..180 {
            w.step(&mut p, 0.0, 0.0, false, false, 1.0 / 60.0);
        }
        assert!(p.grounded);
        assert!(p.y >= base - 0.07 && p.y <= base + 0.08);
    }
}

pub fn inventory_slot_pos(slot: usize) -> Option<(i32, i32)> {
    Some(match slot {
        0 => (154, 28),
        1..=4 => (
            98 + 18 * ((slot - 1) % 2) as i32,
            18 + 18 * ((slot - 1) / 2) as i32,
        ),
        5..=8 => (8, 8 + 18 * (slot - 5) as i32),
        9..=35 => (
            8 + 18 * ((slot - 9) % 9) as i32,
            84 + 18 * ((slot - 9) / 9) as i32,
        ),
        36..=44 => (8 + 18 * (slot - 36) as i32, 142),
        45 => (77, 62),
        _ => return None,
    })
}
pub fn verify_inventory(path: &Path) -> Result<String, String> {
    let s = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut layout, mut defs, mut clicks, mut buckets, mut errors) = (0, 0, 0, 0, 0);
    let ids = [AIR, STONE, APPLE, BUCKET, WATER_BUCKET];
    for l in s.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<usize>().map_err(|e| e.to_string());
        match p[0] {
            "L" => {
                layout += 1;
                errors +=
                    (inventory_slot_pos(n(1)?) != Some((n(2)? as i32, n(3)? as i32))) as usize;
            }
            "H" => {
                defs += 1;
                errors += (max_stack(ids[n(1)?]) != n(2)? as u8) as usize;
            }
            "C" => {
                clicks += 1;
                let a = ItemStack::new(ids[n(3)?], n(4)? as u8);
                let b = ItemStack::new(ids[n(5)?], n(6)? as u8);
                let got = pickup_stack(a, b, n(2)? != 0);
                let want = (
                    ItemStack::new(ids[n(7)?], n(8)? as u8),
                    ItemStack::new(ids[n(9)?], n(10)? as u8),
                );
                errors += (got != want) as usize;
            }
            "K" => {
                buckets += 1;
                let n0 = n(1)? as u8;
                let mut actor = World::new(2641).spawn();
                actor.hotbar = [AIR; 9];
                actor.hotbar_counts = [0; 9];
                actor.selected = 0;
                actor.hotbar[0] = BUCKET;
                actor.hotbar_counts[0] = n0;
                let dest = actor.filled_bucket_destination().unwrap();
                actor.exchange_bucket(WATER_BUCKET, dest);
                errors += (actor.inventory_stack(27) != ItemStack::new(ids[n(2)?], n(3)? as u8)
                    || actor.inventory_stack(28) != ItemStack::new(ids[n(4)?], n(5)? as u8))
                    as usize;
            }
            _ => return Err("Unknown inventory fixture".into()),
        }
    }
    if layout != 46 || defs != 4 || clicks != 1024 || buckets != 16 || errors != 0 {
        return Err(format!(
            "Inventory source {layout}/{defs}/{clicks}, errors={errors}"
        ));
    }
    Ok(format!(
        "source_inventory_slots={layout}\nsource_stack_limits={defs}\nsource_inventory_pickup_cases={clicks}\nsource_bucket_stack_cases={buckets}\nsource_inventory_mismatches={errors}\n"
    ))
}

pub fn verify_inventory_actions(path: &Path) -> Result<String, String> {
    let txt = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut quick, mut swaps, mut offswaps, mut errors) = (0, 0, 0, 0);
    let ids = [AIR, STONE, APPLE, BUCKET, WATER_BUCKET];
    let world = World::new(2641);
    for l in txt.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        if p.len() != 78 || p[0] != "C" {
            return Err(format!("Bad inventory action row: {}", p.len()));
        }
        let parse = |i: usize| -> Result<ItemStack, String> {
            let (a, b) = p[i].split_once(':').ok_or("Bad stack")?;
            let a = a.parse::<usize>().map_err(|e| e.to_string())?;
            let b = b.parse::<u8>().map_err(|e| e.to_string())?;
            Ok(ItemStack::new(ids[a], b))
        };
        let mut player = world.spawn();
        for i in 0..37 {
            player.set_inventory_stack(i, parse(4 + i)?);
        }
        let index = p[2].parse::<usize>().map_err(|e| e.to_string())? - 9;
        let button = p[3].parse::<usize>().map_err(|e| e.to_string())?;
        if p[1] == "true" {
            quick += 1;
            player.quick_move(index);
        } else {
            swaps += 1;
            if button == 40 {
                offswaps += 1;
            }
            player.inventory_swap(index, if button == 40 { 36 } else { 27 + button });
        }
        for i in 0..37 {
            errors += (player.inventory_stack(i) != parse(41 + i)?) as usize;
        }
    }
    if quick != 512 || swaps != 256 || errors != 0 {
        return Err(format!(
            "Source inventory actions {quick}/{swaps}, slot errors={errors}"
        ));
    }
    Ok(format!(
        "source_quick_move_cases={quick}\nsource_hotkey_swap_cases={swaps}\nsource_offhand_swap_cases={offswaps}\nsource_inventory_action_slot_mismatches={errors}\n"
    ))
}

pub fn verify_sapling(path: &Path) -> Result<String, String> {
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let mut shapes = 0;
    let mut soils = 0;
    let mut updates = 0;
    for l in fs::read_to_string(path).map_err(|e| e.to_string())?.lines() {
        let p = l.split_whitespace().collect::<Vec<_>>();
        let b = if p[1] == "0" {
            SAPLING_STAGE0
        } else if p[1] == "1" {
            SAPLING_STAGE1
        } else {
            return Err("Unknown sapling stage".into());
        };
        match p[0] {
            "S" => {
                w.set((0, 1, 0), b);
                let (a, z) = w.boxes((0, 1, 0))[0].ok_or("Missing sapling shape")?;
                for (i, v) in a.into_iter().chain(z).enumerate() {
                    if p[i + 2].parse::<f32>().ok() != Some(v) {
                        return Err("Sapling shape mismatch".into());
                    }
                }
                if p[8] != "true" || p[9] != "0" || !plant(b) {
                    return Err("Sapling source collision/light mismatch".into());
                }
                shapes += 1;
            }
            "P" => {
                let id = if p[2] == "air" {
                    AIR
                } else {
                    crate::craft::item_id(&format!("minecraft:{}", p[2]))
                        .or_else(|| {
                            (0..=MAX_STATE).find(|&i| {
                                crate::palette::game_state(i).name == format!("minecraft:{}", p[2])
                            })
                        })
                        .ok_or("Unknown soil")?
                };
                if sapling_soil(id) != (p[3] == "true") {
                    return Err(format!("Soil mismatch {l}"));
                }
                soils += 1;
            }
            "U" => {
                if p[2] != "true" {
                    return Err("Source support removal mismatch".into());
                }
                updates += 1;
            }
            _ => return Err("Unknown sapling source row".into()),
        }
    }
    if shapes != 2 || soils != 102 || updates != 2 {
        return Err(format!(
            "Incomplete sapling source {shapes}/{soils}/{updates}"
        ));
    }
    Ok(format!(
        "source_sapling_shapes={shapes}\nsource_sapling_soils={soils}\nsource_support_state_updates={updates}\nsource_sapling_mismatches=0\n"
    ))
}

#[cfg(test)]
#[test]
fn sapling_native_placement_and_stage() {
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let mut p = w.spawn();
    p.x = 0.5;
    p.y = 1.;
    p.z = 3.5;
    p.motion_position = None;
    p.yaw = 0.;
    p.pitch = -20.;
    p.selected = 0;
    p.set_inventory_stack(27, ItemStack::new(OAK_SAPLING_ITEM, 3));
    w.set((0, 1, 1), DIRT);
    assert!(
        w.interact_item(&mut p, true),
        "hit={:?}",
        w.hit(p.eye(), p.direction(), 5.).map(|h| (h.block, h.face))
    );
    assert_eq!(w.get(0, 2, 1), SAPLING_STAGE0);
    assert_eq!(p.inventory_stack(27).count, 2);
    w.set((0, 2, 1), SAPLING_STAGE1);
    assert_eq!(
        crate::palette::game_state(SAPLING_STAGE1).properties["stage"],
        "1"
    );
    w.set((0, 1, 1), STONE);
    assert_eq!(w.get(0, 2, 1), AIR);
    assert_eq!(w.drops[0].stack, ItemStack::new(OAK_SAPLING_ITEM, 1));
}

#[cfg(test)]
#[test]
fn source_generated_event_if_supplied() {
    let Ok(p) = std::env::var("XYO_SOURCE_GENERATION_POST") else {
        return;
    };
    println!(
        "{}",
        verify_generated_events(Path::new(&p).parent().unwrap()).unwrap()
    );
}
pub fn verify_generated_events(dir: &std::path::Path) -> Result<String, String> {
    let name = |b: NativeId| -> String {
        let s = crate::palette::game_state(b);
        let key = s.name.strip_prefix("minecraft:").unwrap_or(&s.name);
        if let Some((_, l)) = fluid_state(b) {
            format!("{key}:{l}")
        } else {
            key.into()
        }
    };
    let mut cases = 0;
    let mut cells = 0;
    let mut queue_count = 0;
    let mut actual_writes = 0;
    for f in [
        "source-generation-event.tsv",
        "source-generation-event-controlled.tsv",
    ] {
        let text = std::fs::read_to_string(dir.join(f)).map_err(|e| e.to_string())?;
        let rows = text.lines().collect::<Vec<_>>();
        for batch in rows.chunks_exact(3) {
            let c = batch[0].split_whitespace().collect::<Vec<_>>();
            let a = batch[1].split_whitespace().collect::<Vec<_>>();
            let q = batch[2].split_whitespace().collect::<Vec<_>>();
            if c.len() != 680 || a.len() != 677 || c[0] != "C" || a[0] != "A" || q[0] != "Q" {
                return Err("Generated event fixture columns".into());
            }
            let mut w = World::new_flat(
                2641,
                FlatSpec {
                    min: -64,
                    height: 384,
                    layers: vec![AIR],
                },
            );
            let mut idx = 4;
            // Native coordinates map source-centered fixture to the same cross-chunk seam as Java.
            for y in -2..=1 {
                for z in -6..=6 {
                    for x in -6..=6 {
                        let key = c[idx];
                        let b = if key == "air" {
                            AIR
                        } else if key == "water" {
                            WATER_START
                        } else if key == "lava" {
                            LAVA_START
                        } else {
                            crate::craft::item_id(&format!("minecraft:{key}"))
                                .ok_or_else(|| format!("Source event unsupported {key}"))?
                        };
                        w.edits.insert((15 + x, 100 + y, 8 + z), b);
                        idx += 1;
                    }
                }
            }
            w.water_running = true;
            let kind = fluid_state(w.get(15, 100, 8))
                .ok_or("Source event center is not fluid")?
                .0;
            w.process_fluid_event(kind, (15, 100, 8));
            idx = 1;
            for y in -2..=1 {
                for z in -6..=6 {
                    for x in -6..=6 {
                        let got = name(w.get(15 + x, 100 + y, 8 + z));
                        if got != a[idx] {
                            return Err(format!(
                                "Source generated event {f} case {cases} {x}/{y}/{z}: {got}/{}",
                                a[idx]
                            ));
                        }
                        let old = c[idx + 3];
                        let old = if old == "water" {
                            "water:0"
                        } else if old == "lava" {
                            "lava:0"
                        } else {
                            old
                        };
                        actual_writes += usize::from(old != got);
                        cells += 1;
                        idx += 1;
                    }
                }
            }
            let got = w
                .water_queue
                .pending
                .iter()
                .map(|(&(due, _), &(x, y, z))| {
                    format!("{},{},{},water,{due}", x - 15, y - 100, z - 8)
                })
                .chain(w.lava_queue.pending.iter().map(|(&(due, _), &(x, y, z))| {
                    format!("{},{},{},lava,{due}", x - 15, y - 100, z - 8)
                }))
                .collect::<Vec<_>>();
            if got.iter().map(String::as_str).collect::<Vec<_>>() != q[1..] {
                return Err(format!(
                    "Generated fluid queue {f} case {cases}: {got:?}/{:?}",
                    &q[1..]
                ));
            }
            queue_count += got.len();
            cases += 1;
        }
    }
    Ok(format!(
        "source_generation_immediate_events={cases}\nsource_generation_immediate_cells={cells}\nsource_generation_immediate_writes={actual_writes}\nsource_generation_immediate_queue={queue_count}\nsource_generation_immediate_mismatches=0\n"
    ))
}

#[test]
fn older_source_world_border_and_fluid_if_supplied() {
    let Ok(dir) = std::env::var("XYO_DEEP_ORE_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let snapshot = |w: &World, k: Key| {
        let mut out = Vec::with_capacity(16 * 16 * 384);
        for x in k.0 * 16..k.0 * 16 + 16 {
            for z in k.1 * 16..k.1 * 16 + 16 {
                for y in -64..320 {
                    out.push(w.get(x, y, z));
                }
            }
        }
        out
    };
    for profile in [8, 9] {
        let old = if profile == 8 {
            open(2641)
                .unwrap()
                .enable_iron(true)
                .unwrap()
                .enable_copper(true)
                .unwrap()
                .enable_ordered(true)
                .unwrap()
                .enable_badlands(true)
                .unwrap()
                .enable_iceberg(true)
                .unwrap()
                .enable_caves(true)
                .unwrap()
                .enable_canyon(true)
                .unwrap()
        } else {
            open(2641).unwrap().enable_v9().unwrap()
        };
        let marker = old.generator_marker();
        let legacy_dir = std::path::PathBuf::from(
            std::env::var("XYO_MIXED_LEGACY_WORLD_DIR")
                .expect("Original historical v73 isolated QA fixtures required"),
        );
        let legacy_file = legacy_dir.join(format!("original-v73-source-v{profile}-isolated.xyo"));
        let expected_sha = if profile == 8 {
            "9C269687269B884A2DC94A122C49197A98C42D6D2C4A5FD6A2B38AFF11FA84FD"
        } else {
            "3B6550BDABF769510C0B976F558FD3F5ADC7F0A4D179FC27380529E5FE2E9BC5"
        };
        use sha2::{Digest, Sha256};
        let legacy_bytes = std::fs::read(&legacy_file).unwrap();
        assert_eq!(format!("{:X}", Sha256::digest(&legacy_bytes)), expected_sha);
        assert!(legacy_bytes.starts_with(b"XYO_VOXEL_WORLD 73\n"));
        let (mut legacy, legacy_actor) =
            World::restore_with_source(&legacy_file, |seed| open(seed)).unwrap();
        assert_eq!(legacy.source_generator_marker(), Some(marker));
        assert_eq!(legacy_actor.physical_position(), [13.5, 151., 8.5]);
        assert_eq!(legacy.clock.total, 24005);
        assert_eq!(legacy.water_tick, 2);
        assert_eq!(
            legacy
                .water_queue
                .pending
                .iter()
                .map(|(&k, &p)| (k, p))
                .collect::<Vec<_>>(),
            vec![((5, 0), (12, 150, 8))]
        );
        assert!(legacy.lava_queue.pending.is_empty());
        assert!(!legacy.chunks.contains_key(&(1, 0)));
        assert_eq!(legacy.get(14, 151, 8), PLANK);
        let mut original = World::new_source(old);
        original.stream(8., 8., 0);
        // One block inside the chunk boundary: keep the adjacent playable chunk unloaded.
        assert!(original.set((14, 150, 8), PLANK));
        assert!(!original.chunks.contains_key(&(1, 0)));
        // Small water trough, using native fluid rules and saved scheduled queue.
        for x in 11..=14 {
            for z in 7..=9 {
                original.set((x, 149, z), STONE);
                if z != 8 || x == 11 || x == 14 {
                    original.set((x, 150, z), STONE);
                }
            }
        }
        assert!(original.set((12, 150, 8), WATER_START));
        original.set((14, 151, 8), PLANK);
        original.begin_water_clock();
        for _ in 0..2 {
            original.advance_water_tick();
        }
        assert!(original.pending_water_ticks() > 0);
        assert!(!original.chunks.contains_key(&(1, 0)));
        let mut p = original.spawn();
        p.x = 13.5;
        p.y = 151.;
        p.z = 8.5;
        p.motion_position = None;
        let f = std::env::temp_dir().join(format!(
            "xyocraft-legacy-border-{profile}-{}.xyo",
            std::process::id()
        ));
        original.save(&f, &p).unwrap();
        assert!(
            std::fs::read_to_string(&f)
                .unwrap()
                .contains(&format!("generator {marker}"))
        );
        let (mut resumed, _) = World::restore_with_source(&f, |seed| open(seed)).unwrap();
        assert!(!resumed.chunks.contains_key(&(1, 0)));
        assert_eq!(resumed.get(14, 151, 8), PLANK);
        // Re-save a genuinely old generator under the new persistent clock format.
        original.clock.total = 23995;
        resumed.clock.total = 23995;
        for _ in 0..10 {
            original.clock.tick();
            resumed.clock.tick();
        }
        resumed.save(&f, &p).unwrap();
        assert!(
            std::fs::read_to_string(&f)
                .unwrap()
                .starts_with(if resumed.flat.is_some() {
                    "XYO_VOXEL_WORLD 95\n"
                } else {
                    "XYO_VOXEL_WORLD 94\n"
                })
        );
        assert!(
            std::fs::read_to_string(&f)
                .unwrap()
                .contains(&format!("generator {marker}"))
        );
        let (restored, _) = World::restore_with_source(&f, |seed| open(seed)).unwrap();
        assert_eq!(restored.clock, resumed.clock);
        assert_eq!(restored.edits, resumed.edits);
        assert_eq!(restored.clock, legacy.clock);
        assert_eq!(restored.edits, legacy.edits);
        assert_eq!(restored.water_queue.pending, legacy.water_queue.pending);
        assert_eq!(restored.lava_queue.pending, legacy.lava_queue.pending);
        resumed = restored;
        assert_eq!(
            resumed.pending_water_ticks(),
            original.pending_water_ticks()
        );
        // Both paths stream the exact same neighboring chunks, comparing an uninterrupted old
        // generator to a reopened save after the new build has become the default.
        original.stream(8., 8., 0);
        resumed.stream(8., 8., 0);
        legacy.stream(8., 8., 0);
        original.stream(16.5, 8.5, 1);
        resumed.stream(16.5, 8.5, 1);
        legacy.stream(16.5, 8.5, 1);
        assert!(legacy.source_error().is_none());
        assert!(original.source_error().is_none());
        assert!(resumed.source_error().is_none());
        assert_eq!(snapshot(&original, (1, 0)), snapshot(&resumed, (1, 0)));
        assert_eq!(snapshot(&original, (1, 0)), snapshot(&legacy, (1, 0)));
        assert_eq!(resumed.get(14, 151, 8), PLANK);
        assert_eq!(legacy.get(14, 151, 8), PLANK);
        for _ in 0..30 {
            let events = original.advance_water_tick();
            assert_eq!(events, resumed.advance_water_tick());
            assert_eq!(events, legacy.advance_water_tick());
            assert_eq!(
                original.pending_water_ticks(),
                resumed.pending_water_ticks()
            );
            assert_eq!(original.edits, resumed.edits);
            assert_eq!(original.edits, legacy.edits);
            assert_eq!(original.pending_water_ticks(), legacy.pending_water_ticks());
        }
        assert_eq!(snapshot(&original, (1, 0)), snapshot(&resumed, (1, 0)));
        let mut fresh = World::new_source(open(2641).unwrap().enable_v11().unwrap());
        fresh.stream(16.5, 8.5, 1);
        let fresh_cells = snapshot(&fresh, (1, 0));
        let changed = fresh_cells
            .iter()
            .zip(snapshot(&resumed, (1, 0)))
            .filter(|(a, b)| **a != *b)
            .count();
        let new_ores = fresh_cells
            .iter()
            .filter(|&&b| deep_ore_name(b).is_some())
            .count();
        assert!(changed > 0 && new_ores > 0);
        println!(
            "source legacy v{profile}: 98304 adjacent cells, border edit and 30 fluid ticks preserved; latest same-seed neighbor changes={changed} deep_ores={new_ores}; actual historical v73 and new v94/v95 exact clocks/edits/queues/events preserved"
        );
        std::fs::remove_file(f).unwrap();
    }
}

#[test]
fn source_redstone_state_if_supplied() {
    let Ok(dir) = std::env::var("XYO_REDSTONE_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut r);
    let source = std::fs::read_to_string(dir.join("source-redstone-state.tsv")).unwrap();
    let mut rows = source.lines();
    for id in [REDSTONE_ORE, DEEPSLATE_REDSTONE_ORE] {
        assert_eq!(rows.next().unwrap(), format!("B\t{id}"));
        let mut w = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![STONE; 65],
            },
        );
        w.load_chunk((0, 0));
        let pos = (4, 2, 4);
        let mut p = w.spawn();
        p.x = 4.5;
        p.y = 1.;
        p.z = 7.5;
        p.yaw = 0.;
        p.pitch = 0.;
        p.selected = 0;
        p.motion_position = None;
        p.set_inventory_stack(27, ItemStack::new(IRON_PICKAXE, 1));
        assert!(w.set(pos, id));
        let check = |w: &World, row: &str, op: &str| {
            let v = row.split_whitespace().collect::<Vec<_>>();
            let b = w.get(pos.0, pos.1, pos.2);
            assert_eq!(v[0], op);
            assert_eq!(redstone_lit(b), v[1] == "true");
            assert_eq!(redstone_emission(b), v[2].parse::<u8>().unwrap());
            assert_eq!(redstone_lit(b), v[3] == "true");
        };
        check(&w, rows.next().unwrap(), "default");
        let mut rng = crate::farm::FarmRandom::new(2641);
        assert!(crate::farm::cell_tick(&w, pos, &mut rng).is_none());
        check(&w, rows.next().unwrap(), "random_unlit");
        let mut c = crate::mining::Controller::default();
        assert!(!c.tick(&mut w, &mut p, true, &loot));
        check(&w, rows.next().unwrap(), "attack");
        let b = crate::farm::cell_tick(&w, pos, &mut rng).unwrap();
        assert!(w.set(pos, b));
        check(&w, rows.next().unwrap(), "random_lit");
        p.x = 4.5;
        p.y = 3.;
        p.z = 4.5;
        p.grounded = true;
        p.pose = PlayerPose::Crouching;
        assert!(!w.gameplay_travel_tick(&mut p, 0., 0., false, false, true, true));
        check(&w, rows.next().unwrap(), "sneak_step");
        p.pose = PlayerPose::Standing;
        assert!(w.gameplay_travel_tick(&mut p, 0., 0., false, false, false, true));
        check(&w, rows.next().unwrap(), "step");
        assert!(w.set(pos, id));
        p.x = 4.5;
        p.y = 1.;
        p.z = 7.5;
        p.yaw = 0.;
        p.pitch = 0.;
        p.set_inventory_stack(27, ItemStack::new(STICK, 1));
        assert!(w.interact_item(&mut p, true));
        check(&w, rows.next().unwrap(), "use_stick");
        assert_eq!(p.inventory_stack(27), ItemStack::new(STICK, 1));
        let b = w.get(pos.0, pos.1, pos.2);
        assert!(redstone_lit(b));
        for _ in 0..20 {
            w.advance_farm_tick();
        }
        // Persist a deliberately reactivated state and random selector.
        w.activate_redstone(pos);
        let f = std::env::temp_dir().join(format!(
            "xyocraft-redstone-state-{id}-{}.xyo",
            std::process::id()
        ));
        w.save(&f, &p).unwrap();
        let (mut reopened, _) = World::restore(&f).unwrap();
        reopened.load_chunk((0, 0));
        assert_eq!(w.farm_random, reopened.farm_random);
        assert_eq!(
            reopened.get(pos.0, pos.1, pos.2),
            w.get(pos.0, pos.1, pos.2)
        );
        let mut unlit = false;
        for _ in 0..30000 {
            assert_eq!(w.advance_farm_tick(), reopened.advance_farm_tick());
            assert_eq!(
                w.get(pos.0, pos.1, pos.2),
                reopened.get(pos.0, pos.1, pos.2)
            );
            if !redstone_lit(w.get(pos.0, pos.1, pos.2)) {
                unlit = true;
                break;
            }
        }
        assert!(unlit);
        assert_eq!(w.farm_random, reopened.farm_random);
        std::fs::remove_file(f).unwrap();
    }
    assert!(rows.next().is_none());
    println!("source redstone 14 state/interaction rows and 2 persisted random sequences: exact");
}

#[test]
fn source_clock_save_preserves_playable_state() {
    let mut w = World::new(2641);
    w.set((4, 58, 4), STONE);
    w.clock.total = 23995;
    w.clock.partial = 0.37;
    w.clock.rate = 0.7;
    for _ in 0..17 {
        w.clock.tick();
    }
    let p = w.spawn();
    let path =
        std::env::temp_dir().join(format!("xyocraft-source-clock-{}.xyo", std::process::id()));
    w.save(&path, &p).unwrap();
    let (mut restored, _) = World::restore(&path).unwrap();
    assert_eq!(restored.clock, w.clock);
    assert_eq!(restored.edits, w.edits);
    for _ in 0..400 {
        w.clock.tick();
        restored.clock.tick();
        assert_eq!(restored.clock, w.clock);
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn source_weather_save_and_prepare() {
    let mut w = World::new(2641);
    w.weather.raining = true;
    w.weather.thundering = true;
    for _ in 0..47 {
        w.tick_environment();
    }
    assert!(w.weather.rain > 0. && w.weather.rain < 1.);
    let f = std::env::temp_dir().join(format!("xyocraft-weather-save-{}.xyo", std::process::id()));
    w.save(&f, &w.spawn()).unwrap();
    let (mut restored, _) = World::restore(&f).unwrap();
    assert_eq!(restored.clock, w.clock);
    assert_eq!(restored.weather_rng, w.weather_rng);
    let mut expected = w.weather;
    expected.prepare();
    assert_eq!(restored.weather, expected);
    let mut rng = w.weather_rng;
    for _ in 0..300 {
        expected.tick(true, true, &mut rng);
        restored.tick_environment();
        assert_eq!(expected, restored.weather);
        assert_eq!(rng, restored.weather_rng);
    }
    std::fs::remove_file(f).unwrap();
}
#[test]
fn source_v12_save_border_preserved_v13_when_supplied() {
    let Ok(dir) = std::env::var("XYO_REMAINING_UNDERGROUND_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let mut old = World::new_source(open(2641).unwrap().enable_v12().unwrap());
    let k = (508, 463);
    let neighbor = (509, 463);
    old.load_chunk(k);
    let edit = (k.0 * 16 + 14, 151, k.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&neighbor));
    let mut p = old.spawn();
    p.x = edit.0 as f32 + 0.5;
    p.z = edit.2 as f32 + 0.5;
    p.y = 152.;
    let file = std::env::temp_dir().join(format!("xyocraft-v12-border-{}.xyo", std::process::id()));
    old.save(&file, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&file, |seed| open(seed)).unwrap();
    assert_eq!(reopened.get(edit.0, edit.1, edit.2), PLANK);
    assert!(!reopened.chunks.contains_key(&neighbor));
    old.load_chunk(neighbor);
    reopened.load_chunk(neighbor);
    let snapshot = |w: &World| {
        let mut b = Vec::with_capacity(98304);
        for x in neighbor.0 * 16..(neighbor.0 + 1) * 16 {
            for z in neighbor.1 * 16..(neighbor.1 + 1) * 16 {
                for y in -64..320 {
                    b.push(w.get(x, y, z));
                }
            }
        }
        b
    };
    assert_eq!(snapshot(&old), snapshot(&reopened));
    assert!(reopened.source_error().is_none());
    let mut fresh = World::new_source(open(2641).unwrap().enable_v13().unwrap());
    fresh.load_chunk(k);
    fresh.load_chunk(neighbor);
    let changes = snapshot(&fresh)
        .iter()
        .zip(snapshot(&old))
        .filter(|(a, b)| **a != *b)
        .count();
    assert!(changes > 0, "New v13 source generator must actually differ");
    reopened.save(&file, &p).unwrap();
    assert!(
        std::fs::read_to_string(&file)
            .unwrap()
            .contains("generator overworld_source_ice_ores_post_v12")
    );
    std::fs::remove_file(file).unwrap();
    println!(
        "source_v12_old_save_neighbor_cells=98304 border_edit_preserved=true old_generator_marker_preserved=true new_v13_cells_changed={changes}"
    );
}

#[test]
fn source_v13_save_border_preserved_v14_when_supplied() {
    let Ok(dir) = std::env::var("XYO_SPRINGS_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let mut old = World::new_source(open(2641).unwrap().enable_v13().unwrap());
    let k = (64, 176);
    let neighbor = (65, 176);
    old.load_chunk(k);
    let edit = (k.0 * 16 + 14, 151, k.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&neighbor));
    let mut p = old.spawn();
    p.x = edit.0 as f32 + 0.5;
    p.z = edit.2 as f32 + 0.5;
    p.y = 152.;
    let file = std::env::temp_dir().join(format!("xyocraft-v13-border-{}.xyo", std::process::id()));
    old.save(&file, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&file, |seed| open(seed)).unwrap();
    assert_eq!(reopened.get(edit.0, edit.1, edit.2), PLANK);
    assert!(!reopened.chunks.contains_key(&neighbor));
    old.load_chunk(neighbor);
    reopened.load_chunk(neighbor);
    let snapshot = |w: &World| {
        let mut b = Vec::with_capacity(98304);
        for x in neighbor.0 * 16..(neighbor.0 + 1) * 16 {
            for z in neighbor.1 * 16..(neighbor.1 + 1) * 16 {
                for y in -64..320 {
                    b.push(w.get(x, y, z));
                }
            }
        }
        b
    };
    assert_eq!(snapshot(&old), snapshot(&reopened));
    assert!(reopened.source_error().is_none());
    let mut fresh = World::new_source(open(2641).unwrap().enable_v14().unwrap());
    fresh.load_chunk(k);
    fresh.load_chunk(neighbor);
    let changes = snapshot(&fresh)
        .iter()
        .zip(snapshot(&old))
        .filter(|(a, b)| **a != *b)
        .count();
    assert_eq!(old.get(1055, 89, 2831), STONE);
    assert_eq!(fresh.get(1055, 89, 2831), WATER_START);
    assert!(changes > 0, "New v14 source generator must actually differ");
    reopened.save(&file, &p).unwrap();
    assert!(
        std::fs::read_to_string(&file)
            .unwrap()
            .contains("generator overworld_source_all_underground_v13")
    );
    std::fs::remove_file(file).unwrap();
    println!(
        "source_v13_old_save_neighbor_cells=98304 border_edit_preserved=true old_generator_marker_preserved=true new_v14_cells_changed={changes}"
    );
}

#[test]
fn source_v14_save_border_preserved_v15_when_supplied() {
    let Ok(dir) = std::env::var("XYO_ICE_DECOR_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let mut old = World::new_source(open(2641).unwrap().enable_v14().unwrap());
    let k = (-32, -120);
    let neighbor = (-31, -120);
    old.load_chunk(k);
    let edit = (k.0 * 16 + 14, 151, k.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&neighbor));
    let mut p = old.spawn();
    p.x = edit.0 as f32 + 0.5;
    p.z = edit.2 as f32 + 0.5;
    p.y = 152.;
    let file = std::env::temp_dir().join(format!("xyocraft-v14-border-{}.xyo", std::process::id()));
    old.save(&file, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&file, |seed| open(seed)).unwrap();
    assert_eq!(reopened.get(edit.0, edit.1, edit.2), PLANK);
    assert!(!reopened.chunks.contains_key(&neighbor));
    old.load_chunk(neighbor);
    reopened.load_chunk(neighbor);
    let snapshot = |w: &World| {
        let mut b = Vec::with_capacity(98304);
        for x in neighbor.0 * 16..(neighbor.0 + 1) * 16 {
            for z in neighbor.1 * 16..(neighbor.1 + 1) * 16 {
                for y in -64..320 {
                    b.push(w.get(x, y, z));
                }
            }
        }
        b
    };
    assert_eq!(snapshot(&old), snapshot(&reopened));
    assert!(reopened.source_error().is_none());
    let mut fresh = World::new_source(open(2641).unwrap().enable_v15().unwrap());
    fresh.load_chunk(k);
    fresh.load_chunk(neighbor);
    let changes = snapshot(&fresh)
        .iter()
        .zip(snapshot(&old))
        .filter(|(a, b)| **a != *b)
        .count();
    assert_eq!(old.get(-495, -7, -1905), AIR);
    assert_eq!(fresh.get(-495, -7, -1905), crystal_id(4, false));
    assert!(changes > 0, "New v15 source generator must actually differ");
    reopened.save(&file, &p).unwrap();
    assert!(
        std::fs::read_to_string(&file)
            .unwrap()
            .contains("generator overworld_source_springs_v14")
    );
    std::fs::remove_file(file).unwrap();
    println!(
        "source_v14_old_save_neighbor_cells=98304 border_edit_preserved=true old_generator_marker_preserved=true new_v15_cells_changed={changes}"
    );
}

#[test]
fn source_v15_border_preserved_v16_lichen_when_supplied() {
    let Ok(dir) = std::env::var("XYO_LICHEN_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let ox = 444;
    let oz = 212;
    let mut old = World::new_source(open(2641).unwrap().enable_v15().unwrap());
    old.load_chunk((ox, oz));
    let edit = (ox * 16 + 15, 100, oz * 16 + 8);
    assert!(old.set(edit, PLANK));
    let p = old.spawn();
    let path = std::env::temp_dir().join(format!(
        "xyocraft-v15-lichen-border-{}.xyo",
        std::process::id()
    ));
    old.save(&path, &p).unwrap();
    let (mut reopened, r) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(reopened.get(edit.0, edit.1, edit.2), PLANK);
    old.load_chunk((ox + 1, oz));
    reopened.load_chunk((ox + 1, oz));
    let mut fresh = World::new_source(open(2641).unwrap().enable_v16().unwrap());
    fresh.load_chunk((ox, oz));
    fresh.load_chunk((ox + 1, oz));
    assert_eq!(
        fresh.source.as_ref().unwrap().borrow().generator_marker(),
        "overworld_source_lichen_v16"
    );
    let mut old_cells = 0;
    let mut natural = 0;
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    let b = old.get(x, y, z);
                    assert_eq!(reopened.get(x, y, z), b, "v15 changed at {x},{y},{z}");
                    old_cells += 1;
                    if crate::lichen::is_lichen(fresh.get(x, y, z)) {
                        natural += 1;
                    }
                }
            }
        }
    }
    assert!(natural > 0);
    reopened.save(&path, &r).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("generator overworld_source_ice_decor_v15")
    );
    let f = fresh.spawn();
    fresh.save(&path, &f).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(
        text.starts_with("XYO_VOXEL_WORLD 79\n")
            && text.contains("generator overworld_source_lichen_v16")
    );
    let (mut opened, _) = World::restore_with_source(&path, open).unwrap();
    opened.load_chunk((ox, oz));
    opened.load_chunk((ox + 1, oz));
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        opened.get(x, y, z),
                        fresh.get(x, y, z),
                        "v16 reopen mismatch {x},{y},{z}"
                    );
                }
            }
        }
    }
    std::fs::remove_file(path).unwrap();
    println!(
        "old_v15_cells={old_cells} old_border_save_preserved=true fresh_v16_natural_lichen={natural} v16_reopen_exact=true"
    );
}

#[test]
fn actual_pre_wide_134_save_migration_when_supplied() {
    let Ok(dir) = std::env::var("XYO_WIDE_MIGRATION_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let file = dir.join("source-13.4-u8-world.xyo");
    let original = std::fs::read(&file).unwrap();
    let mut w = World::restore_with_source(&file, open).unwrap().0;
    assert_eq!(std::mem::size_of::<NativeId>(), 4);
    let k = (-32, -120);
    let next = (-31, -120);
    assert!(w.chunks.is_empty());
    assert_eq!(
        w.source.as_ref().unwrap().borrow().generator_marker(),
        "overworld_source_ice_decor_v15"
    );
    let mut ids = Vec::new();
    for l in std::fs::read_to_string(dir.join("source-13.4-u8-edits.tsv"))
        .unwrap()
        .lines()
    {
        let f = l.split('\t').collect::<Vec<_>>();
        let p = (
            f[0].parse::<i32>().unwrap(),
            f[1].parse::<i32>().unwrap(),
            f[2].parse::<i32>().unwrap(),
        );
        let b = f[3].parse::<NativeId>().unwrap();
        assert_eq!(w.get(p.0, p.1, p.2), b);
        let s = crate::palette::game_state(b);
        assert_eq!(crate::registry::key(&s.name, &s.properties), f[4]);
        ids.push((p, b));
    }
    w.load_chunk(k);
    assert!(!w.chunks.contains_key(&next));
    w.load_chunk(next);
    let old = std::fs::read(dir.join("source-13.4-u8-unexplored-neighbor.bin")).unwrap();
    assert_eq!(old.len(), 98304);
    let mut i = 0;
    for x in next.0 * 16..next.0 * 16 + 16 {
        for z in next.1 * 16..next.1 * 16 + 16 {
            for y in -64..320 {
                assert_eq!(
                    w.get(x, y, z),
                    old[i] as NativeId,
                    "old unexplored neighbor {x},{y},{z}"
                );
                i += 1;
            }
        }
    }
    for (p, b) in ids {
        assert_eq!(w.get(p.0, p.1, p.2), b)
    }
    // Unknown but genuinely registered source state must fail the playable save load explicitly.
    let cat = crate::source_catalog::installed().unwrap();
    let (_, unsupported) = cat
        .block_states()
        .find(|(_, s)| s.name == "minecraft:oak_door")
        .unwrap();
    assert!(crate::palette::native_projection(unsupported).is_none());
    let text = String::from_utf8(original.clone()).unwrap();
    let changed = text
        .lines()
        .map(|l| {
            if l.starts_with("state 0 ") {
                format!("state 0 {}", unsupported.json())
            } else {
                l.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert_ne!(changed, text);
    let tmp = std::env::temp_dir().join(format!(
        "xyocraft-unsupported-wide-{}.xyo",
        std::process::id()
    ));
    std::fs::write(&tmp, changed).unwrap();
    let err = World::restore_with_source(&tmp, open)
        .err()
        .expect("Unsupported playable state must reject save");
    assert!(
        err.to_string()
            .contains("Unimplemented playable block state"),
        "{err}"
    );
    std::fs::remove_file(tmp).unwrap();
    assert_eq!(std::fs::read(file).unwrap(), original);
    println!(
        "prewide_134_save_exact=true native_id_bits=32 old_snow_crystals_exact=true old_generator_v15_preserved=true old_unexplored_neighbor_cells={i} unsupported_source_state_explicit_error=true original_save_unchanged=true"
    );
}

#[test]
fn source_v16_border_preserved_v17_large_when_supplied() {
    let Ok(dir) = std::env::var("XYO_LARGE_DRIPSTONE_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let (ox, oz) = (-731, -411);
    let mut old = World::new_source(open(2641).unwrap().enable_v16().unwrap());
    old.load_chunk((ox, oz));
    let edit = (ox * 16 + 15, 100, oz * 16 + 8);
    old.set(edit, PLANK);
    assert!(!old.chunks.contains_key(&(ox + 1, oz)));
    let p = old.spawn();
    let path = std::env::temp_dir().join(format!("v16-large-border-{}.xyo", std::process::id()));
    old.save(&path, &p).unwrap();
    let (mut reopened, p) = World::restore_with_source(&path, open).unwrap();
    let marker = reopened
        .source
        .as_ref()
        .unwrap()
        .borrow()
        .generator_marker();
    assert_eq!(marker, "overworld_source_lichen_v16");
    assert_eq!(reopened.get(edit.0, edit.1, edit.2), PLANK);
    old.load_chunk((ox + 1, oz));
    reopened.load_chunk((ox, oz));
    assert!(!reopened.chunks.contains_key(&(ox + 1, oz)));
    reopened.load_chunk((ox + 1, oz));
    let mut fresh = World::new_source(open(2641).unwrap().enable_v17().unwrap());
    fresh.load_chunk((ox, oz));
    fresh.load_chunk((ox + 1, oz));
    let (mut old_cells, mut natural) = (0, 0);
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        old.get(x, y, z),
                        reopened.get(x, y, z),
                        "v16 mismatch {x},{y},{z}"
                    );
                    old_cells += 1;
                    if fresh.get(x, y, z) == crate::dripstone::BLOCK {
                        natural += 1;
                    }
                }
            }
        }
    }
    assert!(natural > 0);
    assert_eq!(old_cells, 196608);
    reopened.save(&path, &p).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("generator overworld_source_lichen_v16")
    );
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("generator overworld_source_large_dripstone_v17")
    );
    let (mut opened, _) = World::restore_with_source(&path, open).unwrap();
    opened.load_chunk((ox, oz));
    opened.load_chunk((ox + 1, oz));
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(opened.get(x, y, z), fresh.get(x, y, z));
                }
            }
        }
    }
    std::fs::remove_file(path).unwrap();
    println!(
        "old_v16_border_cells={old_cells} edited_border_preserved=true latest_v17_large_natural={natural} v17_save_reopen_exact=true"
    );
}

#[test]
fn source_v17_border_preserved_v18_cluster_when_supplied() {
    let Ok(dir) = std::env::var("XYO_DRIPSTONE_CLUSTER_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let (ox, oz) = (-731, -411);
    let mut old = World::new_source(open(2641).unwrap().enable_v17().unwrap());
    old.load_chunk((ox, oz));
    let edit = (ox * 16 + 15, 100, oz * 16 + 8);
    old.set(edit, PLANK);
    assert!(!old.chunks.contains_key(&(ox + 1, oz)));
    let p = old.spawn();
    let path = std::env::temp_dir().join(format!("v17-cluster-border-{}.xyo", std::process::id()));
    old.save(&path, &p).unwrap();
    let (mut reopened, p) = World::restore_with_source(&path, open).unwrap();
    let marker = reopened
        .source
        .as_ref()
        .unwrap()
        .borrow()
        .generator_marker();
    assert_eq!(marker, "overworld_source_large_dripstone_v17");
    assert_eq!(reopened.get(edit.0, edit.1, edit.2), PLANK);
    old.load_chunk((ox + 1, oz));
    reopened.load_chunk((ox, oz));
    assert!(!reopened.chunks.contains_key(&(ox + 1, oz)));
    reopened.load_chunk((ox + 1, oz));
    let mut fresh = World::new_source(open(2641).unwrap().enable_v18().unwrap());
    fresh.load_chunk((ox, oz));
    fresh.load_chunk((ox + 1, oz));
    let (mut old_cells, mut natural) = (0, 0);
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        old.get(x, y, z),
                        reopened.get(x, y, z),
                        "v16 mismatch {x},{y},{z}"
                    );
                    old_cells += 1;
                    if fresh.get(x, y, z) != AIR
                        && crate::pointed::profile(fresh.get(x, y, z)).is_some()
                    {
                        natural += 1;
                    }
                }
            }
        }
    }
    assert!(natural > 0);
    assert_eq!(old_cells, 196608);
    reopened.save(&path, &p).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("generator overworld_source_large_dripstone_v17")
    );
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("generator overworld_source_dripstone_cluster_v18")
    );
    let (mut opened, _) = World::restore_with_source(&path, open).unwrap();
    opened.load_chunk((ox, oz));
    opened.load_chunk((ox + 1, oz));
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(opened.get(x, y, z), fresh.get(x, y, z));
                }
            }
        }
    }
    std::fs::remove_file(path).unwrap();
    println!(
        "old_v17_border_cells={old_cells} edited_border_preserved=true latest_v18_cluster_natural={natural} v18_save_reopen_exact=true"
    );
}

#[test]
fn source_v18_border_preserved_v19_pointed_when_supplied() {
    let Ok(dir) = std::env::var("XYO_POINTED_GEN_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let (ox, oz) = (-192, 462);
    let mut old = World::new_source(open(2641).unwrap().enable_v18().unwrap());
    old.load_chunk((ox, oz));
    let edit = (ox * 16 + 15, 100, oz * 16 + 8);
    old.set(edit, PLANK);
    assert!(!old.chunks.contains_key(&(ox + 1, oz)));
    let p = old.spawn();
    let path = std::env::temp_dir().join(format!("v18-pointed-border-{}.xyo", std::process::id()));
    old.save(&path, &p).unwrap();
    let (mut reopened, p) = World::restore_with_source(&path, open).unwrap();
    let marker = reopened
        .source
        .as_ref()
        .unwrap()
        .borrow()
        .generator_marker();
    assert_eq!(marker, "overworld_source_dripstone_cluster_v18");
    assert_eq!(reopened.get(edit.0, edit.1, edit.2), PLANK);
    old.load_chunk((ox + 1, oz));
    reopened.load_chunk((ox, oz));
    assert!(!reopened.chunks.contains_key(&(ox + 1, oz)));
    reopened.load_chunk((ox + 1, oz));
    let mut fresh = World::new_source(open(2641).unwrap().enable_v19().unwrap());
    fresh.load_chunk((ox, oz));
    fresh.load_chunk((ox + 1, oz));
    let (mut old_cells, mut natural) = (0, 0);
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        old.get(x, y, z),
                        reopened.get(x, y, z),
                        "v16 mismatch {x},{y},{z}"
                    );
                    old_cells += 1;
                    if fresh.get(x, y, z) != old.get(x, y, z)
                        && crate::pointed::profile(fresh.get(x, y, z)).is_some()
                    {
                        natural += 1;
                    }
                }
            }
        }
    }
    assert!(natural > 0);
    assert_eq!(old_cells, 196608);
    reopened.save(&path, &p).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("generator overworld_source_dripstone_cluster_v18")
    );
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("generator overworld_source_pointed_dripstone_v19")
    );
    let (mut opened, _) = World::restore_with_source(&path, open).unwrap();
    opened.load_chunk((ox, oz));
    opened.load_chunk((ox + 1, oz));
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(opened.get(x, y, z), fresh.get(x, y, z));
                }
            }
        }
    }
    std::fs::remove_file(path).unwrap();
    println!(
        "old_v18_border_cells={old_cells} edited_border_preserved=true latest_v19_pointed_natural={natural} v19_save_reopen_exact=true"
    );
}

#[test]
fn source_v19_border_preserved_v20_freeze_when_supplied() {
    let Ok(dir) = std::env::var("XYO_FREEZE_WORLDGEN_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let (ox, oz) = (-191, -279);
    let mut old = World::new_source(open(2641).unwrap().enable_v19().unwrap());
    old.load_chunk((ox, oz));
    let edit = (ox * 16 + 15, 100, oz * 16 + 8);
    old.set(edit, PLANK);
    assert!(!old.chunks.contains_key(&(ox + 1, oz)));
    let p = old.spawn();
    let path = std::env::temp_dir().join(format!("v19-freeze-border-{}.xyo", std::process::id()));
    old.save(&path, &p).unwrap();
    let (mut reopened, p) = World::restore_with_source(&path, open).unwrap();
    let marker = reopened
        .source
        .as_ref()
        .unwrap()
        .borrow()
        .generator_marker();
    assert_eq!(marker, "overworld_source_pointed_dripstone_v19");
    assert_eq!(reopened.get(edit.0, edit.1, edit.2), PLANK);
    old.load_chunk((ox + 1, oz));
    reopened.load_chunk((ox, oz));
    assert!(!reopened.chunks.contains_key(&(ox + 1, oz)));
    reopened.load_chunk((ox + 1, oz));
    let mut fresh = World::new_source(open(2641).unwrap().enable_v20().unwrap());
    fresh.load_chunk((ox, oz));
    fresh.load_chunk((ox + 1, oz));
    let (mut old_cells, mut natural) = (0, 0);
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        old.get(x, y, z),
                        reopened.get(x, y, z),
                        "v16 mismatch {x},{y},{z}"
                    );
                    old_cells += 1;
                    if fresh.get(x, y, z) != old.get(x, y, z)
                        && (crate::snowy::STATES.contains(&fresh.get(x, y, z))
                            || fresh.get(x, y, z) == crate::ice_block::BLOCK
                            || snow_layer(fresh.get(x, y, z)).is_some())
                    {
                        natural += 1;
                    }
                }
            }
        }
    }
    assert!(natural > 0);
    assert_eq!(old_cells, 196608);
    reopened.save(&path, &p).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("generator overworld_source_pointed_dripstone_v19")
    );
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    let valid = std::fs::read_to_string(&path).unwrap();
    assert!(valid.contains("generator overworld_source_freeze_v20"));
    let incompatible = path.with_extension("wrong-v19.xyo");
    std::fs::write(
        &incompatible,
        valid.replace(
            "generator overworld_source_freeze_v20",
            "generator overworld_source_pointed_dripstone_v19",
        ),
    )
    .unwrap();
    let err = match World::restore_with_source(&incompatible, open) {
        Ok(_) => panic!("v19 accepted v20 generated state"),
        Err(e) => e.to_string(),
    };
    assert!(err.contains("Source generated state"), "{err}");
    std::fs::remove_file(incompatible).unwrap();
    let (mut opened, _) = World::restore_with_source(&path, open).unwrap();
    opened.load_chunk((ox, oz));
    opened.load_chunk((ox + 1, oz));
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(opened.get(x, y, z), fresh.get(x, y, z));
                }
            }
        }
    }
    std::fs::remove_file(path).unwrap();
    println!(
        "old_v19_border_cells={old_cells} edited_border_preserved=true latest_v20_freeze_natural={natural} v20_save_reopen_exact=true"
    );
}
#[test]
fn source_ice_random_tick_actual_when_supplied() {
    let Ok(d) = std::env::var("XYO_ICE_RANDOM_REFERENCE") else {
        return;
    };
    let text = std::fs::read_to_string(std::path::Path::new(&d).join("source-ice-random-tick.tsv"))
        .unwrap();
    let mut n = 0;
    let mut next = None;
    for l in text.lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        let level = v[0].parse::<u8>().unwrap();
        assert_eq!(v[1].parse::<u8>().unwrap(), level);
        assert_eq!(
            v[2],
            if crate::ice_block::random_melt(level) {
                "minecraft:water"
            } else {
                "minecraft:ice"
            }
        );
        let r = v[3].parse::<i64>().unwrap();
        if let Some(prev) = next {
            assert_eq!(r, prev)
        }
        next = Some(r);
        n += 1;
    }
    assert_eq!(n, 16);
    let dir = std::path::PathBuf::from(std::env::var("XYO_RUNTIME_LIGHT_PROFILES").unwrap());
    let light = crate::lightblocks::LocalBlockLight::load(&dir).unwrap();
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.stream(8., 8., 3);
    let mut expected = crate::farm::FarmRandom::new(2641);
    let a = expected.position(0, 16, 0);
    let b = expected.position(0, 16, 0);
    expected.position(0, 16, 0);
    w.set(a, crate::ice_block::BLOCK);
    w.set(b, crate::ice_block::BLOCK);
    w.set((a.0 - 1, a.1, a.2), GLOWSTONE);
    assert!(light.level(&w, a).unwrap().unwrap() > 10);
    assert!(light.level(&w, b).unwrap().unwrap() <= 10);
    assert!(w.has_frozen_random_sections());
    let r = w.advance_frozen_random_tick(&light).unwrap();
    assert_eq!(r, (1, 1, 0));
    assert_eq!(w.get(a.0, a.1, a.2), WATER_START);
    assert_eq!(w.get(b.0, b.1, b.2), crate::ice_block::BLOCK);
    let rng = w.farm_random.unwrap();
    assert_eq!(
        (rng.selector, rng.random),
        (expected.selector, expected.random)
    );
    let p = w.spawn();
    let path =
        std::env::temp_dir().join(format!("source-ice-random-tick-{}.xyo", std::process::id()));
    w.save(&path, &p).unwrap();
    let (mut w, _) = World::restore(&path).unwrap();
    w.stream(8., 8., 3);
    assert!(w.has_frozen_random_sections());
    assert_eq!(w.get(a.0, a.1, a.2), WATER_START);
    assert_eq!(w.get(b.0, b.1, b.2), crate::ice_block::BLOCK);
    let rng = w.farm_random.unwrap();
    assert_eq!(
        (rng.selector, rng.random),
        (expected.selector, expected.random)
    );
    std::fs::remove_file(path).unwrap();
    println!(
        "source_actual_random_tick_levels=16 native_scheduled_positions=3 melt=1 dark_preserved=1 source_rng_unchanged=true save_reopen_exact=true"
    );
}

#[test]
fn source_snow_random_tick_actual_when_supplied() {
    let Ok(d) = std::env::var("XYO_SNOW_RANDOM_REFERENCE") else {
        return;
    };
    let text =
        std::fs::read_to_string(std::path::Path::new(&d).join("source-snow-random-tick.tsv"))
            .unwrap();
    let mut seen = std::collections::BTreeSet::new();
    let mut rng = None;
    for l in text.lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        let layer = v[0].parse::<u8>().unwrap();
        let level = v[1].parse::<u8>().unwrap();
        assert!((1..=8).contains(&layer) && level <= 15 && seen.insert((layer, level)));
        assert_eq!(v[2].parse::<u8>().unwrap(), level);
        assert_eq!(
            v[3],
            if crate::snowy::random_melt(level) {
                "minecraft:air"
            } else {
                "minecraft:snow"
            }
        );
        let r = v[4].parse::<i64>().unwrap();
        if let Some(prev) = rng {
            assert_eq!(r, prev)
        }
        rng = Some(r);
    }
    assert_eq!(seen.len(), 128);
    let dir = std::path::PathBuf::from(std::env::var("XYO_RUNTIME_LIGHT_PROFILES").unwrap());
    let light = crate::lightblocks::LocalBlockLight::load(&dir).unwrap();
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.stream(8., 8., 3);
    let mut expected = crate::farm::FarmRandom::new(2641);
    let a = expected.position(0, 16, 0);
    let b = expected.position(0, 16, 0);
    expected.position(0, 16, 0);
    for p in [a, b] {
        w.set((p.0, p.1 - 1, p.2), GRASS);
        assert!(w.set(p, if p == a { SNOW_START } else { SNOW_END }));
        assert_eq!(w.get(p.0, p.1 - 1, p.2), crate::snowy::GRASS_SNOWY);
    }
    w.set((a.0 - 1, a.1, a.2), GLOWSTONE);
    assert!(light.level(&w, a).unwrap().unwrap() > 11);
    assert!(light.level(&w, b).unwrap().unwrap() <= 11);
    assert_eq!(w.advance_frozen_random_tick(&light).unwrap(), (1, 1, 0));
    assert_eq!(w.drops.len(), 0);
    assert_eq!(w.get(a.0, a.1, a.2), AIR);
    assert_eq!(w.get(a.0, a.1 - 1, a.2), GRASS);
    assert_eq!(w.get(b.0, b.1, b.2), SNOW_END);
    assert_eq!(w.get(b.0, b.1 - 1, b.2), crate::snowy::GRASS_SNOWY);
    let r = w.farm_random.unwrap();
    assert_eq!((r.selector, r.random), (expected.selector, expected.random));
    let p = w.spawn();
    let path = std::env::temp_dir().join(format!(
        "source-snow-random-tick-{}.xyo",
        std::process::id()
    ));
    w.save(&path, &p).unwrap();
    let (mut w, _) = World::restore(&path).unwrap();
    w.stream(8., 8., 3);
    assert!(w.has_frozen_random_sections());
    assert_eq!(w.get(a.0, a.1, a.2), AIR);
    assert_eq!(w.get(a.0, a.1 - 1, a.2), GRASS);
    assert_eq!(w.get(b.0, b.1, b.2), SNOW_END);
    assert_eq!(w.get(b.0, b.1 - 1, b.2), crate::snowy::GRASS_SNOWY);
    assert!(w.drops.is_empty());
    std::fs::remove_file(path).unwrap();
    println!(
        "source_snow_random_layers_and_levels=128 native_scheduled_positions=3 melt=1 dark_preserved=1 snowy_neighbor_updated=true no_drop=true save_reopen_exact=true"
    );
}

#[test]
fn source_v20_border_preserved_v21_grass_when_supplied() {
    let Ok(dir) = std::env::var("XYO_GRASS_GENERATION_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let (ox, oz) = (-381, -93);
    let mut old = World::new_source(open(2641).unwrap().enable_v20().unwrap());
    old.load_chunk((ox, oz));
    let edit = (ox * 16 + 15, 100, oz * 16 + 8);
    old.set(edit, PLANK);
    assert!(!old.chunks.contains_key(&(ox + 1, oz)));
    let p = old.spawn();
    let path = std::env::temp_dir().join(format!("v20-grass-border-{}.xyo", std::process::id()));
    old.save(&path, &p).unwrap();
    let (mut reopened, p) = World::restore_with_source(&path, open).unwrap();
    let marker = reopened
        .source
        .as_ref()
        .unwrap()
        .borrow()
        .generator_marker();
    assert_eq!(marker, "overworld_source_freeze_v20");
    assert_eq!(reopened.get(edit.0, edit.1, edit.2), PLANK);
    old.load_chunk((ox + 1, oz));
    reopened.load_chunk((ox, oz));
    assert!(!reopened.chunks.contains_key(&(ox + 1, oz)));
    reopened.load_chunk((ox + 1, oz));
    let mut fresh = World::new_source(open(2641).unwrap().enable_v21().unwrap());
    fresh.load_chunk((ox, oz));
    fresh.load_chunk((ox + 1, oz));
    let (mut old_cells, mut natural) = (0, 0);
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        old.get(x, y, z),
                        reopened.get(x, y, z),
                        "v16 mismatch {x},{y},{z}"
                    );
                    old_cells += 1;
                    if fresh.get(x, y, z) != old.get(x, y, z) && fresh.get(x, y, z) == SHORT_GRASS {
                        natural += 1;
                    }
                }
            }
        }
    }
    assert!(natural > 0);
    assert_eq!(old_cells, 196608);
    reopened.save(&path, &p).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("generator overworld_source_freeze_v20")
    );
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    let valid = std::fs::read_to_string(&path).unwrap();
    assert!(valid.contains("generator overworld_source_grass_v21"));
    let incompatible = path.with_extension("wrong-v20.xyo");
    std::fs::write(
        &incompatible,
        valid.replace(
            "generator overworld_source_grass_v21",
            "generator overworld_source_freeze_v20",
        ),
    )
    .unwrap();
    let err = match World::restore_with_source(&incompatible, open) {
        Ok(_) => panic!("v20 accepted v21 generated state"),
        Err(e) => e.to_string(),
    };
    assert!(err.contains("Source generated state"), "{err}");
    std::fs::remove_file(incompatible).unwrap();
    let (mut opened, _) = World::restore_with_source(&path, open).unwrap();
    opened.load_chunk((ox, oz));
    opened.load_chunk((ox + 1, oz));
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(opened.get(x, y, z), fresh.get(x, y, z));
                }
            }
        }
    }
    std::fs::remove_file(path).unwrap();
    println!(
        "old_v20_border_cells={old_cells} edited_border_preserved=true latest_v21_grass_natural={natural} v21_save_reopen_exact=true"
    );
}

#[test]
fn source_short_grass_support_gameplay() {
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    let mut p = w.spawn();
    p.hotbar[0] = SHORT_GRASS;
    p.selected = 0;
    p.x = 3.5;
    p.z = 3.5;
    p.y = 7.;
    p.yaw = 0.;
    p.pitch = -89.;
    let below = (3, 4, 3);
    let target = (3, 5, 3);
    w.set(below, FARMLAND_START);
    assert!(w.interact(&p, true));
    assert_eq!(w.get(target.0, target.1, target.2), SHORT_GRASS);
    w.set(below, DIRT);
    assert_eq!(w.get(target.0, target.1, target.2), SHORT_GRASS);
    w.set(below, terrain_id("podzol").unwrap());
    assert_eq!(w.get(target.0, target.1, target.2), SHORT_GRASS);
    w.set(below, STONE);
    assert_eq!(w.get(target.0, target.1, target.2), AIR);
    assert!(!w.interact(&p, true));
    assert_eq!(w.get(target.0, target.1, target.2), AIR);
    println!(
        "source_short_grass_placed_on_farmland=true dirt_and_podzol_retained=true stone_rejected=true support_loss_removed=true"
    );
}

#[test]
fn source_tall_grass_seam_lifecycle_when_supplied() {
    let Ok(d) = std::env::var("XYO_TALL_GRASS_REFERENCE") else {
        return;
    };
    use crate::tall_grass as tg;
    let text =
        std::fs::read_to_string(std::path::Path::new(&d).join("source-tall-grass-life-v6.tsv"))
            .unwrap();
    let mut world = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    world.load_chunk((0, 0));
    let lower = (8, 111, 8);
    let upper = (8, 112, 8);
    let support = (8, 110, 8);
    let state_name = |b| match b {
        tg::LOWER => "Block{minecraft:tall_grass}[half=lower]".into(),
        tg::UPPER => "Block{minecraft:tall_grass}[half=upper]".into(),
        _ => crate::palette::game_state(b).name.clone(),
    };
    let native = |n: &str| match n {
        "minecraft:air" => Some(AIR),
        "minecraft:dirt" => Some(DIRT),
        "minecraft:grass_block" => Some(GRASS),
        "minecraft:farmland" => Some(FARMLAND_START),
        "minecraft:sand" => Some(SAND),
        "minecraft:stone" => Some(STONE),
        _ => terrain_id(n.trim_start_matches("minecraft:")),
    };
    let (mut placement, mut unsupported, mut cleanup, mut drop_rows, mut loot_rows, mut tool_rows) =
        (0, 0, 0, 0, 0, 0);
    let mut rng = None;
    let mut support_drop_count = 0;
    for l in text.lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "P" => {
                let Some(b) = native(v[1]) else {
                    unsupported += 1;
                    continue;
                };
                world.set(lower, AIR);
                world.set(upper, if v[2] == "true" { STONE } else { AIR });
                world.set(support, b);
                assert_eq!(
                    tg::valid_lower(&world, lower),
                    v[3].parse::<bool>().unwrap(),
                    "{l}"
                );
                assert_eq!(
                    tg::place(&mut world, support, (0, 1, 0)),
                    v[4].parse::<bool>().unwrap(),
                    "{l}"
                );
                assert_eq!(state_name(world.get(lower.0, lower.1, lower.2)), v[5]);
                assert_eq!(state_name(world.get(upper.0, upper.1, upper.2)), v[6]);
                placement += 1;
            }
            "R" => {
                world.set(lower, AIR);
                world.set(upper, AIR);
                world.set(support, DIRT);
                assert!(tg::place(&mut world, support, (0, 1, 0)));
                let q = match v[1] {
                    "0" => support,
                    "1" => lower,
                    _ => upper,
                };
                world.set(q, AIR);
                assert_eq!(state_name(world.get(lower.0, lower.1, lower.2)), v[2]);
                assert_eq!(state_name(world.get(upper.0, upper.1, upper.2)), v[3]);
                cleanup += 1;
            }
            "T" => {
                assert_eq!(
                    crate::mining::hardness("minecraft:tall_grass").unwrap().0,
                    v[3].parse::<f32>().unwrap()
                );
                assert_eq!(v[4].parse::<f32>().unwrap(), 1.);
                assert_eq!(v[5], "false");
                if v[2] == "minecraft:shears" {
                    assert_eq!(
                        crate::tool::profile_for(crate::lichen::SHEARS, "minecraft:tall_grass"),
                        Some((1., false))
                    );
                }
                tool_rows += 1;
            }
            "D" => {
                if v[2] == "0" {
                    world.random_loot.clear()
                }
                world.set(lower, AIR);
                world.set(upper, AIR);
                world.set(support, DIRT);
                assert!(tg::place(&mut world, support, (0, 1, 0)));
                world.drops.clear();
                let q = match v[1] {
                    "0" => support,
                    "1" => lower,
                    _ => upper,
                };
                world.set(q, AIR);
                let count = world
                    .drops
                    .iter()
                    .map(|d| {
                        assert_eq!(d.stack.id, WHEAT_SEEDS);
                        usize::from(d.stack.count)
                    })
                    .sum::<usize>();
                assert_eq!(count, v[3].parse::<usize>().unwrap(), "{l}");
                assert_eq!(state_name(world.get(lower.0, lower.1, lower.2)), v[4]);
                assert_eq!(state_name(world.get(upper.0, upper.1, upper.2)), v[5]);
                let initial =
                    crate::worldgen::Xoroshiro::keyed_sequence(2641, "minecraft:blocks/tall_grass");
                let got = world
                    .random_loot
                    .get(&tg::LOWER)
                    .unwrap_or(&initial)
                    .words();
                assert_eq!(
                    got,
                    [
                        v[6].parse::<i64>().unwrap() as u64,
                        v[7].parse::<i64>().unwrap() as u64
                    ],
                    "{l}"
                );
                if v[1] == "0" {
                    support_drop_count += count;
                }
                drop_rows += 1;
            }
            "L" => {
                if v[5] == "0" {
                    rng = Some(crate::worldgen::Xoroshiro::keyed_sequence(
                        v[1].parse::<i64>().unwrap() as u64,
                        "minecraft:blocks/tall_grass",
                    ));
                }
                let r = rng.as_mut().unwrap();
                let out = if v[4] == "false" {
                    ItemStack::EMPTY
                } else if v[3] == "true" {
                    ItemStack::new(SHORT_GRASS, 2)
                } else {
                    crate::mining::random_roll(
                        if v[2] == "true" { tg::UPPER } else { tg::LOWER },
                        r,
                    )
                };
                let n = match out.id {
                    AIR => "air",
                    SHORT_GRASS => "short_grass",
                    WHEAT_SEEDS => "wheat_seeds",
                    _ => panic!("Unexpected native tall grass loot"),
                };
                assert_eq!(n, v[6]);
                assert_eq!(out.count, v[7].parse::<u8>().unwrap());
                assert_eq!(
                    r.words(),
                    [
                        v[10].parse::<i64>().unwrap() as u64,
                        v[11].parse::<i64>().unwrap() as u64
                    ],
                    "{l}"
                );
                loot_rows += 1;
            }
            _ => panic!("{l}"),
        }
    }
    assert_eq!(placement + unsupported, 20);
    assert_eq!(
        (cleanup, drop_rows, loot_rows, tool_rows, support_drop_count),
        (3, 384, 6144, 4, 17)
    );
    println!(
        "native_source_tall_grass_placement={placement} unsupported_source_substrate_cases={unsupported} vertical_seam=111_112 direct_cleanup={cleanup} support_loss_rolls={drop_rows} support_seeds={support_drop_count} paired_loot_rows={loot_rows} exact_rng_state=true"
    );
}
#[test]
fn source_tall_grass_seam_save_when_supplied() {
    let Ok(_) = std::env::var("XYO_TALL_GRASS_REFERENCE") else {
        return;
    };
    use crate::tall_grass as tg;
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    assert!(tg::source_loot(&mut r));
    let loot = crate::mining::Loot::load(&mut r);
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    let mut p = w.spawn();
    let a = (8, 111, 8);
    let b = (8, 112, 8);
    let s = (8, 110, 8);
    w.set(s, GRASS);
    w.set(b, STONE);
    assert!(!tg::place(&mut w, s, (0, 1, 0)));
    assert_eq!(w.get(a.0, a.1, a.2), AIR);
    assert_eq!(w.get(b.0, b.1, b.2), STONE);
    w.set(b, AIR);
    p.selected = 0;
    p.hotbar[0] = tg::ITEM;
    p.hotbar_counts[0] = 2;
    p.x = 8.5;
    p.y = 113.;
    p.z = 8.5;
    p.yaw = 0.;
    p.pitch = -89.;
    assert!(w.interact_item(&mut p, true));
    assert_eq!(p.hotbar_counts[0], 1);
    assert!(tg::paired(&w, a, tg::LOWER));
    assert_eq!(w.get(b.0, b.1, b.2), tg::UPPER);
    let path =
        std::env::temp_dir().join(format!("source-tall-grass-seam-{}.xyo", std::process::id()));
    w.save(&path, &p).unwrap();
    for remove in [a, b, s] {
        let (mut w, _) = World::restore(&path).unwrap();
        w.load_chunk((0, 0));
        assert!(tg::paired(&w, a, tg::LOWER));
        assert_eq!(
            crate::palette::gameplay(crate::palette::game_state(tg::UPPER)),
            Some(tg::UPPER)
        );
        assert!(w.set(remove, AIR));
        assert_eq!(w.get(a.0, a.1, a.2), AIR);
        assert_eq!(w.get(b.0, b.1, b.2), AIR);
    }
    let (mut w, mut p) = World::restore(&path).unwrap();
    w.load_chunk((0, 0));
    p.x = 8.5;
    p.z = 12.;
    p.y = 112.5 - 1.62;
    p.yaw = 0.;
    p.pitch = 0.;
    p.set_inventory_stack(27, ItemStack::new(crate::lichen::SHEARS, 1));
    p.selected = 0;
    let mut mining = crate::mining::Controller::default();
    assert!(mining.tick(&mut w, &mut p, true, &loot));
    assert_eq!(p.inventory_stack(27).damage, 1);
    assert_eq!(w.get(a.0, a.1, a.2), AIR);
    assert_eq!(w.get(b.0, b.1, b.2), AIR);
    assert_eq!(
        w.drops
            .iter()
            .map(|d| {
                assert_eq!(d.stack.id, SHORT_GRASS);
                d.stack.count as usize
            })
            .sum::<usize>(),
        2
    );
    assert!(w.random_loot.get(&tg::LOWER).is_none());
    let (mut loss, lp) = World::restore(&path).unwrap();
    loss.load_chunk((0, 0));
    assert!(loss.set(s, AIR));
    let words = loss.random_loot.get(&tg::LOWER).unwrap().words();
    loss.save(&path, &lp).unwrap();
    let (restored, _) = World::restore(&path).unwrap();
    assert_eq!(restored.random_loot.get(&tg::LOWER).unwrap().words(), words);
    assert_eq!(restored.get(a.0, a.1, a.2), AIR);
    assert_eq!(restored.get(b.0, b.1, b.2), AIR);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_vertical_seam=111_112 actual_right_click_pair=true blocked_upper_no_half=true save_reopen_both=true lower_upper_support_cleanup=true source_shears_yield=2 source_shears_damage=1 no_duplicate_rng=true"
    );
}

#[test]
fn source_v21_border_preserved_v22_tall_grass_when_supplied() {
    let Ok(dir) = std::env::var("XYO_TALL_GRASS_GENERATION_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let (ox, oz) = (-160, 119);
    let mut old = World::new_source(open(2641).unwrap().enable_v21().unwrap());
    old.load_chunk((ox, oz));
    let edit = (ox * 16 + 15, 100, oz * 16 + 8);
    old.set(edit, PLANK);
    assert!(!old.chunks.contains_key(&(ox + 1, oz)));
    let p = old.spawn();
    let path =
        std::env::temp_dir().join(format!("v21-tall-grass-border-{}.xyo", std::process::id()));
    old.save(&path, &p).unwrap();
    let (mut reopened, p) = World::restore_with_source(&path, open).unwrap();
    let marker = reopened
        .source
        .as_ref()
        .unwrap()
        .borrow()
        .generator_marker();
    assert_eq!(marker, "overworld_source_grass_v21");
    assert_eq!(reopened.get(edit.0, edit.1, edit.2), PLANK);
    old.load_chunk((ox + 1, oz));
    reopened.load_chunk((ox, oz));
    assert!(!reopened.chunks.contains_key(&(ox + 1, oz)));
    reopened.load_chunk((ox + 1, oz));
    let mut fresh = World::new_source(open(2641).unwrap().enable_v22().unwrap());
    fresh.load_chunk((ox, oz));
    fresh.load_chunk((ox + 1, oz));
    let (mut old_cells, mut natural) = (0, 0);
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        old.get(x, y, z),
                        reopened.get(x, y, z),
                        "v16 mismatch {x},{y},{z}"
                    );
                    old_cells += 1;
                    if fresh.get(x, y, z) != old.get(x, y, z)
                        && crate::tall_grass::is_tall(fresh.get(x, y, z))
                    {
                        natural += 1;
                    }
                }
            }
        }
    }
    assert!(natural > 0);
    assert_eq!(old_cells, 196608);
    reopened.save(&path, &p).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("generator overworld_source_grass_v21")
    );
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    let valid = std::fs::read_to_string(&path).unwrap();
    assert!(valid.contains("generator overworld_source_tall_grass_v22"));
    let incompatible = path.with_extension("wrong-v21-tall.xyo");
    std::fs::write(
        &incompatible,
        valid.replace(
            "generator overworld_source_tall_grass_v22",
            "generator overworld_source_grass_v21",
        ),
    )
    .unwrap();
    let err = match World::restore_with_source(&incompatible, open) {
        Ok(_) => panic!("v21 accepted v22 generated state"),
        Err(e) => e.to_string(),
    };
    assert!(err.contains("Source generated state"), "{err}");
    std::fs::remove_file(incompatible).unwrap();
    let (mut opened, _) = World::restore_with_source(&path, open).unwrap();
    opened.load_chunk((ox, oz));
    opened.load_chunk((ox + 1, oz));
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(opened.get(x, y, z), fresh.get(x, y, z));
                }
            }
        }
    }
    std::fs::remove_file(path).unwrap();
    println!(
        "old_v21_border_cells={old_cells} edited_border_preserved=true latest_v22_tall_natural={natural} v22_save_reopen_exact=true"
    );
}

#[test]
fn source_large_fern_seam_lifecycle_when_supplied() {
    let Ok(d) = std::env::var("XYO_FERN_REFERENCE") else {
        return;
    };
    use crate::fern as tg;
    let text =
        std::fs::read_to_string(std::path::Path::new(&d).join("source-large-fern-life-v6.tsv"))
            .unwrap();
    let mut world = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    world.load_chunk((0, 0));
    let lower = (8, 111, 8);
    let upper = (8, 112, 8);
    let support = (8, 110, 8);
    let state_name = |b| match b {
        tg::LOWER => "Block{minecraft:large_fern}[half=lower]".into(),
        tg::UPPER => "Block{minecraft:large_fern}[half=upper]".into(),
        _ => crate::palette::game_state(b).name.clone(),
    };
    let native = |n: &str| match n {
        "minecraft:air" => Some(AIR),
        "minecraft:dirt" => Some(DIRT),
        "minecraft:grass_block" => Some(GRASS),
        "minecraft:farmland" => Some(FARMLAND_START),
        "minecraft:sand" => Some(SAND),
        "minecraft:stone" => Some(STONE),
        _ => terrain_id(n.trim_start_matches("minecraft:")),
    };
    let (mut placement, mut unsupported, mut cleanup, mut drop_rows, mut loot_rows, mut tool_rows) =
        (0, 0, 0, 0, 0, 0);
    let mut rng = None;
    let mut support_drop_count = 0;
    for l in text.lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "P" => {
                let Some(b) = native(v[1]) else {
                    unsupported += 1;
                    continue;
                };
                world.set(lower, AIR);
                world.set(upper, if v[2] == "true" { STONE } else { AIR });
                world.set(support, b);
                assert_eq!(
                    tg::valid_lower(&world, lower),
                    v[3].parse::<bool>().unwrap(),
                    "{l}"
                );
                assert_eq!(
                    tg::place(&mut world, support, (0, 1, 0)),
                    v[4].parse::<bool>().unwrap(),
                    "{l}"
                );
                assert_eq!(state_name(world.get(lower.0, lower.1, lower.2)), v[5]);
                assert_eq!(state_name(world.get(upper.0, upper.1, upper.2)), v[6]);
                placement += 1;
            }
            "R" => {
                world.set(lower, AIR);
                world.set(upper, AIR);
                world.set(support, DIRT);
                assert!(tg::place(&mut world, support, (0, 1, 0)));
                let q = match v[1] {
                    "0" => support,
                    "1" => lower,
                    _ => upper,
                };
                world.set(q, AIR);
                assert_eq!(state_name(world.get(lower.0, lower.1, lower.2)), v[2]);
                assert_eq!(state_name(world.get(upper.0, upper.1, upper.2)), v[3]);
                cleanup += 1;
            }
            "T" => {
                assert_eq!(
                    crate::mining::hardness("minecraft:large_fern").unwrap().0,
                    v[3].parse::<f32>().unwrap()
                );
                assert_eq!(v[4].parse::<f32>().unwrap(), 1.);
                assert_eq!(v[5], "false");
                if v[2] == "minecraft:shears" {
                    assert_eq!(
                        crate::tool::profile_for(crate::lichen::SHEARS, "minecraft:large_fern"),
                        Some((1., false))
                    );
                }
                tool_rows += 1;
            }
            "D" => {
                if v[2] == "0" {
                    world.random_loot.clear()
                }
                world.set(lower, AIR);
                world.set(upper, AIR);
                world.set(support, DIRT);
                assert!(tg::place(&mut world, support, (0, 1, 0)));
                world.drops.clear();
                let q = match v[1] {
                    "0" => support,
                    "1" => lower,
                    _ => upper,
                };
                world.set(q, AIR);
                let count = world
                    .drops
                    .iter()
                    .map(|d| {
                        assert_eq!(d.stack.id, WHEAT_SEEDS);
                        usize::from(d.stack.count)
                    })
                    .sum::<usize>();
                assert_eq!(count, v[3].parse::<usize>().unwrap(), "{l}");
                assert_eq!(state_name(world.get(lower.0, lower.1, lower.2)), v[4]);
                assert_eq!(state_name(world.get(upper.0, upper.1, upper.2)), v[5]);
                let initial =
                    crate::worldgen::Xoroshiro::keyed_sequence(2641, "minecraft:blocks/large_fern");
                let got = world
                    .random_loot
                    .get(&tg::LOWER)
                    .unwrap_or(&initial)
                    .words();
                assert_eq!(
                    got,
                    [
                        v[6].parse::<i64>().unwrap() as u64,
                        v[7].parse::<i64>().unwrap() as u64
                    ],
                    "{l}"
                );
                if v[1] == "0" {
                    support_drop_count += count;
                }
                drop_rows += 1;
            }
            "L" => {
                if v[5] == "0" {
                    rng = Some(crate::worldgen::Xoroshiro::keyed_sequence(
                        v[1].parse::<i64>().unwrap() as u64,
                        "minecraft:blocks/large_fern",
                    ));
                }
                let r = rng.as_mut().unwrap();
                let out = if v[4] == "false" {
                    ItemStack::EMPTY
                } else if v[3] == "true" {
                    ItemStack::new(tg::FERN_ITEM, 2)
                } else {
                    crate::mining::random_roll(
                        if v[2] == "true" { tg::UPPER } else { tg::LOWER },
                        r,
                    )
                };
                let n = match out.id {
                    AIR => "air",
                    tg::FERN_ITEM => "fern",
                    WHEAT_SEEDS => "wheat_seeds",
                    _ => panic!("Unexpected native tall grass loot"),
                };
                assert_eq!(n, v[6]);
                assert_eq!(out.count, v[7].parse::<u8>().unwrap());
                assert_eq!(
                    r.words(),
                    [
                        v[10].parse::<i64>().unwrap() as u64,
                        v[11].parse::<i64>().unwrap() as u64
                    ],
                    "{l}"
                );
                loot_rows += 1;
            }
            _ => panic!("{l}"),
        }
    }
    assert_eq!(placement + unsupported, 20);
    assert_eq!(
        (cleanup, drop_rows, loot_rows, tool_rows, support_drop_count),
        (3, 384, 6144, 4, 15)
    );
    println!(
        "native_source_large_fern_placement={placement} unsupported_source_substrate_cases={unsupported} vertical_seam=111_112 direct_cleanup={cleanup} support_loss_rolls={drop_rows} support_seeds={support_drop_count} paired_loot_rows={loot_rows} exact_rng_state=true"
    );
}
#[test]
fn source_large_fern_seam_save_when_supplied() {
    let Ok(_) = std::env::var("XYO_FERN_REFERENCE") else {
        return;
    };
    use crate::fern as tg;
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    assert!(tg::source_loot(&mut r));
    let loot = crate::mining::Loot::load(&mut r);
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    let mut p = w.spawn();
    let a = (8, 111, 8);
    let b = (8, 112, 8);
    let s = (8, 110, 8);
    w.set(s, GRASS);
    w.set(b, STONE);
    assert!(!tg::place(&mut w, s, (0, 1, 0)));
    assert_eq!(w.get(a.0, a.1, a.2), AIR);
    assert_eq!(w.get(b.0, b.1, b.2), STONE);
    w.set(b, AIR);
    p.selected = 0;
    p.hotbar[0] = tg::ITEM;
    p.hotbar_counts[0] = 2;
    p.x = 8.5;
    p.y = 113.;
    p.z = 8.5;
    p.yaw = 0.;
    p.pitch = -89.;
    assert!(w.interact_item(&mut p, true));
    assert_eq!(p.hotbar_counts[0], 1);
    assert!(tg::paired(&w, a, tg::LOWER));
    assert_eq!(w.get(b.0, b.1, b.2), tg::UPPER);
    let path =
        std::env::temp_dir().join(format!("source-large-fern-seam-{}.xyo", std::process::id()));
    w.save(&path, &p).unwrap();
    for remove in [a, b, s] {
        let (mut w, _) = World::restore(&path).unwrap();
        w.load_chunk((0, 0));
        assert!(tg::paired(&w, a, tg::LOWER));
        assert_eq!(
            crate::palette::gameplay(crate::palette::game_state(tg::UPPER)),
            Some(tg::UPPER)
        );
        assert!(w.set(remove, AIR));
        assert_eq!(w.get(a.0, a.1, a.2), AIR);
        assert_eq!(w.get(b.0, b.1, b.2), AIR);
    }
    let (mut w, mut p) = World::restore(&path).unwrap();
    w.load_chunk((0, 0));
    p.x = 8.5;
    p.z = 12.;
    p.y = 112.5 - 1.62;
    p.yaw = 0.;
    p.pitch = 0.;
    p.set_inventory_stack(27, ItemStack::new(crate::lichen::SHEARS, 1));
    p.selected = 0;
    let mut mining = crate::mining::Controller::default();
    assert!(mining.tick(&mut w, &mut p, true, &loot));
    assert_eq!(p.inventory_stack(27).damage, 1);
    assert_eq!(w.get(a.0, a.1, a.2), AIR);
    assert_eq!(w.get(b.0, b.1, b.2), AIR);
    assert_eq!(
        w.drops
            .iter()
            .map(|d| {
                assert_eq!(d.stack.id, tg::FERN_ITEM);
                d.stack.count as usize
            })
            .sum::<usize>(),
        2
    );
    assert!(w.random_loot.get(&tg::LOWER).is_none());
    let (mut loss, lp) = World::restore(&path).unwrap();
    loss.load_chunk((0, 0));
    assert!(loss.set(s, AIR));
    let words = loss.random_loot.get(&tg::LOWER).unwrap().words();
    loss.save(&path, &lp).unwrap();
    let (restored, _) = World::restore(&path).unwrap();
    assert_eq!(restored.random_loot.get(&tg::LOWER).unwrap().words(), words);
    assert_eq!(restored.get(a.0, a.1, a.2), AIR);
    assert_eq!(restored.get(b.0, b.1, b.2), AIR);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_vertical_seam=111_112 actual_right_click_pair=true blocked_upper_no_half=true save_reopen_both=true lower_upper_support_cleanup=true source_shears_yield=2 source_shears_damage=1 no_duplicate_rng=true"
    );
}

#[test]
fn source_fern_lifecycle_when_supplied() {
    let Ok(d) = std::env::var("XYO_FERN_REFERENCE") else {
        return;
    };
    use crate::fern as f;
    let text =
        std::fs::read_to_string(std::path::Path::new(&d).join("source-fern-life-v6.tsv")).unwrap();
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    let p = (8, 111, 8);
    let support = (8, 110, 8);
    let native = |n: &str| match n {
        "minecraft:air" => Some(AIR),
        "minecraft:dirt" => Some(DIRT),
        "minecraft:grass_block" => Some(GRASS),
        "minecraft:farmland" => Some(FARMLAND_START),
        "minecraft:sand" => Some(SAND),
        "minecraft:stone" => Some(STONE),
        _ => terrain_id(n.trim_start_matches("minecraft:")),
    };
    let mut rng = None;
    let (mut placement, mut unsupported, mut tools, mut loot, mut removal, mut drops) =
        (0, 0, 0, 0, 0, 0);
    for l in text.lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "P" => {
                let Some(b) = native(v[1]) else {
                    unsupported += 1;
                    continue;
                };
                w.set(p, AIR);
                w.set(support, b);
                assert_eq!(
                    crate::grass_gen::supports_short_grass(b),
                    v[2].parse::<bool>().unwrap()
                );
                assert_eq!(
                    f::place_small(&mut w, support, (0, 1, 0)),
                    v[3].parse::<bool>().unwrap(),
                    "{l}"
                );
                assert_eq!(crate::palette::game_state(w.get(p.0, p.1, p.2)).name, v[4]);
                placement += 1;
            }
            "T" => {
                assert_eq!(
                    crate::mining::hardness("minecraft:fern").unwrap().0,
                    v[2].parse::<f32>().unwrap()
                );
                assert_eq!(v[3].parse::<f32>().unwrap(), 1.);
                assert_eq!(v[4], "false");
                if v[1] == "minecraft:shears" {
                    assert_eq!(
                        crate::tool::profile_for(crate::lichen::SHEARS, "minecraft:fern"),
                        Some((1., false))
                    );
                }
                tools += 1;
            }
            "L" => {
                if v[3] == "0" {
                    rng = Some(crate::worldgen::Xoroshiro::keyed_sequence(
                        v[1].parse::<i64>().unwrap() as u64,
                        "minecraft:blocks/fern",
                    ));
                }
                let r = rng.as_mut().unwrap();
                let item = if v[2] == "true" {
                    ItemStack::new(f::FERN_ITEM, 1)
                } else {
                    crate::mining::random_roll(f::FERN, r)
                };
                assert_eq!(
                    match item.id {
                        AIR => "air",
                        f::FERN_ITEM => "fern",
                        WHEAT_SEEDS => "wheat_seeds",
                        _ => panic!("Unknown item"),
                    },
                    v[4]
                );
                assert_eq!(item.count, v[5].parse::<u8>().unwrap());
                assert_eq!(
                    r.words(),
                    [
                        v[8].parse::<i64>().unwrap() as u64,
                        v[9].parse::<i64>().unwrap() as u64
                    ],
                    "{l}"
                );
                loot += 1;
            }
            "D" => {
                if v[1] == "0" {
                    w.random_loot.clear()
                }
                w.set(p, AIR);
                w.set(support, DIRT);
                assert!(f::place_small(&mut w, support, (0, 1, 0)));
                w.drops.clear();
                w.set(support, AIR);
                let count = w
                    .drops
                    .iter()
                    .map(|d| {
                        assert_eq!(d.stack.id, WHEAT_SEEDS);
                        usize::from(d.stack.count)
                    })
                    .sum::<usize>();
                assert_eq!(count, v[2].parse::<usize>().unwrap());
                assert_eq!(w.get(p.0, p.1, p.2), AIR);
                let initial =
                    crate::worldgen::Xoroshiro::keyed_sequence(2641, "minecraft:blocks/fern");
                assert_eq!(
                    w.random_loot.get(&f::FERN).unwrap_or(&initial).words(),
                    [
                        v[5].parse::<i64>().unwrap() as u64,
                        v[6].parse::<i64>().unwrap() as u64
                    ],
                    "{l}"
                );
                removal += 1;
                drops += count;
            }
            _ => panic!("{l}"),
        }
    }
    assert_eq!(placement + unsupported, 10);
    assert_eq!((tools, loot, removal, drops), (2, 1536, 128, 19));
    println!(
        "source_fern_placement={placement} unsupported_substrate={unsupported} exact_fern_loot={loot} support_removal={removal} seeds={drops} exact_rng=true"
    );
}

#[test]
fn source_v22_border_preserved_v23_fern_when_supplied() {
    let Ok(dir) = std::env::var("XYO_FERN_GENERATION_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let (ox, oz) = (571, -80);
    let mut old = World::new_source(open(2641).unwrap().enable_v22().unwrap());
    old.load_chunk((ox, oz));
    let edit = (ox * 16 + 15, 100, oz * 16 + 8);
    old.set(edit, PLANK);
    assert!(!old.chunks.contains_key(&(ox + 1, oz)));
    let p = old.spawn();
    let path = std::env::temp_dir().join(format!("v22-fern-border-{}.xyo", std::process::id()));
    old.save(&path, &p).unwrap();
    let (mut reopened, p) = World::restore_with_source(&path, open).unwrap();
    let marker = reopened
        .source
        .as_ref()
        .unwrap()
        .borrow()
        .generator_marker();
    assert_eq!(marker, "overworld_source_tall_grass_v22");
    assert_eq!(reopened.get(edit.0, edit.1, edit.2), PLANK);
    old.load_chunk((ox + 1, oz));
    reopened.load_chunk((ox, oz));
    assert!(!reopened.chunks.contains_key(&(ox + 1, oz)));
    reopened.load_chunk((ox + 1, oz));
    let mut fresh = World::new_source(open(2641).unwrap().enable_v23().unwrap());
    fresh.load_chunk((ox, oz));
    fresh.load_chunk((ox + 1, oz));
    let (mut old_cells, mut natural) = (0, 0);
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        old.get(x, y, z),
                        reopened.get(x, y, z),
                        "v16 mismatch {x},{y},{z}"
                    );
                    old_cells += 1;
                    if fresh.get(x, y, z) != old.get(x, y, z)
                        && crate::fern::is_fern(fresh.get(x, y, z))
                    {
                        natural += 1;
                    }
                }
            }
        }
    }
    assert!(natural > 0);
    assert_eq!(old_cells, 196608);
    reopened.save(&path, &p).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("generator overworld_source_tall_grass_v22")
    );
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    let valid = std::fs::read_to_string(&path).unwrap();
    assert!(valid.contains("generator overworld_source_fern_v23"));
    let incompatible = path.with_extension("wrong-v22-fern.xyo");
    std::fs::write(
        &incompatible,
        valid.replace(
            "generator overworld_source_fern_v23",
            "generator overworld_source_tall_grass_v22",
        ),
    )
    .unwrap();
    let err = match World::restore_with_source(&incompatible, open) {
        Ok(_) => panic!("v22 accepted v23 generated state"),
        Err(e) => e.to_string(),
    };
    assert!(err.contains("Source generated state"), "{err}");
    std::fs::remove_file(incompatible).unwrap();
    let (mut opened, _) = World::restore_with_source(&path, open).unwrap();
    opened.load_chunk((ox, oz));
    opened.load_chunk((ox + 1, oz));
    for cx in ox..=ox + 1 {
        for x in cx * 16..cx * 16 + 16 {
            for z in oz * 16..oz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(opened.get(x, y, z), fresh.get(x, y, z));
                }
            }
        }
    }
    std::fs::remove_file(path).unwrap();
    println!(
        "old_v22_border_cells={old_cells} edited_border_preserved=true latest_v23_fern_natural={natural} v23_save_reopen_exact=true"
    );
}

#[test]
fn source_oak_leaf_runtime_when_supplied() {
    let Ok(d) = std::env::var("XYO_OAK_TREE_REFERENCE") else {
        return;
    };
    use crate::oak_leaves as leaf;
    let text =
        std::fs::read_to_string(std::path::Path::new(&d).join("source-oak-leaf-tool.tsv")).unwrap();
    let mut n = 0;
    for l in text.lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        assert_eq!(v[0], "T");
        assert!(leaf::parse_key(v[1]).is_some());
        assert!(
            (crate::mining::hardness("minecraft:oak_leaves").unwrap().0
                - v[2].parse::<f32>().unwrap())
            .abs()
                < 1e-6
        );
        assert_eq!(
            crate::tool::profile_for(crate::lichen::SHEARS, "minecraft:oak_leaves"),
            Some((v[3].parse().unwrap(), true))
        );
        assert_eq!(&v[4..], &["false", "minecraft:oak_leaves", "1", "true"]);
        n += 1;
    }
    assert_eq!(n, 28);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut r);
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    let dry = (15, 111, 8);
    let wet = (16, 111, 8);
    let log = (14, 111, 8);
    w.set(dry, LEAVES);
    w.set(
        wet,
        leaf::id(leaf::Leaf {
            distance: 7,
            persistent: false,
            wet: true,
        }),
    );
    w.set(log, LOG);
    assert_eq!(
        leaf::profile(w.get(dry.0, dry.1, dry.2)).unwrap().distance,
        7
    );
    let p = w.spawn();
    let path =
        std::env::temp_dir().join(format!("source-oak-leaf-seam-{}.xyo", std::process::id()));
    w.save(&path, &p).unwrap();
    let (mut w, mut p) = World::restore(&path).unwrap();
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    assert_eq!(
        leaf::profile(w.get(dry.0, dry.1, dry.2)).unwrap().distance,
        7
    );
    w.advance_leaf_tick();
    assert_eq!(
        leaf::profile(w.get(dry.0, dry.1, dry.2)).unwrap().distance,
        1
    );
    w.advance_leaf_tick();
    assert_eq!(
        leaf::profile(w.get(wet.0, wet.1, wet.2)).unwrap(),
        leaf::Leaf {
            distance: 2,
            persistent: false,
            wet: true
        }
    );
    w.set(log, AIR);
    for _ in 0..20 {
        w.advance_leaf_tick()
    }
    assert!(leaf::decaying(
        leaf::profile(w.get(dry.0, dry.1, dry.2)).unwrap()
    ));
    assert!(leaf::decaying(
        leaf::profile(w.get(wet.0, wet.1, wet.2)).unwrap()
    ));
    assert!(w.decay_leaf_at(dry));
    assert!(w.decay_leaf_at(wet));
    assert_eq!(w.get(dry.0, dry.1, dry.2), AIR);
    assert_eq!(w.get(wet.0, wet.1, wet.2), WATER_START);
    let pick = (8, 111, 8);
    w.set((8, 110, 8), STONE);
    w.set((9, 111, 8), LOG);
    p.selected = 0;
    p.hotbar[0] = LEAVES;
    p.hotbar_counts[0] = 2;
    p.x = 8.5;
    p.y = 113.;
    p.z = 8.5;
    p.yaw = 0.;
    p.pitch = -89.;
    assert!(w.interact_item(&mut p, true));
    assert_eq!(p.hotbar_counts[0], 1);
    assert_eq!(
        leaf::profile(w.get(8, 111, 8)).unwrap(),
        leaf::Leaf {
            distance: 1,
            persistent: true,
            wet: false
        }
    );
    w.set((9, 111, 8), AIR);
    w.advance_leaf_tick();
    assert!(!w.decay_leaf_at(pick));
    let before = w.random_loot.get(&LEAVES).map(|v| v.words());
    w.drops.clear();
    p.x = 8.5;
    p.y = 111.5 - 1.62;
    p.z = 12.;
    p.yaw = 0.;
    p.pitch = 0.;
    p.grounded = true;
    p.set_inventory_stack(27, ItemStack::new(crate::lichen::SHEARS, 1));
    let mut mining = crate::mining::Controller::default();
    assert!(mining.tick(&mut w, &mut p, true, &loot));
    assert_eq!(p.inventory_stack(27).damage, 1);
    assert_eq!(
        w.drops
            .iter()
            .map(|d| {
                assert_eq!(d.stack.id, LEAVES);
                d.stack.count as usize
            })
            .sum::<usize>(),
        1
    );
    assert_eq!(w.random_loot.get(&LEAVES).map(|v| v.words()), before);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_leaf_tool_rows=28 actual_leaf_distance_queue_cross_chunk=true pending_save_reopen=true dry_decay_air=true wet_decay_water=true right_click_persistent=true shears_drop_and_rng_exact=true"
    );
}

#[test]
fn source_oak_leaf_dual_path_queue_when_supplied() {
    let Ok(dir) = std::env::var("XYO_DUAL_LEAF_REFERENCE") else {
        return;
    };
    use crate::oak_leaves as leaf;
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    let p = |x| (x, 111, 8);
    let control = (17, 111, 9);
    w.set(p(14), LOG);
    w.set(p(20), LOG);
    for x in 15i32..=19 {
        w.set(
            p(x),
            leaf::id(leaf::Leaf {
                distance: (x - 14).min(20 - x) as u8,
                persistent: false,
                wet: false,
            }),
        );
    }
    w.set(
        control,
        leaf::id(leaf::Leaf {
            distance: 4,
            persistent: true,
            wet: false,
        }),
    );
    w.leaf_queue = leaf::Queue::default();
    for x in 15..=19 {
        let a = p(x);
        w.leaf_queue.track(a, w.get(a.0, a.1, a.2));
    }
    let mut actual_tick = 0u64;
    let mut expected_events = Vec::new();
    let mut snapshots = 0;
    let mut events = 0;
    let path =
        std::env::temp_dir().join(format!("source-leaf-dual-path-{}.xyo", std::process::id()));
    let snapshot = |w: &World, v: &[&str], l: &str| {
        let dist = |a: Pos| {
            let b = w.get(a.0, a.1, a.2);
            leaf::profile(b).map_or(if b == AIR { -1 } else { 0 }, |s| s.distance as i32)
        };
        let encoded = w.leaf_queue.encode();
        let pending = encoded
            .lines()
            .next()
            .unwrap()
            .split_whitespace()
            .nth(3)
            .unwrap()
            .parse::<u32>()
            .unwrap();
        assert_eq!(pending, v[2].parse::<u32>().unwrap(), "{l} pending");
        for x in 15..=19 {
            assert_eq!(
                dist(p(x)),
                v[(x - 12) as usize].parse::<i32>().unwrap(),
                "{l} leaf {x}"
            );
        }
        assert_eq!(dist(control), v[8].parse::<i32>().unwrap(), "{l} control");
        assert_eq!(
            leaf::profile(w.get(control.0, control.1, control.2))
                .unwrap()
                .persistent,
            v[9] == "true",
            "{l}"
        );
    };
    let advance = |w: &mut World, expected: &mut Vec<Pos>| {
        let encoded = w.leaf_queue.encode();
        let due = w.leaf_queue.tick + 1;
        let ready = encoded
            .lines()
            .filter_map(|l| {
                let v = l.split_whitespace().collect::<Vec<_>>();
                if v.first() != Some(&"leaf_tick") {
                    return None;
                }
                let t = v[4].parse::<u64>().unwrap();
                (t <= due).then(|| {
                    (
                        v[1].parse().unwrap(),
                        v[2].parse().unwrap(),
                        v[3].parse().unwrap(),
                    )
                })
            })
            .collect::<Vec<Pos>>();
        assert_eq!(ready, *expected, "Exact Java leaf scheduler event order");
        expected.clear();
        w.advance_leaf_tick();
    };
    for l in std::fs::read_to_string(std::path::Path::new(&dir).join("source-dual-leaf-path.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "REMOVE" => {
                let t = v[1].parse::<u64>().unwrap();
                if t > actual_tick {
                    while actual_tick < t {
                        advance(&mut w, &mut expected_events);
                        actual_tick += 1
                    }
                }
                let x = v[2].parse::<i32>().unwrap();
                w.set(p(x), AIR);
                if x == 14 {
                    let player = w.spawn();
                    w.save(&path, &player).unwrap();
                    let (mut restored, _) = World::restore(&path).unwrap();
                    restored.load_chunk((0, 0));
                    restored.load_chunk((1, 0));
                    w = restored;
                }
            }
            "E" => {
                expected_events.push((
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                    v[4].parse().unwrap(),
                ));
                events += 1;
            }
            "T" => {
                let t = v[1].parse::<u64>().unwrap();
                if t <= 25 && t > actual_tick {
                    while actual_tick < t {
                        advance(&mut w, &mut expected_events);
                        actual_tick += 1
                    }
                }
                snapshot(&w, &v, l);
                snapshots += 1;
            }
            "DECAY" => {
                for x in 15..=19 {
                    assert!(w.decay_leaf_at(p(x)));
                }
                assert!(!w.decay_leaf_at(control));
            }
            _ => panic!("{l}"),
        }
    }
    assert_eq!(snapshots, 28);
    assert_eq!(events, 21);
    assert!(expected_events.is_empty());
    std::fs::remove_file(path).unwrap();
    println!(
        "source_dual_leaf_path_snapshots={snapshots} exact_scheduler_events={events} near_log_removed_save_reopen_before_tick=true farther_log_path_preserved_then_removed=true controlled_decay_persistent_control=true"
    );
}
#[test]
fn source_generated_hive_world_payload_when_supplied() {
    let Ok(_) = std::env::var("XYO_BEEHIVE_OAK_REFERENCE") else {
        return;
    };
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    let a = (16, 111, 8);
    let plan = crate::oak_tree::HivePlan {
        pos: a,
        occupied_ticks: vec![(391, 600), (163, 600)],
    };
    assert!(w.set(a, crate::hive::NEST_SOUTH_EMPTY));
    assert!(w.generated_hives.insert(&plan));
    let want = w.generated_hives.clone();
    let p = w.spawn();
    let path = std::env::temp_dir().join(format!("source-hive-payload-{}.xyo", std::process::id()));
    w.save(&path, &p).unwrap();
    let original = std::fs::read_to_string(&path).unwrap();
    assert!(original.starts_with("XYO_VOXEL_WORLD 83"));
    let (mut restored, _) = World::restore(&path).unwrap();
    restored.load_chunk((1, 0));
    assert_eq!(restored.generated_hives, want);
    assert_eq!(restored.get(a.0, a.1, a.2), crate::hive::NEST_SOUTH_EMPTY);
    assert!(!restored.set(a, AIR));
    std::fs::write(&path, original.replace("391,600", "599,600")).unwrap();
    assert!(World::restore(&path).is_err());
    std::fs::remove_file(path).unwrap();
    println!(
        "source_generated_hive_native_save_reopen_exact=true state_id_and_payload_across_chunk=true malformed_source_timer_rejected=true occupied_block_removal_deferred=true"
    );
}
#[test]
fn source_plains_tree_world_runtime_when_supplied() {
    let Ok(dir) = std::env::var("XYO_HIVE_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (-383, -95);
    let b = (-382, -95);
    let tree = (-6113, 78, -1509);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v24().unwrap());
    // Generate through a read before a Chunk exists; pending source leaf data must survive save.
    assert_eq!(fresh.get(tree.0, tree.1, tree.2), LOG);
    assert!(fresh.chunks.is_empty());
    assert!(fresh.leaf_queue.is_empty());
    let p = fresh.spawn();
    let path = std::env::temp_dir().join(format!("v24-plains-pending-{}.xyo", std::process::id()));
    fresh.save(&path, &p).unwrap();
    let pending = std::fs::read_to_string(&path).unwrap();
    assert!(pending.contains("generator overworld_source_plains_trees_v24"));
    assert!(pending.contains("source_tree_leaf_requests 113"));
    let (mut reopened, p) = World::restore_with_source(&path, open).unwrap();
    fresh.load_chunk(a);
    fresh.load_chunk(b);
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(fresh.leaf_queue, reopened.leaf_queue);
    assert!(!fresh.leaf_queue.is_empty());
    assert!(fresh.leaf_queue.tracked.len() >= 50);
    let queue = fresh.leaf_queue.clone();
    assert!(queue.seq < 113);
    let mut cells = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        fresh.get(x, y, z),
                        reopened.get(x, y, z),
                        "v24 pending reopen cell {x} {y} {z}"
                    );
                    cells += 1;
                }
            }
        }
    }
    assert_eq!(cells, 196608);
    reopened.save(&path, &p).unwrap();
    let saved = std::fs::read_to_string(&path).unwrap();
    assert!(saved.contains("source_tree_leaf_requests 0"));
    let (mut r, _) = World::restore_with_source(&path, open).unwrap();
    r.load_chunk(a);
    r.load_chunk(b);
    assert_eq!(r.leaf_queue, queue);
    r.advance_leaf_tick();
    assert!(r.leaf_queue.is_empty());
    assert_eq!(r.get(tree.0, tree.1, tree.2), LOG);
    assert_eq!(r.leaf_queue.tracked, queue.tracked);
    let mut old = World::new_source(open(2641).unwrap().enable_v23().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut old_reopened, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        old_reopened
            .source
            .as_ref()
            .unwrap()
            .borrow()
            .generator_marker(),
        "overworld_source_fern_v23"
    );
    old.load_chunk(b);
    old_reopened.load_chunk(a);
    old_reopened.load_chunk(b);
    let mut delta = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        old.get(x, y, z),
                        old_reopened.get(x, y, z),
                        "old marker neighbor mismatch"
                    );
                    if crate::oak_leaves::is_leaf(fresh.get(x, y, z))
                        || matches!(fresh.get(x, y, z), LOG | LOG_X | LOG_Z)
                    {
                        if fresh.get(x, y, z) != old.get(x, y, z) {
                            delta += 1
                        }
                    }
                }
            }
        }
    }
    assert!(delta >= 59);
    assert_eq!(old_reopened.get(edit.0, edit.1, edit.2), PLANK);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v24_natural_tree_changed_states={delta} v23_border_preserved_cells={cells} pending_leaf_requests_dedup={} leaf_tracking={} pending_and_scheduled_save_reopen_exact=true",
        queue.seq,
        queue.tracked.len()
    );
}
#[test]
fn source_birch_native_lifecycle_when_supplied() {
    let Ok(_) = std::env::var("XYO_BIRCH_REFERENCE") else {
        return;
    };
    use crate::{birch_tree as birch, oak_leaves as leaf};
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut r);
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    let dry = (15, 111, 8);
    let wet = (16, 111, 8);
    let log = (14, 111, 8);
    assert!(w.set(dry, birch::LEAF_END));
    assert!(w.set(
        wet,
        birch::leaf_id(leaf::Leaf {
            distance: 7,
            persistent: false,
            wet: true
        })
    ));
    assert!(w.set(log, birch::LOG_Y));
    let p = w.spawn();
    let path =
        std::env::temp_dir().join(format!("source-birch-leaf-seam-{}.xyo", std::process::id()));
    w.save(&path, &p).unwrap();
    let (mut w, mut p) = World::restore(&path).unwrap();
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    w.advance_leaf_tick();
    assert_eq!(
        birch::leaf_profile(w.get(dry.0, dry.1, dry.2))
            .unwrap()
            .distance,
        1
    );
    w.advance_leaf_tick();
    assert_eq!(
        birch::leaf_profile(w.get(wet.0, wet.1, wet.2)).unwrap(),
        leaf::Leaf {
            distance: 2,
            persistent: false,
            wet: true
        }
    );
    assert!(w.set(log, AIR));
    for _ in 0..20 {
        w.advance_leaf_tick()
    }
    assert!(w.decay_leaf_at(dry));
    assert!(w.decay_leaf_at(wet));
    assert_eq!(w.get(dry.0, dry.1, dry.2), AIR);
    assert_eq!(w.get(wet.0, wet.1, wet.2), WATER_START);
    let before = w.random_loot.get(&birch::LEAF_END).unwrap().words();
    assert!(!w.random_loot.contains_key(&LEAVES));
    w.save(&path, &p).unwrap();
    let (mut w, mut p) = World::restore(&path).unwrap();
    assert_eq!(w.random_loot.get(&birch::LEAF_END).unwrap().words(), before);
    w.load_chunk((0, 0));
    let pick = (8, 111, 8);
    w.set((8, 110, 8), STONE);
    w.set((9, 111, 8), birch::LOG_Y);
    p.selected = 0;
    p.hotbar[0] = birch::LEAF_END;
    p.hotbar_counts[0] = 2;
    p.x = 8.5;
    p.y = 113.;
    p.z = 8.5;
    p.yaw = 0.;
    p.pitch = -89.;
    assert!(
        w.interact_item(&mut p, true),
        "Actual birch leaf right click"
    );
    assert_eq!(p.hotbar_counts[0], 1);
    assert_eq!(
        birch::leaf_profile(w.get(8, 111, 8)).unwrap(),
        leaf::Leaf {
            distance: 1,
            persistent: true,
            wet: false
        }
    );
    w.set((9, 111, 8), AIR);
    w.advance_leaf_tick();
    assert!(!w.decay_leaf_at(pick));
    w.drops.clear();
    p.x = 8.5;
    p.y = 111.5 - 1.62;
    p.z = 12.;
    p.yaw = 0.;
    p.pitch = 0.;
    p.grounded = true;
    p.set_inventory_stack(27, ItemStack::new(crate::lichen::SHEARS, 1));
    let mut mining = crate::mining::Controller::default();
    assert!(mining.tick(&mut w, &mut p, true, &loot));
    assert_eq!(p.inventory_stack(27).damage, 1);
    assert_eq!(
        w.drops
            .iter()
            .map(|d| {
                assert_eq!(d.stack.id, birch::LEAF_END);
                d.stack.count as usize
            })
            .sum::<usize>(),
        1
    );
    assert_eq!(w.random_loot.get(&birch::LEAF_END).unwrap().words(), before);
    std::fs::remove_file(path).unwrap();
    println!(
        "birch_native_cross_chunk_leaf_queue=true dry_decay_air=true wet_decay_water=true species_separate_loot_rng=true save_reopen_exact=true right_click_persistent=true shears_yield_birch=true shears_damage=1 no_loot_rng_consumption=true"
    );
}

#[test]
fn source_acacia_native_leaf_lifecycle_when_supplied() {
    let Ok(_) = std::env::var("XYO_ACACIA_LEAF_REFERENCE") else {
        return;
    };
    use crate::{acacia_tree as acacia, oak_leaves as leaf};
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut r);
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    let dry = (15, 111, 8);
    let wet = (16, 111, 8);
    let log = (14, 111, 8);
    assert!(w.set(dry, acacia::LEAF_END));
    assert!(w.set(
        wet,
        acacia::leaf_id(leaf::Leaf {
            distance: 7,
            persistent: false,
            wet: true
        })
    ));
    assert!(w.set(log, acacia::LOG_Y));
    let p = w.spawn();
    let path = std::env::temp_dir().join(format!(
        "source-acacia-leaf-seam-{}.xyo",
        std::process::id()
    ));
    w.save(&path, &p).unwrap();
    let (mut w, mut p) = World::restore(&path).unwrap();
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    w.advance_leaf_tick();
    assert_eq!(
        acacia::profile(w.get(dry.0, dry.1, dry.2))
            .unwrap()
            .distance,
        1
    );
    w.advance_leaf_tick();
    assert_eq!(
        acacia::profile(w.get(wet.0, wet.1, wet.2)).unwrap(),
        leaf::Leaf {
            distance: 2,
            persistent: false,
            wet: true
        }
    );
    assert!(w.set(log, AIR));
    for _ in 0..20 {
        w.advance_leaf_tick()
    }
    // Original Acacia's source D/R table preserves the wet bit when distance
    // rises after support removal, and only random decay restores source water.
    assert_eq!(
        acacia::profile(w.get(wet.0, wet.1, wet.2)),
        Some(leaf::Leaf {
            distance: 7,
            persistent: false,
            wet: true
        })
    );
    assert_eq!(
        contained_fluid(w.get(wet.0, wet.1, wet.2)),
        Some((crate::fluid::FluidKind::Water, 0))
    );
    assert!(w.decay_leaf_at(dry));
    assert!(w.decay_leaf_at(wet));
    assert_eq!(w.get(dry.0, dry.1, dry.2), AIR);
    assert_eq!(w.get(wet.0, wet.1, wet.2), WATER_START);
    let before = w.random_loot.get(&acacia::LEAF_END).unwrap().words();
    assert!(!w.random_loot.contains_key(&LEAVES));
    w.save(&path, &p).unwrap();
    let (mut w, mut p) = World::restore(&path).unwrap();
    assert_eq!(
        w.random_loot.get(&acacia::LEAF_END).unwrap().words(),
        before
    );
    w.load_chunk((0, 0));
    let pick = (8, 111, 8);
    w.set((8, 110, 8), STONE);
    w.set((9, 111, 8), acacia::LOG_Y);
    p.selected = 0;
    p.hotbar[0] = acacia::LEAF_END;
    p.hotbar_counts[0] = 2;
    p.x = 8.5;
    p.y = 113.;
    p.z = 8.5;
    p.yaw = 0.;
    p.pitch = -89.;
    assert!(
        w.interact_item(&mut p, true),
        "Actual acacia leaf right click"
    );
    assert_eq!(p.hotbar_counts[0], 1);
    assert_eq!(
        acacia::profile(w.get(8, 111, 8)).unwrap(),
        leaf::Leaf {
            distance: 1,
            persistent: true,
            wet: false
        }
    );
    w.set((9, 111, 8), AIR);
    w.advance_leaf_tick();
    assert!(!w.decay_leaf_at(pick));
    w.drops.clear();
    p.x = 8.5;
    p.y = 111.5 - 1.62;
    p.z = 12.;
    p.yaw = 0.;
    p.pitch = 0.;
    p.grounded = true;
    p.set_inventory_stack(27, ItemStack::new(crate::lichen::SHEARS, 1));
    let mut mining = crate::mining::Controller::default();
    assert!(mining.tick(&mut w, &mut p, true, &loot));
    assert_eq!(p.inventory_stack(27).damage, 1);
    assert_eq!(
        w.drops
            .iter()
            .map(|d| {
                assert_eq!(d.stack.id, acacia::LEAF_END);
                d.stack.count as usize
            })
            .sum::<usize>(),
        1
    );
    assert_eq!(
        w.random_loot.get(&acacia::LEAF_END).unwrap().words(),
        before
    );
    std::fs::remove_file(path).unwrap();
    println!(
        "acacia_native_cross_chunk_leaf_queue=true dry_decay_air=true wet_decay_water=true species_separate_loot_rng=true save_reopen_exact=true right_click_persistent=true shears_yield_acacia=true shears_damage=1 no_loot_rng_consumption=true"
    );
}
#[test]
fn source_jungle_native_leaf_lifecycle_when_supplied() {
    let Ok(_) = std::env::var("XYO_JUNGLE_LEAF_REFERENCE") else {
        return;
    };
    use crate::{jungle_tree as jungle, oak_leaves as leaf};
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut r);
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    let dry = (15, 111, 8);
    let wet = (16, 111, 8);
    let log = (14, 111, 8);
    assert!(w.set(dry, jungle::LEAF_END));
    assert!(w.set(
        wet,
        jungle::leaf_id(leaf::Leaf {
            distance: 7,
            persistent: false,
            wet: true
        })
    ));
    assert!(w.set(log, jungle::LOG_Y));
    let p = w.spawn();
    let path = std::env::temp_dir().join(format!(
        "source-jungle-leaf-seam-{}.xyo",
        std::process::id()
    ));
    w.save(&path, &p).unwrap();
    let (mut w, mut p) = World::restore(&path).unwrap();
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    w.advance_leaf_tick();
    assert_eq!(
        jungle::profile(w.get(dry.0, dry.1, dry.2))
            .unwrap()
            .distance,
        1
    );
    w.advance_leaf_tick();
    assert_eq!(
        jungle::profile(w.get(wet.0, wet.1, wet.2)).unwrap(),
        leaf::Leaf {
            distance: 2,
            persistent: false,
            wet: true
        }
    );
    assert!(w.set(log, AIR));
    for _ in 0..20 {
        w.advance_leaf_tick()
    }
    // Original Jungle's source D/R table preserves the wet bit when distance
    // rises after support removal, and only random decay restores source water.
    assert_eq!(
        jungle::profile(w.get(wet.0, wet.1, wet.2)),
        Some(leaf::Leaf {
            distance: 7,
            persistent: false,
            wet: true
        })
    );
    assert_eq!(
        contained_fluid(w.get(wet.0, wet.1, wet.2)),
        Some((crate::fluid::FluidKind::Water, 0))
    );
    assert!(w.decay_leaf_at(dry));
    assert!(w.decay_leaf_at(wet));
    assert_eq!(w.get(dry.0, dry.1, dry.2), AIR);
    assert_eq!(w.get(wet.0, wet.1, wet.2), WATER_START);
    let before = w.random_loot.get(&jungle::LEAF_END).unwrap().words();
    assert!(!w.random_loot.contains_key(&LEAVES));
    w.save(&path, &p).unwrap();
    let (mut w, mut p) = World::restore(&path).unwrap();
    assert_eq!(
        w.random_loot.get(&jungle::LEAF_END).unwrap().words(),
        before
    );
    w.load_chunk((0, 0));
    let pick = (8, 111, 8);
    w.set((8, 110, 8), STONE);
    w.set((9, 111, 8), jungle::LOG_Y);
    p.selected = 0;
    p.hotbar[0] = jungle::LEAF_END;
    p.hotbar_counts[0] = 2;
    p.x = 8.5;
    p.y = 113.;
    p.z = 8.5;
    p.yaw = 0.;
    p.pitch = -89.;
    assert!(
        w.interact_item(&mut p, true),
        "Actual jungle leaf right click"
    );
    assert_eq!(p.hotbar_counts[0], 1);
    assert_eq!(
        jungle::profile(w.get(8, 111, 8)).unwrap(),
        leaf::Leaf {
            distance: 1,
            persistent: true,
            wet: false
        }
    );
    w.set((9, 111, 8), AIR);
    w.advance_leaf_tick();
    assert!(!w.decay_leaf_at(pick));
    w.drops.clear();
    p.x = 8.5;
    p.y = 111.5 - 1.62;
    p.z = 12.;
    p.yaw = 0.;
    p.pitch = 0.;
    p.grounded = true;
    p.set_inventory_stack(27, ItemStack::new(crate::lichen::SHEARS, 1));
    let mut mining = crate::mining::Controller::default();
    assert!(mining.tick(&mut w, &mut p, true, &loot));
    assert_eq!(p.inventory_stack(27).damage, 1);
    assert_eq!(
        w.drops
            .iter()
            .map(|d| {
                assert_eq!(d.stack.id, jungle::LEAF_END);
                d.stack.count as usize
            })
            .sum::<usize>(),
        1
    );
    assert_eq!(
        w.random_loot.get(&jungle::LEAF_END).unwrap().words(),
        before
    );
    std::fs::remove_file(path).unwrap();
    println!(
        "jungle_native_cross_chunk_leaf_queue=true dry_decay_air=true wet_decay_water=true species_separate_loot_rng=true save_reopen_exact=true right_click_persistent=true shears_yield_jungle=true shears_damage=1 no_loot_rng_consumption=true"
    );
}
#[test]
fn source_birch_mixed_leaf_tick_species_when_supplied() {
    let Ok(dir) = std::env::var("XYO_BIRCH_REFERENCE") else {
        return;
    };
    use crate::{birch_tree as birch, oak_leaves as leaf};
    let parse = |s: &str| {
        if s.contains("birch_leaves") {
            Some(birch::leaf_id(leaf::parse_key(
                &s.replace("birch_leaves", "oak_leaves"),
            )?))
        } else {
            leaf::parse_key(s).map(leaf::id)
        }
    };
    let mut count = 0;
    let target = (8, 111, 8);
    let neighbor = (7, 111, 8);
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    for l in std::fs::read_to_string(std::path::Path::new(&dir).join("source-mixed-leaf-tick.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        let a = parse(v[1]).unwrap();
        let b = if v[3].contains("birch_log") {
            birch::LOG_Y
        } else if v[3].contains("oak_log") {
            LOG
        } else {
            parse(v[3]).unwrap()
        };
        let current = if v[2].contains("birch") {
            birch::LEAF_END
        } else {
            LEAVES
        };
        w.set(neighbor, b);
        w.set(target, a);
        w.leaf_queue = Default::default();
        w.leaf_queue.schedule_for(target, current);
        w.advance_leaf_tick();
        assert_eq!(
            w.get(target.0, target.1, target.2),
            parse(v[4]).unwrap(),
            "{l}"
        );
        count += 1;
    }
    assert_eq!(count, 16);
    w.set(neighbor, LOG);
    w.set(target, birch::LEAF_END);
    w.leaf_queue = Default::default();
    w.leaf_queue.track(target, birch::LEAF_END);
    w.leaf_queue.schedule_for(target, LEAVES);
    w.leaf_queue.schedule_for(target, birch::LEAF_END);
    w.leaf_queue.schedule_for(target, birch::LEAF_END);
    assert_eq!(w.leaf_queue.seq, 2);
    let before = w.leaf_queue.clone();
    let path = std::env::temp_dir().join(format!("mixed-leaf-{}.xyo", std::process::id()));
    let p = w.spawn();
    w.save(&path, &p).unwrap();
    let (mut r, _) = World::restore(&path).unwrap();
    r.load_chunk((0, 0));
    assert_eq!(r.leaf_queue, before);
    r.advance_leaf_tick();
    assert_eq!(
        birch::leaf_profile(r.get(target.0, target.1, target.2))
            .unwrap()
            .distance,
        1
    );
    assert!(r.leaf_queue.is_empty());
    std::fs::remove_file(path).unwrap();
    println!(
        "source_mixed_leaf_tick_cases={count} stale_other_species_noop=true same_position_distinct_species_ticks=true save_reopen_species_exact=true old_oak_tick_format_unchanged=true"
    );
}
#[test]
fn source_birch_sapling_native_runtime_when_supplied() {
    let Ok(_) = std::env::var("XYO_BIRCH_SAPLING_REFERENCE") else {
        return;
    };
    use crate::birch_tree as birch;
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    let a = (15, 111, 8);
    for dx in -8..=8 {
        for dz in -8..=8 {
            w.set((a.0 + dx, a.1 - 1, a.2 + dz), GRASS);
        }
    }
    let mut p = w.spawn();
    p.x = 15.5;
    p.y = 113.;
    p.z = 8.5;
    p.yaw = 0.;
    p.pitch = -89.;
    p.motion_position = None;
    p.motion_velocity = None;
    p.grounded = true;
    p.selected = 0;
    p.set_inventory_stack(27, ItemStack::new(birch::SAPLING_ITEM, 3));
    assert!(w.interact_item(&mut p, true));
    assert_eq!(w.get(a.0, a.1, a.2), birch::SAPLING_0);
    assert_eq!(p.inventory_stack(27).count, 2);
    w.set((a.0, a.1 - 1, a.2), AIR);
    assert_eq!(w.get(a.0, a.1, a.2), AIR);
    assert_eq!(
        w.drops.last().unwrap().stack,
        ItemStack::new(birch::SAPLING_ITEM, 1)
    );
    w.set((a.0, a.1 - 1, a.2), GRASS);
    assert!(w.set(a, birch::SAPLING_1));
    assert!(w.set((a.0, a.1 + 3, a.2), STONE));
    p.x = 15.5;
    p.y = 109.6;
    p.z = 11.5;
    p.yaw = 0.;
    p.pitch = 0.;
    p.set_inventory_stack(
        27,
        ItemStack::new(crate::lichen_interactions::BONE_MEAL, 20),
    );
    w.farm_random = Some(crate::farm::FarmRandom::new(-31i64 as u64));
    assert!(w.interact_item(&mut p, true));
    assert_eq!(p.inventory_stack(27).count, 19);
    assert_eq!(w.get(a.0, a.1, a.2), birch::SAPLING_1);
    assert_eq!(w.farm_random.unwrap().random, 23607028676891);
    let path =
        std::env::temp_dir().join(format!("birch-sapling-native-{}.xyo", std::process::id()));
    w.save(&path, &p).unwrap();
    let (mut w, mut p) = World::restore(&path).unwrap();
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    assert_eq!(w.farm_random.unwrap().random, 23607028676891);
    assert!(w.set((a.0, a.1 + 3, a.2), AIR));
    assert!(w.interact_item(&mut p, true));
    assert_eq!(p.inventory_stack(27).count, 18);
    assert_eq!(w.get(a.0, a.1, a.2), birch::LOG_Y);
    assert_eq!(w.farm_random.unwrap().random, 89638618968894);
    w.save(&path, &p).unwrap();
    let (r, _) = World::restore(&path).unwrap();
    assert_eq!(r.get(a.0, a.1, a.2), birch::LOG_Y);
    assert_eq!(r.farm_random, w.farm_random);
    std::fs::remove_file(path).unwrap();
    let dir = std::path::PathBuf::from(std::env::var("XYO_RUNTIME_LIGHT_PROFILES").unwrap());
    let light = crate::lightblocks::LocalBlockLight::load(&dir).unwrap();
    let mut seed = crate::farm::FarmRandom::new(-31i64 as u64);
    let at = seed.position(0, 112, 0);
    assert_eq!(seed.next_int(7), 0);
    for (time, lit) in [(6000, false), (18000, false), (18000, true)] {
        let mut v = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![STONE; 65],
            },
        );
        v.stream(8., 8., 2);
        v.clock.total = time;
        v.set((at.0, at.1 - 1, at.2), GRASS);
        v.set(at, birch::SAPLING_0);
        if lit {
            v.set((at.0 + 1, at.1 + 1, at.2), GLOWSTONE);
        }
        v.farm_random = Some(crate::farm::FarmRandom::new(-31i64 as u64));
        v.advance_frozen_random_tick(&light).unwrap();
        assert_eq!(
            v.get(at.0, at.1, at.2),
            if time == 6000 || lit {
                birch::SAPLING_1
            } else {
                birch::SAPLING_0
            }
        );
    }
    println!(
        "source_birch_actual_placement=true support_loss_birch_sapling_drop=true blocked_retry_bonemeal_actual_rightclick=true exact_rng_23607028676891_89638618968894=true save_reopen_exact=true source_random_day_dark_block_light_dispatch=true"
    );
}

#[test]
fn source_v24_border_preserved_v25_birch_pending_queue_when_supplied() {
    let Ok(dir) = std::env::var("XYO_BIRCH_WORLDGEN_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (1110, 52);
    let b = (1111, 52);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v25().unwrap());
    let mut found = None;
    for x in a.0 * 16..a.0 * 16 + 16 {
        for z in a.1 * 16..a.1 * 16 + 16 {
            for y in 60..85 {
                if crate::birch_tree::log(fresh.get(x, y, z)) {
                    found = Some((x, y, z));
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        if found.is_some() {
            break;
        }
    }
    let tree = found.expect("Original natural birch in v25");
    assert!(fresh.chunks.is_empty());
    assert!(fresh.leaf_queue.is_empty());
    let p = fresh.spawn();
    let path = std::env::temp_dir().join(format!("v25-birch-pending-{}.xyo", std::process::id()));
    fresh.save(&path, &p).unwrap();
    let pending = std::fs::read_to_string(&path).unwrap();
    assert!(pending.contains("generator overworld_source_birch_trees_v25"));
    assert!(
        pending
            .lines()
            .any(|l| l.starts_with("source_tree_leaf_request ")
                && l.split_whitespace().count() == 7
                && l.ends_with(&format!(" {}", crate::birch_tree::LEAF_END)))
    );
    let (mut reopened, p) = World::restore_with_source(&path, open).unwrap();
    fresh.load_chunk(a);
    fresh.load_chunk(b);
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(fresh.leaf_queue, reopened.leaf_queue);
    assert!(fresh.leaf_queue.tracked.len() >= 25);
    let queue = fresh.leaf_queue.clone();
    assert!(!queue.is_empty());
    let mut cells = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        fresh.get(x, y, z),
                        reopened.get(x, y, z),
                        "v25 pending reopen at {x} {y} {z}"
                    );
                    cells += 1;
                }
            }
        }
    }
    assert_eq!(cells, 196608);
    reopened.save(&path, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(reopened.leaf_queue, queue);
    for _ in 0..3 {
        fresh.advance_leaf_tick();
        reopened.advance_leaf_tick();
        assert_eq!(fresh.leaf_queue, reopened.leaf_queue);
    }
    assert!(crate::birch_tree::log(reopened.get(tree.0, tree.1, tree.2)));
    let mut old = World::new_source(open(2641).unwrap().enable_v24().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut old_reopened, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        old_reopened
            .source
            .as_ref()
            .unwrap()
            .borrow()
            .generator_marker(),
        "overworld_source_plains_trees_v24"
    );
    old.load_chunk(b);
    old_reopened.load_chunk(a);
    old_reopened.load_chunk(b);
    let mut delta = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let old_cell = old.get(x, y, z);
                    assert_eq!(
                        old_cell,
                        old_reopened.get(x, y, z),
                        "v24 border cell mismatch"
                    );
                    let id = fresh.get(x, y, z);
                    if crate::birch_tree::log(id) || crate::birch_tree::leaf_profile(id).is_some() {
                        if id != old_cell {
                            delta += 1
                        }
                    }
                }
            }
        }
    }
    assert!(delta >= 50);
    assert_eq!(old_reopened.get(edit.0, edit.1, edit.2), PLANK);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v25_natural_birch_changed_states={delta} v24_border_preserved_cells={cells} pending_leaf_species_and_scheduled_reopen_exact=true leaf_requests_dedup={} leaf_tracking={} old_marker_preserved=true",
        queue.seq,
        queue.tracked.len()
    );
}

#[test]
fn source_spruce_native_lifecycle_when_supplied() {
    let Ok(_) = std::env::var("XYO_SPRUCE_PINE_REFERENCE") else {
        return;
    };
    use crate::{oak_leaves as leaf, spruce_tree as spruce};
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut r);
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    let dry = (15, 111, 8);
    let wet = (16, 111, 8);
    let log = (14, 111, 8);
    assert!(w.set(dry, spruce::LEAF_END));
    assert!(w.set(
        wet,
        spruce::leaf_id(leaf::Leaf {
            distance: 7,
            persistent: false,
            wet: true
        })
    ));
    assert!(w.set(log, spruce::LOG_Y));
    let p = w.spawn();
    let path = std::env::temp_dir().join(format!(
        "source-spruce-leaf-seam-{}.xyo",
        std::process::id()
    ));
    w.save(&path, &p).unwrap();
    let (mut w, mut p) = World::restore(&path).unwrap();
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    w.advance_leaf_tick();
    assert_eq!(
        spruce::leaf_profile(w.get(dry.0, dry.1, dry.2))
            .unwrap()
            .distance,
        1
    );
    w.advance_leaf_tick();
    assert_eq!(
        spruce::leaf_profile(w.get(wet.0, wet.1, wet.2)).unwrap(),
        leaf::Leaf {
            distance: 2,
            persistent: false,
            wet: true
        }
    );
    assert!(w.set(log, AIR));
    for _ in 0..20 {
        w.advance_leaf_tick()
    }
    assert!(w.decay_leaf_at(dry));
    assert!(w.decay_leaf_at(wet));
    assert_eq!(w.get(dry.0, dry.1, dry.2), AIR);
    assert_eq!(w.get(wet.0, wet.1, wet.2), WATER_START);
    let before = w.random_loot.get(&spruce::LEAF_END).unwrap().words();
    assert!(!w.random_loot.contains_key(&LEAVES));
    assert!(!w.random_loot.contains_key(&crate::birch_tree::LEAF_END));
    w.save(&path, &p).unwrap();
    let (mut w, mut p) = World::restore(&path).unwrap();
    assert_eq!(
        w.random_loot.get(&spruce::LEAF_END).unwrap().words(),
        before
    );
    w.load_chunk((0, 0));
    let pick = (8, 111, 8);
    w.set((8, 110, 8), STONE);
    w.set((9, 111, 8), spruce::LOG_Y);
    p.selected = 0;
    p.hotbar[0] = spruce::LEAF_END;
    p.hotbar_counts[0] = 2;
    p.x = 8.5;
    p.y = 113.;
    p.z = 8.5;
    p.yaw = 0.;
    p.pitch = -89.;
    assert!(
        w.interact_item(&mut p, true),
        "Actual spruce leaf right click"
    );
    assert_eq!(p.hotbar_counts[0], 1);
    assert_eq!(
        spruce::leaf_profile(w.get(8, 111, 8)).unwrap(),
        leaf::Leaf {
            distance: 1,
            persistent: true,
            wet: false
        }
    );
    w.set((9, 111, 8), AIR);
    w.advance_leaf_tick();
    assert!(!w.decay_leaf_at(pick));
    w.drops.clear();
    p.x = 8.5;
    p.y = 111.5 - 1.62;
    p.z = 12.;
    p.yaw = 0.;
    p.pitch = 0.;
    p.grounded = true;
    p.set_inventory_stack(27, ItemStack::new(crate::lichen::SHEARS, 1));
    let mut mining = crate::mining::Controller::default();
    assert!(mining.tick(&mut w, &mut p, true, &loot));
    assert_eq!(p.inventory_stack(27).damage, 1);
    assert_eq!(
        w.drops
            .iter()
            .map(|d| {
                assert_eq!(d.stack.id, spruce::LEAF_END);
                d.stack.count as usize
            })
            .sum::<usize>(),
        1
    );
    assert_eq!(
        w.random_loot.get(&spruce::LEAF_END).unwrap().words(),
        before
    );
    std::fs::remove_file(path).unwrap();
    println!(
        "spruce_native_cross_chunk_leaf_queue=true dry_decay_air=true wet_decay_water=true species_separate_loot_rng=true save_reopen_exact=true right_click_persistent=true shears_yield_spruce=true shears_damage=1 no_loot_rng_consumption=true"
    );
}
#[test]
fn spruce_native_sapling_placement_support_and_no_wrong_growth_when_supplied() {
    let Ok(_) = std::env::var("XYO_SPRUCE_PINE_REFERENCE") else {
        return;
    };
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    let p0 = (8, 111, 8);
    w.set((8, 110, 8), GRASS);
    let mut p = w.spawn();
    p.x = 8.5;
    p.y = 112.5;
    p.z = 8.5;
    p.yaw = 0.;
    p.pitch = -89.;
    p.selected = 0;
    p.set_inventory_stack(27, ItemStack::new(crate::spruce_tree::SAPLING_ITEM, 1));
    assert!(w.interact_item(&mut p, true));
    assert_eq!(w.get(p0.0, p0.1, p0.2), crate::spruce_tree::SAPLING_0);
    assert_eq!(p.inventory_stack(27).count, 0);
    w.farm_random = Some(crate::farm::FarmRandom::new((-31i64) as u64));
    assert!(w.fertilize_oak_sapling(p0));
    assert_eq!(w.get(p0.0, p0.1, p0.2), crate::spruce_tree::SAPLING_1);
    assert!(w.set((8, 110, 8), AIR));
    assert_eq!(w.get(p0.0, p0.1, p0.2), AIR);
    assert_eq!(
        w.drops
            .iter()
            .filter(|d| d.stack.id == crate::spruce_tree::SAPLING_ITEM)
            .map(|d| d.stack.count as usize)
            .sum::<usize>(),
        1
    );
    println!(
        "source_spruce_sapling_item_place_support_drop=true no_oak_substitution=true spruce_growth_stage_source=true"
    );
}

#[cfg(test)]
fn source_spruce_meal_fixture(
    scene: i32,
    seed: i64,
    y: i32,
) -> (BTreeMap<Pos, NativeId>, i64, bool) {
    let dir = std::env::var("XYO_MEGA_SPRUCE_PINE_REFERENCE").unwrap();
    let mut current = false;
    let mut found = false;
    let mut expected = BTreeMap::new();
    let (mut rng, mut accepted) = (0, false);
    for l in std::fs::read_to_string(
        std::path::Path::new(&dir).join("source-spruce-sapling-meal-v3.tsv"),
    )
    .unwrap()
    .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        if v[0] == "F" {
            if current {
                break;
            }
            current = v[1].parse::<i32>().unwrap() == scene
                && v[2] == "1"
                && v[3].parse::<i32>().unwrap() == y
                && v[4].parse::<i64>().unwrap() == seed;
            if current {
                found = true;
                accepted = v[5] == "true";
                rng = v[7].parse().unwrap();
            }
        } else if current && v[0] == "B" {
            expected.insert(
                (
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                ),
                crate::spruce_tree::spruce_source_state(v[4]),
            );
        }
    }
    assert!(found);
    (expected, rng, accepted)
}
#[test]
fn source_spruce_sapling_native_runtime_when_supplied() {
    use crate::ore_feature::OreRandom;
    let Ok(_) = std::env::var("XYO_MEGA_SPRUCE_PINE_REFERENCE") else {
        return;
    };
    use crate::spruce_tree as s;
    // Right-click bone meal in real player state, cross chunk seam, blocked, one below/at/above ceiling, reload before and after.
    for (scene, seed, y) in [
        (1, -31, 111),
        (2, -31, 111),
        (0, -31, 111),
        (0, 20, 111),
        (3, 20, 314),
        (4, 20, 313),
        (5, 20, 315),
        (6, -31, 314),
        (7, -31, 313),
        (8, -31, 315),
    ] {
        let mut w = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![STONE; (y + 64) as usize],
            },
        );
        for cx in -1..=2 {
            for cz in -1..=1 {
                w.load_chunk((cx, cz));
            }
        }
        let at = (15, y, 8);
        let base = |(x, dy, z): Pos| -> NativeId {
            if dy == -1 {
                return GRASS;
            }
            if (x, dy, z) == (0, 0, 0) {
                return s::SAPLING_1;
            }
            if dy == 0
                && (scene == 1 || scene == 2 || scene >= 6)
                && (0..=1).contains(&x)
                && (0..=1).contains(&z)
            {
                return if (x + z).rem_euclid(2) == 0 {
                    s::SAPLING_0
                } else {
                    s::SAPLING_1
                };
            }
            if scene == 2 && (x, dy, z) == (0, 3, 0) {
                return STONE;
            }
            AIR
        };
        for dx in -10..=10 {
            for dz in -10..=10 {
                assert!(w.set((at.0 + dx, y - 1, at.2 + dz), GRASS));
            }
        }
        for dx in 0..=1 {
            for dz in 0..=1 {
                let b = base((dx, 0, dz));
                if b != AIR {
                    assert!(w.set((at.0 + dx, y, at.2 + dz), b));
                }
            }
        }
        if scene == 2 {
            assert!(w.set((at.0, y + 3, at.2), STONE));
        }
        let mut p = w.spawn();
        p.x = 15.5;
        p.y = y as f32 + 1.5;
        p.z = 8.5;
        p.yaw = 0.;
        p.pitch = -89.;
        p.selected = 0;
        p.motion_position = None;
        p.motion_velocity = None;
        p.set_inventory_stack(27, ItemStack::new(crate::lichen_interactions::BONE_MEAL, 5));
        w.farm_random = Some(crate::farm::FarmRandom::new(seed as u64));
        let path = std::env::temp_dir().join(format!(
            "spruce-sapling-native-{}-{scene}-{seed}.xyo",
            std::process::id()
        ));
        w.save(&path, &p).unwrap();
        let (mut w, mut p) = World::restore(&path).unwrap();
        for cx in -1..=2 {
            for cz in -1..=1 {
                w.load_chunk((cx, cz));
            }
        }
        let (expected, rng, accepted) = source_spruce_meal_fixture(scene, seed, y);
        assert_eq!(
            w.interact_item(&mut p, true),
            accepted,
            "scene {scene} accepted"
        );
        assert_eq!(
            p.inventory_stack(27).count,
            5 - usize::from(accepted) as u8,
            "scene {scene} count"
        );
        assert_eq!(
            w.farm_random.unwrap().next_long() as i64,
            rng,
            "scene {scene} source rng"
        );
        let mut seen = BTreeMap::new();
        for dx in -10..=10 {
            for dz in -10..=10 {
                for dy in -1..=(319 - y).min(36) {
                    let b = w.get(at.0 + dx, y + dy, at.2 + dz);
                    if b != base((dx, dy, dz)) {
                        seen.insert((dx, dy, dz), b);
                    }
                }
            }
        }
        assert_eq!(seen, expected, "scene {scene} source cells");
        let queue = w.leaf_queue.clone();
        let saved_rng = w.farm_random;
        w.save(&path, &p).unwrap();
        let (mut w, p) = World::restore(&path).unwrap();
        for cx in -1..=2 {
            for cz in -1..=1 {
                w.load_chunk((cx, cz));
            }
        }
        assert_eq!(w.leaf_queue, queue);
        assert_eq!(w.farm_random.map(|r| r.random), saved_rng.map(|r| r.random));
        assert_eq!(p.inventory_stack(27).count, 5 - usize::from(accepted) as u8);
        for (&(dx, dy, dz), &b) in &expected {
            assert_eq!(w.get(at.0 + dx, y + dy, at.2 + dz), b);
        }
        std::fs::remove_file(path).unwrap();
        println!(
            "source_spruce_native_bonemeal_scene={scene} seed={seed} y={y} source_cells={} exact_rng_consumption_reopen=true",
            expected.len()
        );
    }
}
#[test]
fn source_spruce_native_random_light_dispatch_when_supplied() {
    let Ok(_) = std::env::var("XYO_MEGA_SPRUCE_PINE_REFERENCE") else {
        return;
    };
    use crate::spruce_tree as s;
    let dir = std::path::PathBuf::from(std::env::var("XYO_RUNTIME_LIGHT_PROFILES").unwrap());
    let light = crate::lightblocks::LocalBlockLight::load(&dir).unwrap();
    let mut seed = crate::farm::FarmRandom::new(-31i64 as u64);
    let at = seed.position(0, 112, 0);
    assert_eq!(seed.next_int(7), 0);
    for (time, lit) in [(6000, false), (18000, false), (18000, true)] {
        let mut v = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![STONE; 65],
            },
        );
        v.stream(8., 8., 2);
        v.clock.total = time;
        v.set((at.0, at.1 - 1, at.2), GRASS);
        v.set(at, s::SAPLING_0);
        if lit {
            v.set((at.0 + 1, at.1 + 1, at.2), GLOWSTONE);
        }
        v.farm_random = Some(crate::farm::FarmRandom::new(-31i64 as u64));
        v.advance_frozen_random_tick(&light).unwrap();
        assert_eq!(
            v.get(at.0, at.1, at.2),
            if time == 6000 || lit {
                s::SAPLING_1
            } else {
                s::SAPLING_0
            }
        );
    }
    println!("source_spruce_actual_random_day_night_blocklight_dispatch=true");
}
#[test]
fn source_farmland_neighbor_native_tick_save_reopen_when_supplied() {
    let Ok(_) = std::env::var("XYO_FARMLAND_NEIGHBOR_REFERENCE") else {
        return;
    };
    use crate::farmland_neighbor as f;
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    let p = (15, 111, 8);
    let soil = FARMLAND_START + 7;
    assert!(w.set(p, soil));
    assert!(w.set((16, 111, 8), STONE));
    assert!(
        !w.leaf_queue.has_farmland_pending(),
        "Horizontal neighbor cannot schedule farmland"
    );
    assert!(w.set((15, 112, 8), crate::spruce_tree::LEAF_END));
    assert!(w.leaf_queue.has_farmland_pending());
    assert_eq!(
        w.get(p.0, p.1, p.2),
        soil,
        "Source delay one tick, not immediate"
    );
    w.advance_leaf_tick();
    assert_eq!(w.get(p.0, p.1, p.2), DIRT);
    assert!(!w.leaf_queue.has_farmland_pending());
    assert!(w.drops.is_empty());
    assert!(w.set((15, 112, 8), AIR));
    assert!(w.set(p, soil));
    assert!(w.set((15, 112, 8), STONE));
    assert!(w.leaf_queue.has_farmland_pending());
    assert!(w.set((15, 112, 8), AIR));
    w.advance_leaf_tick();
    assert_eq!(
        w.get(p.0, p.1, p.2),
        soil,
        "Source scheduled tick rechecks removed obstruction"
    );
    assert!(!w.leaf_queue.has_farmland_pending());
    assert!(w.set((15, 112, 8), SAND));
    assert!(w.leaf_queue.has_farmland_pending());
    let queue = w.leaf_queue.clone();
    let player = w.spawn();
    let path = std::env::temp_dir().join(format!("farmland-neighbor-{}.xyo", std::process::id()));
    w.save(&path, &player).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .starts_with("XYO_VOXEL_WORLD 85\n")
    );
    let (mut w, player) = World::restore(&path).unwrap();
    assert_eq!(w.leaf_queue, queue);
    assert!(w.leaf_queue.has_farmland_pending());
    w.advance_leaf_tick();
    assert_eq!(
        w.get(p.0, p.1, p.2),
        soil,
        "Unloaded scheduled farmland waits"
    );
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    w.advance_leaf_tick();
    assert_eq!(w.get(p.0, p.1, p.2), DIRT);
    assert!(!w.leaf_queue.has_farmland_pending());
    w.save(&path, &player).unwrap();
    let (w, _) = World::restore(&path).unwrap();
    assert_eq!(w.get(p.0, p.1, p.2), DIRT);
    assert!(!w.leaf_queue.has_farmland_pending());
    std::fs::remove_file(path).unwrap();
    for id in [
        AIR,
        crate::fern::FERN,
        crate::decorators::RED,
        POWDER_SNOW,
        WATER_START,
        WHEAT_START,
    ] {
        assert!(!f::obstructs(id).unwrap(), "Original non-solid state {id}");
    }
    for id in [
        STONE,
        DIRT,
        SAND,
        crate::spruce_tree::LEAF_END,
        crate::birch_tree::LOG_Y,
        LEAVES,
    ] {
        assert!(f::obstructs(id).unwrap(), "Original solid state {id}");
    }
    println!(
        "source_farmland_native_up_only=true exact_delay1=true no_drop=true cancel_rechecks=true unloaded_queue_save_reopen=true typed_neighbor_queue_header85=true"
    );
}
#[test]
fn source_v25_border_preserved_v26_spruce_pending_queue_when_supplied() {
    let Ok(dir) = std::env::var("XYO_SPRUCE_WORLDGEN_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (886, 381);
    let b = (887, 381);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v26().unwrap());
    let mut found = None;
    for x in a.0 * 16..a.0 * 16 + 16 {
        for z in a.1 * 16..a.1 * 16 + 16 {
            for y in 55..130 {
                if crate::spruce_tree::log(fresh.get(x, y, z)) {
                    found = Some((x, y, z));
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        if found.is_some() {
            break;
        }
    }
    let tree = found.expect("Original natural spruce in v26");
    assert!(fresh.chunks.is_empty());
    assert!(fresh.leaf_queue.is_empty());
    let p = fresh.spawn();
    let path = std::env::temp_dir().join(format!("v26-spruce-pending-{}.xyo", std::process::id()));
    fresh.save(&path, &p).unwrap();
    let pending = std::fs::read_to_string(&path).unwrap();
    assert!(pending.contains("generator overworld_source_spruce_trees_v26"));
    assert!(
        pending
            .lines()
            .any(|l| l.starts_with("source_tree_leaf_request ")
                && l.split_whitespace().count() == 7
                && l.ends_with(&format!(" {}", crate::spruce_tree::LEAF_END)))
    );
    let (mut reopened, p) = World::restore_with_source(&path, open).unwrap();
    fresh.load_chunk(a);
    fresh.load_chunk(b);
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(fresh.leaf_queue, reopened.leaf_queue);
    assert!(fresh.leaf_queue.tracked.len() >= 25);
    let queue = fresh.leaf_queue.clone();
    assert!(!queue.is_empty());
    let mut cells = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        fresh.get(x, y, z),
                        reopened.get(x, y, z),
                        "v26 pending reopen at {x} {y} {z}"
                    );
                    cells += 1;
                }
            }
        }
    }
    assert_eq!(cells, 196608);
    reopened.save(&path, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(reopened.leaf_queue, queue);
    for _ in 0..3 {
        fresh.advance_leaf_tick();
        reopened.advance_leaf_tick();
        assert_eq!(fresh.leaf_queue, reopened.leaf_queue);
    }
    assert!(crate::spruce_tree::log(
        reopened.get(tree.0, tree.1, tree.2)
    ));
    let mut old = World::new_source(open(2641).unwrap().enable_v25().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut old_reopened, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        old_reopened
            .source
            .as_ref()
            .unwrap()
            .borrow()
            .generator_marker(),
        "overworld_source_birch_trees_v25"
    );
    old.load_chunk(b);
    old_reopened.load_chunk(a);
    old_reopened.load_chunk(b);
    let mut delta = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let old_cell = old.get(x, y, z);
                    assert_eq!(
                        old_cell,
                        old_reopened.get(x, y, z),
                        "v25 border cell mismatch"
                    );
                    let id = fresh.get(x, y, z);
                    if crate::spruce_tree::log(id) || crate::spruce_tree::leaf_profile(id).is_some()
                    {
                        if id != old_cell {
                            delta += 1
                        }
                    }
                }
            }
        }
    }
    assert!(delta >= 50);
    assert_eq!(old_reopened.get(edit.0, edit.1, edit.2), PLANK);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v26_natural_spruce_changed_states={delta} v25_border_preserved_cells={cells} pending_leaf_species_and_scheduled_reopen_exact=true leaf_requests_dedup={} leaf_tracking={} old_marker_preserved=true",
        queue.seq,
        queue.tracked.len()
    );
}
#[test]
fn source_v26_border_preserved_v27_windswept_when_supplied() {
    let Ok(dir) = std::env::var("XYO_WINDSWEPT_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (876, -253);
    let b = (876, -252);
    let tree = (14022, 88, -4033);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v27().unwrap());
    assert_eq!(
        fresh.get(tree.0, tree.1, tree.2),
        crate::spruce_tree::LOG_Y,
        "Actual Java windswept positive"
    );
    assert!(fresh.chunks.is_empty());
    assert!(fresh.leaf_queue.is_empty());
    let p = fresh.spawn();
    let path = std::env::temp_dir().join(format!("v27-windswept-{}.xyo", std::process::id()));
    fresh.save(&path, &p).unwrap();
    let pending = std::fs::read_to_string(&path).unwrap();
    assert!(pending.contains("generator overworld_source_windswept_trees_v27"));
    assert!(
        pending
            .lines()
            .any(|l| l.starts_with("source_tree_leaf_request ")
                && l.split_whitespace().count() == 7
                && l.ends_with(&format!(" {}", crate::spruce_tree::LEAF_END)))
    );
    let (mut reopened, p) = World::restore_with_source(&path, open).unwrap();
    fresh.load_chunk(a);
    fresh.load_chunk(b);
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(fresh.leaf_queue, reopened.leaf_queue);
    let queue = fresh.leaf_queue.clone();
    assert!(!queue.is_empty());
    let mut cells = 0;
    for cz in a.1..=b.1 {
        for x in a.0 * 16..a.0 * 16 + 16 {
            for z in cz * 16..cz * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        fresh.get(x, y, z),
                        reopened.get(x, y, z),
                        "v27 pending reopen at {x} {y} {z}"
                    );
                    cells += 1;
                }
            }
        }
    }
    assert_eq!(cells, 196608);
    reopened.save(&path, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(reopened.leaf_queue, queue);
    for _ in 0..3 {
        fresh.advance_leaf_tick();
        reopened.advance_leaf_tick();
        assert_eq!(fresh.leaf_queue, reopened.leaf_queue);
    }
    assert_eq!(
        reopened.get(tree.0, tree.1, tree.2),
        crate::spruce_tree::LOG_Y
    );
    let mut old = World::new_source(open(2641).unwrap().enable_v26().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 8, 110, a.1 * 16 + 15);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut old_reopened, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        old_reopened
            .source
            .as_ref()
            .unwrap()
            .borrow()
            .generator_marker(),
        "overworld_source_spruce_trees_v26"
    );
    old.load_chunk(b);
    old_reopened.load_chunk(a);
    old_reopened.load_chunk(b);
    let mut delta = 0;
    for cz in a.1..=b.1 {
        for x in a.0 * 16..a.0 * 16 + 16 {
            for z in cz * 16..cz * 16 + 16 {
                for y in -64..320 {
                    let old_cell = old.get(x, y, z);
                    assert_eq!(old_cell, old_reopened.get(x, y, z), "v26 border mismatch");
                    let id = fresh.get(x, y, z);
                    if crate::spruce_tree::log(id) || crate::spruce_tree::leaf_profile(id).is_some()
                    {
                        if id != old_cell {
                            delta += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(delta >= 50);
    assert_eq!(old_reopened.get(edit.0, edit.1, edit.2), PLANK);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v27_windswept_changed_states={delta} v26_border_preserved_cells={cells} pending_leaf_reopen_exact=true queue_dedup={} old_marker_preserved=true",
        queue.seq
    );
}

#[test]
fn source_v27_border_preserved_v28_flower_nest_when_supplied() {
    let Ok(dir) = std::env::var("XYO_FLOWER_FOREST_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (1111, 595);
    let b = (1112, 595);
    let nest = (17799, 65, 9535);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v28().unwrap());
    assert!(
        crate::hive::profile(fresh.get(nest.0, nest.1, nest.2)).is_some(),
        "Actual Java flower forest nest"
    );
    let p = fresh.spawn();
    let path = std::env::temp_dir().join(format!("v28-flower-nest-{}.xyo", std::process::id()));
    fresh.save(&path, &p).unwrap();
    let pending = std::fs::read_to_string(&path).unwrap();
    assert!(pending.contains("overworld_source_flower_forest_trees_v28"));
    let (mut reopened, p) = World::restore_with_source(&path, open).unwrap();
    fresh.load_chunk(a);
    fresh.load_chunk(b);
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(fresh.leaf_queue, reopened.leaf_queue);
    assert_eq!(fresh.generated_hives, reopened.generated_hives);
    let occupants = &fresh
        .generated_hives
        .nests
        .get(&nest)
        .expect("expected exact generated nest payload")
        .occupants;
    assert_eq!(
        occupants
            .iter()
            .map(|o| (o.ticks_in_hive, o.min_ticks_in_hive))
            .collect::<Vec<_>>(),
        [(128, 600), (1, 600)]
    );
    let mut cells = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        fresh.get(x, y, z),
                        reopened.get(x, y, z),
                        "v28 pending reopen {x} {y} {z}"
                    );
                    cells += 1;
                }
            }
        }
    }
    assert_eq!(cells, 196608);
    reopened.save(&path, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        fresh.leaf_queue.seq, reopened.leaf_queue.seq,
        "Restoring saved hive metadata must not generate new neighboring origins"
    );
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(fresh.generated_hives, reopened.generated_hives);
    assert_eq!(
        fresh.leaf_queue.seq, reopened.leaf_queue.seq,
        "Queue sequence changed after reloading known chunks"
    );
    assert_eq!(fresh.leaf_queue, reopened.leaf_queue);
    for _ in 0..3 {
        fresh.advance_leaf_tick();
        reopened.advance_leaf_tick();
        assert_eq!(fresh.leaf_queue, reopened.leaf_queue);
    }
    assert_eq!(fresh.generated_hives, reopened.generated_hives);
    let mut old = World::new_source(open(2641).unwrap().enable_v27().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut old_reopened, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        old_reopened
            .source
            .as_ref()
            .unwrap()
            .borrow()
            .generator_marker(),
        "overworld_source_windswept_trees_v27"
    );
    old.load_chunk(b);
    old_reopened.load_chunk(a);
    old_reopened.load_chunk(b);
    let mut delta = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let old_cell = old.get(x, y, z);
                    assert_eq!(old_cell, old_reopened.get(x, y, z), "v27 border mismatch");
                    let id = fresh.get(x, y, z);
                    if crate::birch_tree::log(id)
                        || crate::oak_leaves::is_leaf(id)
                        || matches!(id, LOG | LOG_X | LOG_Z)
                        || crate::hive::profile(id).is_some()
                    {
                        if id != old_cell {
                            delta += 1;
                        }
                    }
                }
            }
        }
    }
    assert!(delta > 0);
    assert_eq!(old_reopened.get(edit.0, edit.1, edit.2), PLANK);
    assert_eq!(old.generated_hives, old_reopened.generated_hives);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v28_flower_changed_states={delta} v27_border_preserved_cells={cells} original_nest_payload_exact=true pending_leaf_reopen_exact=true old_marker_preserved=true"
    );
}
#[test]
fn source_v28_border_preserved_v29_natural_forest_flowers_when_supplied() {
    let Ok(dir) = std::env::var("XYO_FOREST_FLOWER_WORLDGEN_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (1111, 595);
    let b = (1112, 595);
    let f = (17776, 64, 9523);
    let u = (17776, 65, 9523);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v29().unwrap());
    assert_eq!(fresh.get(f.0, f.1, f.2), crate::forest_flower::LILAC_LOW);
    assert_eq!(fresh.get(u.0, u.1, u.2), crate::forest_flower::LILAC_UP);
    let p = fresh.spawn();
    let path = std::env::temp_dir().join(format!("v29-natural-flowers-{}.xyo", std::process::id()));
    fresh.save(&path, &p).unwrap();
    assert!(
        std::fs::read_to_string(&path)
            .unwrap()
            .contains("overworld_source_forest_flowers_v29")
    );
    let (mut reopened, p) = World::restore_with_source(&path, open).unwrap();
    fresh.load_chunk(a);
    fresh.load_chunk(b);
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(fresh.leaf_queue, reopened.leaf_queue);
    assert_eq!(fresh.generated_hives, reopened.generated_hives);
    let mut cells = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        fresh.get(x, y, z),
                        reopened.get(x, y, z),
                        "v29 saved flower state {x} {y} {z}"
                    );
                    cells += 1;
                }
            }
        }
    }
    assert_eq!(cells, 196608);
    reopened.save(&path, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(fresh.leaf_queue, reopened.leaf_queue);
    assert_eq!(fresh.generated_hives, reopened.generated_hives);
    assert_eq!(reopened.get(f.0, f.1, f.2), crate::forest_flower::LILAC_LOW);
    assert_eq!(reopened.get(u.0, u.1, u.2), crate::forest_flower::LILAC_UP);
    assert!(reopened.set((f.0, f.1 - 1, f.2), AIR));
    assert_eq!(reopened.get(f.0, f.1, f.2), AIR);
    assert_eq!(reopened.get(u.0, u.1, u.2), AIR);
    assert_eq!(
        reopened
            .drops
            .iter()
            .filter(|d| d.stack.id == crate::forest_flower::LILAC_ITEM)
            .map(|d| d.stack.count as usize)
            .sum::<usize>(),
        1
    );
    let mut old = World::new_source(open(2641).unwrap().enable_v28().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut old_reopened, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        old_reopened
            .source
            .as_ref()
            .unwrap()
            .borrow()
            .generator_marker(),
        "overworld_source_flower_forest_trees_v28"
    );
    old.load_chunk(b);
    old_reopened.load_chunk(a);
    old_reopened.load_chunk(b);
    let mut delta = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let old_cell = old.get(x, y, z);
                    assert_eq!(old_cell, old_reopened.get(x, y, z), "v28 border mismatch");
                    let id = fresh.get(x, y, z);
                    if crate::forest_flower::is_flower(id) && old_cell != id {
                        delta += 1;
                    }
                }
            }
        }
    }
    assert!(delta >= 2);
    assert_eq!(old_reopened.get(edit.0, edit.1, edit.2), PLANK);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v29_flower_new_cells={delta} v28_border_preserved_cells={cells} natural_pair_and_support_drop_once=true original_queue_and_nest_payload_save_reopen=true old_generator_marker_preserved=true"
    );
}
#[test]
fn source_v29_border_preserved_v30_noise_flowers_when_supplied() {
    let Ok(dir) = std::env::var("XYO_NOISE_FLOWER_WORLDGEN_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (1111, 595);
    let b = (1112, 595);
    let f = (17776, 65, 9532);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v30().unwrap());
    assert_eq!(fresh.get(f.0, f.1, f.2), crate::forest_flower::OXEYE_DAISY);
    let p = fresh.spawn();
    let path = std::env::temp_dir().join(format!("v30-noise-flowers-{}.xyo", std::process::id()));
    fresh.save(&path, &p).unwrap();
    let input = std::fs::read_to_string(&path).unwrap();
    assert!(input.contains("overworld_source_noise_flowers_v30"));
    let wrong = path.with_extension("incorrect-v29.xyo");
    std::fs::write(
        &wrong,
        input.replace(
            "overworld_source_noise_flowers_v30",
            "overworld_source_forest_flowers_v29",
        ),
    )
    .unwrap();
    let err = match World::restore_with_source(&wrong, open) {
        Ok(_) => panic!("v29 accepted v30 generated flower"),
        Err(e) => e.to_string(),
    };
    assert!(err.contains("Source generated state"), "{err}");
    std::fs::remove_file(wrong).unwrap();
    let (mut reopened, p) = World::restore_with_source(&path, open).unwrap();
    fresh.load_chunk(a);
    fresh.load_chunk(b);
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(fresh.leaf_queue, reopened.leaf_queue);
    assert_eq!(fresh.generated_hives, reopened.generated_hives);
    let mut cells = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        fresh.get(x, y, z),
                        reopened.get(x, y, z),
                        "v30 saved flower state {x} {y} {z}"
                    );
                    cells += 1;
                }
            }
        }
    }
    assert_eq!(cells, 196608);
    reopened.save(&path, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(fresh.leaf_queue, reopened.leaf_queue);
    assert_eq!(fresh.generated_hives, reopened.generated_hives);
    assert_eq!(
        reopened.get(f.0, f.1, f.2),
        crate::forest_flower::OXEYE_DAISY
    );
    assert!(reopened.set((f.0, f.1 - 1, f.2), AIR));
    assert_eq!(reopened.get(f.0, f.1, f.2), AIR);
    assert_eq!(
        reopened
            .drops
            .iter()
            .filter(|d| d.stack.id == crate::forest_flower::OXEYE_DAISY_ITEM)
            .map(|d| d.stack.count as usize)
            .sum::<usize>(),
        1
    );
    let mut old = World::new_source(open(2641).unwrap().enable_v29().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut old_reopened, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        old_reopened
            .source
            .as_ref()
            .unwrap()
            .borrow()
            .generator_marker(),
        "overworld_source_forest_flowers_v29"
    );
    old.load_chunk(b);
    old_reopened.load_chunk(a);
    old_reopened.load_chunk(b);
    let mut delta = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let old_cell = old.get(x, y, z);
                    assert_eq!(old_cell, old_reopened.get(x, y, z), "v29 border mismatch");
                    let id = fresh.get(x, y, z);
                    if crate::forest_flower::is_flower(id)
                        && !crate::forest_flower::is_tall(id)
                        && old_cell != id
                    {
                        delta += 1;
                    }
                }
            }
        }
    }
    assert!(delta > 0);
    assert_eq!(old_reopened.get(edit.0, edit.1, edit.2), PLANK);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v30_noise_flower_new_cells={delta} v29_border_preserved_cells={cells} natural_oxeye_support_drop_once=true source_queue_nest_payload_save_reopen=true wrong_v29_marker_rejected=true"
    );
}

#[test]
fn source_fresh_survival_player_when_supplied() {
    let Ok(d) = std::env::var("XYO_FRESH_PLAYER_REFERENCE") else {
        return;
    };
    let input =
        std::fs::read_to_string(std::path::Path::new(&d).join("source-fresh-player-inventory.tsv"))
            .unwrap();
    let (mut modes, mut slots, mut equipment, mut menus) = (0, 0, 0, 0);
    for row in input.lines() {
        let v = row.split('\t').collect::<Vec<_>>();
        match v[0] {
            "M" => {
                assert_eq!(v[1], v[2]);
                assert_eq!((&v[3], &v[4], &v[5]), (&"43", &"0", &"true"));
                modes += 1;
            }
            "I" => {
                assert_eq!((&v[3], &v[4]), (&"true", &"0"));
                slots += 1;
            }
            "E" => {
                assert_eq!((&v[3], &v[4]), (&"true", &"0"));
                equipment += 1;
            }
            "U" => {
                assert_eq!((&v[3], &v[4]), (&"true", &"0"));
                menus += 1;
            }
            _ => panic!("Unexpected original row {row}"),
        }
    }
    assert_eq!(modes, 4);
    assert_eq!(slots, 172);
    assert_eq!(modes + slots + equipment + menus, 392);
    let w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let p = w.spawn_survival();
    assert_eq!(p.hotbar, [AIR; 9]);
    assert_eq!(p.hotbar_counts, [0; 9]);
    assert_eq!(p.hotbar_damage, [0; 9]);
    assert_eq!(p.selected, 0);
    assert!(p.backpack.iter().all(|s| *s == ItemStack::EMPTY));
    assert_eq!(p.offhand, ItemStack::EMPTY);
    assert_eq!(p.carried, ItemStack::EMPTY);
    assert!(
        p.crafting
            .iter()
            .chain(p.table_crafting.iter())
            .all(|s| *s == ItemStack::EMPTY)
    );
    assert_eq!(w.spawn().hotbar, HOTBAR);
    let path =
        std::env::temp_dir().join(format!("native-fresh-inventory-{}.xyo", std::process::id()));
    w.save(&path, &p).unwrap();
    let (_, reopened) = World::restore(&path).unwrap();
    assert_eq!(reopened.hotbar, [AIR; 9]);
    assert_eq!(reopened.hotbar_counts, [0; 9]);
    let mut old = w.spawn();
    old.set_inventory_stack(27, ItemStack::new(WOODEN_PICKAXE, 1).with_damage(7));
    old.set_inventory_stack(28, ItemStack::new(APPLE, 3));
    old.offhand = ItemStack::new(PLANK, 4);
    old.set_inventory_stack(0, ItemStack::new(STONE, 5));
    old.selected = 1;
    w.save(&path, &old).unwrap();
    let (_, restored) = World::restore(&path).unwrap();
    assert_eq!(restored.hotbar, old.hotbar);
    assert_eq!(restored.hotbar_counts, old.hotbar_counts);
    assert_eq!(restored.hotbar_damage, old.hotbar_damage);
    assert_eq!(restored.backpack, old.backpack);
    assert_eq!(restored.offhand, old.offhand);
    assert_eq!(restored.selected, old.selected);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_fresh_player_modes4_original_inventory172_menu_and_equipment_empty=true native_supported37_inventory_slots_empty=true qa_sample_spawn_unchanged=true prior_saved_inventory_counts_damage_offhand_selected_exact=true equipment_and_other_modes_deferred=true"
    );
}

#[test]
fn source_moss_v31_migration_when_supplied() {
    let Ok(dir) = std::env::var("XYO_MOSS_WORLDGEN_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (-360, -376);
    let b = (-359, -376);
    let support = (-5753, 119, -6011);
    let carpet = (-5753, 120, -6011);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v31().unwrap());
    fresh.load_chunk(a);
    assert_eq!(
        fresh.source_generator_marker(),
        Some("overworld_source_moss_v31")
    );
    assert_eq!(
        fresh.get(support.0, support.1, support.2),
        crate::moss::BLOCKS[1]
    );
    assert_eq!(
        fresh.get(carpet.0, carpet.1, carpet.2),
        crate::pale_carpet::START
    );
    fresh.load_chunk(b);
    let mut cells = std::collections::BTreeMap::new();
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = fresh.get(x, y, z);
                    if crate::moss::is_moss(id)
                        || crate::moss_veg::is_vegetation(id)
                        || crate::pale_carpet::decode(id).is_some()
                    {
                        cells.insert((x, y, z), id);
                    }
                }
            }
        }
    }
    assert!(!cells.is_empty());
    let path = std::env::temp_dir().join(format!("moss-v31-{}-isolated.xyo", std::process::id()));
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        reopened.source_generator_marker(),
        Some("overworld_source_moss_v31")
    );
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    for (&(x, y, z), &id) in &cells {
        assert_eq!(reopened.get(x, y, z), id);
    }
    assert!(reopened.set(support, AIR));
    assert_eq!(reopened.get(carpet.0, carpet.1, carpet.2), AIR);
    assert_eq!(
        reopened
            .drops
            .iter()
            .filter(|e| e.stack.id == crate::pale_carpet::START)
            .map(|e| e.stack.count as u32)
            .sum::<u32>(),
        1
    );
    let saved = std::fs::read_to_string(&path).unwrap();
    std::fs::write(
        &path,
        saved.replace(
            "overworld_source_moss_v31",
            "overworld_source_noise_flowers_v30",
        ),
    )
    .unwrap();
    assert!(
        World::restore_with_source(&path, open).is_err(),
        "Wrong v30 marker must reject generated moss"
    );
    std::fs::remove_file(&path).unwrap();
    let mut old = World::new_source(open(2641).unwrap().enable_v30().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 120, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut old_reopened, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        old_reopened.source_generator_marker(),
        Some("overworld_source_noise_flowers_v30")
    );
    old.load_chunk(b);
    old_reopened.load_chunk(a);
    old_reopened.load_chunk(b);
    let (mut compared, mut new_moss) = (0, 0);
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let old_cell = old.get(x, y, z);
                    assert_eq!(old_cell, old_reopened.get(x, y, z), "v30 border mismatch");
                    if cells.get(&(x, y, z)).is_some_and(|&id| id != old_cell) {
                        new_moss += 1
                    }
                    compared += 1;
                }
            }
        }
    }
    assert!(new_moss > 0);
    assert_eq!(old_reopened.get(edit.0, edit.1, edit.2), PLANK);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v31_moss_new_cells={new_moss} saved_moss_cells={} v30_border_preserved_cells={compared} natural_support_drop_once=true wrong_marker_rejected=true",
        cells.len()
    );
}

impl World {
    pub fn place_cave_vine(&mut self, clicked: Pos, face: Pos) -> bool {
        let old = self.get(clicked.0, clicked.1, clicked.2);
        let target = if crate::cave_vines::decode(old).is_none()
            && crate::ice_placement::replaceable(
                self,
                clicked,
                crate::cave_vines::START,
                face,
                true,
            ) {
            clicked
        } else {
            (clicked.0 + face.0, clicked.1 + face.1, clicked.2 + face.2)
        };
        if target.1 < self.min_y() || target.1 >= self.max_y() {
            return false;
        }
        let old = self.get(target.0, target.1, target.2);
        if crate::cave_vines::decode(old).is_some()
            || !crate::ice_placement::replaceable(
                self,
                target,
                crate::cave_vines::START,
                face,
                false,
            )
        {
            return false;
        }
        let mut rng = self
            .farm_random
            .unwrap_or_else(|| crate::farm::FarmRandom::new(self.seed));
        let below = self.get(target.0, target.1 - 1, target.2);
        let vine = if crate::cave_vines::decode(below).is_some() {
            crate::cave_vines::Vine {
                age: None,
                berries: false,
            }
        } else {
            crate::cave_vines::placement(&mut rng)
        };
        self.farm_random = Some(rng);
        if !crate::cave_vines::support(self.get(target.0, target.1 + 1, target.2))
            .expect("Original vine support profile")
        {
            return false;
        }
        self.set(target, crate::cave_vines::encode(vine))
    }
    fn update_cave_vine_neighbor(&mut self, p: Pos, b: NativeId, dir: &str) {
        let Some(v) = crate::cave_vines::decode(b) else {
            return;
        };
        let mut rng = self
            .farm_random
            .unwrap_or_else(|| crate::farm::FarmRandom::new(self.seed));
        let (next, tick) = crate::cave_vines::update(
            v,
            dir,
            self.get(p.0, p.1 + 1, p.2),
            self.get(p.0, p.1 - 1, p.2),
            &mut rng,
        )
        .expect("Original vine neighbor profile");
        self.farm_random = Some(rng);
        if tick == 1 {
            self.leaf_queue.schedule_for(p, b)
        }
        let id = crate::cave_vines::encode(next);
        if id != b {
            self.set(p, id);
        }
    }
    pub fn tick_cave_vine_at(&mut self, p: Pos, r: &mut crate::farm::FarmRandom) -> bool {
        let Some(s) = crate::cave_vines::decode(self.get(p.0, p.1, p.2)) else {
            return false;
        };
        let Some((body, head)) = crate::cave_vines::random_growth(
            s,
            p.1 > self.min_y() && self.get(p.0, p.1 - 1, p.2) == AIR,
            r,
        ) else {
            return false;
        };
        if self.set((p.0, p.1 - 1, p.2), crate::cave_vines::encode(head)) {
            assert_eq!(self.get(p.0, p.1, p.2), crate::cave_vines::encode(body));
            return true;
        }
        false
    }
}

#[test]
fn source_ceiling_moss_v32_migration_when_supplied() {
    let Ok(dir) = std::env::var("XYO_CEILING_MOSS_WORLDGEN_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(&dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (444, 212);
    let b = (445, 212);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v32().unwrap());
    fresh.load_chunk(a);
    fresh.load_chunk(b);
    assert_eq!(
        fresh.source_generator_marker(),
        Some("overworld_source_ceiling_moss_v32")
    );
    let mut cells = std::collections::BTreeMap::new();
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = fresh.get(x, y, z);
                    if crate::cave_vines::decode(id).is_some() {
                        cells.insert((x, y, z), id);
                    }
                }
            }
        }
    }
    assert!(!cells.is_empty());
    let catalog = crate::source_catalog::installed().unwrap();
    let target = (7105, -2, 3397);
    let source = crate::palette::gameplay(
        &crate::lightblocks::parse_state("minecraft:cave_vines[age=23,berries=true]").unwrap(),
    )
    .unwrap();
    assert_eq!(cells.get(&target), Some(&source));
    assert_eq!(
        catalog.source_block(source).unwrap().name,
        "minecraft:cave_vines"
    );
    let path = std::env::temp_dir().join(format!(
        "ceiling-moss-v32-{}-isolated.xyo",
        std::process::id()
    ));
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(
        reopened.source_generator_marker(),
        Some("overworld_source_ceiling_moss_v32")
    );
    for (&(x, y, z), &id) in &cells {
        assert_eq!(reopened.get(x, y, z), id);
    }
    let txt = std::fs::read_to_string(&path).unwrap();
    std::fs::write(
        &path,
        txt.replace(
            "overworld_source_ceiling_moss_v32",
            "overworld_source_moss_v31",
        ),
    )
    .unwrap();
    assert!(
        World::restore_with_source(&path, open).is_err(),
        "v31 marker must reject generated cave vines"
    );
    let mut old = World::new_source(open(2641).unwrap().enable_v31().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut old_reopened, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        old_reopened.source_generator_marker(),
        Some("overworld_source_moss_v31")
    );
    old.load_chunk(b);
    old_reopened.load_chunk(a);
    old_reopened.load_chunk(b);
    let (mut compared, mut delta) = (0, 0);
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = old.get(x, y, z);
                    assert_eq!(id, old_reopened.get(x, y, z), "v31 border mismatch");
                    if cells.get(&(x, y, z)).is_some_and(|&n| n != id) {
                        delta += 1;
                    }
                    compared += 1;
                }
            }
        }
    }
    assert!(delta > 0);
    assert_eq!(old_reopened.get(edit.0, edit.1, edit.2), PLANK);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v32_cave_vine_states={} new_v32_states={delta} v31_border_preserved_cells={compared} source_generation_and_save_reopen_exact=true",
        cells.len()
    );
}

#[test]
fn source_client_render_region_no_generation_when_supplied() {
    use sha2::{Digest, Sha256};
    use std::path::PathBuf;
    let Ok(dir) = std::env::var("XYO_MOSS_WORLDGEN_REFERENCE") else {
        return;
    };
    let table = PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let hash = |w: &World| {
        format!(
            "{:x}",
            Sha256::digest(
                w.source
                    .as_ref()
                    .unwrap()
                    .borrow()
                    .encode_decoration()
                    .as_bytes()
            )
        )
    };
    let profiles = crate::lightblocks::installed_profiles().unwrap();
    let mut count = 0;
    for (label, xyz, target) in [
        (
            "pale",
            [-5748.8047f32, 125.5, -6008.969],
            [-5752.5, -6010.5],
        ),
        ("lush", [7098.8433, -3.5, 3401.1567], [7104.5, 3395.5]),
    ] {
        let mut prior = None;
        for reverse in [false, true] {
            let mut w = World::new_source(
                crate::worldgen::SourceTerrain::open(&jar, None, &table, 2641)
                    .unwrap()
                    .enable_v31()
                    .unwrap(),
            );
            let mut p = w.spawn();
            p.x = xyz[0];
            p.y = xyz[1] - 1.62;
            p.z = xyz[2];
            w.stream(target[0], target[1], 2);
            w.stream(p.x, p.z, 3);
            assert!(w.source_error().is_none());
            let before = hash(&w);
            assert_eq!(
                before,
                if label == "pale" {
                    "78698650285e2c5044a20a7b8aecf17867127208bd98c1cfdc802d667143b7a3"
                } else {
                    "9783b5bec374643d2322c93572dbbad66ff081f0ea1aa25e8620a4572d48f889"
                },
                "pre-render original source generation unchanged"
            );
            if let Some(prev) = prior.as_ref() {
                assert_eq!(&before, prev, "same explicit stream order {label}")
            };
            prior = Some(before.clone());
            let mut keys = w.chunks.keys().copied().collect::<Vec<_>>();
            keys.sort_unstable();
            if reverse {
                keys.reverse()
            }
            let cells = crate::render::Renderer::client_fluid_cells_in_order(&w, &p, &keys);
            assert!(!cells.is_empty());
            assert_eq!(
                hash(&w),
                before,
                "fluid read generated source terrain {label}/{reverse}"
            );
            let faces = crate::render::Renderer::client_fluid_face_probe(&cells, &w);
            assert!(faces > 0);
            assert_eq!(
                hash(&w),
                before,
                "fluid mesh generated source terrain {label}/{reverse}"
            );
            let center = World::key(p.x.floor() as i32, p.z.floor() as i32);
            let lighting = crate::lightblocks::ProofLighting::build(
                &w,
                &profiles,
                [[255; 3]; 256],
                Some(&profiles),
                center,
            )
            .unwrap();
            assert!(
                lighting
                    .levels((
                        xyz[0].floor() as i32,
                        xyz[1].floor() as i32,
                        xyz[2].floor() as i32
                    ))
                    .0
                    <= 15
            );
            assert_eq!(
                hash(&w),
                before,
                "client lighting/AO generated source terrain {label}/{reverse}"
            );
            println!(
                "source_client_loaded_region_{label}_{reverse}_no_generation=true before_after_sha256={before} fluid_cells={} fluid_faces={faces}",
                cells.len()
            );
            if !reverse {
                let border = ((center.0 + 4) * 16 - 1, 310, center.1 * 16 + 8);
                let outer = (border.0 + 1, border.1, border.2);
                let adjacent = World::key(outer.0, outer.2);
                assert!(w.chunks.contains_key(&World::key(border.0, border.2)));
                assert!(!w.chunks.contains_key(&adjacent));
                assert_eq!(w.client_render_get(outer.0, outer.1, outer.2), AIR);
                assert_eq!(hash(&w), before);
                // Isolated synthetic border fixture, not the natural screenshot world.
                for x in border.0 - 1..=border.0 {
                    for y in 309..=311 {
                        for z in border.2 - 1..=border.2 + 1 {
                            let pos = (x, y, z);
                            w.edits.insert(pos, AIR);
                            let k = World::key(pos.0, pos.2);
                            w.chunks.get_mut(&k).unwrap().set(
                                pos.0.rem_euclid(16),
                                pos.1,
                                pos.2.rem_euclid(16),
                                AIR,
                            );
                        }
                    }
                }
                w.edits.insert(border, WATER_START);
                w.chunks
                    .get_mut(&World::key(border.0, border.2))
                    .unwrap()
                    .set(
                        border.0.rem_euclid(16),
                        border.1,
                        border.2.rem_euclid(16),
                        WATER_START,
                    );
                let fence = (border.0, border.1 + 1, border.2);
                w.chunks
                    .get_mut(&World::key(fence.0, fence.2))
                    .unwrap()
                    .set(
                        fence.0.rem_euclid(16),
                        fence.1,
                        fence.2.rem_euclid(16),
                        FENCE,
                    );
                let controlled = hash(&w);
                let cells = crate::render::Renderer::world_fluid_cells(&w, &p);
                assert!(cells.contains_key(&border));
                let faces1 =
                    crate::render::Renderer::client_fluid_border_face_probe(&cells, &w, border);
                assert_eq!(
                    faces1,
                    [1, 1, 1, 1],
                    "Both authored boundary sides and reverse faces before arrival"
                );
                assert_eq!(hash(&w), controlled);
                let state = crate::palette::client_effective_state(&w, fence, FENCE);
                assert_eq!(
                    state.properties.get("east").map(String::as_str),
                    Some("false")
                );
                assert_eq!(hash(&w), controlled);
                let epoch = w.region_revision;
                w.load_chunk(adjacent);
                assert!(w.region_revision > epoch);
                assert!(w.chunks.contains_key(&adjacent));
                assert_eq!(
                    w.client_render_get(outer.0, outer.1, outer.2),
                    w.get(outer.0, outer.1, outer.2)
                );
                // Source chunk arrived, present known opaque boundary neighbor in the disposable fixture.
                w.chunks.get_mut(&adjacent).unwrap().set(
                    outer.0.rem_euclid(16),
                    outer.1,
                    outer.2.rem_euclid(16),
                    STONE,
                );
                let q2 = (outer.0, outer.1 + 1, outer.2);
                w.chunks.get_mut(&adjacent).unwrap().set(
                    q2.0.rem_euclid(16),
                    q2.1,
                    q2.2.rem_euclid(16),
                    STONE,
                );
                let after_load = hash(&w);
                let state = crate::palette::client_effective_state(&w, fence, FENCE);
                assert_eq!(
                    state.properties.get("east").map(String::as_str),
                    Some("true")
                );
                let cells = crate::render::Renderer::world_fluid_cells(&w, &p);
                let faces2 =
                    crate::render::Renderer::client_fluid_border_face_probe(&cells, &w, border);
                assert_eq!(
                    faces2,
                    [0, 0, 1, 1],
                    "East authored forward/back pair must vanish and opposite West pair remain: {faces1:?}->{faces2:?}"
                );
                assert_eq!(hash(&w), after_load);
                println!(
                    "source_client_border_{label}_unloaded_empty_then_loaded_known=true region_epoch_invalidates=true east_west_forward_reverse_before={faces1:?} after={faces2:?} dynamic_fence_before_false_after_true=true renderer_no_generation=true"
                );
            }
            count += 1;
        }
    }
    assert_eq!(count, 4);
    println!("source_client_read_regression_4_world_orders_exact=true");
}

#[test]
fn source_native_drop_runtime_v87_migration_preserves_items_and_four_phases() {
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 175],
        },
    );
    let actor = w.spawn();
    let items = [
        ItemStack::new(DIRT, 5),
        ItemStack::new(STONE, 1),
        ItemStack::new(WOODEN_PICKAXE, 1).with_damage(3),
        ItemStack::new(APPLE, 2),
    ];
    for (i, stack) in items.into_iter().enumerate() {
        let mut d = crate::drops::spawn_block((8 + i as i32, 115, 8), stack, i as u64, 2641);
        d.body.age = 50 + i as u16;
        d.body.delay = i as u16 + 1;
        d.body.phase = i as u8;
        d.tick_count = 123 + i as u32;
        d.body.velocity = [0.012 * i as f64, -0.13, 0.];
        d.body.grounded = i == 1;
        w.drops.push(d);
    }
    let base = std::env::temp_dir().join(format!(
        "source-drop-migration-{}-isolated.xyo",
        std::process::id()
    ));
    let legacy_base = base.with_file_name(format!(
        "source-drop-migration-{}-legacy.xyo",
        std::process::id()
    ));
    w.save(&base, &actor).unwrap();
    let v87 = std::fs::read_to_string(&base).unwrap();
    assert!(v87.starts_with("XYO_VOXEL_WORLD 87\n"));
    // Exact legacy v85 layout and legacy drop rows (fallDistance=0 records omit extension). Synthetic QA only.
    std::fs::write(
        &legacy_base,
        v87.replacen("XYO_VOXEL_WORLD 87\n", "XYO_VOXEL_WORLD 85\n", 1),
    )
    .unwrap();
    let (mut legacy, actor) = World::restore(&legacy_base).unwrap();
    assert_eq!(legacy.drops.len(), 4);
    for (a, b) in legacy.drops.iter().zip(&w.drops) {
        assert_eq!((a.body.phase, a.tick_count), (b.body.phase, b.tick_count));
        assert_eq!(a.stack, b.stack);
    }
    for (i, d) in legacy.drops.iter_mut().enumerate() {
        d.body.fall_distance = [0., 1.25, 2.75, 3.5][i];
        d.body.powder_stuck = i == 2;
        d.body.no_physics = i == 2;
        d.body.escape_random = crate::farm::FarmRandom::new(1234 + i as u64);
    }
    legacy.save(&base, &actor).unwrap();
    let (restored, _) = World::restore(&base).unwrap();
    assert_eq!(restored.drops.len(), 4);
    let mut phases = std::collections::BTreeSet::new();
    for (a, b) in restored.drops.iter().zip(&legacy.drops) {
        assert_eq!(a.stack, b.stack);
        assert_eq!(a.body.pos, b.body.pos);
        assert_eq!(a.body.velocity, b.body.velocity);
        assert_eq!(a.body.grounded, b.body.grounded);
        assert_eq!(a.body.age, b.body.age);
        assert_eq!(a.body.delay, b.body.delay);
        assert_eq!(a.body.fall_distance, b.body.fall_distance);
        assert_eq!(a.bob, b.bob);
        assert_eq!(a.health, b.health);
        assert_eq!(a.fire_ticks, b.fire_ticks);
        assert_eq!(a.tick_count, 0);
        assert!(!a.body.powder_stuck);
        assert!(!a.body.no_physics);
        assert_ne!(a.body.escape_random.random, b.body.escape_random.random);
        phases.insert(a.body.phase);
    }
    assert_eq!(phases, std::collections::BTreeSet::from([0, 1, 2, 3]));
    assert_eq!(restored.drops[2].stack.damage, 3);
    std::fs::remove_file(base).unwrap();
    std::fs::remove_file(legacy_base).unwrap();
    println!(
        "source_native_drop_runtime_v85_to_v87_four_preserved_items_all_phases_reset_tick_count_no_loss=true wear_preserved=3 global_entity_id_allocator_deferred=true"
    );
}

#[test]
fn source_client_spore_collision_reads_never_generate_unloaded_chunks_when_supplied() {
    use sha2::{Digest, Sha256};
    let Ok(dir) = std::env::var("XYO_MOSS_WORLDGEN_REFERENCE") else {
        return;
    };
    let table = std::path::Path::new(&dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut w = World::new_source(
        crate::worldgen::SourceTerrain::open(&jar, None, &table, 2641)
            .unwrap()
            .enable_latest()
            .unwrap(),
    );
    w.load_chunk((0, 0));
    let point = (15, 111, 8);
    w.set(point, STONE);
    assert!(!w.chunks.contains_key(&(1, 0)));
    let signature = |w: &World| {
        let mut chunks = w.chunks.keys().copied().collect::<Vec<_>>();
        chunks.sort_unstable();
        (
            format!(
                "{:x}",
                Sha256::digest(
                    w.source
                        .as_ref()
                        .unwrap()
                        .borrow()
                        .encode_decoration()
                        .as_bytes()
                )
            ),
            chunks,
            w.edits.clone(),
            w.leaf_queue.clone(),
        )
    };
    let before = signature(&w);
    let min = [15.99, 112.1, 8.49];
    let max = [16.0, 112.11, 8.50];
    assert!((crate::spore_particle::clip_down(&w, min, max, -0.5) - (-0.1)).abs() < 1e-10);
    assert!(
        w.client_collision_boxes((16, 111, 8))
            .iter()
            .all(Option::is_none)
    );
    // Client fence and stair geometry must use the same loaded-state reads, not source-generation reads.
    let _ = w.client_collision_boxes(point);
    assert_eq!(signature(&w), before);
    w.set(point, FENCE);
    let before = signature(&w);
    let _ = w.client_collision_boxes(point);
    let _ = crate::spore_particle::clip_down(&w, min, max, -0.5);
    assert_eq!(signature(&w), before);
    w.set(point, STAIR_START);
    let before = signature(&w);
    let _ = w.client_collision_boxes(point);
    let _ = crate::spore_particle::clip_down(&w, min, max, -0.5);
    assert_eq!(signature(&w), before);
    w.load_chunk((1, 0));
    w.set((16, 111, 8), STONE);
    let loaded = signature(&w);
    assert_eq!(
        w.client_collision_boxes((16, 111, 8))[0],
        Some(([0.; 3], [1.; 3]))
    );
    let _ = crate::spore_particle::clip_down(&w, [16.0, 112.1, 8.49], [16.01, 112.11, 8.50], -0.5);
    assert_eq!(signature(&w), loaded);
    assert!(w.source_error().is_none());
    println!(
        "source_client_spore_collision_unloaded_neighbor_no_generation_fence_stair_and_loaded_transition_exact=true"
    );
}

// Source-derived death equipment and menu drop helpers, used by shared runtime and isolated source fixtures.
impl World {
    fn source_death_drop_fixture(&mut self, p: &Player, item: ItemStack, velocity: [f64; 3]) {
        assert!(item.id != AIR && crate::drops::supported_item(item.id));
        self.drop_sequence = self.drop_sequence.wrapping_add(1);
        let [x, y, z] = p.physical_position();
        let mut d = crate::drops::spawn_block(
            (x.floor() as i32, y.floor() as i32, z.floor() as i32),
            item,
            self.drop_sequence,
            self.seed,
        );
        d.body.pos = [x, y + p.pose.eye() as f64 - 0.30000001192092896, z];
        d.body.velocity = velocity;
        d.body.delay = 40;
        self.drops.push(d);
    }
    pub(crate) fn source_fixture_death_equipment(
        &mut self,
        p: &mut Player,
        keep: bool,
        rng: &mut crate::farm::FarmRandom,
    ) {
        if keep {
            return;
        }
        let slots = (27..36)
            .chain(0..27)
            .chain(std::iter::once(36))
            .collect::<Vec<_>>();
        assert!(slots.iter().all(|&i| {
            let s = p.inventory_stack(i);
            s.id == AIR || crate::drops::supported_item(s.id)
        }));
        for i in slots {
            let item = p.inventory_stack(i);
            if item.id == AIR {
                continue;
            }
            let v = crate::death_source::source_death_scatter(rng);
            self.source_death_drop_fixture(p, item, v);
            p.set_inventory_stack(i, ItemStack::EMPTY);
        }
    }
    pub(crate) fn source_fixture_death_menu_remove(
        &mut self,
        p: &mut Player,
        table: bool,
        rng: &mut crate::farm::FarmRandom,
        java_yaw: f32,
        java_pitch: f32,
    ) {
        let inputs = if table {
            p.table_crafting.to_vec()
        } else {
            p.crafting.to_vec()
        };
        let items = std::iter::once(p.carried).chain(inputs).collect::<Vec<_>>();
        assert!(
            items
                .iter()
                .all(|s| s.id == AIR || crate::drops::supported_item(s.id))
        );
        for item in items {
            if item.id == AIR {
                continue;
            }
            let v = crate::death_source::source_menu_drop(rng, java_yaw, java_pitch);
            self.source_death_drop_fixture(p, item, v);
        }
        p.carried = ItemStack::EMPTY;
        if table {
            p.table_crafting.fill(ItemStack::EMPTY)
        } else {
            p.crafting.fill(ItemStack::EMPTY)
        }
    }
    pub(crate) fn source_fixture_respawn_equipment(&self, p: &mut Player, keep: bool) {
        let old = (0..37).map(|i| p.inventory_stack(i)).collect::<Vec<_>>();
        let selected = p.selected;
        *p = self.spawn_survival();
        if keep {
            for (i, s) in old.into_iter().enumerate() {
                p.set_inventory_stack(i, s)
            }
            p.selected = selected;
        }
    }
}
impl World {
    pub(crate) fn source_fixture_process_death_rule(
        &mut self,
        p: &mut Player,
        menu: crate::death_rule::Menu,
    ) -> bool {
        use crate::death_rule::Phase;
        let Some(mut rule) = self.death_rule else {
            return false;
        };
        if p.health > 0. || rule.phase != Phase::Alive {
            return false;
        }
        self.source_fixture_death_equipment(p, rule.keep, &mut rule.rng);
        rule.phase = Phase::DeadEquipmentProcessed;
        rule.menu = menu;
        self.death_rule = Some(rule);
        true
    }
    pub(crate) fn source_fixture_respawn_death_rule(
        &mut self,
        p: &mut Player,
        java_yaw: f32,
        java_pitch: f32,
    ) -> bool {
        self.respawn_explicit_death(p, java_yaw, java_pitch)
            .expect("Source death fixture preflight")
    }
}

impl World {
    // Private staged runtime wiring: activate only on brand-new source Survival saves at final integration.
    pub(crate) fn initialize_source_death_rule(&mut self) {
        assert!(self.death_rule.is_none());
        self.death_rule = Some(crate::death_rule::DeathRule::fresh(self.seed));
    }
    fn preflight_death_stacks(&self, p: &Player) -> Result<(), String> {
        let supported = |s: ItemStack| s.id == AIR || crate::drops::supported_item(s.id);
        if (0..37)
            .map(|i| p.inventory_stack(i))
            .chain(std::iter::once(p.carried))
            .chain(p.crafting)
            .chain(p.table_crafting)
            .any(|s| !supported(s))
        {
            return Err("Death inventory contains an unsupported item; no death inventory mutation performed".into());
        }
        Ok(())
    }
    pub(crate) fn process_player_death(
        &mut self,
        p: &mut Player,
        menu: crate::death_rule::Menu,
    ) -> Result<bool, String> {
        if p.health > 0.
            || self
                .death_rule
                .is_none_or(|r| r.phase != crate::death_rule::Phase::Alive)
        {
            return Ok(false);
        }
        self.preflight_death_stacks(p)?;
        Ok(self.source_fixture_process_death_rule(p, menu))
    }
    fn respawn_explicit_death(
        &mut self,
        p: &mut Player,
        java_yaw: f32,
        java_pitch: f32,
    ) -> Result<bool, String> {
        use crate::death_rule::{Menu, Phase};
        let Some(mut rule) = self.death_rule else {
            return Ok(false);
        };
        if rule.phase != Phase::DeadEquipmentProcessed || p.health > 0. {
            return Ok(false);
        }
        self.preflight_death_stacks(p)?;
        // Source Player.remove first removes inventoryMenu, then active external menu.
        // Native currently has one shared cursor: active table/furnace cursor belongs to external menu.
        // Any latent grid retained by older return_crafting when full is explicitly conserved.
        let mut items = Vec::new();
        if matches!(rule.menu, Menu::Table | Menu::Furnace) {
            items.extend(p.crafting);
            items.push(p.carried);
            items.extend(p.table_crafting);
        } else {
            items.push(p.carried);
            items.extend(p.crafting);
            items.extend(p.table_crafting);
        }
        for item in items {
            if item.id == AIR {
                continue;
            }
            let velocity =
                crate::death_source::source_menu_drop(&mut rule.rng, java_yaw, java_pitch);
            self.source_death_drop_fixture(p, item, velocity);
        }
        p.carried = ItemStack::EMPTY;
        p.crafting.fill(ItemStack::EMPTY);
        p.table_crafting.fill(ItemStack::EMPTY);
        self.source_fixture_respawn_equipment(p, rule.keep);
        rule.phase = Phase::Alive;
        rule.menu = Menu::None;
        self.death_rule = Some(rule);
        Ok(true)
    }
    pub(crate) fn respawn_player_runtime(&mut self, p: &mut Player) -> Result<bool, String> {
        if p.health > 0. {
            return Ok(false);
        }
        if self.death_rule.is_none() {
            self.respawn(p);
            return Ok(true);
        }
        // Native yaw0 faces -Z; source Java yaw0 faces +Z; Native positive pitch looks up.
        let yaw = p.yaw + 180.;
        let pitch = -p.pitch;
        self.respawn_explicit_death(p, yaw, pitch)
    }
}

#[test]
fn source_spore_v33_migration_when_supplied() {
    let Ok(dir) = std::env::var("XYO_SPORE_WORLDGEN_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(&dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (444, 213);
    let b = (445, 213);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v33().unwrap());
    fresh.load_chunk(a);
    fresh.load_chunk(b);
    assert_eq!(
        fresh.source_generator_marker(),
        Some("overworld_source_spore_blossom_v33")
    );
    let mut cells = std::collections::BTreeMap::new();
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = fresh.get(x, y, z);
                    if id == crate::spore_blossom::BLOCK {
                        cells.insert((x, y, z), id);
                        assert!(crate::spore_blossom::support(fresh.get(x, y + 1, z)).unwrap());
                    }
                }
            }
        }
    }
    assert_eq!(
        cells.keys().copied().collect::<Vec<_>>(),
        vec![(7104, -2, 3412), (7115, 5, 3414)]
    );
    let path = std::env::temp_dir().join(format!("spore-v33-{}-isolated.xyo", std::process::id()));
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(
        reopened.source_generator_marker(),
        Some("overworld_source_spore_blossom_v33")
    );
    for (&(x, y, z), &id) in &cells {
        assert_eq!(reopened.get(x, y, z), id);
    }
    let txt = std::fs::read_to_string(&path).unwrap();
    std::fs::write(
        &path,
        txt.replace(
            "overworld_source_spore_blossom_v33",
            "overworld_source_ceiling_moss_v32",
        ),
    )
    .unwrap();
    assert!(
        World::restore_with_source(&path, open).is_err(),
        "v32 marker must reject naturally generated spore state"
    );
    let mut old = World::new_source(open(2641).unwrap().enable_v32().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut restored, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        restored.source_generator_marker(),
        Some("overworld_source_ceiling_moss_v32")
    );
    old.load_chunk(b);
    restored.load_chunk(a);
    restored.load_chunk(b);
    let mut compared = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = old.get(x, y, z);
                    assert_eq!(id, restored.get(x, y, z), "v32 border state mismatch");
                    assert_ne!(id, crate::spore_blossom::BLOCK);
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(restored.get(edit.0, edit.1, edit.2), PLANK);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v33_natural_spore_states={} old_v32_border_cells_preserved={compared} source_generation_and_save_reopen_exact=true",
        cells.len()
    );
}

#[test]
fn source_standalone_v34_migration_when_supplied() {
    let Ok(dir) = std::env::var("XYO_STANDALONE_VINES_WORLDGEN_REFERENCE") else {
        return;
    };
    let root = std::path::PathBuf::from(&dir);
    let table = root.with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (444, 213);
    let b = (445, 213);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v34().unwrap());
    fresh.load_chunk(a);
    fresh.load_chunk(b);
    assert_eq!(
        fresh.source_generator_marker(),
        Some("overworld_source_standalone_vines_v34")
    );
    let cat = crate::source_catalog::installed().unwrap();
    let mut expected = std::collections::BTreeMap::new();
    for l in std::fs::read_to_string(root.join("source-standalone-vines-lush-south-forward.tsv"))
        .unwrap()
        .lines()
    {
        let p = l.split('\t').collect::<Vec<_>>();
        if p[0] == "B" && p[5].starts_with("Block{minecraft:cave_vines") {
            let name = p[5].strip_prefix("Block{").unwrap().replace('}', "");
            let state = crate::lightblocks::parse_state(&name).unwrap();
            expected.insert(
                (
                    p[1].parse().unwrap(),
                    p[2].parse().unwrap(),
                    p[3].parse().unwrap(),
                ),
                cat.source_block_id(&state).unwrap(),
            );
        }
    }
    let mut actual = std::collections::BTreeMap::new();
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = fresh.get(x, y, z);
                    if crate::cave_vines::decode(id).is_some() {
                        actual.insert((x, y, z), id);
                    }
                }
            }
        }
    }
    assert_eq!(actual, expected);
    assert!(!actual.is_empty());
    let path = std::env::temp_dir().join(format!(
        "standalone-v34-{}-isolated.xyo",
        std::process::id()
    ));
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(
        reopened.source_generator_marker(),
        Some("overworld_source_standalone_vines_v34")
    );
    for (&(x, y, z), &id) in &actual {
        assert_eq!(reopened.get(x, y, z), id);
    }
    let mut old = World::new_source(open(2641).unwrap().enable_v33().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut restored, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        restored.source_generator_marker(),
        Some("overworld_source_spore_blossom_v33")
    );
    old.load_chunk(b);
    restored.load_chunk(a);
    restored.load_chunk(b);
    let (mut compared, mut delta) = (0, 0);
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = old.get(x, y, z);
                    assert_eq!(id, restored.get(x, y, z), "v33 border state mismatch");
                    if actual.get(&(x, y, z)).is_some_and(|&v| v != id) {
                        delta += 1;
                    }
                    compared += 1;
                }
            }
        }
    }
    assert!(delta > 0);
    assert_eq!(restored.get(edit.0, edit.1, edit.2), PLANK);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v34_natural_vine_states={} new_v34_states={delta} old_v33_border_cells_preserved={compared} source_generation_save_reopen_exact=true",
        actual.len()
    );
}

#[test]
fn source_classic_v35_migration_when_supplied() {
    let Ok(dir) = std::env::var("XYO_CLASSIC_VINES_WORLDGEN_REFERENCE") else {
        return;
    };
    let root = std::path::PathBuf::from(&dir);
    let table = root.with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (444, 212);
    let b = (445, 212);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v35().unwrap());
    fresh.load_chunk(a);
    fresh.load_chunk(b);
    assert_eq!(
        fresh.source_generator_marker(),
        Some("overworld_source_classic_vines_v35")
    );
    let cat = crate::source_catalog::installed().unwrap();
    let mut expected = std::collections::BTreeMap::new();
    for l in std::fs::read_to_string(root.join("source-classic-vines-lush-forward.tsv"))
        .unwrap()
        .lines()
    {
        let p = l.split('\t').collect::<Vec<_>>();
        if p[0] == "B" && p[5].starts_with("Block{minecraft:vine}") {
            let name = p[5].strip_prefix("Block{").unwrap().replace('}', "");
            let state = crate::lightblocks::parse_state(&name).unwrap();
            expected.insert(
                (
                    p[1].parse().unwrap(),
                    p[2].parse().unwrap(),
                    p[3].parse().unwrap(),
                ),
                cat.source_block_id(&state).unwrap(),
            );
        }
    }
    let mut actual = std::collections::BTreeMap::new();
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = fresh.get(x, y, z);
                    if crate::decorators::vine(id).is_some() {
                        actual.insert((x, y, z), id);
                    }
                }
            }
        }
    }
    assert_eq!(actual, expected);
    assert_eq!(actual.len(), 2);
    let path =
        std::env::temp_dir().join(format!("classic-v35-{}-isolated.xyo", std::process::id()));
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(
        reopened.source_generator_marker(),
        Some("overworld_source_classic_vines_v35")
    );
    for (&(x, y, z), &id) in &actual {
        assert_eq!(reopened.get(x, y, z), id);
    }
    let mut old = World::new_source(open(2641).unwrap().enable_v34().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut restored, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        restored.source_generator_marker(),
        Some("overworld_source_standalone_vines_v34")
    );
    old.load_chunk(b);
    restored.load_chunk(a);
    restored.load_chunk(b);
    let (mut compared, mut delta) = (0, 0);
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = old.get(x, y, z);
                    assert_eq!(id, restored.get(x, y, z), "v34 border state mismatch");
                    if actual.get(&(x, y, z)).is_some_and(|&v| v != id) {
                        delta += 1;
                    }
                    compared += 1;
                }
            }
        }
    }
    assert!(delta > 0);
    assert_eq!(restored.get(edit.0, edit.1, edit.2), PLANK);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v35_natural_classic_vine_states={} new_v35_states={delta} old_v34_border_cells_preserved={compared} source_generation_save_reopen_exact=true",
        actual.len()
    );
}

#[test]
fn all_current_source_loot_rng_save_reopen_no_stale_limit() {
    let ids = playable_block_ids()
        .filter(|&id| crate::mining::random_key(id).is_some())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids.len(), 28);
    assert!(
        ids.contains(&crate::azalea_leaf::END) && ids.contains(&crate::azalea_leaf::FLOWER_END)
    );
    assert!(!ids.contains(&COPPER_ORE));
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let player = w.spawn();
    for (i, id) in ids.into_iter().enumerate() {
        let mut g = crate::worldgen::Xoroshiro::keyed_sequence(
            2641,
            crate::mining::random_key(id).unwrap(),
        );
        for _ in 0..=i {
            g.next_float();
        }
        w.random_loot.insert(id, g);
    }
    w.copper_rng = Some(crate::worldgen::Xoroshiro::keyed_sequence(
        2641,
        "minecraft:blocks/copper_ore",
    ));
    let before = w
        .random_loot
        .iter()
        .map(|(&id, r)| (id, r.words()))
        .collect::<std::collections::BTreeMap<_, _>>();
    let copper = w.copper_rng.as_ref().unwrap().words();
    let path = std::env::temp_dir().join(format!(
        "all-source-loot-rng-{}-isolated.xyo",
        std::process::id()
    ));
    w.save(&path, &player).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("loot_rngs 29\n"));
    let (reopened, _) = World::restore(&path).unwrap();
    assert_eq!(
        reopened
            .random_loot
            .iter()
            .map(|(&id, r)| (id, r.words()))
            .collect::<std::collections::BTreeMap<_, _>>(),
        before
    );
    assert_eq!(reopened.copper_rng.unwrap().words(), copper);
    let line = text.lines().find(|x| x.starts_with("loot_rng ")).unwrap();
    let duplicate = text.replacen("loot_rngs 29\n", &format!("loot_rngs 30\n{line}\n"), 1);
    std::fs::write(&path, duplicate).unwrap();
    assert!(World::restore(&path).is_err());
    let id = line.split_whitespace().nth(1).unwrap();
    let unknown = line.replacen(&format!("loot_rng {id} "), "loot_rng 2147483647 ", 1);
    std::fs::write(&path, text.replacen(line, &unknown, 1)).unwrap();
    assert!(World::restore(&path).is_err());
    let mut prior = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    prior.random_loot.insert(
        LEAVES,
        crate::worldgen::Xoroshiro::keyed_sequence(2641, "minecraft:blocks/oak_leaves"),
    );
    prior.save(&path, &player).unwrap();
    let (prior_reopen, _) = World::restore(&path).unwrap();
    assert_eq!(prior_reopen.random_loot.len(), 1);
    assert_eq!(
        prior.random_loot[&LEAVES].words(),
        prior_reopen.random_loot[&LEAVES].words()
    );
    std::fs::remove_file(path).unwrap();
    println!(
        "native_all_current_source_loot_rngs29_exact_save_reopen_legacy_one_valid_overflow_unknown_rejected=true"
    );
}

#[test]
fn source_actual_azalea_save_restore_original_one_mib_stack_when_supplied() {
    let Ok(dir) = std::env::var("XYO_AZALEA_STACK_RESTORE_REFERENCE") else {
        return;
    };
    let p = std::path::PathBuf::from(dir).join("five-leaf-species-isolated.xyo");
    let bytes = std::fs::read(&p).unwrap();
    use sha2::{Digest, Sha256};
    assert_eq!(
        format!("{:x}", Sha256::digest(&bytes)),
        "4581bb1e2909ade4148ff1eadbb465f164830ae4456ea269a3a7d0005a444b23"
    );
    let jar = std::path::PathBuf::from(std::env::var_os("XYO_REFERENCE_JAR").unwrap());
    let table =
        std::path::PathBuf::from(std::env::var_os("XYO_AZALEA_STACK_BIOME_REFERENCE").unwrap());
    // Original 64-bit executable reserve=1 MiB. This fixed caller pressure reflects the measured actual render/QA caller frames, without a larger stack or world changes.
    #[inline(never)]
    fn restore_under_caller_pressure(
        p: &std::path::Path,
        jar: &std::path::Path,
        table: &std::path::Path,
    ) -> (World, Player) {
        let mut caller = [0u8; 640 * 1024];
        std::hint::black_box(&mut caller);
        let result = World::restore_with_source(p, |seed| {
            crate::worldgen::SourceTerrain::open(jar, None, table, seed)
        })
        .unwrap();
        std::hint::black_box(&mut caller);
        result
    }
    let (w, actor) = std::thread::Builder::new()
        .name("source-restore-original-1MiB".into())
        .stack_size(1024 * 1024)
        .spawn(move || restore_under_caller_pressure(&p, &jar, &table))
        .unwrap()
        .join()
        .unwrap();
    let ids = [
        LEAVES,
        crate::birch_tree::LEAF_END,
        crate::spruce_tree::LEAF_END,
        crate::azalea_leaf::END,
        crate::azalea_leaf::FLOWER_END,
        PLANK,
    ];
    for (i, b) in ids.into_iter().enumerate() {
        assert_eq!(w.get(-6077 + i as i32 * 2, 150, -1480), b);
    }
    let out = std::env::temp_dir().join(format!(
        "azalea-stack-exact-{}-isolated.xyo",
        std::process::id()
    ));
    w.save(&out, &actor).unwrap();
    let before = std::str::from_utf8(&bytes).unwrap();
    let after = std::fs::read_to_string(&out).unwrap();
    let selected = |s: &str| {
        s.lines()
            .filter(|l| {
                l.starts_with("source_")
                    || l.starts_with("generator ")
                    || l.starts_with("block ")
                    || l.starts_with("palette ")
            })
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let old = selected(before);
    let new = selected(&after);
    assert!(old.len() > 100_000);
    assert_eq!(old, new, "source save cells and source order unchanged");
    std::fs::remove_file(out).unwrap();
    println!(
        "source_actual_azalea_save_original1048576_stack_caller_pressure655360_preserved_order_cells={} exact=true",
        old.len()
    );
}
#[test]
fn source_explicit_active_empty_initial_fluid_roundtrip_92_93_when_supplied() {
    let Ok(dir) = std::env::var("XYO_AZALEA_EMPTY_QUEUE_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    use sha2::{Digest, Sha256};
    let source = std::fs::read(dir.join("source-azalea-empty-queue.tsv")).unwrap();
    assert_eq!(
        format!("{:x}", Sha256::digest(&source)),
        "cb641cbf20f475306ef56441ee2a472e4ae46446406cbbc5ab8bbbb74a83fd4f"
    );
    let rows = std::str::from_utf8(&source).unwrap();
    assert_eq!(rows.lines().filter(|l| l.starts_with("F\t")).count(), 3);
    assert_eq!(
        rows.lines()
            .filter(|l| l.starts_with("Q\t")
                && l.contains("\ttrue\t0\t0\t0\t0\tfalse\tBlock{minecraft:water}[level=0]"))
            .count(),
        2
    );
    assert!(rows.starts_with("G\tinit\t0\t0"));
    let old =
        std::path::PathBuf::from(std::env::var("XYO_AZALEA_OLD_EMPTY_NATIVE_REFERENCE").unwrap())
            .join("azalea-retry-8-isolated.xyo");
    let raw = std::fs::read(&old).unwrap();
    assert_eq!(
        format!("{:x}", Sha256::digest(&raw)),
        "f280c46ea4a8f294193b6c9e447333abd6bb7f4e0884c4b0ff56b15f6865be54"
    );
    let (legacy, _) = World::restore(&old).unwrap();
    assert_eq!(
        legacy
            .water_queue
            .positions
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>(),
        [(15, 112, 8), (16, 115, 8)].into_iter().collect()
    );
    let path = std::env::temp_dir().join(format!(
        "source-empty-fluid-v92-v93-{}-isolated.xyo",
        std::process::id()
    ));
    for flat in [false, true] {
        let mut w = if flat {
            World::new_flat(
                2641,
                FlatSpec {
                    min: -64,
                    height: 384,
                    layers: vec![STONE; 65],
                },
            )
        } else {
            World::new(2641)
        };
        let mut p = w.spawn();
        p.motion_velocity = Some([0., 0., 0.]);
        let cells = if flat {
            [(15, 112, 8), (16, 115, 8)]
        } else {
            [(15, 52, 8), (16, 55, 8)]
        };
        for q in cells {
            assert!(q.1 > w.min_y() && q.1 < w.max_y());
            assert_ne!(w.get(q.0, q.1, q.2), WATER_START);
            assert!(w.set(q, WATER_START));
        }
        w.water_running = true;
        w.water_tick = 0;
        w.water_queue = crate::fluid::WaterQueue::new();
        w.lava_queue = crate::fluid::WaterQueue::new();
        w.save(&path, &p).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with(if flat {
            "XYO_VOXEL_WORLD 93\n"
        } else {
            "XYO_VOXEL_WORLD 92\n"
        }));
        assert!(text.contains("water_clock 0 0 0\n"));
        let (r, rp) = World::restore(&path).unwrap();
        assert!(r.water_running);
        assert_eq!(r.water_tick, 0);
        assert_eq!(r.water_queue.sequence, 0);
        assert!(r.water_queue.pending.is_empty() && r.lava_queue.pending.is_empty());
        for q in cells {
            assert_eq!(r.get(q.0, q.1, q.2), WATER_START);
        }
        assert_eq!(r.edits, w.edits);
        assert_eq!(rp.inventory_stack(27), p.inventory_stack(27));
        let forged = text.replacen("water_clock 0 0 0\n", "water_clock 1 0 0\n", 1);
        std::fs::write(&path, forged).unwrap();
        assert!(World::restore(&path).is_err());
        w.water_running = false;
        w.save(&path, &p).unwrap();
        let old = std::fs::read_to_string(&path).unwrap();
        assert!(
            !old.starts_with("XYO_VOXEL_WORLD 92\n") && !old.starts_with("XYO_VOXEL_WORLD 93\n")
        );
        let (restored, _) = World::restore(&path).unwrap();
        assert_eq!(
            restored
                .water_queue
                .positions
                .iter()
                .copied()
                .collect::<std::collections::BTreeSet<_>>(),
            cells.into_iter().collect()
        );
        w.water_running = true;
        w.water_queue.schedule(cells[0], 5);
        w.save(&path, &p).unwrap();
        let (nonempty, _) = World::restore(&path).unwrap();
        assert_eq!(nonempty.water_queue.pending, w.water_queue.pending);
        assert_eq!(nonempty.water_queue.sequence, w.water_queue.sequence);
        assert_eq!(nonempty.edits, w.edits);
    }
    std::fs::remove_file(path).unwrap();
    println!(
        "source_explicit_empty_active_time0_normal92_flat93_legacy79_and_inactive_init_preserved_nonempty_no_duplicate_malformed_rejected=true"
    );
}
#[test]
fn source_actual_weather_frozen_fresh_and_restore_original_one_mib_when_supplied() {
    let Ok(dir) = std::env::var("XYO_WEATHER_STACK_RESTORE_REFERENCE") else {
        return;
    };
    let path = std::path::PathBuf::from(dir).join("native-weather-world.xyo");
    let before = std::fs::read(&path).unwrap();
    use sha2::{Digest, Sha256};
    assert_eq!(
        format!("{:x}", Sha256::digest(&before)),
        "f1f12b8aecfe8cc2853dd6c17fea122195b970248b6c52c7ade37e68ec4ccc9b"
    );
    let jar = std::path::PathBuf::from(std::env::var_os("XYO_REFERENCE_JAR").unwrap());
    let table =
        std::path::PathBuf::from(std::env::var_os("XYO_AZALEA_STACK_BIOME_REFERENCE").unwrap());
    #[inline(never)]
    fn fresh(jar: &std::path::Path, table: &std::path::Path) -> World {
        let mut caller = [0u8; 640 * 1024];
        std::hint::black_box(&mut caller);
        let world = World::new_source(
            crate::worldgen::SourceTerrain::open(jar, None, table, 2641)
                .unwrap()
                .enable_latest()
                .unwrap(),
        );
        std::hint::black_box(&mut caller);
        world
    }
    #[inline(never)]
    fn reopen(
        p: &std::path::Path,
        jar: &std::path::Path,
        table: &std::path::Path,
    ) -> (World, Player) {
        let mut caller = [0u8; 640 * 1024];
        std::hint::black_box(&mut caller);
        let result = World::restore_with_source(p, |seed| {
            crate::worldgen::SourceTerrain::open(jar, None, table, seed)
        })
        .unwrap();
        std::hint::black_box(&mut caller);
        result
    }
    let jt = jar.clone();
    let tb = table.clone();
    let mut snow = std::thread::Builder::new()
        .name("source-frozen-latest-1MiB".into())
        .stack_size(1024 * 1024)
        .spawn(move || fresh(&jt, &tb))
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(
        snow.source_generator_marker(),
        Some(crate::worldgen::SourceTerrain::LATEST_GENERATOR)
    );
    snow.stream(-2941.5, 6940.5, 2);
    let biome = snow.source_biome(-2942, 64, 6940).unwrap();
    assert!(
        biome.contains("frozen_ocean"),
        "original frozen scene biome {biome}"
    );
    let (old, actor) = std::thread::Builder::new()
        .name("source-weather-restore-1MiB".into())
        .stack_size(1024 * 1024)
        .spawn(move || reopen(&path, &jar, &table))
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(
        old.source_generator_marker(),
        Some("overworld_source_classic_vines_v35")
    );
    assert!(old.weather.raining && old.weather.rain == 1.0);
    let out = std::env::temp_dir().join(format!(
        "weather-stack-exact-{}-isolated.xyo",
        std::process::id()
    ));
    old.save(&out, &actor).unwrap();
    let after = std::fs::read_to_string(&out).unwrap();
    let old = std::str::from_utf8(&before).unwrap();
    let rows = |s: &str| {
        s.lines()
            .filter(|l| {
                l.starts_with("source_")
                    || l.starts_with("generator ")
                    || l.starts_with("block ")
                    || l.starts_with("palette ")
                    || l.starts_with("weather_")
                    || l.starts_with("clock ")
            })
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let expected = rows(old);
    assert!(expected.len() > 100_000);
    assert_eq!(expected, rows(&after));
    std::fs::remove_file(out).unwrap();
    println!(
        "source_weather_frozen_latest_fresh_restore_original1048576_stack_caller_pressure655360_marker_and_weather_rows={} exact=true biome={biome}",
        expected.len()
    );
}
#[test]
fn source_rooted_azalea_v36_migration_when_supplied() {
    let Ok(dir) = std::env::var("XYO_ROOTED_AZALEA_WORLDGEN_REFERENCE") else {
        return;
    };
    let root = std::path::PathBuf::from(&dir);
    let table = root.with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (-1420, 995);
    let b = (-1419, 995);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v36().unwrap());
    fresh.load_chunk(a);
    fresh.load_chunk(b);
    assert_eq!(
        fresh.source_generator_marker(),
        Some("overworld_source_rooted_azalea_v36")
    );
    let txt =
        std::fs::read_to_string(root.join("source-rooted-azalea-positive--1420-995-forward.tsv"))
            .unwrap();
    let mut expected = std::collections::BTreeMap::new();
    for l in txt.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        if p[0] != "B" {
            continue;
        }
        let id = if p[5] == "rooted_dirt" {
            Some(crate::hanging_roots::DIRT)
        } else if p[5].starts_with("Block{minecraft:hanging_roots}")
            || p[5].starts_with("Block{minecraft:azalea_leaves}")
            || p[5].starts_with("Block{minecraft:flowering_azalea_leaves}")
        {
            let state = crate::lightblocks::parse_state(
                &p[5].strip_prefix("Block{").unwrap().replace('}', ""),
            )
            .unwrap();
            crate::palette::gameplay(&state)
        } else {
            None
        };
        if let Some(id) = id {
            expected.insert(
                (
                    p[1].parse().unwrap(),
                    p[2].parse().unwrap(),
                    p[3].parse().unwrap(),
                ),
                id,
            );
        }
    }
    assert_eq!(expected.len(), 556);
    let mut actual = std::collections::BTreeMap::new();
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = fresh.get(x, y, z);
                    if id == crate::hanging_roots::DIRT
                        || crate::hanging_roots::is_root(id)
                        || crate::azalea_leaf::species(id).is_some()
                    {
                        actual.insert((x, y, z), id);
                    }
                }
            }
        }
    }
    assert_eq!(actual, expected, "All natural root states");
    let queue = fresh.leaf_queue.encode();
    assert!(
        queue.contains(&format!(" {}", crate::azalea_leaf::END))
            || queue.contains(&format!(" {}", crate::azalea_leaf::FLOWER_END))
    );
    let path = std::env::temp_dir().join(format!("rooted-v36-{}-isolated.xyo", std::process::id()));
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    let (mut restored, _) = World::restore_with_source(&path, open).unwrap();
    restored.load_chunk(a);
    restored.load_chunk(b);
    assert_eq!(
        restored.source_generator_marker(),
        Some("overworld_source_rooted_azalea_v36")
    );
    assert_eq!(
        restored.leaf_queue.encode(),
        queue,
        "Natural source leaf queue persistence"
    );
    for (&(x, y, z), &id) in &actual {
        assert_eq!(restored.get(x, y, z), id);
    }
    let mut old = World::new_source(open(2641).unwrap().enable_v35().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut old_restored, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        old_restored.source_generator_marker(),
        Some("overworld_source_classic_vines_v35")
    );
    old.load_chunk(b);
    old_restored.load_chunk(a);
    old_restored.load_chunk(b);
    let (mut compared, mut delta) = (0, 0);
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = old.get(x, y, z);
                    assert_eq!(old_restored.get(x, y, z), id, "Old v35 border migration");
                    if actual.get(&(x, y, z)).is_some_and(|&b| b != id) {
                        delta += 1;
                    }
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(old_restored.get(edit.0, edit.1, edit.2), PLANK);
    assert!(delta > 0);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v36_natural_azalea_states={} old_v35_border_cells_preserved={compared} new_v36_states={delta} pending_leaf_queue_save_exact=true source_generation_save_reopen_exact=true",
        actual.len()
    );
}

#[test]
fn source_lush_clay_v37_migration_when_supplied() {
    let Ok(dir) = std::env::var("XYO_LUSH_CLAY_WORLDGEN_REFERENCE") else {
        return;
    };
    let root = std::path::PathBuf::from(&dir);
    let table = root.with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (444, 213);
    let b = (445, 213);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v37().unwrap());
    fresh.load_chunk(a);
    fresh.load_chunk(b);
    assert_eq!(
        fresh.source_generator_marker(),
        Some("overworld_source_lush_clay_v37")
    );
    let txt =
        std::fs::read_to_string(root.join("source-lush-clay-v2-lush-south-forward.tsv")).unwrap();
    let mut expected = std::collections::BTreeMap::new();
    for l in txt.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        if p[0] != "B" || !p[5].contains("dripleaf") {
            continue;
        }
        let state =
            crate::lightblocks::parse_state(&p[5].strip_prefix("Block{").unwrap().replace('}', ""))
                .unwrap();
        let id = crate::source_catalog::installed()
            .unwrap()
            .source_block_id(&state)
            .unwrap();
        expected.insert(
            (
                p[1].parse().unwrap(),
                p[2].parse().unwrap(),
                p[3].parse().unwrap(),
            ),
            id,
        );
    }
    assert!(!expected.is_empty());
    let mut actual = std::collections::BTreeMap::new();
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = fresh.get(x, y, z);
                    if crate::dripleaf_runtime::is(id) {
                        actual.insert((x, y, z), id);
                    }
                }
            }
        }
    }
    assert_eq!(
        actual, expected,
        "All natural Dripleaf states including waterlogged/facing/half"
    );
    let queue = fresh.leaf_queue.encode();
    let path =
        std::env::temp_dir().join(format!("lush-clay-v37-{}-isolated.xyo", std::process::id()));
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    let (mut restored, _) = World::restore_with_source(&path, open).unwrap();
    restored.load_chunk(a);
    restored.load_chunk(b);
    assert_eq!(
        restored.source_generator_marker(),
        Some("overworld_source_lush_clay_v37")
    );
    assert_eq!(
        restored.leaf_queue.encode(),
        queue,
        "Natural source queue persistence"
    );
    for (&(x, y, z), &id) in &actual {
        assert_eq!(restored.get(x, y, z), id);
    }
    let mut old = World::new_source(open(2641).unwrap().enable_v36().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut old_restored, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        old_restored.source_generator_marker(),
        Some("overworld_source_rooted_azalea_v36")
    );
    old.load_chunk(b);
    old_restored.load_chunk(a);
    old_restored.load_chunk(b);
    let (mut compared, mut delta) = (0, 0);
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = old.get(x, y, z);
                    assert_eq!(old_restored.get(x, y, z), id, "Old v36 border migration");
                    if actual.get(&(x, y, z)).is_some_and(|&b| b != id) {
                        delta += 1;
                    }
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(old_restored.get(edit.0, edit.1, edit.2), PLANK);
    assert!(delta > 0);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v37_natural_dripleaf_states={} old_v36_border_cells_preserved={compared} new_v37_states={delta} pending_leaf_queue_save_exact=true source_generation_save_reopen_exact=true",
        actual.len()
    );
}

#[test]
fn source_sugar_cane_v38_migration_when_supplied() {
    let Ok(dir) = std::env::var("XYO_SUGAR_CANE_WORLDGEN_REFERENCE") else {
        return;
    };
    let root = std::path::PathBuf::from(&dir);
    let table = root.with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (-384, -101);
    let b = (-383, -101);
    let expected =
        std::fs::read_to_string(root.join("source-sugar-cane-positive-v2--384--101-forward.tsv"))
            .unwrap()
            .lines()
            .filter_map(|l| {
                let v = l.split('\t').collect::<Vec<_>>();
                if v[0] == "B" && v[5] == "Block{minecraft:sugar_cane}[age=0]" {
                    Some((
                        v[1].parse::<i32>().unwrap(),
                        v[2].parse::<i32>().unwrap(),
                        v[3].parse::<i32>().unwrap(),
                    ))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
    assert_eq!(expected.len(), 5);
    let mut new = World::new_source(open(2641).unwrap().enable_v38().unwrap());
    new.load_chunk(a);
    new.load_chunk(b);
    assert_eq!(
        new.source_generator_marker(),
        Some("overworld_source_sugar_cane_v38")
    );
    for &(x, y, z) in &expected {
        assert_eq!(
            new.get(x, y, z),
            crate::sugar_cane::START,
            "Natural original cane coordinate {x},{y},{z}"
        );
    }
    let mut actual = std::collections::BTreeMap::new();
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = new.get(x, y, z);
                    if crate::sugar_cane::is(id) {
                        actual.insert((x, y, z), id);
                    }
                }
            }
        }
    }
    assert!(actual.len() >= 5);
    let queue = new.leaf_queue.encode();
    let path = std::env::temp_dir().join(format!("sugar-v38-{}-isolated.xyo", std::process::id()));
    let p = new.spawn();
    new.save(&path, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(
        reopened.source_generator_marker(),
        Some("overworld_source_sugar_cane_v38")
    );
    assert_eq!(reopened.leaf_queue.encode(), queue);
    for (&(x, y, z), &id) in &actual {
        assert_eq!(reopened.get(x, y, z), id);
    }
    let mut old = World::new_source(open(2641).unwrap().enable_v37().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut restored, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        restored.source_generator_marker(),
        Some("overworld_source_lush_clay_v37")
    );
    old.load_chunk(b);
    restored.load_chunk(a);
    restored.load_chunk(b);
    let mut compared = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = old.get(x, y, z);
                    assert_eq!(restored.get(x, y, z), id, "Old v37 generator border");
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(restored.get(edit.0, edit.1, edit.2), PLANK);
    for &(x, y, z) in &expected {
        assert!(!crate::sugar_cane::is(restored.get(x, y, z)));
    }
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v38_natural_cane_source_coordinates={} actual_sample={} old_v37_border_cells_preserved={compared} save_reopen_and_queue_exact=true",
        expected.len(),
        actual.len()
    );
}

/// Original actual one-event Java source, isolated raw setup mirrors the
/// source LevelChunkSection fixture (not ordinary interactive placement).
/// Initial current-runtime audit intentionally reports all mismatches before
/// asserting; no source state or deferred event is silently substituted.
#[test]
fn source_supported_fluid_neighbor_runtime_when_supplied() {
    use sha2::{Digest, Sha256};
    use std::collections::BTreeMap;
    let Ok(path) = std::env::var("XYO_SOURCE_FLUID_SUPPORTED_NEIGHBOR") else {
        return;
    };
    let raw = std::fs::read(path).unwrap();
    assert_eq!(
        format!("{:X}", Sha256::digest(&raw)),
        "E0078FD32D940ACDDBACDC7CC14DF76AFC28EE7CF51602ECD79832333F6F2B65"
    );
    #[derive(Default)]
    struct Case {
        lava: bool,
        k: i32,
        dx: i32,
        base: u32,
        target: u32,
        d: BTreeMap<Pos, (u32, u32)>,
        q: Vec<(u64, Pos, bool)>,
        next: i64,
    }
    let mut cases = BTreeMap::<usize, Case>::new();
    for row in std::str::from_utf8(&raw).unwrap().lines() {
        let v = row.split('\t').collect::<Vec<_>>();
        let n = |i: usize| v[i].parse::<usize>().unwrap();
        let coord = |i: usize| v[i].parse::<i32>().unwrap();
        let id = n(1);
        match v[0] {
            "C" => {
                assert_eq!(v[7], "true");
                cases.insert(
                    id,
                    Case {
                        lava: v[2] == "lava",
                        k: coord(3),
                        dx: coord(4),
                        base: n(5) as u32,
                        target: n(6) as u32,
                        ..Default::default()
                    },
                );
            }
            "D" => {
                cases
                    .get_mut(&id)
                    .unwrap()
                    .d
                    .insert((coord(2), coord(3), coord(4)), (n(5) as u32, n(6) as u32));
            }
            "Q" => {
                assert_eq!(v[2], "1");
                assert_eq!(v[3], "fluid");
                assert_eq!(v[10], "NORMAL");
                cases.get_mut(&id).unwrap().q.push((
                    n(9) as u64,
                    (coord(5), coord(6), coord(7)),
                    v[8] == "minecraft:lava",
                ));
            }
            "N" => {}
            "R" => {
                cases.get_mut(&id).unwrap().next = v[5].parse().unwrap();
            }
            _ => panic!("{row}"),
        }
    }
    assert_eq!(cases.len(), 42);
    let cat = crate::source_catalog::installed().unwrap();
    let to_native = |raw: u32| {
        let st = cat
            .source_block(crate::source_catalog::BLOCK_BASE + raw)
            .unwrap();
        crate::palette::native_projection(st)
            .unwrap_or_else(|| panic!("Source fixture state not playable {raw} {st:?}"))
    };
    let to_raw = |b: NativeId| {
        cat.source_block_id(crate::palette::game_state(b)).unwrap()
            - crate::source_catalog::BLOCK_BASE
    };
    let o = (15, 160, 8);
    let rel = |p: Pos| (p.0 - o.0, p.1 - o.1, p.2 - o.2);
    let abs = |p: Pos| (p.0 + o.0, p.1 + o.1, p.2 + o.2);
    let (mut bad_states, mut bad_queues, mut bad_rng, mut remote_bad, mut deferred_cases) =
        (0, 0, 0, 0, 0);
    let mut report = String::new();
    for (id, c) in cases {
        let mut w = World::new_flat(
            0,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![STONE; 65],
            },
        );
        let mut initial = BTreeMap::new();
        for y in -1..=2 {
            for z in -7..=7 {
                for x in -7..=7 {
                    let p = (x, y, z);
                    let raw = if p == (0, 0, 0) {
                        c.base
                    } else if p == (c.dx, 0, 0) && c.k != 0 {
                        c.target
                    } else if y == -1 && z == 0 && x == c.dx && (c.k == 1 || c.k == 2) {
                        10
                    } else if y == -1 {
                        1
                    } else {
                        0
                    };
                    w.edits.insert(abs(p), to_native(raw));
                    initial.insert(p, raw);
                }
            }
        }
        for cx in 0..=1 {
            for cz in 0..=1 {
                w.load_chunk((cx, cz));
            }
        }
        for (&p, &raw) in &initial {
            let q = abs(p);
            assert_eq!(
                to_raw(w.get(q.0, q.1, q.2)),
                raw,
                "Exact raw source fixture initial state {id}/{p:?}"
            );
        }
        w.water_running = true;
        w.water_tick = 100;
        w.water_queue = crate::fluid::WaterQueue::new();
        w.lava_queue = crate::fluid::WaterQueue::new();
        w.weather_rng = crate::weather::LegacyWeatherRng::seeded(2641);
        w.water_deferred = 0;
        let kind = if c.lava {
            crate::fluid::FluidKind::Lava
        } else {
            crate::fluid::FluidKind::Water
        };
        w.process_fluid_event(kind, o);
        let mut actual = BTreeMap::new();
        for (&p, &old) in &initial {
            let q = abs(p);
            let now = to_raw(w.get(q.0, q.1, q.2));
            if now != old {
                actual.insert(p, (old, now));
            }
        }
        let mut queue = w
            .water_queue
            .pending
            .iter()
            .map(|(&(due, seq), &p)| (due, seq, rel(p), false))
            .chain(
                w.lava_queue
                    .pending
                    .iter()
                    .map(|(&(due, seq), &p)| (due, seq, rel(p), true)),
            )
            .collect::<Vec<_>>();
        queue.sort_by_key(|&(due, seq, _, lava)| (due, seq, lava));
        let order = queue
            .into_iter()
            .map(|(due, _, p, lava)| (due, p, lava))
            .collect::<Vec<_>>();
        let mut rng = w.weather_rng;
        let next = rng.next_long();
        let state_ok = actual == c.d;
        let queue_ok = order == c.q;
        let rng_ok = next == c.next;
        bad_states += usize::from(!state_ok);
        bad_queues += usize::from(!queue_ok);
        bad_rng += usize::from(!rng_ok);
        remote_bad += usize::from(c.dx > 1 && !state_ok);
        deferred_cases += usize::from(w.water_deferred != 0);
        let line = format!(
            "C\t{id}\t{}\t{}\t{}\tstateExact={state_ok}\tqueueExact={queue_ok}\trngExact={rng_ok}\tdeferred={}\tactualWrites={}\tsourceWrites={}\tactualQueue={}\tsourceQueue={}\tactualDrops={}\n",
            if c.lava { "lava" } else { "water" },
            c.k,
            c.dx,
            w.water_deferred,
            actual.len(),
            c.d.len(),
            order.len(),
            c.q.len(),
            w.drops.len()
        );
        print!("{line}");
        report += &line;
        for (p, (old, new)) in actual {
            report += &format!("D\t{id}\t{:?}\t{old}\t{new}\n", p);
        }
        for (q, (due, p, lava)) in order.into_iter().enumerate() {
            report += &format!(
                "Q\t{id}\t{q}\t{due}\t{:?}\t{}\n",
                p,
                if lava { "lava" } else { "water" }
            );
        }
        report += &format!("R\t{id}\t{next}\t{}\n", c.next);
    }
    let summary = format!(
        "source_supported_neighbor_cases42 mismatched_states={bad_states} mismatched_queues={bad_queues} mismatched_rng={bad_rng} remote_state_mismatches={remote_bad} deferred_cases={deferred_cases}\n"
    );
    print!("{summary}");
    report += &summary;
    if let Ok(out) = std::env::var("XYO_FLUID_SUPPORTED_NEIGHBOR_REPORT") {
        std::fs::write(out, report).unwrap();
    }
    assert_eq!(
        (bad_states, bad_queues, bad_rng, deferred_cases),
        (0, 0, 0, 0),
        "Current native source fluid runtime mismatch; preserve all actual rows"
    );
}

impl crate::fluid_runtime::Runtime for World {
    type State = crate::fluid_runtime::RuntimeBlock;
    fn state(&self, p: Pos) -> Self::State {
        crate::fluid_runtime::runtime_block(self, p, self.get(p.0, p.1, p.2))
    }
    fn liquid(&self, b: Self::State) -> crate::fluid_runtime::Fluid {
        b.liquid()
    }
    fn is_solid(&self, b: Self::State) -> bool {
        crate::fluid_runtime::profile(b).solid
    }
    fn may_hold(&self, b: Self::State) -> bool {
        crate::fluid_runtime::profile(b).may_hold
    }
    fn holds(&self, _p: Pos, b: Self::State, f: crate::fluid_runtime::Fluid) -> bool {
        crate::fluid_runtime::profile(b).holds(f)
    }
    fn replace(
        &self,
        p: Pos,
        b: Self::State,
        f: crate::fluid_runtime::Fluid,
        d: crate::fluid_runtime::Direction,
    ) -> bool {
        let old = b.liquid();
        let above = contained_fluid(self.get(p.0, p.1 + 1, p.2));
        let above_same = old.is_some_and(|f| above.is_some_and(|a| a.0 == f.kind));
        crate::fluid_runtime::profile(b).replace(f, d, above_same)
    }
    fn pass_wall(
        &self,
        p: Pos,
        a: Self::State,
        d: crate::fluid_runtime::Direction,
        q: Pos,
        b: Self::State,
    ) -> bool {
        crate::fluid_runtime::wall(a, p, b, q, d)
    }
    fn legacy_state(&self, f: crate::fluid_runtime::Fluid) -> Self::State {
        crate::fluid_runtime::runtime_block(
            self,
            (0, 0, 0),
            f.map_or(AIR, |n| fluid_id(n.kind, n.level)),
        )
    }
    fn update_center(
        &mut self,
        p: Pos,
        old: crate::fluid_runtime::Liquid,
        new: crate::fluid_runtime::Fluid,
    ) {
        use crate::fluid::FluidKind;
        let (base, _) = crate::fluid::delay_and_drop(old.kind, self.fast_lava);
        let mut delay = base as u64;
        // Original LavaFluid.getSpreadDelay is drawn before setBlock, even
        // when LiquidBlock.onPlace first enqueues the base delay.
        if old.kind == FluidKind::Lava
            && old.level < 8
            && new.is_some_and(|n| {
                n.level < 8 && crate::fluid::amount(n.level) > crate::fluid::amount(old.level)
            })
            && !contained_fluid(self.get(p.0, p.1 + 1, p.2))
                .is_some_and(|(kind, _)| kind == old.kind)
        {
            if self.weather_rng.bounded(4) != 0 {
                delay *= 4;
            }
        }
        self.set(p, new.map_or(AIR, |n| fluid_id(n.kind, n.level)));
        if let Some(n) = new {
            self.schedule_fluid_delay(p, n.kind, delay);
        }
    }
    fn spread_to(
        &mut self,
        p: Pos,
        d: crate::fluid_runtime::Direction,
        kind: crate::fluid::FluidKind,
        new: crate::fluid_runtime::Fluid,
    ) {
        use crate::fluid::FluidKind;
        use crate::fluid_runtime::Direction;
        let old = self.get(p.0, p.1, p.2);
        let target = crate::fluid_runtime::runtime_block(self, p, old);
        // Original LavaFluid.spreadTo downward water reacts only pure LiquidBlock
        // to stone; a contained source is not destructively replaced.
        if kind == FluidKind::Lava
            && d == Direction::Down
            && target.liquid().is_some_and(|f| f.kind == FluidKind::Water)
        {
            if fluid_state(old).is_some() {
                self.set(p, STONE);
            }
            return;
        }
        let profile = crate::fluid_runtime::profile(target);
        if profile.container {
            if new.is_some_and(|n| n.kind == FluidKind::Water && n.level == 0)
                && target.liquid().is_none()
            {
                if let Some(id) = target.with_source_water() {
                    if self.set_with_fluid_schedule(p, id, false) {
                        self.schedule_fluid(p, FluidKind::Water);
                    }
                } else {
                    self.water_deferred += 1;
                    if (std::env::var_os("XYO_MIXED_FLUID_ONLY_QA").is_some()
                        || std::env::var_os("XYO_FLUID_UNLOAD_ONLY_QA").is_some())
                    {
                        eprintln!(
                            "MIXED_DEFER\tunsupported_container\t{}\t{}\t{}\t{}\t{}",
                            p.0, p.1, p.2, old, self.water_deferred
                        );
                    } /* Explicit unsupported new wet block state; never replace its host with pure water. */
                }
            }
            return;
        }
        // Source 26.4.1 FlowingFluid.spreadTo invokes beforeDestroyingBlock
        // and destroyBlock(pos,true) for BOTH water and lava before setting
        // the incoming state. destroyBlock first restores old contained fluid
        // (pure opposite fluid is retained for that intermediate write).
        if old != AIR {
            self.fluid_destroy_loot(p, old);
            let intermediate = contained_fluid(old).map_or(AIR, |(k, l)| fluid_id(k, l));
            self.set(p, intermediate);
        }
        self.set(p, new.map_or(AIR, |n| fluid_id(n.kind, n.level)));
    }
}
impl World {
    fn fluid_destroy_loot(&mut self, p: Pos, b: NativeId) {
        let state = crate::palette::game_state(b);
        let name = state
            .name
            .strip_prefix("minecraft:")
            .expect("Original source block namespace");
        let mut items = Vec::new();
        let mut one = ItemStack::EMPTY;
        match name {
            "air" | "water" | "lava" | "powder_snow" | "snow" | "vine" => {}
            "sugar_cane" => one = ItemStack::new(crate::sugar_cane::ITEM, 1),
            "glow_lichen" | "hanging_roots" | "small_dripleaf" => {}
            "ice_crystal" => one = ItemStack::new(ICE_CRYSTAL_ITEM, 1),
            "big_dripleaf" | "big_dripleaf_stem" => {
                one = ItemStack::new(crate::big_dripleaf::ITEM, 1)
            }
            "short_grass" | "fern" => one = self.random_loot(b),
            // Original dead bush returns a list containing even EMPTY, so popResource consumes position draws.
            "dead_bush" => items.push(self.random_loot(b)),
            "short_dry_grass" | "tall_dry_grass" => {}
            "tall_grass" => one = crate::tall_grass::drop_for_pair(self, p, b, false),
            "large_fern" => one = crate::fern::drop_for_pair(self, p, b, false),
            "wheat" => items = self.wheat_loot(b),
            "cave_vines" | "cave_vines_plant" => one = crate::cave_vines::loot(b),
            "lilac" | "rose_bush" | "peony" => one = crate::forest_flower::loot(b),
            "pale_moss_carpet" => {
                if crate::pale_carpet::decode(b).is_some_and(|v| v.bottom) {
                    one = ItemStack::new(crate::pale_carpet::START, 1)
                }
            }
            "jungle_sapling"=>one=ItemStack::new(crate::jungle_tree::SAPLING_ITEM,1),
            "cocoa"=>one=ItemStack::new(crate::cocoa::BEANS,crate::cocoa::Cocoa::decode(b).expect("Original cocoa wash state").beans()),
            "acacia_sapling" | "allium" | "azalea" | "azure_bluet" | "birch_sapling"
            | "brown_mushroom" | "cactus_flower" | "cornflower" | "dandelion"
            | "flowering_azalea" | "lily_of_the_valley" | "moss_carpet" | "oak_sapling"
            | "orange_tulip" | "oxeye_daisy" | "pink_tulip" | "poppy" | "red_mushroom"
            | "red_tulip" | "spore_blossom" | "spruce_sapling" | "torch" | "white_tulip" => {
                one = ItemStack::new(
                    fluid_washed_item(&state.name).unwrap_or_else(|| {
                        panic!("Source fluid washed item missing {}", state.name)
                    }),
                    1,
                );
            }
            _ => panic!("Unverified source washed block loot: {}", state.name),
        }
        if one.id != AIR {
            items.push(one)
        }
        for item in items {
            self.spawn_fluid_block_drop(p, item);
        }
    }
    pub(crate) fn spawn_fluid_block_drop(&mut self, pos: Pos, stack: ItemStack) {
        // Block.popResource reads three Level.random doubles before spawning.
        let offset = |rng: &mut crate::weather::LegacyWeatherRng| rng.next_double() * 0.5 - 0.25;
        let x = pos.0 as f64 + 0.5 + offset(&mut self.weather_rng);
        let y = pos.1 as f64 + 0.5 + offset(&mut self.weather_rng) - 0.125;
        let z = pos.2 as f64 + 0.5 + offset(&mut self.weather_rng);
        if stack.id == AIR || stack.count == 0 {
            return;
        }
        self.drop_sequence = self.drop_sequence.wrapping_add(1);
        let mut entity = crate::drops::spawn_block(pos, stack, self.drop_sequence, self.seed);
        entity.body.pos = [x, y, z];
        // Original ItemEntity own independent RNG sequence; Native seed
        // policy deliberately distinct from the source's random entropy.
        use crate::ore_feature::OreRandom;
        let mut random = crate::farm::FarmRandom::new(
            self.seed ^ self.drop_sequence.wrapping_mul(0x9e3779b97f4a7c15),
        );
        entity.bob = random.next_float() * std::f32::consts::PI * 2.;
        let _source_yaw = random.next_float() * 360.;
        entity.body.velocity = [
            random.next_double() * 0.2 - 0.1,
            0.2,
            random.next_double() * 0.2 - 0.1,
        ];
        entity.body.escape_random = random;
        self.drops.push(entity);
    }
}
#[cfg(test)]
mod source_fluid_runtime_controls {
    use super::*;
    use std::collections::BTreeMap;
    const O: Pos = (15, 160, 8);
    fn to_native(raw: u32) -> Option<NativeId> {
        let cat = crate::source_catalog::installed().unwrap();
        crate::palette::native_projection(
            cat.source_block(crate::source_catalog::BLOCK_BASE + raw)
                .unwrap(),
        )
    }
    fn to_raw(b: NativeId) -> u32 {
        crate::source_catalog::installed()
            .unwrap()
            .source_block_id(crate::palette::game_state(b))
            .unwrap()
            - crate::source_catalog::BLOCK_BASE
    }
    fn read(env: &str, sha: &str) -> Option<String> {
        use sha2::{Digest, Sha256};
        let p = std::env::var_os(env)?;
        let bytes = std::fs::read(p).unwrap();
        assert_eq!(format!("{:X}", Sha256::digest(&bytes)), sha);
        Some(String::from_utf8(bytes).unwrap())
    }
    fn abs(p: Pos) -> Pos {
        (p.0 + O.0, p.1 + O.1, p.2 + O.2)
    }
    fn rel(p: Pos) -> Pos {
        (p.0 - O.0, p.1 - O.1, p.2 - O.2)
    }
    fn new_world(seed: i64) -> World {
        World::new_flat(
            seed as u64,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![STONE; 65],
            },
        )
    }
    fn fixture(
        seed: i64,
        level_seed: i64,
        raw_at: impl Fn(Pos) -> u32,
    ) -> (World, BTreeMap<Pos, u32>) {
        let mut w = new_world(seed);
        let mut before = BTreeMap::new();
        for y in -1..=2 {
            for z in -7..=7 {
                for x in -7..=7 {
                    let p = (x, y, z);
                    let raw = raw_at(p);
                    w.edits.insert(
                        abs(p),
                        to_native(raw)
                            .unwrap_or_else(|| panic!("Unmapped original fixture raw {raw}")),
                    );
                    before.insert(p, raw);
                }
            }
        }
        for cx in 0..=1 {
            for cz in 0..=1 {
                w.load_chunk((cx, cz));
            }
        }
        for (&p, &raw) in &before {
            let q = abs(p);
            assert_eq!(
                to_raw(w.get(q.0, q.1, q.2)),
                raw,
                "Source raw fixture initial"
            );
        }
        w.water_running = true;
        w.water_tick = 100;
        w.water_queue = crate::fluid::WaterQueue::new();
        w.lava_queue = crate::fluid::WaterQueue::new();
        w.leaf_queue = crate::oak_leaves::Queue::default();
        w.leaf_queue.tick = 100;
        w.weather_rng = crate::weather::LegacyWeatherRng::seeded(level_seed as u64);
        w.water_deferred = 0;
        (w, before)
    }
    fn changed(w: &World, before: &BTreeMap<Pos, u32>) -> BTreeMap<Pos, (u32, u32)> {
        before
            .iter()
            .filter_map(|(&p, &old)| {
                let q = abs(p);
                let now = crate::fluid_runtime::runtime_block(&w, q, w.get(q.0, q.1, q.2)).raw;
                (now != old).then_some((p, (old, now)))
            })
            .collect()
    }
    fn queue(w: &World) -> Vec<(u64, Pos, bool)> {
        let mut q = w
            .water_queue
            .pending
            .iter()
            .map(|(&(due, seq), &p)| (due, seq, rel(p), false))
            .chain(
                w.lava_queue
                    .pending
                    .iter()
                    .map(|(&(due, seq), &p)| (due, seq, rel(p), true)),
            )
            .collect::<Vec<_>>();
        q.sort_by_key(|&(due, seq, _, lava)| (due, seq, lava));
        q.into_iter().map(|(d, _, p, l)| (d, p, l)).collect()
    }
    fn block_queue(w: &World) -> Vec<(Pos, u64, String)> {
        w.leaf_queue
            .encode()
            .lines()
            .filter_map(|l| {
                let v = l.split_whitespace().collect::<Vec<_>>();
                (v[0] == "leaf_tick").then(|| {
                    let p = rel((
                        v[1].parse().unwrap(),
                        v[2].parse().unwrap(),
                        v[3].parse().unwrap(),
                    ));
                    let kind = v
                        .get(6)
                        .map(|v| v.parse::<NativeId>().unwrap())
                        .unwrap_or(LEAVES);
                    (
                        p,
                        v[4].parse().unwrap(),
                        crate::palette::game_state(kind).name.clone(),
                    )
                })
            })
            .collect()
    }
    #[derive(Default)]
    struct Changes {
        d: BTreeMap<Pos, (u32, u32)>,
        q: Vec<(u64, Pos, bool)>,
        bq: Vec<(Pos, u64, String)>,
        next: i64,
    }
    impl Changes {
        fn parse(&mut self, v: &[&str]) {
            let n = |i: usize| v[i].parse::<u32>().unwrap();
            let p = |i: usize| {
                (
                    v[i].parse().unwrap(),
                    v[i + 1].parse().unwrap(),
                    v[i + 2].parse().unwrap(),
                )
            };
            match v[0] {
                "D" => {
                    self.d.insert(p(2), (n(5), n(6)));
                }
                "Q" => {
                    assert_eq!(v[2], "1");
                    assert_eq!(v[10], "NORMAL");
                    if v[3] == "fluid" {
                        self.q.push((n(9) as u64, p(5), v[8] == "minecraft:lava"));
                    } else {
                        self.bq.push((p(5), n(9) as u64, v[8].to_string()));
                    }
                }
                "N" => {}
                _ => panic!("Unexpected source changes {v:?}"),
            }
        }
    }
    #[test]
    fn contained_source_events_when_supplied() {
        let Some(text) = read(
            "XYO_SOURCE_FLUID_CONTAINED_EVENT",
            "32F28D0FFDDAE06B43D6880D38016B04603907D47217FA5EA51B4EC35BDDFE93",
        ) else {
            return;
        };
        #[derive(Default)]
        struct Case {
            k: usize,
            wet: bool,
            scene: usize,
            dx: i32,
            center: u32,
            target: u32,
            c: Changes,
        }
        let mut cases = BTreeMap::<usize, Case>::new();
        for row in text.lines() {
            let v = row.split('\t').collect::<Vec<_>>();
            let i = v[1].parse::<usize>().unwrap();
            let n = |j: usize| v[j].parse::<u32>().unwrap();
            match v[0] {
                "C" => {
                    assert_eq!(v[8], "true");
                    cases.insert(
                        i,
                        Case {
                            k: n(2) as usize,
                            wet: v[3] == "true",
                            scene: n(4) as usize,
                            dx: n(5) as i32,
                            center: n(6),
                            target: n(7),
                            ..Default::default()
                        },
                    );
                }
                "R" => cases.get_mut(&i).unwrap().c.next = v[5].parse().unwrap(),
                _ => cases.get_mut(&i).unwrap().c.parse(&v),
            }
        }
        assert_eq!(cases.len(), 72);
        let (mut supported, mut bad) = (0, 0);
        let mut report = String::new();
        let cat = crate::source_catalog::installed().unwrap();
        let clay = cat
            .source_block_id(
                &crate::palette::State::new("minecraft:clay", BTreeMap::new()).unwrap(),
            )
            .unwrap()
            - crate::source_catalog::BLOCK_BASE;
        for (i, c) in cases {
            let upper = if c.k == 7 {
                let s = cat
                    .source_block(crate::source_catalog::BLOCK_BASE + c.target)
                    .unwrap();
                let mut props = s.properties.clone();
                props.insert("half".into(), "upper".into());
                cat.source_block_id(&crate::palette::State::new(&s.name, props).unwrap())
                    .unwrap()
                    - crate::source_catalog::BLOCK_BASE
            } else {
                0
            };
            let (mut w, before) = fixture(0, 2641, |p| {
                let (x, y, z) = p;
                if p == (0, 0, 0) {
                    c.center
                } else if p == (c.dx, 0, 0) {
                    c.target
                } else if c.k == 2 && p == (c.dx, 1, 0) {
                    1
                } else if (c.k == 4 || c.k == 7) && p == (c.dx, -1, 0) {
                    clay
                } else if c.k == 7 && p == (c.dx, 1, 0) {
                    upper
                } else if c.scene == 1 && p == (c.dx + 1, 0, 0) {
                    89
                } else if y == -1 {
                    1
                } else {
                    0
                }
            });
            w.process_fluid_event(
                if c.scene == 2 {
                    crate::fluid::FluidKind::Lava
                } else {
                    crate::fluid::FluidKind::Water
                },
                O,
            );
            let a = changed(&w, &before);
            let q = queue(&w);
            let bq = block_queue(&w);
            let mut rng = w.weather_rng;
            let next = rng.next_long();

            let ok = a == c.c.d
                && q == c.c.q
                && bq == c.c.bq
                && next == c.c.next
                && w.water_deferred == 0;
            bad += usize::from(!ok);
            supported += 1;
            let l = format!(
                "C\t{i}\tstate={}\tfluidQueue={}\tblockQueue={}\trng={}\tdeferred={}\n",
                a == c.c.d,
                q == c.c.q,
                bq == c.c.bq,
                next == c.c.next,
                w.water_deferred
            );
            report += &l;
            print!("{l}");
            if !ok {
                report += &format!(
                    "DIFF\t{i}\t{a:?}\t{:?}\t{q:?}\t{:?}\t{bq:?}\t{:?}\t{next}\t{}\n",
                    c.c.d, c.c.q, c.c.bq, c.c.next
                )
            }
        }
        if let Ok(p) = std::env::var("XYO_FLUID_CONTAINED_REPORT") {
            std::fs::write(p, &report).unwrap();
        }
        println!(
            "source_contained_actual_supported={supported} wet_fence_stair_cases_now_adopted=12 mismatches={bad}"
        );
        assert_eq!((supported, bad), (72, 0));
    }
    #[test]
    fn pointed_source_fluid_events_when_supplied() {
        let Some(text) = read(
            "XYO_SOURCE_FLUID_POINTED_EVENT",
            "9D9689BB25D84FC7867A57F6E817DC0141E0A50A00D4AB850979D462FF00411F",
        ) else {
            return;
        };
        #[derive(Default)]
        struct Case {
            k: usize,
            scene: usize,
            dx: i32,
            center: u32,
            target: u32,
            origin: Pos,
            nibble: (u8, u8),
            c: Changes,
        }
        let mut cases = BTreeMap::<usize, Case>::new();
        for row in text.lines() {
            let v = row.split('\t').collect::<Vec<_>>();
            let i = v[1].parse::<usize>().unwrap();
            let n = |j: usize| v[j].parse::<u32>().unwrap();
            match v[0] {
                "C" => {
                    assert_eq!(v[8], "true");
                    cases.insert(
                        i,
                        Case {
                            k: n(2) as usize,
                            scene: n(4) as usize,
                            dx: n(5) as i32,
                            center: n(6),
                            target: n(7),
                            ..Default::default()
                        },
                    );
                }
                "P" => {
                    let c = cases.get_mut(&i).unwrap();
                    c.origin = (
                        v[2].parse().unwrap(),
                        v[3].parse().unwrap(),
                        v[4].parse().unwrap(),
                    );
                    c.nibble = (n(5) as u8, n(6) as u8);
                }
                "R" => cases.get_mut(&i).unwrap().c.next = v[5].parse().unwrap(),
                _ => cases.get_mut(&i).unwrap().c.parse(&v),
            }
        }
        assert_eq!(cases.len(), 72);
        let mut bad = 0;
        let mut report = String::new();
        for (i, c) in cases {
            let o = c.origin;
            let abs = |p: Pos| (p.0 + o.0, p.1 + o.1, p.2 + o.2);
            let rel = |p: Pos| (p.0 - o.0, p.1 - o.1, p.2 - o.2);
            let h = crate::render::block_render_seed((o.0 + c.dx, 0, o.2));
            assert_eq!(((h & 15) as u8, ((h >> 8) & 15) as u8), c.nibble);
            let mut w = new_world(0);
            let mut before = BTreeMap::new();
            for y in -1..=2 {
                for z in -7..=7 {
                    for x in -7..=7 {
                        let p = (x, y, z);
                        let raw = if p == (0, 0, 0) {
                            c.center
                        } else if p == (c.dx, 0, 0) {
                            c.target
                        } else if c.k == 1 && p == (c.dx, -1, 0) {
                            0
                        } else if c.k == 1 && p == (c.dx, 1, 0) {
                            1
                        } else if c.scene == 1 && p == (c.dx + 1, 0, 0) {
                            89
                        } else if y == -1 {
                            1
                        } else {
                            0
                        };
                        w.edits.insert(abs(p), to_native(raw).unwrap());
                        before.insert(p, raw);
                    }
                }
            }
            for cx in 0..=1 {
                for cz in 0..=1 {
                    w.load_chunk((cx, cz));
                }
            }
            for (&p, &raw) in &before {
                let at = abs(p);
                assert_eq!(to_raw(w.get(at.0, at.1, at.2)), raw);
            }
            w.water_running = true;
            w.water_tick = 100;
            w.water_queue = crate::fluid::WaterQueue::new();
            w.lava_queue = crate::fluid::WaterQueue::new();
            w.leaf_queue = crate::oak_leaves::Queue::default();
            w.leaf_queue.tick = 100;
            w.weather_rng = crate::weather::LegacyWeatherRng::seeded(2641);
            w.water_deferred = 0;
            w.process_fluid_event(
                if c.scene == 2 {
                    crate::fluid::FluidKind::Lava
                } else {
                    crate::fluid::FluidKind::Water
                },
                o,
            );
            let a = before
                .iter()
                .filter_map(|(&p, &old)| {
                    let q = abs(p);
                    let now = crate::fluid_runtime::runtime_block(&w, q, w.get(q.0, q.1, q.2)).raw;
                    (now != old).then_some((p, (old, now)))
                })
                .collect::<BTreeMap<_, _>>();
            let mut q = w
                .water_queue
                .pending
                .iter()
                .map(|(&(due, seq), &p)| (due, seq, rel(p), false))
                .chain(
                    w.lava_queue
                        .pending
                        .iter()
                        .map(|(&(due, seq), &p)| (due, seq, rel(p), true)),
                )
                .collect::<Vec<_>>();
            q.sort_by_key(|&(due, seq, _, lava)| (due, seq, lava));
            let q = q
                .into_iter()
                .map(|(d, _, p, l)| (d, p, l))
                .collect::<Vec<_>>();
            let mut rng = w.weather_rng;
            let next = rng.next_long();
            let ok = a == c.c.d
                && q == c.c.q
                && next == c.c.next
                && w.leaf_queue.is_empty()
                && w.water_deferred == 0;
            bad += usize::from(!ok);
            report += &format!(
                "C\t{i}\t{:?}\t{:?}\tstate={}\tqueue={}\trng={}\tdeferred={}\n",
                o,
                c.nibble,
                a == c.c.d,
                q == c.c.q,
                next == c.c.next,
                w.water_deferred
            );
            if !ok {
                report += &format!("DIFF\t{i}\t{a:?}\t{:?}\t{q:?}\t{:?}\n", c.c.d, c.c.q);
            }
        }
        if let Ok(p) = std::env::var("XYO_FLUID_POINTED_REPORT") {
            std::fs::write(p, &report).unwrap();
        }
        println!(
            "source_pointed_direct_fluid_cases=72 exact_dynamic_offsets_and_waterlogged_state_queue mismatches={bad}"
        );
        assert_eq!(bad, 0);
    }
    #[derive(Debug)]
    struct Drop {
        item: Option<NativeId>,
        count: u8,
        pos: [f64; 3],
        age: u16,
        delay: u16,
    }
    fn drop_row(v: &[&str]) -> Drop {
        let item = fluid_washed_item(v[3]);
        assert_eq!(
            crate::source_catalog::installed()
                .unwrap()
                .source_item_id(v[3]),
            Some(crate::source_catalog::ITEM_BASE + v[4].parse::<u32>().unwrap())
        );
        Drop {
            item,
            count: v[5].parse().unwrap(),
            pos: [
                v[6].parse().unwrap(),
                v[7].parse().unwrap(),
                v[8].parse().unwrap(),
            ],
            age: v[9].parse().unwrap(),
            delay: v[10].parse().unwrap(),
        }
    }
    fn drops_match(w: &World, source: &[Drop], origin: Pos) -> bool {
        w.drops.len() == source.len()
            && w.drops.iter().zip(source).all(|(a, b)| {
                Some(a.stack.id) == b.item
                    && a.stack.count == b.count
                    && a.body.age == b.age
                    && a.body.delay == b.delay
                    && [origin.0, origin.1, origin.2]
                        .into_iter()
                        .enumerate()
                        .all(|(k, d)| (a.body.pos[k] - d as f64 - b.pos[k]).abs() <= 8e-13)
            })
    }
    fn keyed_next(w: &World, b: NativeId, key: &str) -> i64 {
        let k = if crate::tall_grass::is_tall(b) {
            crate::tall_grass::LOWER
        } else if crate::fern::is_large(b) {
            crate::fern::LOWER
        } else if wheat(b) {
            WHEAT_END
        } else {
            b
        };
        let mut rng = w
            .random_loot
            .get(&k)
            .copied()
            .unwrap_or_else(|| crate::worldgen::Xoroshiro::keyed_sequence(w.seed, key));
        rng.next_long() as i64
    }
    #[test]
    fn washed_no_tool_loot_when_supplied() {
        let Some(text) = read(
            "XYO_SOURCE_FLUID_WASHED_LOOT",
            "46755042B77E8818D2B3360ACC429CF4589A03E9B570BF013CCFC4F25C9F9CED",
        ) else {
            return;
        };
        #[derive(Default)]
        struct Case {
            raw: u32,
            seed: i64,
            key: String,
            items: Vec<Drop>,
            drops: usize,
            rng: i64,
            keyed: Option<i64>,
        }
        let mut cases = BTreeMap::<usize, Case>::new();
        let mut stacks = 0;
        for l in text.lines() {
            let v = l.split('\t').collect::<Vec<_>>();
            if v[0] == "WORLD" {
                assert_eq!(v[1], "0");
                continue;
            }
            let i = v[1].parse().unwrap();
            match v[0] {
                "C" => {
                    cases.insert(
                        i,
                        Case {
                            raw: v[2].parse().unwrap(),
                            seed: v[4].parse().unwrap(),
                            key: v[6].into(),
                            ..Default::default()
                        },
                    );
                }
                "G" => stacks += 1,
                "I" => cases.get_mut(&i).unwrap().items.push(drop_row(&v)),
                "R" => {
                    let c = cases.get_mut(&i).unwrap();
                    c.drops = v[2].parse().unwrap();
                    c.rng = v[3].parse().unwrap();
                    c.keyed = v[4].parse().ok();
                }
                _ => panic!("{l}"),
            }
        }
        assert_eq!((cases.len(), stacks), (1238, 584));
        let (mut bad, mut unsupported) = (0, 0);
        let mut report = String::new();
        let origin = (16, 160, 8);
        for (i, c) in cases {
            let Some(b) = to_native(c.raw) else {
                assert_eq!(c.raw, 4926, "Unexpected unmapped source washed block");
                unsupported += 1;
                report += &format!("C\t{i}\tSOURCE_ONLY_TORCH_UNADOPTED\n");
                continue;
            };
            assert!(
                c.items.iter().all(|d| d.item.is_some()),
                "Currently adopted washed item must map"
            );
            let mut w = new_world(c.seed);
            w.edits.insert(origin, b);
            w.edits.insert((origin.0, origin.1 - 1, origin.2), DIRT);
            w.edits.insert((origin.0, origin.1 + 1, origin.2), AIR);
            w.weather_rng = crate::weather::LegacyWeatherRng::seeded(c.seed as u64);
            w.fluid_destroy_loot(origin, b);
            let mut rng = w.weather_rng;
            let a = rng.next_long();
            let k = c.keyed.map(|_| keyed_next(&w, b, &c.key));
            let ok = drops_match(&w, &c.items, origin) && a == c.rng && k == c.keyed;
            bad += usize::from(!ok);
            if !ok {
                report += &format!(
                    "C\t{i}\t{}\t{}\tdrops={}/{}\tLevel={a}/{}\tkey={k:?}/{:?}\n",
                    c.raw,
                    c.seed,
                    w.drops.len(),
                    c.drops,
                    c.rng,
                    c.keyed
                );
            }
        }
        if let Ok(p) = std::env::var("XYO_FLUID_WASHED_REPORT") {
            std::fs::write(p, &report).unwrap();
        }
        println!(
            "source_washed_no_tool_cases=1234 original_adopted_item_stacks=580 source_only_torch={unsupported} mismatches={bad}"
        );
        assert_eq!((unsupported, bad), (4, 0), "{report}");
    }
    #[test]
    fn dry_plant_washed_loot_when_supplied() {
        let Some(text) = read(
            "XYO_SOURCE_DRY_PLANT_WASHED_LOOT",
            "8709DD136781F931221B11B3DF861A0F70581D2D2DE6A93B78AED1E7868AB661",
        ) else {
            return;
        };
        #[derive(Default)]
        struct Case {
            raw: u32,
            seed: i64,
            key: String,
            items: Vec<Drop>,
            drops: usize,
            rng: i64,
            keyed: i64,
        }
        let mut cases = BTreeMap::<usize, Case>::new();
        let mut g = Vec::new();
        for l in text.lines() {
            let v = l.split('\t').collect::<Vec<_>>();
            if v[0] == "WORLD" {
                assert_eq!(v[1], "0");
                continue;
            }
            let i = v[1].parse().unwrap();
            match v[0] {
                "C" => {
                    cases.insert(
                        i,
                        Case {
                            raw: v[2].parse().unwrap(),
                            seed: v[4].parse().unwrap(),
                            key: v[6].into(),
                            ..Default::default()
                        },
                    );
                }
                "G" => g.push((i, v[2], v[3], v[4])),
                "I" => cases.get_mut(&i).unwrap().items.push(drop_row(&v)),
                "R" => {
                    let c = cases.get_mut(&i).unwrap();
                    c.drops = v[2].parse().unwrap();
                    c.rng = v[3].parse().unwrap();
                    c.keyed = v[4].parse().unwrap();
                }
                _ => panic!("{l}"),
            }
        }
        assert_eq!(cases.len(), 12);
        assert_eq!(
            g,
            [
                (0, "minecraft:air", "0", "0"),
                (1, "minecraft:stick", "1083", "2"),
                (2, "minecraft:air", "0", "0"),
                (3, "minecraft:air", "0", "0")
            ]
        );
        for (i, c) in cases {
            let b = to_native(c.raw).unwrap();
            let mut w = new_world(c.seed);
            w.weather_rng = crate::weather::LegacyWeatherRng::seeded(c.seed as u64);
            w.fluid_destroy_loot(O, b);
            let mut rng = w.weather_rng;
            assert!(drops_match(&w, &c.items, O), "dry loot {i}");
            assert_eq!(w.drops.len(), c.drops);
            assert_eq!(rng.next_long(), c.rng, "dry Level {i}");
            assert_eq!(keyed_next(&w, b, &c.key), c.keyed, "dry keyed {i}");
        }
        println!(
            "source_dry_plant_washed_loot=12 empty_dead_bush_stack_position_draws_exact=true short_tall_no_draw=true"
        );
    }
    #[test]
    fn dry_plant_direct_fluid_when_supplied() {
        let Some(text) = read(
            "XYO_SOURCE_DRY_PLANT_FLUID_WASH",
            "77B3716709F13D493DCDA3F2A04F8348724B1413B213FD185F81132E591D8A92",
        ) else {
            return;
        };
        #[derive(Default)]
        struct Case {
            lava: bool,
            seed: i64,
            key_seed: i64,
            key: String,
            target: u32,
            after: u32,
            count: usize,
            c: Changes,
            items: Vec<Drop>,
            keyed: i64,
        }
        let mut cases = BTreeMap::<usize, Case>::new();
        for l in text.lines() {
            let v = l.split('\t').collect::<Vec<_>>();
            if v[0] == "WORLD" {
                assert_eq!(v[1], "0");
                continue;
            }
            let i = v[1].parse().unwrap();
            match v[0] {
                "C" => {
                    assert_eq!(v[8], "true");
                    cases.insert(
                        i,
                        Case {
                            lava: v[2] == "lava",
                            seed: v[4].parse().unwrap(),
                            key_seed: v[5].parse().unwrap(),
                            key: v[6].into(),
                            target: v[7].parse().unwrap(),
                            ..Default::default()
                        },
                    );
                }
                "I" => cases.get_mut(&i).unwrap().items.push(drop_row(&v)),
                "R" => {
                    let c = cases.get_mut(&i).unwrap();
                    c.after = v[2].parse().unwrap();
                    c.count = v[3].parse().unwrap();
                    c.c.next = v[4].parse().unwrap();
                    c.keyed = v[5].parse().unwrap();
                }
                _ => cases.get_mut(&i).unwrap().c.parse(&v),
            }
        }
        assert_eq!(cases.len(), 30);
        let sand = to_raw(SAND);
        for (i, c) in cases {
            let (mut w, before) = fixture(c.key_seed, c.seed, |p| {
                if p == (0, 0, 0) {
                    if c.lava { 105 } else { 89 }
                } else if p == (1, 0, 0) {
                    c.target
                } else if p == (1, -1, 0) {
                    sand
                } else if p.1 == -1 {
                    1
                } else {
                    0
                }
            });
            w.falling = crate::falling::Falling::default();
            w.falling.tick = 100;
            w.process_fluid_event(
                if c.lava {
                    crate::fluid::FluidKind::Lava
                } else {
                    crate::fluid::FluidKind::Water
                },
                O,
            );
            let bq = w
                .falling
                .pending
                .iter()
                .map(|(&(due, _), &(p, b))| {
                    (rel(p), due, crate::palette::game_state(b).name.clone())
                })
                .collect::<Vec<_>>();
            assert_eq!(changed(&w, &before), c.c.d, "dry flow state {i}");
            assert_eq!(queue(&w), c.c.q, "dry flow queue {i}");
            assert_eq!(bq, c.c.bq, "dry flow block queue {i}");
            assert!(block_queue(&w).is_empty());
            assert_eq!(to_raw(w.get(O.0 + 1, O.1, O.2)), c.after);
            assert!(drops_match(&w, &c.items, O), "dry flow drops {i}");
            assert_eq!(w.drops.len(), c.count);
            let mut rng = w.weather_rng;
            assert_eq!(rng.next_long(), c.c.next, "dry flow Level {i}");
            assert_eq!(
                keyed_next(&w, to_native(c.target).unwrap(), &c.key),
                c.keyed,
                "dry flow keyed {i}"
            );
            assert_eq!(w.water_deferred, 0);
        }
        println!(
            "source_dry_plant_direct_fluid_wash=30 actual_state_queue_drops_Level_and_keyed_rng_exact=true"
        );
    }
    #[test]
    fn acacia_sapling_direct_fluid_when_supplied() {
        let Some(text) = read(
            "XYO_SOURCE_ACACIA_SAPLING_FLUID_WASH",
            "AB03653719ED2D8F746F4159C9093B90C71D3F1F25158EE2D7810A11795570BC",
        ) else {
            return;
        };
        #[derive(Default)]
        struct Case {
            lava: bool,
            seed: i64,
            key_seed: i64,
            key: String,
            target: u32,
            after: u32,
            count: usize,
            c: Changes,
            items: Vec<Drop>,
            keyed: i64,
        }
        let mut cases = BTreeMap::<usize, Case>::new();
        for l in text.lines() {
            let v = l.split('\t').collect::<Vec<_>>();
            if v[0] == "WORLD" {
                assert_eq!(v[1], "0");
                continue;
            }
            let i = v[1].parse().unwrap();
            match v[0] {
                "C" => {
                    assert_eq!(v[8], "true");
                    cases.insert(
                        i,
                        Case {
                            lava: v[2] == "lava",
                            seed: v[4].parse().unwrap(),
                            key_seed: v[5].parse().unwrap(),
                            key: v[6].into(),
                            target: v[7].parse().unwrap(),
                            ..Default::default()
                        },
                    );
                }
                "I" => cases.get_mut(&i).unwrap().items.push(drop_row(&v)),
                "R" => {
                    let c = cases.get_mut(&i).unwrap();
                    c.after = v[2].parse().unwrap();
                    c.count = v[3].parse().unwrap();
                    c.c.next = v[4].parse().unwrap();
                    c.keyed = v[5].parse().unwrap();
                }
                _ => cases.get_mut(&i).unwrap().c.parse(&v),
            }
        }
        assert_eq!(cases.len(), 20);
        let dirt = to_raw(DIRT);
        for (i, c) in cases {
            let (mut w, before) = fixture(c.key_seed, c.seed, |p| {
                if p == (0, 0, 0) {
                    if c.lava { 105 } else { 89 }
                } else if p == (1, 0, 0) {
                    c.target
                } else if p == (1, -1, 0) {
                    dirt
                } else if p.1 == -1 {
                    1
                } else {
                    0
                }
            });
            w.falling = crate::falling::Falling::default();
            w.falling.tick = 100;
            w.process_fluid_event(
                if c.lava {
                    crate::fluid::FluidKind::Lava
                } else {
                    crate::fluid::FluidKind::Water
                },
                O,
            );
            let bq = w
                .falling
                .pending
                .iter()
                .map(|(&(due, _), &(p, b))| {
                    (rel(p), due, crate::palette::game_state(b).name.clone())
                })
                .collect::<Vec<_>>();
            assert_eq!(changed(&w, &before), c.c.d, "acacia sapling flow state {i}");
            assert_eq!(queue(&w), c.c.q, "acacia sapling flow queue {i}");
            assert_eq!(bq, c.c.bq, "acacia sapling flow block queue {i}");
            assert!(block_queue(&w).is_empty());
            assert_eq!(to_raw(w.get(O.0 + 1, O.1, O.2)), c.after);
            assert!(
                drops_match(&w, &c.items, O),
                "acacia sapling flow drops {i}"
            );
            assert_eq!(w.drops.len(), c.count);
            let mut rng = w.weather_rng;
            assert_eq!(rng.next_long(), c.c.next, "acacia sapling flow Level {i}");
            assert_eq!(
                keyed_next(&w, to_native(c.target).unwrap(), &c.key),
                c.keyed,
                "acacia sapling flow keyed {i}"
            );
            assert_eq!(w.water_deferred, 0);
        }
        println!(
            "source_acacia_sapling_direct_fluid_wash=20 actual_state_queue_drops_Level_and_keyed_rng_exact=true"
        );
    }
    #[test]
    fn jungle_cocoa_direct_fluid_when_supplied() {
        let Some(text) = read(
            "XYO_SOURCE_JUNGLE_COCOA_FLUID_WASH",
            "BE9926414927D6F6A7F8A228B22686DC5FD23214A6FF79F1F462200548EEFDDC",
        ) else {
            return;
        };
        #[derive(Default)]
        struct Case {
            lava: bool,
            seed: i64,
            key_seed: i64,
            key: String,
            target: u32,
            after: u32,
            count: usize,
            c: Changes,
            items: Vec<Drop>,
            keyed: i64,
        }
        let mut cases = BTreeMap::<usize, Case>::new();
        for l in text.lines() {
            let v = l.split('\t').collect::<Vec<_>>();
            if v[0] == "WORLD" {
                assert_eq!(v[1], "0");
                continue;
            }
            let i = v[1].parse().unwrap();
            match v[0] {
                "C" => {
                    assert_eq!(v[8], "true");
                    cases.insert(
                        i,
                        Case {
                            lava: v[2] == "lava",
                            seed: v[4].parse().unwrap(),
                            key_seed: v[5].parse().unwrap(),
                            key: v[6].into(),
                            target: v[7].parse().unwrap(),
                            ..Default::default()
                        },
                    );
                }
                "I" => cases.get_mut(&i).unwrap().items.push(drop_row(&v)),
                "R" => {
                    let c = cases.get_mut(&i).unwrap();
                    c.after = v[2].parse().unwrap();
                    c.count = v[3].parse().unwrap();
                    c.c.next = v[4].parse().unwrap();
                    c.keyed = v[5].parse().unwrap();
                }
                _ => cases.get_mut(&i).unwrap().c.parse(&v),
            }
        }
        assert_eq!(cases.len(), 44);
        let dirt = to_raw(DIRT);
        for (i, c) in cases {
            let cocoa = crate::cocoa::Cocoa::decode(to_native(c.target).unwrap());
            let dx=if cocoa.is_some_and(|v|v.facing==crate::cocoa::Dir::West){-1}else{1};
            let support=cocoa.map(|v|{let d=v.facing.vector();(dx+d.0,d.1,d.2)});
            let (mut w, before) = fixture(c.key_seed, c.seed, |p| {
                if p == (0, 0, 0) {
                    if c.lava { 105 } else { 89 }
                } else if p == (dx, 0, 0) {
                    c.target
                } else if cocoa.is_none()&&p == (dx, -1, 0) {
                    dirt
                } else if Some(p)==support {
                    149
                } else if p.1 == -1 {
                    1
                } else {
                    0
                }
            });
            w.falling = crate::falling::Falling::default();
            w.falling.tick = 100;
            w.process_fluid_event(
                if c.lava {
                    crate::fluid::FluidKind::Lava
                } else {
                    crate::fluid::FluidKind::Water
                },
                O,
            );
            let bq = w
                .falling
                .pending
                .iter()
                .map(|(&(due, _), &(p, b))| {
                    (rel(p), due, crate::palette::game_state(b).name.clone())
                })
                .collect::<Vec<_>>();
            assert_eq!(changed(&w, &before), c.c.d, "jungle cocoa flow state {i}");
            assert_eq!(queue(&w), c.c.q, "jungle cocoa flow queue {i}");
            assert_eq!(bq, c.c.bq, "jungle cocoa flow block queue {i}");
            assert!(block_queue(&w).is_empty());
            assert_eq!(to_raw(w.get(O.0 + dx, O.1, O.2)), c.after);
            assert!(
                drops_match(&w, &c.items, O),
                "jungle cocoa flow drops {i}"
            );
            assert_eq!(w.drops.len(), c.count);
            let mut rng = w.weather_rng;
            assert_eq!(rng.next_long(), c.c.next, "jungle cocoa flow Level {i}");
            assert_eq!(
                keyed_next(&w, to_native(c.target).unwrap(), &c.key),
                c.keyed,
                "jungle cocoa flow keyed {i}"
            );
            assert_eq!(w.water_deferred, 0);
        }
        println!(
            "source_jungle_cocoa_direct_fluid_wash=44 actual_state_queue_drops_Level_and_keyed_rng_exact=true"
        );
    }
    #[test]
    fn direct_fluid_drop_and_lava_delay_when_supplied() {
        let Some(text) = read(
            "XYO_SOURCE_FLUID_DROP_LAVA_DELAY",
            "2CCC127BECCCA91A3B823D373F6D02693E235FB42412284DBC6DD0BA360FE670",
        ) else {
            return;
        };
        #[derive(Default)]
        struct Case {
            lava: bool,
            plant: bool,
            seed: i64,
            key_seed: i64,
            key: String,
            target: u32,
            center: u32,
            c: Changes,
            items: Vec<Drop>,
            keyed: Option<i64>,
            delay: usize,
        }
        let mut cases = BTreeMap::<usize, Case>::new();
        for l in text.lines() {
            let v = l.split('\t').collect::<Vec<_>>();
            if v[0] == "WORLD" {
                assert_eq!(v[1], "0");
                continue;
            }
            let i = v[1].parse().unwrap();
            match v[0] {
                "C" => {
                    assert_eq!(v[8], "true");
                    let lava = v[2] == "lava";
                    cases.insert(
                        i,
                        Case {
                            lava,
                            plant: true,
                            seed: v[4].parse().unwrap(),
                            key_seed: v[5].parse().unwrap(),
                            key: v[6].into(),
                            target: v[7].parse().unwrap(),
                            center: if lava { 105 } else { 89 },
                            ..Default::default()
                        },
                    );
                }
                "L" => {
                    cases.insert(
                        i,
                        Case {
                            lava: true,
                            seed: v[4].parse().unwrap(),
                            center: 105 + v[2].parse::<u32>().unwrap(),
                            target: 105 + v[3].parse::<u32>().unwrap(),
                            delay: v[10].parse().unwrap(),
                            ..Default::default()
                        },
                    );
                }
                "I" => cases.get_mut(&i).unwrap().items.push(drop_row(&v)),
                "R" => {
                    let c = cases.get_mut(&i).unwrap();
                    c.c.next = v[4].parse().unwrap();
                    c.keyed = v[5].parse().ok();
                }
                "V" => cases.get_mut(&i).unwrap().c.next = v[3].parse().unwrap(),
                _ => cases.get_mut(&i).unwrap().c.parse(&v),
            }
        }
        assert_eq!(cases.len(), 168);
        let (mut bad, mut delayed) = (0, 0);
        let mut report = String::new();
        for (i, c) in cases {
            let (mut w, before) = fixture(c.key_seed, c.seed, |p| {
                if p == (0, 0, 0) {
                    c.center
                } else if p == (1, 0, 0) {
                    c.target
                } else if c.plant && p == (1, -1, 0) {
                    10
                } else if p.1 == -1 {
                    1
                } else {
                    0
                }
            });
            w.process_fluid_event(
                if c.lava {
                    crate::fluid::FluidKind::Lava
                } else {
                    crate::fluid::FluidKind::Water
                },
                O,
            );
            let a = changed(&w, &before);
            let q = queue(&w);
            let bq = block_queue(&w);
            let mut rng = w.weather_rng;
            let next = rng.next_long();
            let keyed = c
                .keyed
                .map(|_| keyed_next(&w, to_native(c.target).unwrap(), &c.key));
            let drop_ok = drops_match(&w, &c.items, O);
            let ok = a == c.c.d
                && q == c.c.q
                && bq == c.c.bq
                && next == c.c.next
                && keyed == c.keyed
                && drop_ok
                && w.water_deferred == 0;
            bad += usize::from(!ok);
            delayed += usize::from(c.delay == 120);
            report += &format!(
                "C\t{i}\tstate={}\tqueue={}\tblockQueue={}\tLevelRng={}\tkeyedRng={}\tdrops={}\tdeferred={}\n",
                a == c.c.d,
                q == c.c.q,
                bq == c.c.bq,
                next == c.c.next,
                keyed == c.keyed,
                drop_ok,
                w.water_deferred
            );
            if !ok {
                report += &format!(
                    "DIFF\t{i}\t{a:?}\t{:?}\t{q:?}\t{:?}\t{next}\t{}\t{keyed:?}\t{:?}\n",
                    c.c.d, c.c.q, c.c.next, c.keyed
                );
            }
        }
        if let Ok(p) = std::env::var("XYO_FLUID_DROP_LAVA_REPORT") {
            std::fs::write(p, &report).unwrap();
        }
        println!(
            "source_actual_direct_drop40_lava_delay128 delayed_source_cases={delayed} mismatches={bad}"
        );
        assert_eq!((delayed, bad), (44, 0));
    }
}
// Existing playable item aliases which have no recipe yet are not part of
// craft::item_id's limited current recipe catalog. Use the genuine adopted
// source item IDs for wash drops; never invent a torch item that is not adopted.
fn fluid_washed_item(name: &str) -> Option<NativeId> {
    match name {
        "minecraft:stick" => Some(STICK),
        "minecraft:cactus_flower" => Some(crate::cactus::FLOWER_ITEM),
        "minecraft:glow_berries" => Some(crate::cave_vines::BERRY_ITEM),
        "minecraft:spore_blossom" => Some(crate::spore_blossom::ITEM),
        _ => crate::craft::item_id(name),
    }
}
#[cfg(test)]
mod source_manual_bucket_controls {
    use super::*;
    use std::collections::BTreeMap;
    const O: Pos = (16, 160, 8);
    fn at(q: Pos) -> Pos {
        (q.0 + O.0, q.1 + O.1, q.2 + O.2)
    }
    fn rel(q: Pos) -> Pos {
        (q.0 - O.0, q.1 - O.1, q.2 - O.2)
    }
    fn native(raw: u32) -> NativeId {
        let c = crate::source_catalog::installed().unwrap();
        crate::palette::native_projection(
            c.source_block(crate::source_catalog::BLOCK_BASE + raw)
                .unwrap(),
        )
        .unwrap()
    }
    fn raw(w: &World, p: Pos) -> u32 {
        let b = w.get(p.0, p.1, p.2);
        crate::source_catalog::installed()
            .unwrap()
            .source_block_id(&crate::palette::effective_state(w, p, b))
            .unwrap()
            - crate::source_catalog::BLOCK_BASE
    }
    fn player(item: NativeId, amount: u8) -> Player {
        let mut p = Player {
            death_view: Default::default(),
            death_camera_previous_position: None,
            death_cause: crate::death_rule::Cause::Unknown,
            fire_ticks: 0,
            extinguish_sound_cooldown: 0,
            water_effect_random: None,
            water_entry: Default::default(),
            void_damage: Default::default(),
            motion_position: None,
            motion_velocity: None,
            jump_delay: 0,
            fall_distance: 0.,
            health: 20.,
            food: 20,
            air: 300,
            saturation: 5.,
            exhaustion: 0.,
            food_timer: 0,
            eye_water: false,
            pose: PlayerPose::Standing,
            swimming: false,
            snow: Default::default(),
            camera_eye_override: None,
            x: 16.5,
            y: 161.7,
            z: 8.5,
            yaw: 0.,
            pitch: -90.,
            vy: 0.,
            grounded: false,
            selected: 0,
            hotbar: [AIR; 9],
            hotbar_counts: [0; 9],
            hotbar_damage: [0; 9],
            backpack: [ItemStack::EMPTY; 27],
            carried: ItemStack::EMPTY,
            offhand: ItemStack::EMPTY,
            crafting: [ItemStack::EMPTY; 4],
            table_crafting: [ItemStack::EMPTY; 9],
        };
        p.set_inventory_stack(27, ItemStack::new(item, amount));
        p
    }
    fn fixture(
        center: u32,
        side: bool,
        ground: NativeId,
        cane: bool,
    ) -> (World, BTreeMap<Pos, u32>) {
        let mut w = World::new_flat(
            0,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![AIR],
            },
        );
        let mut initial = BTreeMap::new();
        for y in -2..=4 {
            for z in -2..=2 {
                for x in -2..=2 {
                    let q = (x, y, z);
                    let b = if q == (0, 0, 0) {
                        native(center)
                    } else if side && q == (-1, 0, 0) {
                        STONE
                    } else if cane && q == (1, -1, 0) {
                        WATER_START
                    } else if q == (0, -1, 0) {
                        ground
                    } else if y == -1 {
                        STONE
                    } else {
                        AIR
                    };
                    w.edits.insert(at(q), b);
                }
            }
        }
        for cx in 0..=1 {
            w.load_chunk((cx, 0));
        }
        for y in -2..=4 {
            for z in -2..=2 {
                for x in -2..=2 {
                    let p = at((x, y, z));
                    initial.insert((x, y, z), raw(&w, p));
                }
            }
        }
        w.water_running = true;
        w.water_tick = 100;
        w.water_queue = crate::fluid::WaterQueue::new();
        w.lava_queue = crate::fluid::WaterQueue::new();
        w.leaf_queue = crate::oak_leaves::Queue::default();
        w.leaf_queue.tick = 100;
        w.falling = crate::falling::Falling::default();
        w.falling.tick = 100;
        w.weather_rng = crate::weather::LegacyWeatherRng::seeded(2641);
        (w, initial)
    }
    #[derive(Default, Debug)]
    struct Expected {
        row: String,
        changes: BTreeMap<Pos, (u32, u32)>,
        fluid: Vec<(u64, Pos, bool)>,
        block: Vec<(u64, Pos, String)>,
        drops: Vec<(String, u8, [f64; 3])>,
        target: u32,
        rng: i64,
        item: String,
        count: u8,
        slots: BTreeMap<usize, (String, u8)>,
    }
    fn parse(path: &str, hash: &str) -> Option<BTreeMap<usize, Expected>> {
        use sha2::{Digest, Sha256};
        let file = std::env::var_os(path)?;
        let bytes = std::fs::read(file).unwrap();
        assert_eq!(format!("{:X}", Sha256::digest(&bytes)), hash);
        let mut cases = BTreeMap::<usize, Expected>::new();
        let text = String::from_utf8(bytes).unwrap();
        for line in text.lines() {
            let v = line.split('\t').collect::<Vec<_>>();
            if matches!(v[0], "END" | "WORLD") {
                continue;
            }
            let i = v[1].parse().unwrap();
            let n = |j: usize| v[j].parse::<u32>().unwrap();
            let p = |j: usize| {
                (
                    v[j].parse().unwrap(),
                    v[j + 1].parse().unwrap(),
                    v[j + 2].parse().unwrap(),
                )
            };
            match v[0] {
                "P" | "B" | "K" | "C" => {
                    assert!(
                        cases
                            .insert(
                                i,
                                Expected {
                                    row: line.into(),
                                    ..Default::default()
                                }
                            )
                            .is_none()
                    );
                }
                "D" => {
                    cases
                        .get_mut(&i)
                        .unwrap()
                        .changes
                        .insert(p(2), (n(5), n(6)));
                }
                "Q" => {
                    let c = cases.get_mut(&i).unwrap();
                    assert_eq!(v[9], "NORMAL");
                    if v[2] == "fluid" {
                        c.fluid.push((n(8) as u64, p(4), v[7] == "minecraft:lava"))
                    } else {
                        c.block.push((n(8) as u64, p(4), v[7].into()))
                    }
                }
                "I" => {
                    cases.get_mut(&i).unwrap().drops.push((
                        v[2].into(),
                        n(3) as u8,
                        [
                            v[4].parse().unwrap(),
                            v[5].parse().unwrap(),
                            v[6].parse().unwrap(),
                        ],
                    ));
                }
                "V" => {
                    cases
                        .get_mut(&i)
                        .unwrap()
                        .slots
                        .insert(n(2) as usize, (v[3].into(), n(4) as u8));
                }
                "R" => {
                    let c = cases.get_mut(&i).unwrap();
                    c.target = n(2);
                    assert_eq!(c.fluid.len(), n(3) as usize);
                    assert_eq!(c.block.len(), n(4) as usize);
                    assert_eq!(c.drops.len(), n(5) as usize);
                    c.rng = v[6].parse().unwrap();
                    c.item = v[7].into();
                    c.count = n(8) as u8
                }
                _ => panic!("Unexpected source row {line}"),
            }
        }
        Some(cases)
    }
    fn item_key(id: NativeId) -> String {
        if id == AIR {
            return "minecraft:air".into();
        }
        if id == BUCKET {
            return "minecraft:bucket".into();
        }
        if id == WATER_BUCKET {
            return "minecraft:water_bucket".into();
        }
        if id == LAVA_BUCKET {
            return "minecraft:lava_bucket".into();
        }
        if id == crate::sugar_cane::ITEM {
            return "minecraft:sugar_cane".into();
        }
        if id == ICE_CRYSTAL_ITEM {
            return "minecraft:ice_crystal".into();
        }
        if id == OAK_SAPLING_ITEM {
            return "minecraft:oak_sapling".into();
        }
        if id == STAIR_START {
            return "minecraft:oak_stairs".into();
        }
        if id == FENCE {
            return "minecraft:oak_fence".into();
        }
        if let Some(s) = crate::source_catalog::installed().unwrap().source_item(id) {
            return s.to_string();
        }
        crate::palette::game_state(id).name.clone()
    }
    fn inventory(w: &World, p: &Player, c: &Expected, before: &BTreeMap<Pos, u32>) -> Vec<String> {
        let mut fail = Vec::new();
        let d = before
            .iter()
            .filter_map(|(&q, &old)| {
                let new = raw(w, at(q));
                (old != new).then_some((q, (old, new)))
            })
            .collect::<BTreeMap<_, _>>();
        if d != c.changes {
            fail.push(format!("changes {d:?} != {:?}", c.changes))
        }
        let mut q = w
            .water_queue
            .pending
            .iter()
            .map(|(&(t, s), &p)| (t, s, rel(p), false))
            .chain(
                w.lava_queue
                    .pending
                    .iter()
                    .map(|(&(t, s), &p)| (t, s, rel(p), true)),
            )
            .collect::<Vec<_>>();
        q.sort_by_key(|x| (x.0, x.1, x.3));
        let q = q
            .into_iter()
            .map(|(t, _, p, k)| (t, p, k))
            .collect::<Vec<_>>();
        if q != c.fluid {
            fail.push(format!("fluid {q:?} != {:?}", c.fluid))
        }
        let mut bq = w
            .falling
            .pending
            .iter()
            .map(|(&(t, _), &(p, b))| (t, rel(p), crate::palette::game_state(b).name.clone()))
            .collect::<Vec<_>>();
        bq.extend(w.leaf_queue.encode().lines().filter_map(|l| {
            let v = l.split_whitespace().collect::<Vec<_>>();
            if v[0] != "leaf_tick" {
                return None;
            }
            let p = rel((
                v[1].parse().unwrap(),
                v[2].parse().unwrap(),
                v[3].parse().unwrap(),
            ));
            let kind = v
                .get(6)
                .map(|v| v.parse::<NativeId>().unwrap())
                .unwrap_or(LEAVES);
            Some((
                v[4].parse().unwrap(),
                p,
                crate::palette::game_state(kind).name.clone(),
            ))
        }));
        bq.sort_by_key(|x| x.0);
        if bq != c.block {
            fail.push(format!("block {bq:?} != {:?}", c.block))
        }
        let mut rng = w.weather_rng;
        if rng.next_long() != c.rng {
            fail.push("level RNG".into())
        }
        if raw(w, O) != c.target {
            fail.push("target".into())
        }
        let stack = p.inventory_stack(27);
        if item_key(stack.id) != c.item || stack.count != c.count {
            fail.push(format!(
                "held {} {} != {} {}",
                item_key(stack.id),
                stack.count,
                c.item,
                c.count
            ))
        }
        if w.drops.len() != c.drops.len()
            || !w.drops.iter().zip(&c.drops).all(|(a, b)| {
                item_key(a.stack.id) == b.0
                    && a.stack.count == b.1
                    && [O.0, O.1, O.2]
                        .into_iter()
                        .enumerate()
                        .all(|(k, d)| (a.body.pos[k] - d as f64 - b.2[k]).abs() < 1e-12)
            })
        {
            fail.push(format!(
                "drops actual={:?} source={:?}",
                w.drops
                    .iter()
                    .map(|d| (item_key(d.stack.id), d.stack.count, d.body.pos))
                    .collect::<Vec<_>>(),
                c.drops
            ))
        }
        fail
    }
    #[test]
    fn source_wet_fence_stair_placement_and_buckets_when_supplied() {
        let Some(cases) = parse(
            "XYO_SOURCE_WET_FENCE_STAIR_BUCKET",
            "BE76A0AA7B4319E5397EAF7D4231EFBBE5928B6BA9CF98E10F2ADCFB1D90E95C",
        ) else {
            return;
        };
        assert_eq!(cases.len(), 207);
        let mut bad = 0;
        let mut report = String::new();
        for (i, c) in cases {
            let v = c.row.split('\t').collect::<Vec<_>>();
            let k = v[2].parse::<usize>().unwrap();
            let n = |j: usize| v[j].parse::<u32>().unwrap();
            let (mut w, before);
            let mut p;
            let success;
            match v[0] {
                "P" => {
                    (w, before) = fixture(n(5), true, STONE, false);
                    p = player(if k == 0 { FENCE } else { STAIR_START }, 2);
                    p.y = 160. + if v[4] == "1" { 0.35 } else { 2. };
                    p.yaw = if k == 0 {
                        0.
                    } else {
                        ((k - 1) % 4) as f32 * 90.
                    };
                    let h = Hit {
                        block: at((-1, 0, 0)),
                        face: (1, 0, 0),
                        local_y: if k >= 5 { 0.75 } else { 0.25 },
                    };
                    success = w.place_fence_stair(&p, h, p.hotbar[0]);
                    if success {
                        p.hotbar_counts[0] -= 1;
                    }
                }
                "B" => {
                    (w, before) = fixture(n(6), false, STONE, false);
                    p = player([BUCKET, WATER_BUCKET, LAVA_BUCKET][n(4) as usize], 1);
                    if v[5] == "true" {
                        p.pose = PlayerPose::Crouching
                    }
                    success = w.interact_item(&mut p, true);
                }
                _ => continue,
            }
            let mut fail = inventory(&w, &p, &c, &before);
            if success != v.last().unwrap().starts_with("Success") {
                fail.push(format!(
                    "result actual={success} source={}",
                    v.last().unwrap()
                ))
            }
            bad += usize::from(!fail.is_empty());
            report += &format!(
                "{i}	{}	{fail:?}
",
                v[0]
            );
        }
        if let Ok(path) = std::env::var("XYO_WET_FENCE_STAIR_BUCKET_REPORT") {
            std::fs::write(path, &report).unwrap()
        }
        println!("source_wet_fence_stair_placement=90 bucket=108 failures={bad}");
        assert_eq!(bad, 0, "{report}")
    }
    #[test]
    fn source_manual_bucket_pure_plant_when_supplied() {
        let Some(cases) = parse(
            "XYO_SOURCE_MANUAL_BUCKET",
            "3D396BCBD5F2FDAF6BD483C63A0A36111DC18BD381821DB97DFE52787578ADDA",
        ) else {
            return;
        };
        assert_eq!(cases.len(), 180);
        let mut report = String::new();
        let mut bad = 0;
        for (i, c) in cases {
            let v = c.row.split('\t').collect::<Vec<_>>();
            let n = |j: usize| v[j].parse::<usize>().unwrap();
            let k = n(2);
            let b = n(3);
            let (mut w, before) = fixture(
                n(6) as u32,
                false,
                if (7..=10).contains(&k) {
                    DIRT
                } else if k == 11 || k == 12 {
                    SAND
                } else {
                    STONE
                },
                k == 12,
            );
            let mut p = player([BUCKET, WATER_BUCKET, LAVA_BUCKET][b], 1);
            if v[4] == "true" {
                p.pose = PlayerPose::Crouching
            }
            if n(5) == 1 {
                p.x = 16.03;
                p.z = 8.03;
            }
            let state = crate::fluid_runtime::runtime_block(&w, O, w.get(O.0, O.1, O.2));
            let e = crate::manual_bucket::eligibility(state);
            assert_eq!(
                e.can_replace(crate::fluid::FluidKind::Water),
                v[7] == "true"
            );
            assert_eq!(e.can_replace(crate::fluid::FluidKind::Lava), v[8] == "true");
            let hit = w.hit_with_sources(p.eye(), p.direction(), 4.5, b == 0);
            let mut errors = Vec::new();
            let dest = (
                v[10].parse().unwrap(),
                v[11].parse().unwrap(),
                v[12].parse().unwrap(),
            );
            if !hit.is_some_and(|h| rel(h.block) == dest && h.face == (0, 1, 0)) {
                errors.push(format!("ray {hit:?} vs {dest:?}"))
            }
            let original = native(n(6) as u32);
            let result = w.interact_item(&mut p, true);
            errors.extend(inventory(&w, &p, &c, &before));
            if result != v[14].starts_with("Success") {
                errors.push("result".into())
            }
            let key = v[15];
            let mut rng = w
                .random_loot
                .get(&original)
                .copied()
                .unwrap_or_else(|| crate::worldgen::Xoroshiro::keyed_sequence(w.seed, key));
            if rng.next_long() as i64 != v[16].parse::<i64>().unwrap() {
                errors.push("keyed source RNG".into())
            }
            bad += usize::from(!errors.is_empty());
            report += &format!("{i}\t{errors:?}\n");
        }
        if let Ok(path) = std::env::var("XYO_MANUAL_BUCKET_REPORT") {
            std::fs::write(path, &report).unwrap()
        }
        println!("source_manual_bucket_pure_plant=180 failures={bad}");
        assert_eq!(bad, 0, "{report}")
    }

    #[test]
    fn source_dry_plant_manual_bucket_when_supplied() {
        let Some(cases) = parse(
            "XYO_SOURCE_DRY_PLANT_MANUAL_BUCKET",
            "BDE366B92B673BB6AD7AE743416CD288CCD98BE5590CC9AA71B2A705A6F46752",
        ) else {
            return;
        };
        assert_eq!(cases.len(), 36);
        let mut report = String::new();
        let mut bad = 0;
        for (i, c) in cases {
            let v = c.row.split('\t').collect::<Vec<_>>();
            let n = |j: usize| v[j].parse::<usize>().unwrap();
            let b = n(3);
            let (mut w, before) = fixture(n(6) as u32, false, SAND, false);
            let mut p = player([BUCKET, WATER_BUCKET, LAVA_BUCKET][b], 1);
            if v[4] == "true" {
                p.pose = PlayerPose::Crouching
            }
            if n(5) == 1 {
                p.x = 16.03;
                p.z = 8.03;
            }
            let state = crate::fluid_runtime::runtime_block(&w, O, w.get(O.0, O.1, O.2));
            let e = crate::manual_bucket::eligibility(state);
            assert_eq!(
                e.can_replace(crate::fluid::FluidKind::Water),
                v[7] == "true"
            );
            assert_eq!(e.can_replace(crate::fluid::FluidKind::Lava), v[8] == "true");
            let hit = w.hit_with_sources(p.eye(), p.direction(), 4.5, b == 0);
            let mut errors = Vec::new();
            let dest = (
                v[10].parse().unwrap(),
                v[11].parse().unwrap(),
                v[12].parse().unwrap(),
            );
            if !hit.is_some_and(|h| rel(h.block) == dest && h.face == (0, 1, 0)) {
                errors.push(format!("ray {hit:?} vs {dest:?}"))
            }
            let original = native(n(6) as u32);
            let result = w.interact_item(&mut p, true);
            errors.extend(inventory(&w, &p, &c, &before));
            if result != v[14].starts_with("Success") {
                errors.push("result".into())
            }
            let key = v[15];
            let mut rng = w
                .random_loot
                .get(&original)
                .copied()
                .unwrap_or_else(|| crate::worldgen::Xoroshiro::keyed_sequence(w.seed, key));
            if rng.next_long() as i64 != v[16].parse::<i64>().unwrap() {
                errors.push("keyed source RNG".into())
            }
            bad += usize::from(!errors.is_empty());
            report += &format!("{i}\t{errors:?}\n");
        }
        println!("source_dry_plant_manual_bucket=36 failures={bad}");
        assert_eq!(bad, 0, "{report}")
    }
    #[test]
    fn source_acacia_sapling_manual_bucket_when_supplied() {
        let Some(cases) = parse(
            "XYO_SOURCE_ACACIA_SAPLING_MANUAL_BUCKET",
            "E63FB746BE3BF70F7252119E571B77967918D7F10CC5A014717F028E32F5DF67",
        ) else {
            return;
        };
        assert_eq!(cases.len(), 24);
        let mut report = String::new();
        let mut bad = 0;
        for (i, c) in cases {
            let v = c.row.split('\t').collect::<Vec<_>>();
            let n = |j: usize| v[j].parse::<usize>().unwrap();
            let b = n(3);
            let (mut w, before) = fixture(n(6) as u32, false, DIRT, false);
            let mut p = player([BUCKET, WATER_BUCKET, LAVA_BUCKET][b], 1);
            if v[4] == "true" {
                p.pose = PlayerPose::Crouching
            }
            if n(5) == 1 {
                p.x = 16.03;
                p.z = 8.03;
            }
            let state = crate::fluid_runtime::runtime_block(&w, O, w.get(O.0, O.1, O.2));
            let e = crate::manual_bucket::eligibility(state);
            assert_eq!(
                e.can_replace(crate::fluid::FluidKind::Water),
                v[7] == "true"
            );
            assert_eq!(e.can_replace(crate::fluid::FluidKind::Lava), v[8] == "true");
            let hit = w.hit_with_sources(p.eye(), p.direction(), 4.5, b == 0);
            let mut errors = Vec::new();
            let dest = (
                v[10].parse().unwrap(),
                v[11].parse().unwrap(),
                v[12].parse().unwrap(),
            );
            if !hit.is_some_and(|h| rel(h.block) == dest && h.face == (0, 1, 0)) {
                errors.push(format!("ray {hit:?} vs {dest:?}"))
            }
            let original = native(n(6) as u32);
            let result = w.interact_item(&mut p, true);
            errors.extend(inventory(&w, &p, &c, &before));
            if result != v[14].starts_with("Success") {
                errors.push("result".into())
            }
            let key = v[15];
            let mut rng = w
                .random_loot
                .get(&original)
                .copied()
                .unwrap_or_else(|| crate::worldgen::Xoroshiro::keyed_sequence(w.seed, key));
            if rng.next_long() as i64 != v[16].parse::<i64>().unwrap() {
                errors.push("keyed source RNG".into())
            }
            bad += usize::from(!errors.is_empty());
            report += &format!("{i}\t{errors:?}\n");
        }
        println!("source_acacia_sapling_manual_bucket=24 failures={bad}");
        assert_eq!(bad, 0, "{report}")
    }
    #[test]
    fn source_jungle_cocoa_manual_bucket_when_supplied() {
        let Some(cases) = parse(
            "XYO_SOURCE_JUNGLE_COCOA_MANUAL_BUCKET",
            "38AC87C12B101B4538ECF1C48321C89EE614E827C81C1B7F19E8A8898446518D",
        ) else {
            return;
        };
        assert_eq!(cases.len(), 168);
        let mut report = String::new();
        let mut bad = 0;
        for (i, c) in cases {
            let v = c.row.split('\t').collect::<Vec<_>>();
            let n = |j: usize| v[j].parse::<usize>().unwrap();
            let b = n(3);
            let (mut w, mut before) = fixture(n(6) as u32, false, DIRT, false);
            let cocoa=crate::cocoa::Cocoa::decode(native(n(6) as u32));
            if let Some(c)=cocoa { let d=c.facing.vector();let pp=at(d);assert!(w.set(pp,crate::jungle_tree::LOG_Y));before.insert(d,raw(&w,pp)); }
            let mut p = player([BUCKET, WATER_BUCKET, LAVA_BUCKET][b], 1);
            if v[4] == "true" {
                p.pose = PlayerPose::Crouching
            }
            if n(5) == 1 {
                p.x = 16.03;
                p.z = 8.03;
            } else if let Some(c)=cocoa {let d=c.facing.vector();p.x+=d.0 as f32*0.3125;p.z+=d.2 as f32*0.3125;}
            let state = crate::fluid_runtime::runtime_block(&w, O, w.get(O.0, O.1, O.2));
            let e = crate::manual_bucket::eligibility(state);
            assert_eq!(
                e.can_replace(crate::fluid::FluidKind::Water),
                v[7] == "true"
            );
            assert_eq!(e.can_replace(crate::fluid::FluidKind::Lava), v[8] == "true");
            let hit = w.hit_with_sources(p.eye(), p.direction(), 4.5, b == 0);
            let mut errors = Vec::new();
            let dest = (
                v[10].parse().unwrap(),
                v[11].parse().unwrap(),
                v[12].parse().unwrap(),
            );
            if !hit.is_some_and(|h| rel(h.block) == dest && h.face == (0, 1, 0)) {
                errors.push(format!("ray {hit:?} vs {dest:?}"))
            }
            let original = native(n(6) as u32);
            let result = w.interact_item(&mut p, true);
            errors.extend(inventory(&w, &p, &c, &before));
            if result != v[14].starts_with("Success") {
                errors.push("result".into())
            }
            let key = v[15];
            let mut rng = w
                .random_loot
                .get(&original)
                .copied()
                .unwrap_or_else(|| crate::worldgen::Xoroshiro::keyed_sequence(w.seed, key));
            if rng.next_long() as i64 != v[16].parse::<i64>().unwrap() {
                errors.push("keyed source RNG".into())
            }
            bad += usize::from(!errors.is_empty());
            report += &format!("{i}\t{errors:?}\n");
        }
        println!("source_jungle_cocoa_manual_bucket=168 failures={bad}");
        assert_eq!(bad, 0, "{report}")
    }
    #[test]
    fn source_inside_fluid_ray_when_supplied() {
        use sha2::{Digest, Sha256};
        let Ok(path) = std::env::var("XYO_SOURCE_INSIDE_FLUID_RAY") else {
            return;
        };
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(
            format!("{:X}", Sha256::digest(&bytes)),
            "3B6AA6E67D475801D6AD03C27BF73E00D1B534D0213480E12E7C1E1B915E34DE"
        );
        let mut cases = BTreeMap::<usize, Expected>::new();
        let mut rays = BTreeMap::<usize, Vec<String>>::new();
        let mut results = BTreeMap::<usize, bool>::new();
        let mut count = [0; 7];
        for line in String::from_utf8(bytes).unwrap().lines() {
            let v = line.split('\t').collect::<Vec<_>>();
            if matches!(v[0], "WORLD" | "END") {
                continue;
            }
            let id = v[1].parse::<usize>().unwrap();
            let pos = |j: usize| {
                (
                    v[j].parse().unwrap(),
                    v[j + 1].parse().unwrap(),
                    v[j + 2].parse().unwrap(),
                )
            };
            let n = |j: usize| v[j].parse::<u32>().unwrap();
            match v[0] {
                "C" => {
                    assert!(
                        cases
                            .insert(
                                id,
                                Expected {
                                    row: line.into(),
                                    ..Default::default()
                                }
                            )
                            .is_none()
                    );
                    count[0] += 1
                }
                "H" => {
                    rays.entry(id).or_default().push(line.into());
                    count[1] += 1
                }
                "B" => {
                    assert!(results.insert(id, v[2].starts_with("Success")).is_none());
                    count[2] += 1
                }
                "D" => {
                    cases
                        .get_mut(&id)
                        .unwrap()
                        .changes
                        .insert(pos(2), (n(5), n(6)));
                    count[3] += 1
                }
                "Q" => {
                    let c = cases.get_mut(&id).unwrap();
                    assert_eq!(v[9], "NORMAL");
                    if v[2] == "fluid" {
                        c.fluid
                            .push((n(8) as u64, pos(4), v[7] == "minecraft:lava"))
                    } else {
                        c.block.push((n(8) as u64, pos(4), v[7].into()))
                    }
                    count[4] += 1
                }
                "I" => {
                    cases.get_mut(&id).unwrap().drops.push((
                        v[2].into(),
                        n(3) as u8,
                        [
                            v[4].parse().unwrap(),
                            v[5].parse().unwrap(),
                            v[6].parse().unwrap(),
                        ],
                    ));
                    count[5] += 1
                }
                "R" => {
                    let c = cases.get_mut(&id).unwrap();
                    c.target = n(2);
                    assert_eq!(
                        (c.fluid.len(), c.block.len(), c.drops.len()),
                        (n(3) as usize, n(4) as usize, n(5) as usize)
                    );
                    c.rng = v[6].parse().unwrap();
                    c.item = v[7].into();
                    c.count = n(8) as u8;
                    count[6] += 1
                }
                _ => panic!("{line}"),
            }
        }
        assert_eq!(
            (count[0], count[1], count[2], count[3], count[4], count[6]),
            (243, 1215, 243, 201, 218, 243)
        );
        let mut report = String::new();
        let (mut bad, mut clear, mut ray_bad, mut game_bad) = (0, 0, 0, 0);
        for (i, c) in cases {
            let v = c.row.split('\t').collect::<Vec<_>>();
            let b = v[4].parse::<usize>().unwrap();
            let (mut w, mut before) = fixture(v[5].parse().unwrap(), false, STONE, false);
            for y in [-1, -2] {
                for x in -1..=1 {
                    for z in -1..=1 {
                        reset_raw(&mut w, &mut before, (x, y, z), AIR)
                    }
                }
            }
            for q in [(0, -3, 0), (0, 0, 2), (0, 0, -2), (0, 2, 0)] {
                reset_raw(&mut w, &mut before, q, STONE)
            }
            let eye = [
                v[9].parse::<f64>().unwrap() + 16.,
                v[10].parse::<f64>().unwrap() + 160.,
                v[11].parse::<f64>().unwrap() + 8.,
            ];
            let end = [
                v[12].parse::<f64>().unwrap() + 16.,
                v[13].parse::<f64>().unwrap() + 160.,
                v[14].parse::<f64>().unwrap() + 8.,
            ];
            let reach = v[17].parse::<f64>().unwrap();
            let dir = std::array::from_fn::<_, 3, _>(|k| (end[k] - eye[k]) / reach);
            let mut p = player([BUCKET, WATER_BUCKET, LAVA_BUCKET][b], 1);
            p.yaw = v[15].parse::<f32>().unwrap() + 180.;
            p.pitch = -v[16].parse::<f32>().unwrap();
            let pos = [eye[0], eye[1] - p.pose.eye() as f64, eye[2]];
            p.x = pos[0] as f32;
            p.y = pos[1] as f32;
            p.z = pos[2] as f32;
            p.motion_position = Some(pos);
            clear += usize::from(v[8] == "true");
            let mut errors = Vec::new();
            let mut rb = 0;
            for h in &rays[&i] {
                let h = h.split('\t').collect::<Vec<_>>();
                if !matches!(h[2], "SOURCE_ONLY" | "NONE" | "ITEM_POV") {
                    continue;
                }
                let source = h[2] == "SOURCE_ONLY" || (h[2] == "ITEM_POV" && b == 0);
                let actual = w.hit_with_sources_precise(eye, dir, reach, source);
                let expected = if h[3] == "BLOCK" {
                    Some((
                        (
                            h[4].parse().unwrap(),
                            h[5].parse().unwrap(),
                            h[6].parse().unwrap(),
                        ),
                        match h[7] {
                            "north" => (0, 0, -1),
                            "south" => (0, 0, 1),
                            "east" => (1, 0, 0),
                            "west" => (-1, 0, 0),
                            "up" => (0, 1, 0),
                            "down" => (0, -1, 0),
                            _ => panic!("{h:?}"),
                        },
                        h[9].parse::<f64>().unwrap() - h[5].parse::<f64>().unwrap(),
                    ))
                } else {
                    None
                };
                let eq = match (actual, expected) {
                    (None, None) => true,
                    (Some(a), Some((p, f, y))) => {
                        rel(a.block) == p
                            && a.face == f
                            && (f64::from(a.local_y) - y).abs() < 0.000025
                    }
                    _ => false,
                };
                if !eq {
                    rb += 1;
                    errors.push(format!(
                        "{} ray {:?} expected {:?} inside={}",
                        h[2], actual, expected, h[11]
                    ));
                }
            }
            ray_bad += rb;
            let result = w.interact_item(&mut p, true);
            let mut g = inventory(&w, &p, &c, &before);
            if result != results[&i] {
                g.push(format!("result {result} != {}", results[&i]));
            }
            game_bad += usize::from(!g.is_empty());
            errors.extend(g);
            bad += usize::from(!errors.is_empty());
            report += &format!(
                "{i}\tmode={}\ttest={}\tbucket={b}\tclear={}\t{errors:?}\n",
                v[2], v[3], v[8]
            );
        }
        assert_eq!(clear, 198);
        if let Ok(out) = std::env::var("XYO_INSIDE_FLUID_RAY_REPORT") {
            std::fs::write(out, &report).unwrap()
        }
        println!(
            "source_inside_fluid_ray243_cases729_combined_rays198_clear201_changes218_ticks_exact ray_mismatches={ray_bad} gameplay_mismatches={game_bad} cases_failed={bad}"
        );
        assert_eq!((bad, ray_bad, game_bad), (0, 0, 0), "{report}");
    }
    fn reset_raw(w: &mut World, before: &mut BTreeMap<Pos, u32>, q: Pos, b: NativeId) {
        let p = at(q);
        w.edits.insert(p, b);
        w.chunks.get_mut(&World::key(p.0, p.2)).unwrap().set(
            p.0.rem_euclid(16),
            p.1,
            p.2.rem_euclid(16),
            b,
        );
        before.insert(q, raw(w, p));
    }
    #[test]
    fn source_manual_contained_bucket_when_supplied() {
        let Some(cases) = parse(
            "XYO_SOURCE_MANUAL_CONTAINED_BUCKET",
            "6EA6003405CA66629893605CD65EDA766583EFF70772A30923B0FF12634436B4",
        ) else {
            return;
        };
        assert_eq!(cases.len(), 48);
        let mut bad = 0;
        let mut report = String::new();
        for (i, c) in cases {
            let v = c.row.split('\t').collect::<Vec<_>>();
            let k = v[2].parse::<usize>().unwrap();
            let wet = v[3] == "true";
            let kind = if v[4] == "0" {
                crate::fluid::FluidKind::Water
            } else {
                crate::fluid::FluidKind::Lava
            };
            let source = native(v[6].parse().unwrap());
            let (mut w, mut before) = fixture(
                v[6].parse().unwrap(),
                k == 0,
                if k >= 3 { CLAY } else { STONE },
                false,
            );
            if k == 1 {
                reset_raw(&mut w, &mut before, (0, 1, 0), STONE)
            }
            if k == 3 {
                let mut s = crate::small_dripleaf::Small::decode(source).unwrap();
                s.upper = true;
                reset_raw(&mut w, &mut before, (0, 1, 0), s.encode());
            }
            if k == 5 {
                let mut s = crate::big_dripleaf::Big::decode(source).unwrap();
                s.wet = false;
                s.tilt = Some(crate::big_dripleaf::Tilt::None);
                reset_raw(&mut w, &mut before, (0, 1, 0), s.encode());
            }
            let mut p = player(
                if kind == crate::fluid::FluidKind::Water {
                    WATER_BUCKET
                } else {
                    LAVA_BUCKET
                },
                1,
            );
            if v[5] == "true" {
                p.pose = PlayerPose::Crouching
            }
            let result = w.empty_liquid_bucket(O, kind);
            let mut errors = inventory(&w, &p, &c, &before);
            if result != (v[7] == "true") {
                errors.push("emptyContents result".into())
            }
            let mut rng = w
                .random_loot
                .get(&source)
                .copied()
                .unwrap_or_else(|| crate::worldgen::Xoroshiro::keyed_sequence(w.seed, v[8]));
            if rng.next_long() as i64 != v[9].parse::<i64>().unwrap() {
                errors.push("keyed source RNG".into())
            }
            bad += usize::from(!errors.is_empty());
            report += &format!("{i}\t{k}\t{wet}\t{errors:?}\n");
        }
        if let Ok(path) = std::env::var("XYO_MANUAL_CONTAINED_BUCKET_REPORT") {
            std::fs::write(path, &report).unwrap()
        }
        println!("source_manual_contained_bucket=48 failures={bad}");
        assert_eq!(bad, 0, "{report}")
    }
    #[test]
    fn source_wet_break_and_bucket_stack_when_supplied() {
        let Some(cases) = parse(
            "XYO_SOURCE_WET_HAND_BUCKET_STACK",
            "596EDF3B2B89D3DE6971CAD825AAE5B448868424A23648DA1160429D8E40A945",
        ) else {
            return;
        };
        assert_eq!(cases.len(), 21);
        let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
        let mut reference = crate::assets::Reference::open(&jar, None, &[]).unwrap();
        let loot = crate::mining::Loot::load(&mut reference);
        let mut bad = 0;
        let mut report = String::new();
        for (i, c) in cases {
            let v = c.row.split('\t').collect::<Vec<_>>();
            let (mut w, before);
            let mut p;
            let mut errors = Vec::new();
            if v[0] == "K" {
                (w, before) = fixture(v[3].parse().unwrap(), false, STONE, false);
                p = player(AIR, 0);
                p.grounded = true;
                let name = crate::palette::game_state(w.get(O.0, O.1, O.2))
                    .name
                    .clone();
                assert_eq!(
                    crate::mining::progress(&name, true, false),
                    Some(v[5].parse::<f32>().unwrap())
                );
                let mut mining = crate::mining::Controller::default();
                let mut hit = false;
                for _ in 0..=62 {
                    if mining.tick(&mut w, &mut p, true, &loot) {
                        hit = true;
                        break;
                    }
                }
                if !hit {
                    errors.push("hand mining failed".into())
                }
            } else {
                let raw = if v[2] == "0" { 89 } else { 105 };
                (w, before) = fixture(raw, false, STONE, false);
                p = player(BUCKET, v[3].parse().unwrap());
                p.motion_position = Some([16.5, 161.7, 8.5]);
                if v[4] == "true" {
                    for slot in 0..36 {
                        if slot != 27 {
                            p.set_inventory_stack(slot, ItemStack::new(STONE, 64));
                        }
                    }
                }
                if !w.interact_item(&mut p, true) {
                    errors.push("bucket pickup failed".into())
                }
                let mut slots = BTreeMap::new();
                for slot in 0..36 {
                    let native = if slot < 9 { 27 + slot } else { slot - 9 };
                    let stack = p.inventory_stack(native);
                    if stack.count > 0 {
                        slots.insert(slot, (item_key(stack.id), stack.count));
                    }
                }
                if slots != c.slots {
                    errors.push(format!("inventory slots {slots:?} source {:?}", c.slots))
                }
            }
            errors.extend(inventory(&w, &p, &c, &before));
            bad += usize::from(!errors.is_empty());
            report += &format!("{i}\t{errors:?}\n");
        }
        if let Ok(path) = std::env::var("XYO_WET_HAND_BUCKET_STACK_REPORT") {
            std::fs::write(path, &report).unwrap()
        }
        println!("source_wet_hand_break=9 bucket_stack=12 failures={bad}");
        assert_eq!(bad, 0, "{report}")
    }
    #[test]
    fn source_wet_fence_stair_state_models_save_reopen_when_supplied() {
        if std::env::var_os("XYO_SOURCE_WET_FENCE_STAIR_BUCKET").is_none() {
            return;
        }
        let cat = crate::source_catalog::installed().unwrap();
        let mut count = [0, 0];
        for raw in (5463..=5542).chain(9048..=9079) {
            let st = cat
                .source_block(crate::source_catalog::BLOCK_BASE + raw)
                .unwrap();
            if !matches!(
                st.name.as_str(),
                "minecraft:oak_fence" | "minecraft:oak_stairs"
            ) || st.properties.get("waterlogged").map(String::as_str) != Some("true")
            {
                continue;
            }
            let b = crate::palette::native_projection(st).unwrap();
            assert!(crate::wet_fence_stairs::is_wet(b));
            assert_eq!(
                contained_fluid(b),
                Some((crate::fluid::FluidKind::Water, 0))
            );
            let dry = crate::wet_fence_stairs::with_water(b, false).unwrap();
            assert_eq!(contained_fluid(dry), None);
            assert_eq!(crate::wet_fence_stairs::with_water(dry, true), Some(b));
            count[usize::from(st.name == "minecraft:oak_stairs")] += 1;
        }
        assert_eq!(count, [16, 40]);
        let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
        let mut reference = crate::assets::Reference::open(&jar, None, &[]).unwrap();
        for key in ["oak_fence", "oak_stairs"] {
            let value = reference
                .base_json(&format!("assets/minecraft/blockstates/{key}.json"))
                .unwrap();
            assert!(
                !value.to_string().contains("waterlogged"),
                "Original wet/dry same model predicate {key}"
            );
        }
        let mut w = World::new_flat(
            0,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![AIR],
            },
        );
        for x in 0..=1 {
            w.load_chunk((x, 0));
        }
        let mut states = Vec::new();
        for (i, b) in [crate::wet_fence_stairs::FENCE_WET]
            .into_iter()
            .chain(crate::wet_fence_stairs::STAIRS_WET)
            .enumerate()
        {
            let q = (9 + i as i32 * 2, 160, 8);
            assert!(w.set((q.0, q.1 - 1, q.2), STONE));
            assert!(w.set(q, b));
            states.push((q, b));
        }
        assert!(w.set((8, 160, 8), STONE));
        w.water_running = true;
        w.water_tick = 100;
        w.water_queue = crate::fluid::WaterQueue::new();
        for &(q, _) in &states {
            w.schedule_fluid(q, crate::fluid::FluidKind::Water)
        }
        let pending = w.water_queue.pending.clone();
        let snapshot = states
            .iter()
            .map(|&(q, b)| {
                (
                    raw(&w, q),
                    w.boxes(q),
                    w.collision_boxes(q),
                    w.fence_mask(q),
                    contained_fluid(b),
                )
            })
            .collect::<Vec<_>>();
        let mut p = player(BUCKET, 1);
        p.pitch = -89.;
        let path = std::env::temp_dir().join(format!(
            "source-wet-fence-stair-nine-{}-isolated.xyo",
            std::process::id()
        ));
        assert!(!path.exists());
        w.save(&path, &p).unwrap();
        let (mut restored, rp) = World::restore(&path).unwrap();
        for x in 0..=1 {
            restored.load_chunk((x, 0));
        }
        assert_eq!(restored.water_tick, 100);
        assert_eq!(restored.water_queue.pending, pending);
        assert_eq!(rp.inventory_stack(27), p.inventory_stack(27));
        for (i, &(q, b)) in states.iter().enumerate() {
            assert_eq!(restored.get(q.0, q.1, q.2), b);
            assert_eq!(
                (
                    raw(&restored, q),
                    restored.boxes(q),
                    restored.collision_boxes(q),
                    restored.fence_mask(q),
                    contained_fluid(b)
                ),
                snapshot[i]
            );
        }
        std::fs::remove_file(path).unwrap();
        println!(
            "source_wet_fence16_stair40_original_state_projection_model_key_nine_save_reopen_pending_exact=true"
        );
    }
}

#[cfg(test)]
#[path = "world_mixed_scheduler_tests.rs"]
mod source_mixed_scheduler_tests;

#[cfg(test)]
#[path = "world_fluid_unload_tests.rs"]
mod source_fluid_unload_tests;

#[test]
fn source_cactus_v39_migration_when_supplied() {
    let Ok(dir) = std::env::var("XYO_CACTUS_WORLDGEN_REFERENCE") else {
        return;
    };
    let root = std::path::PathBuf::from(&dir);
    let table = root.with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    let a = (89, 144);
    let b = (90, 144);
    let expected = std::fs::read_to_string(root.join("source-cactus-positive-89-144-forward.tsv"))
        .unwrap()
        .lines()
        .filter_map(|l| {
            let v = l.split('\t').collect::<Vec<_>>();
            if v[0] == "B" && v[5] == "Block{minecraft:cactus}[age=0]" {
                Some((
                    v[1].parse::<i32>().unwrap(),
                    v[2].parse::<i32>().unwrap(),
                    v[3].parse::<i32>().unwrap(),
                ))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(expected.len(), 7);
    let mut new = World::new_source(open(2641).unwrap().enable_v39().unwrap());
    new.load_chunk(a);
    new.load_chunk(b);
    assert_eq!(
        new.source_generator_marker(),
        Some("overworld_source_cactus_v39")
    );
    for &(x, y, z) in &expected {
        assert_eq!(
            new.get(x, y, z),
            crate::cactus::START,
            "Natural original cactus coordinate {x},{y},{z}"
        );
    }
    let mut actual = std::collections::BTreeMap::new();
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = new.get(x, y, z);
                    if crate::cactus::is(id) {
                        actual.insert((x, y, z), id);
                    }
                }
            }
        }
    }
    assert!(actual.len() >= 7);
    let queue = new.leaf_queue.encode();
    let path = std::env::temp_dir().join(format!("cactus-v39-{}-isolated.xyo", std::process::id()));
    let p = new.spawn();
    new.save(&path, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(
        reopened.source_generator_marker(),
        Some("overworld_source_cactus_v39")
    );
    assert_eq!(reopened.leaf_queue.encode(), queue);
    for (&(x, y, z), &id) in &actual {
        assert_eq!(reopened.get(x, y, z), id);
    }
    let mut old = World::new_source(open(2641).unwrap().enable_v38().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut restored, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        restored.source_generator_marker(),
        Some("overworld_source_sugar_cane_v38")
    );
    old.load_chunk(b);
    restored.load_chunk(a);
    restored.load_chunk(b);
    let mut compared = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = old.get(x, y, z);
                    assert_eq!(restored.get(x, y, z), id, "Old v38 generator border");
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(restored.get(edit.0, edit.1, edit.2), PLANK);
    for &(x, y, z) in &expected {
        assert!(!crate::cactus::is(restored.get(x, y, z)));
    }
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v39_natural_cactus_source_coordinates={} actual_sample={} old_v38_border_cells_preserved={compared} save_reopen_and_queue_exact=true",
        expected.len(),
        actual.len()
    );
}

#[test]
fn source_blue_ice_water_and_frost_neighbor_events_when_supplied() {
    use crate::cracking_ice as ice;
    use sha2::{Digest, Sha256};
    let Ok(file) = std::env::var("XYO_BLUE_ICE_WATER_SOURCE_FILE") else {
        return;
    };
    let bytes = std::fs::read(file).unwrap();
    assert_eq!(
        format!("{:X}", Sha256::digest(&bytes)),
        "FF638220BB2F77599C85C698F936896A97118E12C6002ACA8CC5C1127B75BB7D"
    );
    let target = (16, 112, 8);
    let make = || {
        let mut w = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![STONE; 65],
            },
        );
        w.load_chunk((0, 0));
        w.load_chunk((1, 0));
        w.begin_water_clock();
        w
    };
    // Source fixture explicitly writes Blue Ice with flags2|16|32 and no neighbor
    // event. Test-only raw setup represents that saved/static state; actual
    // gameplay positive and removal controls route through World::set.
    let suppress_blue = |w: &mut World, p: Pos| {
        assert_eq!(w.get(p.0, p.1, p.2), AIR);
        w.edits.insert(p, BLUE_ICE);
        let key = World::key(p.0, p.2);
        w.chunks.get_mut(&key).unwrap().set(
            p.0.rem_euclid(CHUNK),
            p.1,
            p.2.rem_euclid(CHUNK),
            BLUE_ICE,
        );
    };
    let water_delay = |w: &World, p: Pos| {
        w.water_queue
            .pending
            .iter()
            .find_map(|(&(due, _), &at)| (at == p).then_some(due as i64 - w.water_tick as i64))
            .unwrap_or(-1)
    };
    let mut c = [0usize; 3];
    let mut reopens = 0;
    for line in std::str::from_utf8(&bytes).unwrap().lines() {
        let f = line.split('\t').collect::<Vec<_>>();
        let n = |i: usize| f[i].parse::<u32>().unwrap();
        match f[0] {
            "B" => {
                let (x, y, z) = ice::source_fixture_direction(f[1]);
                let adjacent = (target.0 + x, target.1 + y, target.2 + z);
                let scene = n(3);
                let mut w = make();
                let water = WATER_START + n(2);
                w.weather_rng = crate::weather::LegacyWeatherRng::seeded(17);
                if scene == 0 {
                    suppress_blue(&mut w, adjacent);
                    assert!(w.set(target, water));
                } else {
                    assert!(w.set(target, water));
                    if scene == 1 || scene >= 3 {
                        w.water_queue = crate::fluid::WaterQueue::new();
                    }
                    if scene == 2 {
                        w.water_queue.schedule(target, w.water_tick + 3);
                    }
                    if scene <= 2 {
                        assert!(w.set(adjacent, BLUE_ICE));
                    } else {
                        suppress_blue(&mut w, adjacent);
                        if scene == 4 {
                            assert!(w.set(adjacent, AIR));
                        }
                    }
                }
                assert_eq!(
                    ice::source_raw_id(w.get(target.0, target.1, target.2)),
                    n(4),
                    "{line}"
                );
                assert_eq!(
                    ice::source_raw_id(w.get(adjacent.0, adjacent.1, adjacent.2)),
                    n(5),
                    "{line}"
                );
                assert_eq!(
                    water_delay(&w, target),
                    f[6].parse::<i64>().unwrap(),
                    "{line}"
                );
                assert_eq!(
                    ice::source_pending_delay(&w, target, ice::BRITTLE),
                    f[7].parse::<i64>().unwrap(),
                    "{line}"
                );
                assert_eq!(
                    {
                        let mut r = w.weather_rng;
                        r.next_long()
                    },
                    f[8].parse::<i64>().unwrap(),
                    "{line}"
                );
                if scene == 2 || scene == 3 {
                    let save = std::env::temp_dir().join(format!(
                        "cracking-ice-blue-queue-{}-{}.xyo",
                        std::process::id(),
                        c[0]
                    ));
                    assert!(!save.exists());
                    let p = w.spawn_survival();
                    let old = w.get(target.0, target.1, target.2);
                    let queue = (
                        w.water_queue.pending.clone(),
                        w.water_queue.positions.clone(),
                        w.water_queue.sequence,
                    );
                    let blockq = w.leaf_queue.clone();
                    w.save(&save, &p).unwrap();
                    let (mut reopened, _) = World::restore(&save).unwrap();
                    reopened.load_chunk((0, 0));
                    reopened.load_chunk((1, 0));
                    assert_eq!(reopened.get(target.0, target.1, target.2), old);
                    assert_eq!(
                        (
                            reopened.water_queue.pending,
                            reopened.water_queue.positions,
                            reopened.water_queue.sequence
                        ),
                        queue
                    );
                    assert_eq!(reopened.leaf_queue, blockq);
                    assert!(reopened.water_running);
                    std::fs::remove_file(save).unwrap();
                    reopens += 1;
                }
                c[0] += 1;
            }
            "R" => {
                let mut w = make();
                assert!(w.set(target, ice::FROSTED + n(1)));
                let dirs = [(-1, 0, 0), (1, 0, 0), (0, 0, -1)];
                for &(x, y, z) in dirs.iter().take(n(2) as usize) {
                    assert!(w.set((target.0 + x, target.1 + y, target.2 + z), ice::FROSTED))
                }
                let scene = n(3);
                if scene == 1 {
                    assert!(w.set((target.0, target.1, target.2 + 1), STONE));
                }
                w.leaf_queue = Default::default();
                w.water_queue = crate::fluid::WaterQueue::new();
                w.weather_rng = crate::weather::LegacyWeatherRng::seeded(17);
                assert!(w.set(
                    if scene == 0 {
                        (target.0 - 1, target.1, target.2)
                    } else {
                        (target.0, target.1, target.2 + 1)
                    },
                    AIR
                ));
                for (p, col) in [
                    (target, 4),
                    ((target.0 + 1, target.1, target.2), 5),
                    ((target.0, target.1, target.2 - 1), 6),
                ] {
                    assert_eq!(ice::source_raw_id(w.get(p.0, p.1, p.2)), n(col), "{line}");
                }
                assert_eq!(
                    ice::source_pending_delay(&w, target, ice::FROSTED),
                    f[7].parse::<i64>().unwrap(),
                    "{line}"
                );
                assert_eq!(
                    water_delay(&w, target),
                    f[8].parse::<i64>().unwrap(),
                    "{line}"
                );
                assert_eq!(
                    {
                        let mut r = w.weather_rng;
                        r.next_long()
                    },
                    f[9].parse::<i64>().unwrap(),
                    "{line}"
                );
                c[1] += 1;
            }
            "M" => {
                let raw = n(1);
                if !ice::is(crate::source_catalog::BLOCK_BASE + raw) {
                    continue;
                }
                let b = crate::source_catalog::BLOCK_BASE + raw;
                let src = crate::palette::game_state(b);
                let (h, hand) = crate::mining::hardness(&src.name).unwrap();
                assert_eq!(h, f[4].parse::<f32>().unwrap(), "{line}");
                assert_eq!(block_friction(b), f[5].parse::<f32>().unwrap());
                assert_eq!(hand, f[7] == "false");
                assert_eq!(f[6], "false");
                assert_eq!(f[8], "1");
                c[2] += 1;
            }
            _ => panic!("{line}"),
        }
    }
    assert_eq!(c, [150, 24, 8]);
    assert_eq!(reopens, 60);
    println!(
        "source_blue_ice_actual_native_events150_frost_neighbor24_metadata8_pending_water60_save_reopen_exact=true"
    );
}

#[test]
fn source_ice_melt_first_fluid_tick_bridge_when_supplied() {
    use sha2::{Digest, Sha256};
    let Ok(path) = std::env::var("XYO_SOURCE_ICE_MELT_FLUID_BRIDGE") else {
        return;
    };
    let bytes = std::fs::read(path).unwrap();
    assert_eq!(
        format!("{:X}", Sha256::digest(&bytes)),
        "B45CC10A9A75AE209AEB8CDFBF67E02C427809A4FA31B51917692270E4145CD5"
    );
    let text = std::str::from_utf8(&bytes).unwrap();
    let origin = (16, 160, 8);
    let at = |p: Pos| (p.0 + origin.0, p.1 + origin.1, p.2 + origin.2);
    let rel = |p: Pos| (p.0 - origin.0, p.1 - origin.1, p.2 - origin.2);
    let cat = crate::source_catalog::installed().unwrap();
    let raw = |w: &World, p: Pos| {
        cat.source_block_id(&crate::palette::effective_state(w, p, w.get(p.0, p.1, p.2)))
            .unwrap()
            - crate::source_catalog::BLOCK_BASE
    };
    let rows = |tag: &str, id: usize, t: i32| {
        text.lines()
            .filter(move |line| {
                let mut v = line.split('\t');
                v.next() == Some(tag)
                    && v.next().and_then(|i| i.parse::<usize>().ok()) == Some(id)
                    && v.next().and_then(|i| i.parse::<i32>().ok()) == Some(t)
            })
            .collect::<Vec<_>>()
    };
    let mut report = String::new();
    let mut counts = [0; 5];
    let mut failures = 0;
    for line in text.lines().filter(|l| l.starts_with("C\t")) {
        let c = line.split('\t').collect::<Vec<_>>();
        let id = c[1].parse::<usize>().unwrap();
        let kind = c[2].parse::<u8>().unwrap();
        let light = c[3].parse::<u8>().unwrap();
        let seed = c[4].parse::<u64>().unwrap();
        let source_raw = c[5].parse::<u32>().unwrap();
        let start = c[6].parse::<u64>().unwrap();
        let due = c[7].parse::<u64>().unwrap();
        counts[0] += 1;
        let mut w = World::new_flat(
            0,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![AIR],
            },
        );
        let mut before = BTreeMap::new();
        for y in -2i32..=4 {
            for z in -2i32..=2 {
                for x in -2i32..=2 {
                    let q = (x, y, z);
                    let b = if y == -1 || (y == 0 && (x.abs() == 2 || z.abs() == 2)) {
                        STONE
                    } else {
                        AIR
                    };
                    w.edits.insert(at(q), b);
                }
            }
        }
        for cx in 0..=1 {
            w.load_chunk((cx, 0));
        }
        w.water_running = true;
        w.water_tick = start;
        w.water_queue = crate::fluid::WaterQueue::new();
        w.lava_queue = crate::fluid::WaterQueue::new();
        w.leaf_queue = crate::oak_leaves::Queue::default();
        w.leaf_queue.tick = start;
        w.weather_rng = crate::weather::LegacyWeatherRng::seeded(seed);
        let b = crate::palette::native_projection(
            cat.source_block(crate::source_catalog::BLOCK_BASE + source_raw)
                .unwrap(),
        )
        .unwrap();
        assert!(w.set(origin, b));
        for y in -2..=4 {
            for z in -2..=2 {
                for x in -2..=2 {
                    let q = (x, y, z);
                    before.insert(q, raw(&w, at(q)));
                }
            }
        }
        // Source LevelTicks fixture jumps its gameTime to the original scheduled due.
        // The raw light is an explicit source oracle input, as in the Java light-layer
        // control, not a claim of natural-world equivalent lighting for this fixture.
        for t in -1..=6i32 {
            let mut events = Vec::<(char, Pos, String)>::new();
            let now = if t < 0 { start } else { due + t as u64 };
            if t >= 0 {
                w.water_tick = now;
                w.leaf_queue.tick = now - 1;
                if t == 0 && kind == 1 && crate::ice_block::random_melt(light) {
                    assert!(w.set(origin, WATER_START));
                }
                let ready = w
                    .leaf_queue
                    .begin_tick_species_if(|p, _| w.chunks.contains_key(&World::key(p.0, p.2)));
                for (p, k) in ready {
                    let name = crate::palette::game_state(k).name.clone();
                    events.push(('B', rel(p), name));
                    if k == crate::cracking_ice::FROSTED {
                        crate::cracking_ice::scheduled_frost(&mut w, p, light)
                    } else {
                        assert_eq!(k, crate::cracking_ice::BRITTLE);
                    }
                }
                if t == 0 && kind == 2 {
                    assert!(crate::cracking_ice::brittle_step(&mut w, origin));
                }
                w.dispatch_mixed_fluid_current(None, |_, event| {
                    events.push((
                        'F',
                        rel(event.pos),
                        if event.kind == crate::fluid::FluidKind::Water {
                            "minecraft:water".into()
                        } else {
                            "minecraft:lava".into()
                        },
                    ));
                });
            }
            let ts = rows("T", id, t);
            assert_eq!(ts.len(), 1);
            let v = ts[0].split('\t').collect::<Vec<_>>();
            assert_eq!(v[5].parse::<u8>().unwrap(), light);
            assert_eq!(v[6].parse::<u8>().unwrap(), light);
            counts[1] += 1;
            let ds = rows("D", id, t);
            counts[2] += ds.len();
            let want = ds
                .into_iter()
                .map(|l| {
                    let v = l.split('\t').collect::<Vec<_>>();
                    (
                        (
                            v[3].parse().unwrap(),
                            v[4].parse().unwrap(),
                            v[5].parse().unwrap(),
                        ),
                        (v[6].parse().unwrap(), v[7].parse().unwrap()),
                    )
                })
                .collect::<BTreeMap<Pos, (u32, u32)>>();
            let actual = before
                .iter()
                .filter_map(|(&q, &old)| {
                    let new = raw(&w, at(q));
                    (old != new).then_some((q, (old, new)))
                })
                .collect::<BTreeMap<_, _>>();
            let qs = rows("Q", id, t);
            counts[3] += qs.len();
            let want_q = qs
                .into_iter()
                .map(|l| {
                    let v = l.split('\t').collect::<Vec<_>>();
                    assert_eq!(v[10], "NORMAL");
                    (
                        v[3].chars().next().unwrap(),
                        (
                            v[5].parse().unwrap(),
                            v[6].parse().unwrap(),
                            v[7].parse().unwrap(),
                        ),
                        v[8].to_owned(),
                        v[9].parse::<u64>().unwrap(),
                    )
                })
                .collect::<Vec<_>>();
            let mut actual_q = w
                .water_queue
                .pending
                .iter()
                .map(|(&(d, s), &p)| (d, s, rel(p), "minecraft:water".to_owned()))
                .chain(
                    w.lava_queue
                        .pending
                        .iter()
                        .map(|(&(d, s), &p)| (d, s, rel(p), "minecraft:lava".to_owned())),
                )
                .collect::<Vec<_>>();
            actual_q.sort_by_key(|v| (v.0, v.1));
            let mut q = actual_q
                .into_iter()
                .map(|(d, _, p, name)| ('F', p, name, d))
                .collect::<Vec<_>>();
            q.extend(w.leaf_queue.encode().lines().filter_map(|l| {
                let v = l.split_whitespace().collect::<Vec<_>>();
                if v[0] != "leaf_tick" {
                    return None;
                }
                let k = v
                    .get(6)
                    .map(|v| v.parse::<NativeId>().unwrap())
                    .unwrap_or(LEAVES);
                Some((
                    'B',
                    rel((
                        v[1].parse().unwrap(),
                        v[2].parse().unwrap(),
                        v[3].parse().unwrap(),
                    )),
                    crate::palette::game_state(k).name.clone(),
                    v[4].parse().unwrap(),
                ))
            }));
            let es = rows("E", id, t);
            counts[4] += es.len();
            let want_events = es
                .into_iter()
                .map(|l| {
                    let v = l.split('\t').collect::<Vec<_>>();
                    (
                        v[3].chars().next().unwrap(),
                        (
                            v[4].parse().unwrap(),
                            v[5].parse().unwrap(),
                            v[6].parse().unwrap(),
                        ),
                        v[7].to_owned(),
                    )
                })
                .collect::<Vec<_>>();
            let mut rng = w.weather_rng;
            let state = (w.water_tick, raw(&w, origin), rng.next_long());
            let expected = (
                v[3].parse().unwrap(),
                v[4].parse().unwrap(),
                v[7].parse().unwrap(),
            );
            let ok = state == expected
                && actual == want
                && q == want_q
                && events == want_events
                && w.water_deferred == 0;
            if !ok {
                failures += 1;
            }
            report += &format!(
                "{id}\t{t}\tok={ok}\tstate={state:?}/{expected:?}\tdelta={actual:?}/{want:?}\tqueues={q:?}/{want_q:?}\tevents={events:?}/{want_events:?}\tdeferred={}\n",
                w.water_deferred
            );
        }
    }
    assert_eq!(counts, [12, 96, 88, 106, 8]);
    if let Ok(out) = std::env::var("XYO_ICE_MELT_BRIDGE_REPORT") {
        std::fs::write(out, &report).unwrap();
    }
    println!(
        "source_ice_melt_fluid_bridge12_cases96_states88_deltas106_queues8_callbacks_exact failures={failures}"
    );
    assert_eq!(failures, 0, "{report}");
}
#[test]
fn source_dry_vegetation_shared_rng_meal_and_source_drop_when_supplied() {
    use crate::dry_vegetation as dry;
    use sha2::{Digest, Sha256};
    let Ok(path) = std::env::var("XYO_DRY_MEAL_DROP_SOURCE_FILE") else {
        return;
    };
    let raw = std::fs::read(path).unwrap();
    assert_eq!(
        format!("{:X}", Sha256::digest(&raw)),
        "B2444333DA93B131219BCE66A079FF07AD7E292D16213ED913C1C6938952FBE9"
    );
    let rows = std::str::from_utf8(&raw)
        .unwrap()
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let source_state = |s: &str| match s.parse::<u32>().unwrap() {
        0 => AIR,
        1 => STONE,
        n => crate::source_catalog::BLOCK_BASE + n,
    };
    let peek = |w: &World| {
        let mut r = w.weather_rng;
        r.next_long() as i64
    };
    let mut r = crate::assets::Reference::open(
        &std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),
        None,
        &[],
    )
    .unwrap();
    let tables = crate::mining::Loot::load(&mut r);
    let mut counts = [0; 3];
    let target = (15, 112, 8);
    let mut setup = |seed: u64, b: NativeId| {
        let mut w = World::new_flat(
            seed,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![STONE; 65],
            },
        );
        w.load_chunk((0, 0));
        w.load_chunk((1, 0));
        w.set((15, 111, 8), SAND);
        w.set(target, b);
        let mut p = w.spawn();
        p.x = 15.5;
        p.y = 114.;
        p.z = 8.5;
        p.yaw = 0.;
        p.pitch = -89.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.selected = 0;
        (w, p)
    };
    for scene in 0..5 {
        for seed in [0u64, 17, 2641] {
            let (mut w, mut p) = setup(seed, dry::SHORT);
            for (i, d) in dry::HORIZONTAL.into_iter().enumerate() {
                let q = (target.0 + d.0, target.1, target.2 + d.2);
                w.set((q.0, q.1 - 1, q.2), if scene == 1 { STONE } else { SAND });
                if scene == 2 || scene == 3 && i != 1 || scene == 4 && i == 0 {
                    w.set(q, STONE);
                }
            }
            p.set_inventory_stack(
                27,
                ItemStack::new(crate::lichen_interactions::BONE_MEAL, 12),
            );
            w.weather_rng = crate::weather::LegacyWeatherRng::seeded(seed);
            for v in rows.iter().filter(|v| {
                v[0] == "G"
                    && v[1].parse::<usize>().unwrap() == scene
                    && v[2].parse::<u64>().unwrap() == seed
            }) {
                assert_eq!(w.get(15, 112, 8), source_state(v[4]));
                assert_eq!(peek(&w), v[8].parse::<i64>().unwrap());
                let ok = w.interact_item(&mut p, true);
                assert_eq!(ok, v[5] == "true", "{v:?}");
                assert_eq!(p.inventory_stack(27).count, v[6].parse::<u8>().unwrap());
                assert_eq!(w.get(15, 112, 8), source_state(v[7]));
                assert_eq!(peek(&w), v[9].parse::<i64>().unwrap());
                for (i, d) in dry::HORIZONTAL.into_iter().enumerate() {
                    assert_eq!(
                        w.get(15 + d.0, 112, 8 + d.2),
                        source_state(v[10 + i]),
                        "{v:?}"
                    );
                }
                counts[0] += 1;
            }
        }
    }
    for scene in 0..4 {
        for seed in [0u64, 17, 2641, 3901] {
            let (mut w, mut p) = setup(seed, dry::DEAD);
            w.weather_rng = crate::weather::LegacyWeatherRng::seeded(seed);
            let v = rows
                .iter()
                .find(|v| {
                    v[0] == "D"
                        && v[1].parse::<usize>().unwrap() == scene
                        && v[2].parse::<u64>().unwrap() == seed
                })
                .unwrap();
            assert_eq!(peek(&w), v[5].parse::<i64>().unwrap());
            if scene <= 1 {
                assert!(w.set((15, 111, 8), if scene == 0 { AIR } else { STONE }));
            } else {
                p.set_inventory_stack(
                    27,
                    ItemStack::new(
                        if scene == 2 {
                            AIR
                        } else {
                            crate::lichen::SHEARS
                        },
                        1,
                    ),
                );
                let mut mine = crate::mining::Controller::default();
                assert!(mine.tick(&mut w, &mut p, true, &tables));
            }
            assert_eq!(w.get(15, 112, 8), source_state(v[3]));
            assert_eq!(w.drops.len(), v[4].parse::<usize>().unwrap());
            assert_eq!(peek(&w), v[6].parse::<i64>().unwrap(), "{v:?}");
            let mut loot = w.random_loot.get(&dry::DEAD).cloned().unwrap_or_else(|| {
                crate::worldgen::Xoroshiro::keyed_sequence(seed, "minecraft:blocks/dead_bush")
            });
            assert_eq!(
                loot.next_long() as i64,
                v[7].parse::<i64>().unwrap(),
                "{v:?}"
            );
            for (row, drop) in rows
                .iter()
                .filter(|v| {
                    v[0] == "I"
                        && v[1].parse::<usize>().unwrap() == scene
                        && v[2].parse::<u64>().unwrap() == seed
                })
                .zip(&w.drops)
            {
                assert_eq!(drop.stack.id, crate::craft::item_id(row[3]).unwrap());
                assert_eq!(drop.stack.count, row[4].parse::<u8>().unwrap());
                for i in 0..3 {
                    assert!((drop.body.pos[i] - row[5 + i].parse::<f64>().unwrap()).abs() < 1e-12);
                }
                assert_eq!(drop.body.velocity[1], 0.2);
                assert!(drop.body.velocity[0].abs() <= 0.1 && drop.body.velocity[2].abs() <= 0.1);
                counts[2] += 1;
            }
            counts[1] += 1;
        }
    }
    assert_eq!((counts[0], counts[1]), (105, 16));
    assert_eq!(counts[2], rows.iter().filter(|v| v[0] == "I").count());
    println!(
        "source_dry_vegetation actual shared_rng_meal={} drop_cases={} original_world_xyz={} empty_stack_draws_included=true separate_entity_rng_ranges=true",
        counts[0], counts[1], counts[2]
    );
}
#[test]
fn source_dry_vegetation_runtime_when_supplied() {
    use crate::dry_vegetation as d;
    let Ok(dir) = std::env::var("XYO_DRY_VEGETATION_RUNTIME_REFERENCE") else {
        return;
    };
    let text = std::fs::read_to_string(
        std::path::Path::new(&dir).join("source-dry-vegetation-runtime.tsv"),
    )
    .unwrap();
    let mut w = None;
    let mut seed = 0;
    let (mut rows, mut reopens) = (0, 0);
    let pos = (15, 111, 8);
    for l in text.lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        if v[0] == "H" {
            seed = v[1].parse::<u64>().unwrap();
            continue;
        }
        if v[0] != "R" {
            continue;
        }
        let b = crate::source_catalog::BLOCK_BASE + v[1].parse::<u32>().unwrap();
        let scene = v[2].parse::<u32>().unwrap();
        if scene == 0 {
            let mut a = World::new_flat(
                seed,
                FlatSpec {
                    min: -64,
                    height: 384,
                    layers: vec![STONE; 65],
                },
            );
            a.load_chunk((0, 0));
            a.load_chunk((1, 0));
            w = Some(a);
        }
        let a = w.as_mut().unwrap();
        a.set((15, 110, 8), SAND);
        a.set(pos, b);
        a.drops.clear();
        match scene % 4 {
            0 => {
                a.set((15, 110, 8), AIR);
            }
            1 => {
                a.set((15, 110, 8), STONE);
            }
            2 => {
                a.set((15, 110, 8), RED_SAND);
            }
            _ => {
                a.set((16, 111, 8), STONE);
                a.set((16, 111, 8), AIR);
            }
        }
        let exp = v[3].parse::<u32>().unwrap();
        assert_eq!(
            a.get(15, 111, 8),
            if exp == 0 {
                AIR
            } else {
                crate::source_catalog::BLOCK_BASE + exp
            },
            "{l} state"
        );
        assert_eq!(
            a.drops
                .iter()
                .filter(|e| e.stack.id == STICK)
                .map(|e| e.stack.count as u32)
                .sum::<u32>(),
            v[4].parse::<u32>().unwrap(),
            "{l} sticks"
        );
        assert_eq!(
            a.drops
                .iter()
                .filter(|e| e.stack.id == d::item(b).unwrap())
                .map(|e| e.stack.count as u32)
                .sum::<u32>(),
            v[5].parse::<u32>().unwrap(),
            "{l} plant"
        );
        let name = crate::mining::random_key(b).unwrap();
        let rng = a
            .random_loot
            .entry(b)
            .or_insert_with(|| crate::worldgen::Xoroshiro::keyed_sequence(seed, name));
        assert_eq!(
            rng.next_long() as i64,
            v[6].parse::<i64>().unwrap(),
            "{l} random sequence"
        );
        if scene == 31 {
            let path =
                std::env::temp_dir().join(format!("dry-veg-{}-isolated.xyo", std::process::id()));
            let player = a.spawn();
            let expected = a.random_loot.clone();
            a.save(&path, &player).unwrap();
            let (mut restored, _) = World::restore(&path).unwrap();
            restored.load_chunk((0, 0));
            restored.load_chunk((1, 0));
            assert_eq!(
                restored
                    .random_loot
                    .iter()
                    .map(|(k, v)| (*k, v.words()))
                    .collect::<BTreeMap<_, _>>(),
                expected
                    .iter()
                    .map(|(k, v)| (*k, v.words()))
                    .collect::<BTreeMap<_, _>>()
            );
            *a = restored;
            std::fs::remove_file(path).unwrap();
            reopens += 1;
        }
        rows += 1;
    }
    assert_eq!((rows, reopens), (192, 3));
    println!(
        "source_dry_vegetation_runtime exact_support_loss_rows={rows} original_keyed_sequence_reopen={reopens} cross_chunk_side_and_valid_support_control=true"
    );
}

#[test]
fn source_dry_vegetation_v40_migration_when_supplied() {
    let Ok(dir) = std::env::var("XYO_DRY_VEGETATION_WORLDGEN_REFERENCE") else {
        return;
    };
    let root = std::path::PathBuf::from(dir);
    let table = root.with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    use crate::dry_vegetation as d;
    let a = (106, 140);
    let b = (107, 140);
    let expected = std::fs::read_to_string(root.join("source-dry-positive-106-140-forward.tsv"))
        .unwrap()
        .lines()
        .filter_map(|line| {
            let v = line.split('\t').collect::<Vec<_>>();
            if v[0] != "B" {
                return None;
            }
            let id = match v[5] {
                "dead_bush" => d::DEAD,
                "short_dry_grass" => d::SHORT,
                "tall_dry_grass" => d::TALL,
                _ => return None,
            };
            Some((
                (
                    v[1].parse::<i32>().unwrap(),
                    v[2].parse::<i32>().unwrap(),
                    v[3].parse::<i32>().unwrap(),
                ),
                id,
            ))
        })
        .collect::<BTreeMap<_, _>>();
    assert_eq!(expected.len(), 12);
    assert_eq!(expected.values().filter(|&&id| id == d::DEAD).count(), 1);
    assert_eq!(expected.values().filter(|&&id| id == d::SHORT).count(), 6);
    assert_eq!(expected.values().filter(|&&id| id == d::TALL).count(), 5);
    let mut new = World::new_source(open(2641).unwrap().enable_v40().unwrap());
    new.load_chunk(a);
    new.load_chunk(b);
    assert_eq!(
        new.source_generator_marker(),
        Some("overworld_source_dry_vegetation_v40")
    );
    for (&(x, y, z), &id) in &expected {
        assert_eq!(new.get(x, y, z), id, "Original dry vegetation {x},{y},{z}");
    }
    let mut actual = BTreeMap::new();
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = new.get(x, y, z);
                    if d::is(id) {
                        actual.insert((x, y, z), id);
                    }
                }
            }
        }
    }
    let queue = new.leaf_queue.encode();
    let path = std::env::temp_dir().join(format!("dry-v40-{}-isolated.xyo", std::process::id()));
    let player = new.spawn();
    new.save(&path, &player).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(
        reopened.source_generator_marker(),
        Some("overworld_source_dry_vegetation_v40")
    );
    assert_eq!(reopened.leaf_queue.encode(), queue);
    for (&(x, y, z), &id) in &actual {
        assert_eq!(reopened.get(x, y, z), id);
    }
    let mut old = World::new_source(open(2641).unwrap().enable_v39().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut restored, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        restored.source_generator_marker(),
        Some("overworld_source_cactus_v39")
    );
    old.load_chunk(b);
    restored.load_chunk(a);
    restored.load_chunk(b);
    let mut compared = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        restored.get(x, y, z),
                        old.get(x, y, z),
                        "Old v39 border at {x},{y},{z}"
                    );
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(restored.get(edit.0, edit.1, edit.2), PLANK);
    for &(x, y, z) in expected.keys() {
        assert!(!d::is(restored.get(x, y, z)));
    }
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v40_natural_dry_original_coordinates={} actual_sample={} old_v39_border_cells_preserved={compared} save_reopen_and_queue_exact=true",
        expected.len(),
        actual.len()
    );
}

#[test]
fn source_dry_vegetation_roof_single_cell_when_supplied() {
    use crate::dry_vegetation as d;
    use sha2::{Digest, Sha256};
    let Ok(path) = std::env::var("XYO_DRY_ROOF_MEAL_SOURCE_FILE") else {
        return;
    };
    let raw = std::fs::read(path).unwrap();
    assert_eq!(
        format!("{:X}", Sha256::digest(&raw)),
        "CD55E3C0A0D8026BD3BE970F2B057CF8FB90C879EC089FDBA2CD32F6B7ADA0CD"
    );
    let rows = std::str::from_utf8(&raw)
        .unwrap()
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 27);
    let state = |s: &str| match s.parse::<u32>().unwrap() {
        0 => AIR,
        1 => STONE,
        n => crate::source_catalog::BLOCK_BASE + n,
    };
    let p0 = (15, 112, 8);
    let mut matched = 0;
    for mode in 0..2 {
        for seed in [0u64, 17, 2641] {
            let mut w = World::new_flat(
                seed,
                FlatSpec {
                    min: -64,
                    height: 384,
                    layers: vec![STONE; 65],
                },
            );
            w.load_chunk((0, 0));
            w.load_chunk((1, 0));
            w.set((15, 111, 8), SAND);
            w.set(p0, d::SHORT);
            if mode == 1 {
                assert!(w.set((15, 113, 8), STONE));
            }
            for (i, off) in d::HORIZONTAL.into_iter().enumerate() {
                let q = (p0.0 + off.0, p0.1, p0.2 + off.2);
                w.set((q.0, q.1 - 1, q.2), SAND);
                if i != 1 {
                    assert!(w.set(q, STONE));
                }
            }
            let mut p = w.spawn();
            p.x = 18.5;
            p.y = 112.5;
            p.z = 8.5;
            let eye = p.eye();
            let dx = 15.5 - eye[0];
            let dy = 112.3 - eye[1];
            let dz = 8.5 - eye[2];
            p.yaw = dx.atan2(-dz).to_degrees();
            p.pitch = dy.atan2((dx * dx + dz * dz).sqrt()).to_degrees();
            p.motion_position = None;
            p.motion_velocity = None;
            p.selected = 0;
            p.set_inventory_stack(27, ItemStack::new(crate::lichen_interactions::BONE_MEAL, 5));
            w.weather_rng = crate::weather::LegacyWeatherRng::seeded(seed);
            for r in rows.iter().filter(|r| {
                r[1].parse::<usize>().unwrap() == mode && r[2].parse::<u64>().unwrap() == seed
            }) {
                assert_eq!(w.get(15, 112, 8), state(r[4]));
                assert_eq!(w.get(15, 113, 8), state(r[5]));
                assert_eq!(p.inventory_stack(27).count, r[6].parse::<u8>().unwrap());
                let mut rng = w.weather_rng;
                assert_eq!(rng.next_long() as i64, r[11].parse::<i64>().unwrap());
                assert_eq!(w.hit(p.eye(), p.direction(), 5.).unwrap().block, p0);
                assert_eq!(w.interact_item(&mut p, true), r[7] == "true", "{r:?}");
                assert_eq!(w.get(15, 112, 8), state(r[8]));
                assert_eq!(w.get(15, 113, 8), state(r[9]));
                assert_eq!(p.inventory_stack(27).count, r[10].parse::<u8>().unwrap());
                let mut rng = w.weather_rng;
                assert_eq!(rng.next_long() as i64, r[12].parse::<i64>().unwrap());
                assert_eq!(w.get(16, 112, 8), state(r[13]));
                matched += 1;
            }
        }
    }
    // Original Java glass roof has identical source mechanics, but glass is not yet a playable Native block.
    let mut glass = 0;
    for r in rows.iter().filter(|r| r[1] == "2") {
        let peer = rows
            .iter()
            .find(|v| v[1] == "1" && v[2] == r[2] && v[3] == r[3])
            .unwrap();
        assert_eq!(r[5], "661");
        assert_eq!(r[9], "661");
        for i in [2, 3, 4, 6, 7, 8, 10, 11, 12, 13] {
            assert_eq!(r[i], peer[i]);
        }
        glass += 1;
    }
    assert_eq!((matched, glass), (18, 9));
    println!(
        "source_dry_roof27_java_rows_actual_native18_air_stone_single_cell_roof_preserved_east_only_reject_exact_rng=true source_glass9_semantics_only_not_native_playable=true"
    );
}
#[test]
fn source_acacia_sapling_native_runtime_when_supplied() {
    let Ok(_) = std::env::var("XYO_ACACIA_SAPLING_REFERENCE") else {
        return;
    };
    use crate::acacia_tree as acacia;
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    let a = (15, 111, 8);
    for dx in -8..=8 {
        for dz in -8..=8 {
            w.set((a.0 + dx, a.1 - 1, a.2 + dz), GRASS);
        }
    }
    let mut p = w.spawn();
    p.x = 15.5;
    p.y = 113.;
    p.z = 8.5;
    p.yaw = 0.;
    p.pitch = -89.;
    p.motion_position = None;
    p.motion_velocity = None;
    p.grounded = true;
    p.selected = 0;
    p.set_inventory_stack(27, ItemStack::new(acacia::SAPLING_ITEM, 3));
    assert!(w.interact_item(&mut p, true));
    assert_eq!(w.get(a.0, a.1, a.2), acacia::SAPLING_0);
    assert_eq!(p.inventory_stack(27).count, 2);
    w.set((a.0, a.1 - 1, a.2), AIR);
    assert_eq!(w.get(a.0, a.1, a.2), AIR);
    assert_eq!(
        w.drops.last().unwrap().stack,
        ItemStack::new(acacia::SAPLING_ITEM, 1)
    );
    w.set((a.0, a.1 - 1, a.2), GRASS);
    assert!(w.set(a, acacia::SAPLING_1));
    assert!(w.set((a.0, a.1 + 3, a.2), STONE));
    p.x = 15.5;
    p.y = 109.6;
    p.z = 11.5;
    p.yaw = 0.;
    p.pitch = 0.;
    p.set_inventory_stack(
        27,
        ItemStack::new(crate::lichen_interactions::BONE_MEAL, 20),
    );
    w.weather_rng = crate::weather::LegacyWeatherRng::seeded(-31i64 as u64);
    assert!(w.interact_item(&mut p, true));
    assert_eq!(p.inventory_stack(27).count, 19);
    assert_eq!(w.get(a.0, a.1, a.2), acacia::SAPLING_1);
    assert_eq!(w.weather_rng.state, 23607028676891);
    let path =
        std::env::temp_dir().join(format!("acacia-sapling-native-{}.xyo", std::process::id()));
    w.save(&path, &p).unwrap();
    let (mut w, mut p) = World::restore(&path).unwrap();
    w.load_chunk((0, 0));
    w.load_chunk((1, 0));
    assert_eq!(w.weather_rng.state, 23607028676891);
    assert!(w.set((a.0, a.1 + 3, a.2), AIR));
    assert!(w.interact_item(&mut p, true));
    assert_eq!(p.inventory_stack(27).count, 18);
    assert_eq!(w.get(a.0, a.1, a.2), acacia::LOG_Y);
    assert_eq!(w.weather_rng.state, 33105364509212);
    let source_dir =
        std::path::PathBuf::from(std::env::var("XYO_ACACIA_SAPLING_REFERENCE").unwrap());
    let rows = std::fs::read_to_string(source_dir.join("source-sapling-retry.tsv")).unwrap();
    let mut source_count = 0;
    let mut source_started = false;
    for line in rows.lines() {
        let v = line.split('\t').collect::<Vec<_>>();
        if v[0] == "R" {
            if v[1] != "-31" {
                if source_started {
                    break;
                }
                continue;
            }
            source_started = true;
        } else if source_started && v[0] == "B" {
            let p = (
                a.0 + v[1].parse::<i32>().unwrap(),
                a.1 + v[2].parse::<i32>().unwrap(),
                a.2 + v[3].parse::<i32>().unwrap(),
            );
            assert_eq!(
                w.get(p.0, p.1, p.2),
                crate::acacia_sapling::source_id(v[4]),
                "Original -31 real rightclick acacia {line}"
            );
            source_count += 1;
        }
    }
    assert!(source_count > 30);
    println!("source_acacia_actual_right_click_tree_states={source_count}");

    w.save(&path, &p).unwrap();
    let (r, _) = World::restore(&path).unwrap();
    assert_eq!(r.get(a.0, a.1, a.2), acacia::LOG_Y);
    assert_eq!(r.weather_rng, w.weather_rng);
    std::fs::remove_file(path).unwrap();
    let dir = std::path::PathBuf::from(std::env::var("XYO_RUNTIME_LIGHT_PROFILES").unwrap());
    let light = crate::lightblocks::LocalBlockLight::load(&dir).unwrap();
    let mut seed = crate::farm::FarmRandom::new(-31i64 as u64);
    let at = seed.position(0, 112, 0);
    assert_eq!(seed.next_int(7), 0);
    for (time, lit) in [(6000, false), (18000, false), (18000, true)] {
        let mut v = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![STONE; 65],
            },
        );
        v.stream(8., 8., 2);
        v.clock.total = time;
        v.set((at.0, at.1 - 1, at.2), GRASS);
        v.set(at, acacia::SAPLING_0);
        if lit {
            v.set((at.0 + 1, at.1 + 1, at.2), GLOWSTONE);
        }
        v.farm_random = Some(crate::farm::FarmRandom::new(-31i64 as u64));
        v.advance_frozen_random_tick(&light).unwrap();
        assert_eq!(
            v.get(at.0, at.1, at.2),
            if time == 6000 || lit {
                acacia::SAPLING_1
            } else {
                acacia::SAPLING_0
            }
        );
    }
    println!(
        "source_acacia_actual_shared_level_rng=true source_acacia_actual_placement=true support_loss_acacia_sapling_drop=true blocked_retry_bonemeal_actual_rightclick=true exact_rng_23607028676891_33105364509212=true save_reopen_exact=true source_random_day_dark_block_light_dispatch=true"
    );
}

#[test]
fn source_savanna_v41_native_migration_when_supplied() {
    let Ok(dir) = std::env::var("XYO_SAVANNA_WORLDGEN_REFERENCE") else {
        return;
    };
    let root = std::path::PathBuf::from(dir);
    let table = root.with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| crate::worldgen::SourceTerrain::open(&jar, None, &table, seed);
    use crate::acacia_tree as ac;
    let a = (-160, 118);
    let b = (-159, 118);
    let expected = std::fs::read_to_string(root.join("source-savanna-160-118-forward.tsv"))
        .unwrap()
        .lines()
        .filter_map(|line| {
            let v = line.split('\t').collect::<Vec<_>>();
            if v[0] != "B" {
                return None;
            }
            let id = if v[5].starts_with("Block{minecraft:acacia_log}") {
                if v[5].contains("axis=x") {
                    ac::LOG_X
                } else if v[5].contains("axis=y") {
                    ac::LOG_Y
                } else if v[5].contains("axis=z") {
                    ac::LOG_Z
                } else {
                    panic!("Unexpected log {}", v[5])
                }
            } else if v[5].starts_with("Block{minecraft:acacia_leaves}") {
                let d = v[5]
                    .split("distance=")
                    .nth(1)
                    .unwrap()
                    .split(',')
                    .next()
                    .unwrap()
                    .parse::<u8>()
                    .unwrap();
                ac::leaf_id(crate::oak_leaves::Leaf {
                    distance: d,
                    persistent: v[5].contains("persistent=true"),
                    wet: v[5].contains("waterlogged=true"),
                })
            } else {
                return None;
            };
            Some((
                (
                    v[1].parse::<i32>().unwrap(),
                    v[2].parse::<i32>().unwrap(),
                    v[3].parse::<i32>().unwrap(),
                ),
                id,
            ))
        })
        .collect::<BTreeMap<_, _>>();
    assert_eq!(expected.len(), 88);
    let mut fresh = World::new_source(open(2641).unwrap().enable_v41().unwrap());
    fresh.load_chunk(a);
    fresh.load_chunk(b);
    assert_eq!(
        fresh.source_generator_marker(),
        Some("overworld_source_savanna_trees_v41")
    );
    for (&(x, y, z), &id) in &expected {
        assert_eq!(fresh.get(x, y, z), id, "Source Savanna {x},{y},{z}");
    }
    let mut actual = BTreeMap::new();
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    let id = fresh.get(x, y, z);
                    if ac::is_playable(id) {
                        actual.insert((x, y, z), id);
                    }
                }
            }
        }
    }
    let queue = fresh.leaf_queue.encode();
    let path =
        std::env::temp_dir().join(format!("savanna-v41-{}-isolated.xyo", std::process::id()));
    let p = fresh.spawn();
    fresh.save(&path, &p).unwrap();
    let (mut reopened, _) = World::restore_with_source(&path, open).unwrap();
    reopened.load_chunk(a);
    reopened.load_chunk(b);
    assert_eq!(
        reopened.source_generator_marker(),
        Some("overworld_source_savanna_trees_v41")
    );
    assert_eq!(reopened.leaf_queue.encode(), queue);
    for (&(x, y, z), &id) in &actual {
        assert_eq!(reopened.get(x, y, z), id);
    }
    let mut old = World::new_source(open(2641).unwrap().enable_v40().unwrap());
    old.load_chunk(a);
    let edit = (a.0 * 16 + 15, 110, a.1 * 16 + 8);
    assert!(old.set(edit, PLANK));
    assert!(!old.chunks.contains_key(&b));
    let p = old.spawn();
    old.save(&path, &p).unwrap();
    let (mut restored, _) = World::restore_with_source(&path, open).unwrap();
    assert_eq!(
        restored.source_generator_marker(),
        Some("overworld_source_dry_vegetation_v40")
    );
    old.load_chunk(b);
    restored.load_chunk(a);
    restored.load_chunk(b);
    let mut compared = 0;
    for cx in a.0..=b.0 {
        for x in cx * 16..cx * 16 + 16 {
            for z in a.1 * 16..a.1 * 16 + 16 {
                for y in -64..320 {
                    assert_eq!(
                        restored.get(x, y, z),
                        old.get(x, y, z),
                        "Old v40 border at {x},{y},{z}"
                    );
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(restored.get(edit.0, edit.1, edit.2), PLANK);
    for &(x, y, z) in expected.keys() {
        assert!(!ac::is_playable(restored.get(x, y, z)));
    }
    std::fs::remove_file(path).unwrap();
    println!(
        "source_v41_natural_acacia_original_coordinates={} actual_sample={} old_v40_border_cells_preserved={compared} save_reopen_and_queue_exact=true",
        expected.len(),
        actual.len()
    );
}
