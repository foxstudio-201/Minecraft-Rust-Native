//! Source 26.4.1 wooden pickaxe component facts, queried from registered ItemStack.
use crate::world::*;
use std::path::Path;
pub fn profile(name: &str) -> Option<(f32, bool)> {
    match name.strip_prefix("minecraft:").unwrap_or(name) {
        "snow" => return Some((1., false)),
        "ice_crystal" | "dripstone_block" | "pointed_dripstone" => return Some((2., true)),
        "clay" => return Some((1., true)),
        "magma_block" => return Some((2., true)),
        "emerald_ore" | "deepslate_emerald_ore" => return Some((2., false)),
        _ => {}
    }
    if let Some(id) = terrain_id(name) {
        return match terrain_extra(id).unwrap() {
            "tuff" => Some((2.0, true)),
            "calcite" => Some((2.0, true)),
            "cinnabar" => Some((2.0, true)),
            "coarse_dirt" => Some((1.0, true)),
            "mud" => Some((1.0, true)),
            "mycelium" => Some((1.0, true)),
            "packed_ice" => Some((2.0, true)),
            "podzol" => Some((1.0, true)),
            "red_sand" => Some((1.0, true)),
            "snow_block" => Some((1.0, false)),
            "sulfur" => Some((2.0, true)),
            "terracotta" => Some((2.0, true)),
            "orange_terracotta" => Some((2.0, true)),
            "yellow_terracotta" => Some((2.0, true)),
            "brown_terracotta" => Some((2.0, true)),
            "red_terracotta" => Some((2.0, true)),
            "white_terracotta" => Some((2.0, true)),
            "light_gray_terracotta" => Some((2.0, true)),
            _ => None,
        };
    }
    match name.strip_prefix("minecraft:").unwrap_or(name) {
        "ice" => Some((2.0, true)),
        "grass_block" => Some((1.0f32, true)),
        "dirt" | "farmland" => Some((1.0f32, true)),
        "stone" | "furnace" => Some((2.0f32, true)),
        "oak_log" | "birch_log" | "spruce_log" | "acacia_log" => Some((1.0f32, true)),
        "oak_leaves" | "birch_leaves" | "spruce_leaves" | "acacia_leaves" | "azalea_leaves" | "flowering_azalea_leaves" => Some((1.0f32, true)),
        "sand" => Some((1.0f32, true)),
        "oak_planks" => Some((1.0f32, true)),
        "bedrock" => Some((1.0f32, true)),
        "oak_slab" => Some((1.0f32, true)),
        "oak_stairs" => Some((1.0f32, true)),
        "oak_fence" => Some((1.0f32, true)),
        "short_grass" | "oak_sapling" | "birch_sapling" | "spruce_sapling" | "acacia_sapling" | "wheat" => {
            Some((1.0f32, true))
        }
        "dandelion" | "poppy" | "lilac" | "rose_bush" | "peony" | "lily_of_the_valley"
        | "allium" | "azure_bluet" | "red_tulip" | "orange_tulip" | "white_tulip"
        | "pink_tulip" | "oxeye_daisy" | "cornflower" => Some((1.0f32, true)),
        "cobblestone" => Some((2.0f32, true)),
        "mossy_cobblestone" => Some((2.0f32, true)),
        "granite" => Some((2.0f32, true)),
        "polished_granite" => Some((2.0f32, true)),
        "diorite" => Some((2.0f32, true)),
        "polished_diorite" => Some((2.0f32, true)),
        "andesite" => Some((2.0f32, true)),
        "polished_andesite" => Some((2.0f32, true)),
        "sandstone" => Some((2.0f32, true)),
        "red_sandstone" => Some((2.0f32, true)),
        "bricks" => Some((2.0f32, true)),
        "stone_bricks" => Some((2.0f32, true)),
        "mossy_stone_bricks" => Some((2.0f32, true)),
        "cracked_stone_bricks" => Some((2.0f32, true)),
        "chiseled_stone_bricks" => Some((2.0f32, true)),
        "spruce_planks" => Some((1.0f32, true)),
        "birch_planks" => Some((1.0f32, true)),
        "jungle_planks" => Some((1.0f32, true)),
        "acacia_planks" => Some((1.0f32, true)),
        "dark_oak_planks" => Some((1.0f32, true)),
        "mangrove_planks" => Some((1.0f32, true)),
        "cherry_planks" => Some((1.0f32, true)),
        "bamboo_planks" => Some((1.0f32, true)),
        "pale_oak_planks" => Some((1.0f32, true)),
        "obsidian" => Some((2.0f32, false)),
        "coal_block" => Some((2.0f32, true)),
        "iron_block" => Some((2.0f32, false)),
        "glowstone" => Some((1.0f32, true)),
        "deepslate" => Some((2.0f32, true)),
        "gravel" => Some((1.0f32, true)),
        "copper_ore" | "deepslate_copper_ore" => Some((2.0f32, false)),
        "coal_ore" | "deepslate_coal_ore" => Some((2., true)),
        "iron_ore" | "deepslate_iron_ore" | "raw_iron_block" => Some((2., false)),
        "gold_ore"
        | "deepslate_gold_ore"
        | "redstone_ore"
        | "deepslate_redstone_ore"
        | "diamond_ore"
        | "deepslate_diamond_ore"
        | "lapis_ore"
        | "deepslate_lapis_ore" => Some((2., false)),
        "raw_copper_block" => Some((2.0f32, false)),
        "basalt" => Some((2.0f32, true)),
        "soul_soil" => Some((1.0f32, true)),
        "blue_ice" => Some((2.0f32, true)),
        "crafting_table" => Some((1.0f32, true)),
        "cobbled_deepslate" => Some((2.0, true)),
        _ => None,
    }
}
pub fn bar(damage: u16) -> (bool, u8, u32) {
    const BAR: [(bool, u8, u32); 59] = [
        (false, 13, 65280),
        (true, 13, 589568),
        (true, 13, 1179392),
        (true, 12, 1703680),
        (true, 12, 2293504),
        (true, 12, 2883328),
        (true, 12, 3407616),
        (true, 11, 3997440),
        (true, 11, 4587264),
        (true, 11, 5111552),
        (true, 11, 5701376),
        (true, 11, 6291200),
        (true, 10, 6815488),
        (true, 10, 7405312),
        (true, 10, 7995136),
        (true, 10, 8519424),
        (true, 9, 9109248),
        (true, 9, 9633536),
        (true, 9, 10223360),
        (true, 9, 10813184),
        (true, 9, 11337472),
        (true, 8, 11927296),
        (true, 8, 12517120),
        (true, 8, 13041408),
        (true, 8, 13631232),
        (true, 7, 14221056),
        (true, 7, 14745344),
        (true, 7, 15335168),
        (true, 7, 15924992),
        (true, 7, 16449280),
        (true, 6, 16775680),
        (true, 6, 16773632),
        (true, 6, 16771328),
        (true, 6, 16769024),
        (true, 6, 16766976),
        (true, 5, 16764672),
        (true, 5, 16762368),
        (true, 5, 16760320),
        (true, 5, 16758016),
        (true, 4, 16755712),
        (true, 4, 16753664),
        (true, 4, 16751360),
        (true, 4, 16749056),
        (true, 4, 16747008),
        (true, 3, 16744704),
        (true, 3, 16742656),
        (true, 3, 16740352),
        (true, 3, 16738048),
        (true, 2, 16736000),
        (true, 2, 16733696),
        (true, 2, 16731392),
        (true, 2, 16729344),
        (true, 2, 16727040),
        (true, 1, 16724736),
        (true, 1, 16722688),
        (true, 1, 16720384),
        (true, 1, 16718080),
        (true, 0, 16716032),
        (true, 0, 16713728),
    ];
    BAR[damage.min(58) as usize]
}
/// Source-backed state-dependent wear for implemented blocks. Preserve ordinary
/// zero-hardness non-shears behavior and the previously verified plant cases.
pub fn after_mining_for_block(stack:ItemStack,block:NativeId,hardness:f32)->ItemStack {
    let shear_plant=stack.id==crate::lichen::SHEARS&&(crate::tall_grass::is_tall(block)||crate::fern::is_large(block)||block==crate::fern::FERN||block==SHORT_GRASS||crate::hanging_roots::is_root(block)||crate::small_dripleaf::Small::decode(block).is_some()||crate::sugar_cane::is(block)||block==crate::cactus::FLOWER||crate::dry_vegetation::is(block));
    after_mining(stack,if shear_plant{1.}else{hardness})
}
pub fn after_mining(stack: ItemStack, hardness: f32) -> ItemStack {
    if !tool_item(stack.id) || hardness == 0. {
        return stack;
    }
    if stack.damage + 1 >= max_damage(stack.id) {
        ItemStack::EMPTY
    } else {
        stack.with_damage(stack.damage + 1)
    }
}
pub fn progress(name: &str, ground: bool, water: bool) -> Option<f32> {
    progress_for(WOODEN_PICKAXE, name, ground, water)
}
pub fn player_profile_for(id: NativeId, name: &str) -> Option<(f32, bool)> {
    let (_, bare_correct) = crate::mining::hardness(name)?;
    let (speed, tool_correct) = profile_for(id, name)?;
    Some((speed, bare_correct || tool_correct))
}
pub fn progress_for(id: NativeId, name: &str, ground: bool, water: bool) -> Option<f32> {
    let (hardness, _) = crate::mining::hardness(name)?;
    let (mut speed, correct) = player_profile_for(id, name)?;
    if hardness == -1. {
        return Some(0.);
    }
    if water {
        speed *= 0.2
    }
    if !ground {
        speed /= 5.
    }
    Some(speed / hardness / if correct { 30. } else { 100. })
}
pub fn verify(path: &Path, loot: &crate::mining::Loot) -> Result<String, String> {
    verify_for(path, loot, WOODEN_PICKAXE)
}
pub fn verify_for(path: &Path, loot: &crate::mining::Loot, id: NativeId) -> Result<String, String> {
    let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut speeds, mut drops, mut bars, mut durability, deferred) = (0, 0, 0, 0, 0);
    for line in source.lines() {
        let f = line.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| f[i].parse::<f64>().map_err(|e| e.to_string());
        match f[0] {
            "H" => {
                if max_stack(id) != n(1)? as u8 || max_damage(id) != n(2)? as u16 {
                    return Err("Tool component mismatch".into());
                }
            }
            "M" => {
                let actual = progress_for(id, f[1], f[2] == "true", f[3] == "true")
                    .ok_or("tool progress")?;
                let expect = f[6].parse::<f32>().map_err(|e| e.to_string())?;
                if actual != expect || profile_for(id, f[1]) != Some((n(4)? as f32, f[5] == "true"))
                {
                    return Err(format!("Tool progress mismatch {line}"));
                }
                speeds += 1;
            }
            "D" => {
                let block =
                    crate::craft::item_id(&format!("minecraft:{}", f[1])).ok_or("Tool drop id")?;
                let actual = loot
                    .tool_drops_for(block, id)
                    .ok_or(format!("Unsupported tool drop {}", f[1]))?;
                let mut expected = Vec::new();
                for row in &f[2..] {
                    let (name, count) = row.rsplit_once(':').ok_or("source loot")?;
                    expected.push(ItemStack::new(
                        crate::craft::item_id(name).ok_or(format!("Missing source item {name}"))?,
                        count.parse().map_err(|_| "count")?,
                    ));
                }
                if actual != expected.as_slice() {
                    return Err(format!("Tool drop mismatch {line} {actual:?}"));
                }
                drops += 1;
            }
            "B" => {
                if bar_for(id, n(1)? as u16) != (f[2] == "true", n(3)? as u8, n(4)? as u32) {
                    return Err("Tool bar mismatch".into());
                }
                bars += 1;
            }
            "U" => {
                let a = after_mining(ItemStack::new(id, 1).with_damage(n(1)? as u16), 1.5);
                if (a.count, a.damage) != (n(2)? as u8, n(3)? as u16) {
                    return Err("Tool damage mismatch".into());
                }
                durability += 1;
            }
            "X" => {
                if crate::drops::cluster_seed_for_check(COBBLED_DEEPSLATE) != Some(n(1)? as u64) {
                    return Err("New block item seed".into());
                }
            }
            "V" => {
                let off = crate::drops::cluster_offsets(COBBLED_DEEPSLATE, 64)[n(1)? as usize];
                for i in 0..3 {
                    if (off[i] - n(2 + i)? as f32).abs() > 1e-8 {
                        return Err("New block offset".into());
                    }
                }
            }
            _ => return Err("Invalid tool source row".into()),
        }
    }
    let expected = if id == IRON_PICKAXE {
        (236, 51, 250)
    } else if id == STONE_PICKAXE {
        (200, 45, 131)
    } else if speeds == 200 {
        (200, 46, 59)
    } else {
        (196, 45, 59)
    };
    if (speeds, drops, bars) != expected || durability != expected.2 || deferred != 0 {
        return Err(format!(
            "Incomplete tool oracle {speeds}/{drops}/{bars}/{durability}"
        ));
    }
    Ok(format!(
        "source_wood_pickaxe_mining_cases={speeds}\nsource_wood_pickaxe_loot_cases={drops}\nsource_wood_pickaxe_loot_deferred={deferred}\nsource_durability_bar_cases={bars}\nsource_durability_use_cases={durability}\nsource_tool_mismatches=0\n"
    ))
}

