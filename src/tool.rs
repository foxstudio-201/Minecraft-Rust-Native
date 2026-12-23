//! Source 26.4.1 wooden pickaxe component facts, queried from registered ItemStack.
use crate::world::*;
use std::path::Path;
pub fn profile(name: &str) -> Option<(f32, bool)> {
    match name.strip_prefix("minecraft:").unwrap_or(name) {
        "grass_block" => Some((1.0f32, true)),
        "dirt" | "farmland" => Some((1.0f32, true)),
        "stone" | "furnace" => Some((2.0f32, true)),
        "oak_log" => Some((1.0f32, true)),
        "oak_leaves" => Some((1.0f32, true)),
        "sand" => Some((1.0f32, true)),
        "oak_planks" => Some((1.0f32, true)),
        "bedrock" => Some((1.0f32, true)),
        "oak_slab" => Some((1.0f32, true)),
        "oak_stairs" => Some((1.0f32, true)),
        "oak_fence" => Some((1.0f32, true)),
        "short_grass" | "oak_sapling" | "wheat" => Some((1.0f32, true)),
        "dandelion" => Some((1.0f32, true)),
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
        "copper_ore" => Some((2.0f32, false)),
        "coal_ore" | "deepslate_coal_ore" => Some((2., true)),
        "iron_ore" | "deepslate_iron_ore" | "raw_iron_block" => Some((2., false)),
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
pub fn progress_for(id: u8, name: &str, ground: bool, water: bool) -> Option<f32> {
    let (hardness, _) = crate::mining::hardness(name)?;
    let (mut speed, correct) = profile_for(id, name)?;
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
pub fn verify_for(path: &Path, loot: &crate::mining::Loot, id: u8) -> Result<String, String> {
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
    let expected = if id == STONE_PICKAXE {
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

pub fn profile_for(id: u8, name: &str) -> Option<(f32, bool)> {
    if id == WOODEN_HOE {
        return crate::mining::hardness(name).map(|(_, c)| {
            (
                if name.strip_prefix("minecraft:").unwrap_or(name) == "oak_leaves" {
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
    if id != STONE_PICKAXE {
        return None;
    }
    match name.strip_prefix("minecraft:").unwrap_or(name) {
        "grass_block" => Some((1.0f32, true)),
        "dirt" | "farmland" => Some((1.0f32, true)),
        "stone" | "furnace" => Some((4.0f32, true)),
        "oak_log" => Some((1.0f32, true)),
        "oak_leaves" => Some((1.0f32, true)),
        "sand" => Some((1.0f32, true)),
        "oak_planks" => Some((1.0f32, true)),
        "bedrock" => Some((1.0f32, true)),
        "oak_slab" => Some((1.0f32, true)),
        "oak_stairs" => Some((1.0f32, true)),
        "oak_fence" => Some((1.0f32, true)),
        "short_grass" | "oak_sapling" | "wheat" => Some((1.0f32, true)),
        "dandelion" => Some((1.0f32, true)),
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
        "copper_ore" => Some((4.0f32, true)),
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
pub fn bar_for(id: u8, damage: u16) -> (bool, u8, u32) {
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
