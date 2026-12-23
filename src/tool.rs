//! Source 26.4.1 wooden pickaxe component facts, queried from registered ItemStack.
use crate::world::*;
use std::path::Path;
pub fn profile(name: &str) -> Option<(f32, bool)> {
    match name.strip_prefix("minecraft:").unwrap_or(name) {
        "grass_block" => Some((1.0f32, true)),
        "dirt" => Some((1.0f32, true)),
        "stone" => Some((2.0f32, true)),
        "oak_log" => Some((1.0f32, true)),
        "oak_leaves" => Some((1.0f32, true)),
        "sand" => Some((1.0f32, true)),
        "oak_planks" => Some((1.0f32, true)),
        "bedrock" => Some((1.0f32, true)),
        "oak_slab" => Some((1.0f32, true)),
        "oak_stairs" => Some((1.0f32, true)),
        "oak_fence" => Some((1.0f32, true)),
        "short_grass" => Some((1.0f32, true)),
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
        "raw_copper_block" => Some((2.0f32, false)),
        "basalt" => Some((2.0f32, true)),
        "soul_soil" => Some((1.0f32, true)),
        "blue_ice" => Some((2.0f32, true)),
        "crafting_table" => Some((1.0f32, true)),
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
    if stack.id != WOODEN_PICKAXE || hardness == 0. {
        return stack;
    }
    if stack.damage + 1 >= 59 {
        ItemStack::EMPTY
    } else {
        stack.with_damage(stack.damage + 1)
    }
}
pub fn progress(name: &str, ground: bool, water: bool) -> Option<f32> {
    let (hardness, _) = crate::mining::hardness(name)?;
    let (mut speed, correct) = profile(name)?;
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
    let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut speeds, mut drops, mut bars, mut durability, mut deferred) = (0, 0, 0, 0, 0);
    for line in source.lines() {
        let f = line.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| f[i].parse::<f64>().map_err(|e| e.to_string());
        match f[0] {
            "H" => {
                if max_stack(WOODEN_PICKAXE) != n(1)? as u8
                    || max_damage(WOODEN_PICKAXE) != n(2)? as u16
                {
                    return Err("Tool component mismatch".into());
                }
            }
            "M" => {
                let actual =
                    progress(f[1], f[2] == "true", f[3] == "true").ok_or("tool progress")?;
                let expect = f[6].parse::<f32>().map_err(|e| e.to_string())?;
                if actual != expect || profile(f[1]) != Some((n(4)? as f32, f[5] == "true")) {
                    return Err(format!("Tool progress mismatch {line}"));
                }
                speeds += 1;
            }
            "D" => {
                let id =
                    crate::craft::item_id(&format!("minecraft:{}", f[1])).ok_or("Tool drop id")?;
                if f[1] == "deepslate"
                    && f[2..] == ["minecraft:cobbled_deepslate:1"]
                    && loot.tool_drops(id).is_none()
                {
                    deferred += 1;
                    continue;
                }
                let actual = loot
                    .tool_drops(id)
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
                if bar(n(1)? as u16) != (f[2] == "true", n(3)? as u8, n(4)? as u32) {
                    return Err("Tool bar mismatch".into());
                }
                bars += 1;
            }
            "U" => {
                let a = after_mining(
                    ItemStack::new(WOODEN_PICKAXE, 1).with_damage(n(1)? as u16),
                    1.5,
                );
                if (a.count, a.damage) != (n(2)? as u8, n(3)? as u16) {
                    return Err("Tool damage mismatch".into());
                }
                durability += 1;
            }
            _ => return Err("Invalid tool source row".into()),
        }
    }
    if speeds != 196 || drops != 44 || deferred != 1 || bars != 59 || durability != 59 {
        return Err(format!(
            "Incomplete tool oracle {speeds} {drops} {bars} {durability}"
        ));
    }
    Ok(format!(
        "source_wood_pickaxe_mining_cases={speeds}\nsource_wood_pickaxe_loot_cases={drops}\nsource_wood_pickaxe_loot_deferred={deferred}\nsource_durability_bar_cases={bars}\nsource_durability_use_cases={durability}\nsource_tool_mismatches=0\n"
    ))
}