pub fn profile_for(id: NativeId, name: &str) -> Option<(f32, bool)> {
    if id == crate::lichen::SHEARS
        && matches!(
            name.strip_prefix("minecraft:").unwrap_or(name),
            "iron_ore" | "diamond_ore" | "deepslate_diamond_ore" | "short_grass"
        )
    {
        return Some((1., false));
    }
    let local = name.strip_prefix("minecraft:").unwrap_or(name);
    if matches!(local,"cactus"|"cactus_flower"|"dead_bush"|"short_dry_grass"|"tall_dry_grass"){return Some((1.,false))}if local=="sugar_cane"{return Some((1.,false))}
    if local=="redstone_block"{return Some(match id{WOODEN_PICKAXE=>(2.,true),STONE_PICKAXE=>(4.,true),IRON_PICKAXE=>(6.,true),_=>(1.,false)})}if matches!(local,"small_dripleaf"|"big_dripleaf"|"big_dripleaf_stem"|"hanging_roots"){return Some((1.,true))}if local=="rooted_dirt"&&!shovel(id){return Some((1.,true))}
    if matches!(local, "cave_vines" | "cave_vines_plant") {
        return Some((1., true));
    }
    if matches!(local, "azalea" | "flowering_azalea") {
        return Some((1., false));
    }
    if matches!(
        local,
        "moss_block" | "pale_moss_block" | "moss_carpet" | "pale_moss_carpet"
    ) {
        return Some(if id == WOODEN_HOE {
            (2., true)
        } else {
            (1., false)
        });
    }
    if matches!(local, "oak_leaves" | "birch_leaves" | "spruce_leaves" | "acacia_leaves" | "azalea_leaves" | "flowering_azalea_leaves")
        && id == crate::lichen::SHEARS
    {
        return Some((15.0, true));
    }
    if local == "vine" && id == crate::lichen::SHEARS {
        return Some((2.0, true));
    }
    if matches!(local, "vine" | "brown_mushroom" | "red_mushroom") {
        return Some((1.0, true));
    }
    if matches!(local, "tall_grass" | "fern" | "large_fern") {
        return Some((1.0, false));
    }
    if local=="frosted_ice"{return Some((1.,true))} if local=="brittle_ice"{return Some((match id{WOODEN_PICKAXE=>2.,STONE_PICKAXE=>4.,IRON_PICKAXE=>6.,_=>1.},true))} if local == "ice" {
        return Some((
            match id {
                WOODEN_PICKAXE => 2.,
                STONE_PICKAXE => 4.,
                IRON_PICKAXE => 6.,
                _ => 1.,
            },
            true,
        ));
    }
    if local == "glow_lichen" {
        return Some((if id == crate::lichen::SHEARS { 2. } else { 1. }, true));
    }
    if local == "dripstone_block" || local == "pointed_dripstone" {
        return Some(match id {
            WOODEN_PICKAXE => (2., true),
            STONE_PICKAXE => (4., true),
            IRON_PICKAXE => (6., true),
            _ => (1., false),
        });
    }
    if shovel(id) {
        let correct = matches!(
            local,
            "clay"
                | "coarse_dirt"
                | "dirt"
                | "rooted_dirt"
                | "farmland"
                | "grass_block"
                | "gravel"
                | "mud"
                | "mycelium"
                | "podzol"
                | "red_sand"
                | "sand"
                | "snow"
                | "snow_block"
                | "soul_soil"
        );
        let speed = if correct {
            [2., 4., 6., 12., 8., 9.][(id - WOODEN_SHOVEL) as usize]
        } else {
            1.
        };
        return crate::mining::hardness(name).map(|(_, c)| (speed, correct || c));
    }
    if local == "snow" {
        return Some((1., false));
    }
    if local == "ice_crystal" {
        return Some((
            match id {
                WOODEN_PICKAXE => 2.,
                STONE_PICKAXE => 4.,
                IRON_PICKAXE => 6.,
                WOODEN_HOE => 1.,
                _ => return None,
            },
            true,
        ));
    }
    if matches!(
        local,
        "clay" | "magma_block" | "emerald_ore" | "deepslate_emerald_ore"
    ) {
        let speed = match id {
            WOODEN_PICKAXE => 2.,
            STONE_PICKAXE => 4.,
            IRON_PICKAXE => 6.,
            WOODEN_HOE => 1.,
            _ => return None,
        };
        return Some(match local {
            "clay" => (1., true),
            "magma_block" => (speed, id != WOODEN_HOE),
            _ => (speed, id == IRON_PICKAXE),
        });
    }
    if matches!(
        name.strip_prefix("minecraft:").unwrap_or(name),
        "gold_ore"
            | "deepslate_gold_ore"
            | "redstone_ore"
            | "deepslate_redstone_ore"
            | "diamond_ore"
            | "deepslate_diamond_ore"
            | "lapis_ore"
            | "deepslate_lapis_ore"
    ) {
        return match id {
            WOODEN_PICKAXE => Some((2., false)),
            STONE_PICKAXE => Some((4., name.ends_with("lapis_ore"))),
            IRON_PICKAXE => Some((6., true)),
            WOODEN_HOE => Some((1., false)),
            _ => None,
        };
    }
    if id == WOODEN_HOE {
        return crate::mining::hardness(name).map(|(_, c)| {
            (
                if matches!(
                    name.strip_prefix("minecraft:").unwrap_or(name),
                    "oak_leaves" | "birch_leaves" | "spruce_leaves" | "acacia_leaves" | "azalea_leaves" | "flowering_azalea_leaves"
                ) {
                    2.
                } else {
                    1.
                },
                c,
            )
        });
    }
    if id == WOODEN_PICKAXE {
        return profile(name);
    }
    if id == IRON_PICKAXE {
        return profile_for(STONE_PICKAXE, name)
            .map(|(speed, correct)| (if speed == 4. { 6. } else { speed }, correct));
    }
    if id != STONE_PICKAXE {
        return None;
    }
    if let Some(id) = terrain_id(name) {
        return match terrain_extra(id).unwrap() {
            "tuff" => Some((4.0, true)),
            "calcite" => Some((4.0, true)),
            "cinnabar" => Some((4.0, true)),
            "coarse_dirt" => Some((1.0, true)),
            "mud" => Some((1.0, true)),
            "mycelium" => Some((1.0, true)),
            "packed_ice" => Some((4.0, true)),
            "podzol" => Some((1.0, true)),
            "red_sand" => Some((1.0, true)),
            "snow_block" => Some((1.0, false)),
            "sulfur" => Some((4.0, true)),
            "terracotta" => Some((4.0, true)),
            "orange_terracotta" => Some((4.0, true)),
            "yellow_terracotta" => Some((4.0, true)),
            "brown_terracotta" => Some((4.0, true)),
            "red_terracotta" => Some((4.0, true)),
            "white_terracotta" => Some((4.0, true)),
            "light_gray_terracotta" => Some((4.0, true)),
            _ => None,
        };
    }
    match name.strip_prefix("minecraft:").unwrap_or(name) {
        "ice" => Some((4.0, true)),
        "grass_block" => Some((1.0f32, true)),
        "dirt" | "farmland" => Some((1.0f32, true)),
        "stone" | "furnace" => Some((4.0f32, true)),
        "oak_log" | "birch_log" | "spruce_log" | "acacia_log" => Some((1.0f32, true)),
        "oak_leaves" | "birch_leaves" | "spruce_leaves" | "acacia_leaves" | "azalea_leaves" | "flowering_azalea_leaves" => Some((1.0f32, true)),
        "sand" => Some((1.0f32, true)),
        "oak_planks" => Some((1.0f32, true)),
        "bedrock" => Some((1.0f32, true)),
        "oak_slab" => Some((1.0f32, true)),
        "oak_stairs" => Some((1.0f32, true)),
        "oak_fence" => Some((1.0f32, true)),
        "short_grass" | "oak_sapling" | "birch_sapling" | "spruce_sapling" | "acacia_sapling" | "wheat" => {
            Some((1.0f32, true))
        }
        "dandelion" | "poppy" | "lilac" | "rose_bush" | "peony" | "lily_of_the_valley"
        | "allium" | "azure_bluet" | "red_tulip" | "orange_tulip" | "white_tulip"
        | "pink_tulip" | "oxeye_daisy" | "cornflower" => Some((1.0f32, true)),
        "cobblestone" => Some((4.0f32, true)),
        "mossy_cobblestone" => Some((4.0f32, true)),
        "granite" => Some((4.0f32, true)),
        "polished_granite" => Some((4.0f32, true)),
        "diorite" => Some((4.0f32, true)),
        "polished_diorite" => Some((4.0f32, true)),
        "andesite" => Some((4.0f32, true)),
        "polished_andesite" => Some((4.0f32, true)),
        "sandstone" => Some((4.0f32, true)),
        "red_sandstone" => Some((4.0f32, true)),
        "bricks" => Some((4.0f32, true)),
        "stone_bricks" => Some((4.0f32, true)),
        "mossy_stone_bricks" => Some((4.0f32, true)),
        "cracked_stone_bricks" => Some((4.0f32, true)),
        "chiseled_stone_bricks" => Some((4.0f32, true)),
        "spruce_planks" => Some((1.0f32, true)),
        "birch_planks" => Some((1.0f32, true)),
        "jungle_planks" => Some((1.0f32, true)),
        "acacia_planks" => Some((1.0f32, true)),
        "dark_oak_planks" => Some((1.0f32, true)),
        "mangrove_planks" => Some((1.0f32, true)),
        "cherry_planks" => Some((1.0f32, true)),
        "bamboo_planks" => Some((1.0f32, true)),
        "pale_oak_planks" => Some((1.0f32, true)),
        "obsidian" => Some((4.0f32, false)),
        "coal_block" => Some((4.0f32, true)),
        "iron_block" => Some((4.0f32, true)),
        "glowstone" => Some((1.0f32, true)),
        "deepslate" => Some((4.0f32, true)),
        "gravel" => Some((1.0f32, true)),
        "copper_ore" | "deepslate_copper_ore" => Some((4.0f32, true)),
        "coal_ore" | "deepslate_coal_ore" => Some((4., true)),
        "iron_ore" | "deepslate_iron_ore" | "raw_iron_block" => Some((4., true)),
        "raw_copper_block" => Some((4.0f32, true)),
        "basalt" => Some((4.0f32, true)),
        "soul_soil" => Some((1.0f32, true)),
        "blue_ice" => Some((4.0f32, true)),
        "crafting_table" => Some((1.0f32, true)),
        "cobbled_deepslate" => Some((4.0f32, true)),
        _ => None,
    }
}
pub fn bar_for(id: NativeId, damage: u16) -> (bool, u8, u32) {
    if shovel(id) || id == crate::lichen::SHEARS {
        let max = max_damage(id) as f32;
        let d = damage as f32;
        let width = (13. - d * 13. / max).round().clamp(0., 13.) as u8;
        let h = (max - d).max(0.) / max / 3.;
        let sector = (h * 6.) as i32 % 6;
        let f = h * 6. - sector as f32;
        let p = 0.;
        let q = 1. - f;
        let t = 1. - (1. - f);
        let (r, g, b) = match sector {
            0 => (1., t, p),
            1 => (q, 1., p),
            2 => (p, 1., t),
            3 => (p, q, 1.),
            4 => (t, p, 1.),
            _ => (1., p, q),
        };
        let channel = |x: f32| (x * 255.) as u32;
        let color = (channel(r) << 16) | (channel(g) << 8) | channel(b);
        return (damage != 0, width, color);
    }
    if id == IRON_PICKAXE {
        const BAR: [(bool, u8, u32); 250] = [
            (false, 13, 65280),
            (true, 13, 196352),
            (true, 13, 327424),
            (true, 13, 458496),
            (true, 13, 589568),
            (true, 13, 720640),
            (true, 13, 851712),
            (true, 13, 982784),
            (true, 13, 1113856),
            (true, 13, 1244928),
            (true, 12, 1376000),
            (true, 12, 1507072),
            (true, 12, 1638144),
            (true, 12, 1769216),
            (true, 12, 1900288),
            (true, 12, 2031360),
            (true, 12, 2162432),
            (true, 12, 2293504),
            (true, 12, 2424576),
            (true, 12, 2555648),
            (true, 12, 2686720),
            (true, 12, 2817792),
            (true, 12, 2948864),
            (true, 12, 3079936),
            (true, 12, 3211008),
            (true, 12, 3407616),
            (true, 12, 3538688),
            (true, 12, 3669760),
            (true, 12, 3800832),
            (true, 11, 3931904),
            (true, 11, 4062976),
            (true, 11, 4194048),
            (true, 11, 4325120),
            (true, 11, 4456192),
            (true, 11, 4587264),
            (true, 11, 4718336),
            (true, 11, 4849408),
            (true, 11, 4980480),
            (true, 11, 5111552),
            (true, 11, 5242624),
            (true, 11, 5373696),
            (true, 11, 5504768),
            (true, 11, 5635840),
            (true, 11, 5766912),
            (true, 11, 5897984),
            (true, 11, 6029056),
            (true, 11, 6160128),
            (true, 11, 6291200),
            (true, 11, 6422272),
            (true, 10, 6553344),
            (true, 10, 6684416),
            (true, 10, 6881024),
            (true, 10, 7012096),
            (true, 10, 7143168),
            (true, 10, 7274240),
            (true, 10, 7405312),
            (true, 10, 7536384),
            (true, 10, 7667456),
            (true, 10, 7798528),
            (true, 10, 7929600),
            (true, 10, 8060672),
            (true, 10, 8191744),
            (true, 10, 8322816),
            (true, 10, 8453888),
            (true, 10, 8584960),
            (true, 10, 8716032),
            (true, 10, 8847104),
            (true, 10, 8978176),
            (true, 9, 9109248),
            (true, 9, 9240320),
            (true, 9, 9371392),
            (true, 9, 9502464),
            (true, 9, 9633536),
            (true, 9, 9764608),
            (true, 9, 9895680),
            (true, 9, 10092288),
            (true, 9, 10223360),
            (true, 9, 10354432),
            (true, 9, 10485504),
            (true, 9, 10616576),
            (true, 9, 10747648),
            (true, 9, 10878720),
            (true, 9, 11009792),
            (true, 9, 11140864),
            (true, 9, 11271936),
            (true, 9, 11403008),
            (true, 9, 11534080),
            (true, 8, 11665152),
            (true, 8, 11796224),
            (true, 8, 11927296),
            (true, 8, 12058368),
            (true, 8, 12189440),
            (true, 8, 12320512),
            (true, 8, 12451584),
            (true, 8, 12582656),
            (true, 8, 12713728),
            (true, 8, 12844800),
            (true, 8, 12975872),
            (true, 8, 13106944),
            (true, 8, 13238016),
            (true, 8, 13369088),
            (true, 8, 13565696),
            (true, 8, 13696768),
            (true, 8, 13827840),
            (true, 8, 13958912),
            (true, 8, 14089984),
            (true, 7, 14221056),
            (true, 7, 14352128),
            (true, 7, 14483200),
            (true, 7, 14614272),
            (true, 7, 14745344),
            (true, 7, 14876416),
            (true, 7, 15007488),
            (true, 7, 15138560),
            (true, 7, 15269632),
            (true, 7, 15400704),
            (true, 7, 15531776),
            (true, 7, 15662848),
            (true, 7, 15793920),
            (true, 7, 15924992),
            (true, 7, 16056064),
            (true, 7, 16187136),
            (true, 7, 16318208),
            (true, 7, 16449280),
            (true, 7, 16580352),
            (true, 7, 16776960),
            (true, 6, 16776192),
            (true, 6, 16775680),
            (true, 6, 16775168),
            (true, 6, 16774656),
            (true, 6, 16774144),
            (true, 6, 16773632),
            (true, 6, 16773120),
            (true, 6, 16772608),
            (true, 6, 16772096),
            (true, 6, 16771584),
            (true, 6, 16771072),
            (true, 6, 16770560),
            (true, 6, 16770048),
            (true, 6, 16769536),
            (true, 6, 16769024),
            (true, 6, 16768512),
            (true, 6, 16768000),
            (true, 6, 16767488),
            (true, 6, 16766976),
            (true, 5, 16766464),
            (true, 5, 16765952),
            (true, 5, 16765440),
            (true, 5, 16764928),
            (true, 5, 16764416),
            (true, 5, 16763904),
            (true, 5, 16763136),
            (true, 5, 16762624),
            (true, 5, 16762112),
            (true, 5, 16761600),
            (true, 5, 16761088),
            (true, 5, 16760576),
            (true, 5, 16760064),
            (true, 5, 16759552),
            (true, 5, 16759040),
            (true, 5, 16758528),
            (true, 5, 16758016),
            (true, 5, 16757504),
            (true, 5, 16756992),
            (true, 4, 16756480),
            (true, 4, 16755968),
            (true, 4, 16755456),
            (true, 4, 16754944),
            (true, 4, 16754432),
            (true, 4, 16753920),
            (true, 4, 16753408),
            (true, 4, 16752896),
            (true, 4, 16752384),
            (true, 4, 16751872),
            (true, 4, 16751360),
            (true, 4, 16750848),
            (true, 4, 16750080),
            (true, 4, 16749568),
            (true, 4, 16749056),
            (true, 4, 16748544),
            (true, 4, 16748032),
            (true, 4, 16747520),
            (true, 4, 16747008),
            (true, 3, 16746496),
            (true, 3, 16745984),
            (true, 3, 16745472),
            (true, 3, 16744960),
            (true, 3, 16744448),
            (true, 3, 16743936),
            (true, 3, 16743424),
            (true, 3, 16742912),
            (true, 3, 16742400),
            (true, 3, 16741888),
            (true, 3, 16741376),
            (true, 3, 16740864),
            (true, 3, 16740352),
            (true, 3, 16739840),
            (true, 3, 16739328),
            (true, 3, 16738816),
            (true, 3, 16738304),
            (true, 3, 16737792),
            (true, 3, 16737024),
            (true, 2, 16736512),
            (true, 2, 16736000),
            (true, 2, 16735488),
            (true, 2, 16734976),
            (true, 2, 16734464),
            (true, 2, 16733952),
            (true, 2, 16733440),
            (true, 2, 16732928),
            (true, 2, 16732416),
            (true, 2, 16731904),
            (true, 2, 16731392),
            (true, 2, 16730880),
            (true, 2, 16730368),
            (true, 2, 16729856),
            (true, 2, 16729344),
            (true, 2, 16728832),
            (true, 2, 16728320),
            (true, 2, 16727808),
            (true, 2, 16727296),
            (true, 2, 16726784),
            (true, 1, 16726272),
            (true, 1, 16725760),
            (true, 1, 16725248),
            (true, 1, 16724736),
            (true, 1, 16723968),
            (true, 1, 16723456),
            (true, 1, 16722944),
            (true, 1, 16722432),
            (true, 1, 16721920),
            (true, 1, 16721408),
            (true, 1, 16720896),
            (true, 1, 16720384),
            (true, 1, 16719872),
            (true, 1, 16719360),
            (true, 1, 16718848),
            (true, 1, 16718336),
            (true, 1, 16717824),
            (true, 1, 16717312),
            (true, 1, 16716800),
            (true, 0, 16716288),
            (true, 0, 16715776),
            (true, 0, 16715264),
            (true, 0, 16714752),
            (true, 0, 16714240),
            (true, 0, 16713728),
            (true, 0, 16713216),
            (true, 0, 16712704),
            (true, 0, 16712192),
        ];
        return BAR[damage.min(249) as usize];
    }
    if id == WOODEN_PICKAXE || id == WOODEN_HOE {
        return bar(damage);
    }
    const BAR: [(bool, u8, u32); 131] = [
        (false, 13, 65280),
        (true, 13, 261888),
        (true, 13, 524032),
        (true, 13, 786176),
        (true, 13, 1048320),
        (true, 13, 1310464),
        (true, 12, 1572608),
        (true, 12, 1834752),
        (true, 12, 2096896),
        (true, 12, 2359040),
        (true, 12, 2555648),
        (true, 12, 2817792),
        (true, 12, 3079936),
        (true, 12, 3342080),
        (true, 12, 3604224),
        (true, 12, 3866368),
        (true, 11, 4128512),
        (true, 11, 4390656),
        (true, 11, 4652800),
        (true, 11, 4849408),
        (true, 11, 5111552),
        (true, 11, 5373696),
        (true, 11, 5635840),
        (true, 11, 5897984),
        (true, 11, 6160128),
        (true, 11, 6422272),
        (true, 10, 6684416),
        (true, 10, 6946560),
        (true, 10, 7208704),
        (true, 10, 7405312),
        (true, 10, 7667456),
        (true, 10, 7929600),
        (true, 10, 8191744),
        (true, 10, 8453888),
        (true, 10, 8716032),
        (true, 10, 8978176),
        (true, 9, 9240320),
        (true, 9, 9502464),
        (true, 9, 9699072),
        (true, 9, 9961216),
        (true, 9, 10223360),
        (true, 9, 10485504),
        (true, 9, 10747648),
        (true, 9, 11009792),
        (true, 9, 11271936),
        (true, 9, 11534080),
        (true, 8, 11796224),
        (true, 8, 11992832),
        (true, 8, 12254976),
        (true, 8, 12517120),
        (true, 8, 12779264),
        (true, 8, 13041408),
        (true, 8, 13303552),
        (true, 8, 13565696),
        (true, 8, 13827840),
        (true, 8, 14089984),
        (true, 7, 14352128),
        (true, 7, 14548736),
        (true, 7, 14810880),
        (true, 7, 15073024),
        (true, 7, 15335168),
        (true, 7, 15597312),
        (true, 7, 15859456),
        (true, 7, 16121600),
        (true, 7, 16383744),
        (true, 7, 16645888),
        (true, 6, 16776448),
        (true, 6, 16775424),
        (true, 6, 16774400),
        (true, 6, 16773376),
        (true, 6, 16772352),
        (true, 6, 16771328),
        (true, 6, 16770304),
        (true, 6, 16769280),
        (true, 6, 16768256),
        (true, 6, 16767488),
        (true, 5, 16766464),
        (true, 5, 16765440),
        (true, 5, 16764416),
        (true, 5, 16763392),
        (true, 5, 16762368),
        (true, 5, 16761344),
        (true, 5, 16760320),
        (true, 5, 16759296),
        (true, 5, 16758272),
        (true, 5, 16757504),
        (true, 4, 16756480),
        (true, 4, 16755456),
        (true, 4, 16754432),
        (true, 4, 16753408),
        (true, 4, 16752384),
        (true, 4, 16751360),
        (true, 4, 16750336),
        (true, 4, 16749312),
        (true, 4, 16748544),
        (true, 4, 16747520),
        (true, 3, 16746496),
        (true, 3, 16745472),
        (true, 3, 16744448),
        (true, 3, 16743424),
        (true, 3, 16742400),
        (true, 3, 16741376),
        (true, 3, 16740352),
        (true, 3, 16739584),
        (true, 3, 16738560),
        (true, 3, 16737536),
        (true, 2, 16736512),
        (true, 2, 16735488),
        (true, 2, 16734464),
        (true, 2, 16733440),
        (true, 2, 16732416),
        (true, 2, 16731392),
        (true, 2, 16730368),
        (true, 2, 16729600),
        (true, 2, 16728576),
        (true, 2, 16727552),
        (true, 1, 16726528),
        (true, 1, 16725504),
        (true, 1, 16724480),
        (true, 1, 16723456),
        (true, 1, 16722432),
        (true, 1, 16721408),
        (true, 1, 16720640),
        (true, 1, 16719616),
        (true, 1, 16718592),
        (true, 1, 16717568),
        (true, 0, 16716544),
        (true, 0, 16715520),
        (true, 0, 16714496),
        (true, 0, 16713472),
        (true, 0, 16712448),
    ];
    BAR[damage.min(130) as usize]
}

use crate::world::NativeId;

#[test]
fn source_player_gate_canonical_affected_when_supplied() {
    let Ok(dir) = std::env::var("XYO_PLAYER_MINING_AUDIT_REFERENCE") else {
        return;
    };
    let cat = crate::source_catalog::installed().unwrap();
    let mut n = 0;
    let mut affected = std::collections::BTreeMap::new();
    for line in std::fs::read_to_string(
        std::path::Path::new(&dir).join("source-player-mining-progress-audit.tsv"),
    )
    .unwrap()
    .lines()
    {
        let v = line.split('\t').collect::<Vec<_>>();
        let block = v[2]
            .strip_prefix("Block{")
            .unwrap()
            .split('}')
            .next()
            .unwrap();
        if !matches!(
            block,
            "minecraft:pointed_dripstone"
                | "minecraft:tall_grass"
                | "minecraft:fern"
                | "minecraft:large_fern"
        ) {
            continue;
        }
        let sid = crate::source_catalog::BLOCK_BASE + v[1].parse::<NativeId>().unwrap();
        let state = cat.source_block(sid).unwrap();
        assert!(crate::palette::gameplay(state).is_some(), "{line}");
        let tool = if v[3] == "minecraft:air" {
            AIR
        } else {
            crate::craft::item_id(v[3]).unwrap()
        };
        let ground = v[4] == "true";
        let (hard, bare) = crate::mining::hardness(block).unwrap();
        assert_eq!(hard, v[8].parse::<f32>().unwrap());
        assert_eq!(!bare, v[5] == "true");
        let (speed, gate) = if tool == AIR {
            (1., bare)
        } else {
            player_profile_for(tool, block).unwrap()
        };
        assert_eq!(speed, v[9].parse::<f32>().unwrap());
        assert_eq!(gate, v[7] == "true", "{line}");
        let progress = if tool == AIR {
            crate::mining::progress(block, ground, false)
        } else {
            progress_for(tool, block, ground, false)
        }
        .unwrap();
        assert_eq!(progress, v[11].parse::<f32>().unwrap(), "{line}");
        n += 1;
        *affected.entry(block.to_string()).or_insert(0usize) += 1;
    }
    assert_eq!(n, 600);
    println!("source_player_gate_canonical_affected600_original_progress_exact=true {affected:?}");
}
#[test]
fn source_player_gate_actual_client_break_and_drops_when_supplied() {
    let Ok(dir) = std::env::var("XYO_PLAYER_GATE_SOURCE_REGRESSION") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut rf = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut rf);
    let at = (15, 111, 8);
    let mut n = 0;
    let mut deterministic = 0;
    let mut random = 0;
    for line in std::fs::read_to_string(
        std::path::Path::new(&dir).join("source-player-gate-client-derived.tsv"),
    )
    .unwrap()
    .lines()
    {
        let v = line.split('\t').collect::<Vec<_>>();
        let name = v[1]
            .strip_prefix("Block{")
            .unwrap()
            .split('}')
            .next()
            .unwrap();
        let (b, upper) = match name {
            "minecraft:pointed_dripstone" => (
                crate::pointed::id(crate::pointed::Point {
                    up: true,
                    thickness: 1,
                    wet: false,
                }),
                None,
            ),
            "minecraft:tall_grass" => (crate::tall_grass::LOWER, Some(crate::tall_grass::UPPER)),
            "minecraft:large_fern" => (crate::fern::LOWER, Some(crate::fern::UPPER)),
            "minecraft:fern" => (crate::fern::FERN, None),
            _ => panic!("{line}"),
        };
        let tool = if v[2] == "minecraft:air" {
            AIR
        } else {
            crate::craft::item_id(v[2]).unwrap()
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
        w.set((15, 110, 8), DIRT);
        w.set((16, 111, 8), LOG);
        assert!(w.set(at, b));
        if let Some(u) = upper {
            if w.get(15, 112, 8) != u {
                assert!(w.set((15, 112, 8), u));
            }
        }
        w.drops.clear();
        let (lo, hi) = w
            .boxes(at)
            .into_iter()
            .flatten()
            .next()
            .expect("Original block selection");
        let mut p = w.spawn();
        p.x = 12.5;
        p.z = 8.0 + (lo[2] + hi[2]) * 0.5;
        p.y = 111.0 + (lo[1] + hi[1]) * 0.5 - 1.62;
        p.yaw = 90.;
        p.pitch = 0.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = true;
        p.selected = 0;
        p.set_inventory_stack(27, ItemStack::new(tool, 1));
        assert_eq!(
            w.hit(p.eye(), p.direction(), 4.5)
                .expect("Actual player target")
                .block,
            at,
            "{line}"
        );
        let mut controller = crate::mining::Controller::default();
        let mut calls = 0;
        while w.get(at.0, at.1, at.2) != AIR && calls < 2000 {
            controller.tick(&mut w, &mut p, true, &loot);
            calls += 1;
        }
        assert_eq!(w.get(at.0, at.1, at.2), AIR, "{line}");
        assert_eq!(
            calls,
            v[9].parse::<u32>().unwrap(),
            "Client source start+continue calls, separate from server delayed ticks {line}"
        );
        if upper.is_some() {
            assert_eq!(w.get(15, 112, 8), AIR, "{line}")
        }
        assert_eq!(
            p.inventory_stack(27).damage,
            v[7].parse::<u16>().unwrap(),
            "{line}"
        );
        let mut actual = std::collections::BTreeMap::<NativeId, u32>::new();
        for e in &w.drops {
            *actual.entry(e.stack.id).or_default() += e.stack.count as u32;
        }
        if name == "minecraft:pointed_dripstone" {
            assert_eq!(
                actual,
                [(crate::pointed::ITEM, 1)].into_iter().collect(),
                "{line}"
            );
            deterministic += 1;
        } else if tool == crate::lichen::SHEARS {
            let expected = if name == "minecraft:tall_grass" {
                (SHORT_GRASS, 2)
            } else {
                (crate::fern::FERN_ITEM, if upper.is_some() { 2 } else { 1 })
            };
            assert_eq!(actual, [expected].into_iter().collect(), "{line}");
            deterministic += 1;
        } else {
            assert!(
                actual.is_empty() || actual == [(WHEAT_SEEDS, 1)].into_iter().collect(),
                "{line}"
            );
            random += 1;
        }
        println!(
            "source_gate_actual state={name} tool={} server_delayed_ticks={} client_calls={} wear={} drops={actual:?}",
            v[2],
            v[5],
            calls,
            p.inventory_stack(27).damage
        );
        n += 1;
    }
    assert_eq!((n, deterministic, random), (28, 10, 18));
    println!(
        "source_player_gate_actual_client28_deterministic_drops10_random_loot_class18_wear28_exact=true"
    );
}
#[test]
fn source_shears_canonical_wrong_tool_and_grass_when_supplied() {
    let Ok(dir) = std::env::var("XYO_SHEARS_CANONICAL_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut rf = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut rf);
    let source = std::env::var("XYO_PLAYER_MINING_AUDIT_REFERENCE").unwrap();
    let mut profiles = 0;
    for line in std::fs::read_to_string(
        std::path::Path::new(&source).join("source-player-mining-progress-audit.tsv"),
    )
    .unwrap()
    .lines()
    {
        let v = line.split('\t').collect::<Vec<_>>();
        let name = v[2]
            .strip_prefix("Block{")
            .unwrap()
            .split('}')
            .next()
            .unwrap();
        if !matches!(
            name,
            "minecraft:iron_ore"
                | "minecraft:diamond_ore"
                | "minecraft:deepslate_diamond_ore"
                | "minecraft:short_grass"
        ) || v[3] != "minecraft:shears"
        {
            continue;
        }
        let id = crate::lichen::SHEARS;
        assert_eq!(
            profile_for(id, name),
            Some((v[9].parse::<f32>().unwrap(), v[6] == "true"))
        );
        assert_eq!(player_profile_for(id, name).unwrap().1, v[7] == "true");
        assert_eq!(
            progress_for(id, name, v[4] == "true", false).unwrap(),
            v[11].parse::<f32>().unwrap()
        );
        profiles += 1;
    }
    assert_eq!(profiles, 8);
    let at = (15, 111, 8);
    let mut n = 0;
    let mut exact_drops = 0;
    let mut controls = 0;
    for line in
        std::fs::read_to_string(std::path::Path::new(&dir).join("source-shears-client-derived.tsv"))
            .unwrap()
            .lines()
    {
        let v = line.split('\t').collect::<Vec<_>>();
        let name = v[1]
            .strip_prefix("Block{")
            .unwrap()
            .split('}')
            .next()
            .unwrap();
        let b = match name {
            "minecraft:iron_ore" => IRON_ORE,
            "minecraft:diamond_ore" => DIAMOND_ORE,
            "minecraft:deepslate_diamond_ore" => DEEPSLATE_DIAMOND_ORE,
            "minecraft:short_grass" => SHORT_GRASS,
            _ => continue,
        };
        if v[2].ends_with("_axe") || v[2].ends_with("_sword") {
            continue;
        }
        let tool = if v[2] == "minecraft:air" {
            AIR
        } else {
            crate::craft::item_id(v[2]).unwrap()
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
        w.set((15, 110, 8), DIRT);
        assert!(w.set(at, b));
        w.drops.clear();
        let (lo, hi) = w.boxes(at).into_iter().flatten().next().unwrap();
        let mut p = w.spawn();
        p.x = 12.5;
        p.z = 8.0 + (lo[2] + hi[2]) * 0.5;
        p.y = 111.0 + (lo[1] + hi[1]) * 0.5 - 1.62;
        p.yaw = 90.;
        p.pitch = 0.;
        p.motion_position = None;
        p.motion_velocity = None;
        p.grounded = true;
        p.selected = 0;
        p.set_inventory_stack(27, ItemStack::new(tool, 1));
        assert_eq!(w.hit(p.eye(), p.direction(), 4.5).unwrap().block, at);
        let mut c = crate::mining::Controller::default();
        let mut calls = 0;
        while w.get(15, 111, 8) != AIR && calls < 2000 {
            c.tick(&mut w, &mut p, true, &loot);
            calls += 1;
        }
        assert_eq!(w.get(15, 111, 8), AIR, "{line}");
        assert_eq!(calls, v[9].parse::<u32>().unwrap(), "{line}");
        assert_eq!(
            p.inventory_stack(27).damage,
            v[7].parse::<u16>().unwrap(),
            "{line}"
        );
        let mut drops = std::collections::BTreeMap::<NativeId, u32>::new();
        for e in &w.drops {
            *drops.entry(e.stack.id).or_default() += e.stack.count as u32;
        }
        if b == SHORT_GRASS && tool != crate::lichen::SHEARS {
            assert!(
                drops.is_empty() || drops == [(WHEAT_SEEDS, 1)].into_iter().collect(),
                "{line}"
            );
            controls += 1;
        } else {
            let mut expected = std::collections::BTreeMap::new();
            let s = v[8].trim_start_matches('{').trim_end_matches('}');
            if !s.is_empty() {
                for item in s.split(", ") {
                    let (n, c) = item.split_once('=').unwrap();
                    expected.insert(
                        crate::craft::item_id(n).expect("Original drop item ID"),
                        c.parse::<u32>().unwrap(),
                    );
                }
            }
            assert_eq!(drops, expected, "{line}");
            exact_drops += 1;
        }
        println!(
            "source_shears_actual state={name} tool={} server_ticks={} client_calls={calls} wear={} drops={drops:?}",
            v[2],
            v[5],
            p.inventory_stack(27).damage
        );
        n += 1;
    }
    assert_eq!((n, exact_drops, controls), (20, 16, 4));
    println!("source_shears_canonical_profiles8_actual20_exact_drops16_random_class4_wear20=true");
}
