use crate::{assets::Reference, world::*};
use serde_json::Value;
use std::{collections::BTreeSet, path::Path};
type Result<T> = std::result::Result<T, String>;
#[derive(Clone)]
struct Recipe {
    key: String,
    out: ItemStack,
    shape: Option<(usize, usize)>,
    ingredients: Vec<BTreeSet<NativeId>>,
}
pub struct Recipes {
    recipes: Vec<Recipe>,
}
pub(crate) fn item_id(name: &str) -> Option<NativeId> {
    let key = name.strip_prefix("minecraft:")?;
    match key {
        "dead_bush" => Some(crate::dry_vegetation::DEAD_ITEM),
        "short_dry_grass" => Some(crate::dry_vegetation::SHORT_ITEM),
        "tall_dry_grass" => Some(crate::dry_vegetation::TALL_ITEM),
        "stick" => Some(STICK),
        "wooden_pickaxe" => Some(WOODEN_PICKAXE),
        "stone_pickaxe" => Some(STONE_PICKAXE),
        "raw_copper" => Some(RAW_COPPER),
        "flint" => Some(FLINT),
        "glowstone_dust" => Some(GLOWSTONE_DUST),
        "wheat_seeds" => Some(WHEAT_SEEDS),
        "azalea_leaves" => Some(crate::azalea_leaf::END),
        "flowering_azalea_leaves" => Some(crate::azalea_leaf::FLOWER_END),
        "acacia_log" => Some(crate::acacia_tree::LOG_Y),
        "jungle_log" => Some(crate::jungle_tree::LOG_Y),
        "stripped_jungle_log" => Some(crate::jungle_tree::LOG_BASES[1] + 1),
        "jungle_wood" => Some(crate::jungle_tree::LOG_BASES[2] + 1),
        "stripped_jungle_wood" => Some(crate::jungle_tree::LOG_BASES[3] + 1),
        "jungle_sapling" => Some(crate::jungle_tree::SAPLING_ITEM),
        "cocoa_beans" => Some(crate::cocoa::BEANS),
        "jungle_leaves" => Some(crate::jungle_tree::LEAF_END),
        "acacia_leaves" => Some(crate::acacia_tree::LEAF_END),
        "acacia_sapling" => Some(crate::acacia_tree::SAPLING_ITEM),
        "spruce_log" => Some(crate::spruce_tree::LOG_Y),
        "spruce_leaves" => Some(crate::spruce_tree::LEAF_END),
        "spruce_sapling" => Some(crate::spruce_tree::SAPLING_ITEM),
        "birch_log" => Some(crate::birch_tree::LOG_Y),
        "birch_leaves" => Some(crate::birch_tree::LEAF_END),
        "birch_sapling" => Some(crate::birch_tree::SAPLING_ITEM),
        "oak_sapling" => Some(OAK_SAPLING_ITEM),
        "poppy" => Some(crate::oak_sapling::POPPY_ITEM),
        "lilac" => Some(crate::forest_flower::LILAC_ITEM),
        "rose_bush" => Some(crate::forest_flower::ROSE_ITEM),
        "peony" => Some(crate::forest_flower::PEONY_ITEM),
        "lily_of_the_valley" => Some(crate::forest_flower::LILY_ITEM),
        "allium" => Some(crate::forest_flower::ALLIUM_ITEM),
        "azure_bluet" => Some(crate::forest_flower::AZURE_BLUET_ITEM),
        "red_tulip" => Some(crate::forest_flower::RED_TULIP_ITEM),
        "orange_tulip" => Some(crate::forest_flower::ORANGE_TULIP_ITEM),
        "white_tulip" => Some(crate::forest_flower::WHITE_TULIP_ITEM),
        "pink_tulip" => Some(crate::forest_flower::PINK_TULIP_ITEM),
        "oxeye_daisy" => Some(crate::forest_flower::OXEYE_DAISY_ITEM),
        "cornflower" => Some(crate::forest_flower::CORNFLOWER_ITEM),
        "pale_moss_carpet" => Some(crate::pale_carpet::START),
        "moss_carpet" => Some(crate::moss_veg::CARPET),
        "azalea" => Some(crate::moss_veg::AZALEA),
        "flowering_azalea" => Some(crate::moss_veg::FLOWERING),
        "moss_block" => Some(crate::moss::BLOCKS[0]),
        "pale_moss_block" => Some(crate::moss::BLOCKS[1]),
        "wooden_hoe" => Some(WOODEN_HOE),
        "wheat" => Some(WHEAT_ITEM),
        "copper_ingot" => Some(COPPER_INGOT),
        "coal" => Some(COAL),
        "charcoal" => Some(CHARCOAL),
        "raw_iron" => Some(RAW_IRON),
        "raw_gold" => Some(RAW_GOLD),
        "redstone" => Some(REDSTONE_DUST),
        "redstone_block" => Some(crate::redstone_power::BLOCK),
        "small_dripleaf" => Some(crate::small_dripleaf::ITEM),
        "big_dripleaf" => Some(crate::big_dripleaf::ITEM),
        "diamond" => Some(DIAMOND),
        "lapis_lazuli" => Some(LAPIS_LAZULI),
        "clay_ball" => Some(CLAY_BALL),
        "emerald" => Some(EMERALD),
        "ice_crystal" => Some(ICE_CRYSTAL_ITEM),
        "glow_lichen" => Some(crate::lichen::LICHEN_ITEM),
        "shears" => Some(crate::lichen::SHEARS),
        "bone_meal" => Some(crate::lichen_interactions::BONE_MEAL),
        "dripstone_block" => Some(crate::dripstone::ITEM),
        "ice" => Some(crate::ice_block::ITEM),
        "tall_grass" => Some(crate::tall_grass::ITEM),
        "fern" => Some(crate::fern::FERN_ITEM),
        "vine" => Some(crate::decorators::VINE_ITEM),
        "red_mushroom" => Some(crate::decorators::RED_ITEM),
        "brown_mushroom" => Some(crate::decorators::BROWN_ITEM),
        "large_fern" => Some(crate::fern::ITEM),
        "pointed_dripstone" => Some(crate::pointed::ITEM),
        "brittle_ice" => Some(crate::cracking_ice::BRITTLE_ITEM),
        "snow" => Some(SNOW_START),
        "snowball" => Some(SNOWBALL),
        "wooden_shovel" => Some(WOODEN_SHOVEL),
        "stone_shovel" => Some(STONE_SHOVEL),
        "iron_shovel" => Some(IRON_SHOVEL),
        "golden_shovel" => Some(GOLDEN_SHOVEL),
        "diamond_shovel" => Some(DIAMOND_SHOVEL),
        "netherite_shovel" => Some(NETHERITE_SHOVEL),
        "iron_ingot" => Some(IRON_INGOT),
        "iron_pickaxe" => Some(IRON_PICKAXE),
        "apple" => Some(APPLE),
        "bread" => Some(BREAD),
        "cooked_beef" => Some(COOKED_BEEF),
        "bucket" => Some(BUCKET),
        "water_bucket" => Some(WATER_BUCKET),
        "powder_snow" => Some(POWDER_SNOW),
        "powder_snow_bucket" => Some(POWDER_SNOW_BUCKET),
        "lava_bucket" => Some(LAVA_BUCKET),
        _ => CATALOG
            .iter()
            .copied()
            .filter(|&id| id <= MAX_STATE)
            .find(|&id| crate::palette::game_state(id).name == name),
    }
}
pub(crate) fn ingredient(r: &mut Reference, v: &Value) -> Result<BTreeSet<NativeId>> {
    let mut out = BTreeSet::new();
    if let Some(name) = v.as_str() {
        if let Some(tag) = name.strip_prefix("#minecraft:") {
            let data: Value =
                serde_json::from_slice(&r.read(&format!("data/minecraft/tags/item/{tag}.json"))?)
                    .map_err(|e| e.to_string())?;
            for value in data["values"].as_array().ok_or("Missing tag values")? {
                out.extend(ingredient(r, value)?);
            }
        } else if let Some(id) = item_id(name) {
            out.insert(id);
        }
    } else if let Some(list) = v.as_array() {
        for el in list {
            out.extend(ingredient(r, el)?);
        }
    } else {
        return Err("Unsupported ingredient syntax".into());
    }
    Ok(out)
}
impl Recipes {
    pub fn load(r: &mut Reference) -> Result<Self> {
        let mut recipes = Vec::new();
        for key in [
            "oak_planks",
            "stick",
            "crafting_table",
            "oak_slab",
            "oak_stairs",
            "oak_fence",
            "wooden_pickaxe",
            "wooden_hoe",
            "bread",
            "furnace",
            "stone_pickaxe",
            "raw_copper_block",
            "raw_copper",
            "glowstone",
            "coal",
            "coal_block",
            "raw_iron",
            "raw_iron_block",
            "iron_ingot_from_iron_block",
            "iron_block",
            "iron_pickaxe",
            "redstone_block",
            "redstone",
            "clay",
            "wooden_shovel",
            "stone_shovel",
            "iron_shovel",
            "diamond_shovel",
            "snow_block",
            "snow",
            "shears",
        ] {
            let data: Value =
                serde_json::from_slice(&r.read(&format!("data/minecraft/recipe/{key}.json"))?)
                    .map_err(|e| e.to_string())?;
            let out = ItemStack::new(
                item_id(
                    data["result"]["id"]
                        .as_str()
                        .ok_or("Missing recipe result")?,
                )
                .ok_or("Unsupported output")?,
                data["result"]["count"].as_u64().unwrap_or(1) as u8,
            );
            let mut ingredients = Vec::new();
            let mut shape = None;
            match data["type"].as_str() {
                Some("minecraft:crafting_shapeless") => {
                    for el in data["ingredients"]
                        .as_array()
                        .ok_or("Missing ingredients")?
                    {
                        ingredients.push(ingredient(r, el)?);
                    }
                }
                Some("minecraft:crafting_shaped") => {
                    let rows = data["pattern"].as_array().ok_or("Missing pattern")?;
                    let height = rows.len();
                    let width = rows[0].as_str().ok_or("Bad pattern")?.chars().count();
                    if width > 3 || height > 3 {
                        return Err("Unsupported recipe grid".into());
                    }
                    shape = Some((width, height));
                    for row in rows {
                        let row = row.as_str().ok_or("Bad pattern")?;
                        if row.chars().count() != width {
                            return Err("Ragged pattern".into());
                        }
                        for c in row.chars() {
                            ingredients.push(if c == ' ' {
                                BTreeSet::new()
                            } else {
                                ingredient(r, &data["key"][c.to_string()])?
                            });
                        }
                    }
                }
                _ => return Err("Unsupported recipe type".into()),
            }
            recipes.push(Recipe {
                key: format!("minecraft:{key}"),
                out,
                shape,
                ingredients,
            });
        }
        Ok(Self { recipes })
    }
    fn matches(recipe: &Recipe, g: &[ItemStack]) -> bool {
        let size = if g.len() == 4 { 2 } else { 3 };
        if let Some((w, h)) = recipe.shape {
            if w > size || h > size {
                return false;
            }
            for y in 0..=size - h {
                for x in 0..=size - w {
                    for mirror in [false, true] {
                        let mut matched = true;
                        for j in 0..size {
                            for i in 0..size {
                                let id = g[j * size + i].id;
                                let valid = if i >= x && i < x + w && j >= y && j < y + h {
                                    let k = if mirror { w - 1 - (i - x) } else { i - x };
                                    let set = &recipe.ingredients[(j - y) * w + k];
                                    if set.is_empty() {
                                        id == AIR
                                    } else {
                                        set.contains(&id)
                                    }
                                } else {
                                    id == AIR
                                };
                                matched &= valid;
                            }
                        }
                        if matched {
                            return true;
                        }
                    }
                }
            }
            false
        } else {
            let ids = g
                .iter()
                .filter(|s| s.id != AIR)
                .map(|s| s.id)
                .collect::<Vec<_>>();
            fn assign(ids: &[NativeId], sets: &[BTreeSet<NativeId>], used: u16) -> bool {
                if ids.is_empty() {
                    return true;
                }
                for (i, set) in sets.iter().enumerate() {
                    if used & (1 << i) == 0
                        && set.contains(&ids[0])
                        && assign(&ids[1..], sets, used | (1 << i))
                    {
                        return true;
                    }
                }
                false
            }
            ids.len() == recipe.ingredients.len() && assign(&ids, &recipe.ingredients, 0)
        }
    }
    pub fn result(&self, g: &[ItemStack]) -> ItemStack {
        self.recipes
            .iter()
            .find(|r| Self::matches(r, g))
            .map(|r| r.out)
            .unwrap_or(ItemStack::EMPTY)
    }
    pub fn take(&self, p: &mut Player) -> bool {
        self.take_grid(p, false)
    }
    pub fn take_grid(&self, p: &mut Player, table: bool) -> bool {
        let out = if table {
            self.result(&p.table_crafting)
        } else {
            self.result(&p.crafting)
        };
        if out.id == AIR {
            return false;
        }
        if p.carried.id != AIR
            && (!p.carried.same_item(out) || p.carried.count + out.count > max_stack(out.id))
        {
            return false;
        }
        p.carried = ItemStack::new(out.id, p.carried.count + out.count);
        let grid: &mut [ItemStack] = if table {
            &mut p.table_crafting
        } else {
            &mut p.crafting
        };
        for s in grid {
            if s.id != AIR {
                *s = ItemStack::new(s.id, s.count - 1);
            }
        }
        true
    }
    pub fn verify(&self, path: &Path) -> Result<String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let ids = [AIR, LOG, PLANK, 40, STONE, APPLE];
        let (mut rows, mut supported, mut unsupported, mut errors) = (0, 0, 0, 0);
        for l in text.lines() {
            let p = l.split('\t').collect::<Vec<_>>();
            let mut g = [ItemStack::EMPTY; 4];
            for i in 0..4 {
                g[i] = ItemStack::new(
                    ids[p[i + 1].parse::<usize>().map_err(|e| e.to_string())?],
                    1,
                );
            }
            let actual = self.recipes.iter().find(|r| Self::matches(r, &g));
            let expect = self.recipes.iter().find(|r| r.key == p[5]);
            if let Some(want) = expect {
                supported += 1;
                errors += (actual.map(|r| r.key.as_str()) != Some(want.key.as_str())
                    || item_id(p[6]) != Some(want.out.id)
                    || p[7].parse::<u8>().map_err(|e| e.to_string())? != want.out.count)
                    as usize;
            } else {
                unsupported += (p[5] != "-") as usize;
                errors += actual.is_some() as usize;
            }
            rows += 1;
        }
        if rows != 1536 || errors != 0 {
            return Err(format!("Craft source {rows}, errors={errors}"));
        }
        Ok(format!(
            "source_craft_grids={rows}\nsource_supported_recipe_matches={supported}\nsource_unsupported_recipe_matches={unsupported}\nsource_craft_mismatches={errors}\n"
        ))
    }

    pub fn verify_table(&self, path: &Path) -> Result<String> {
        let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let ids = [AIR, LOG, PLANK, 40, STONE, APPLE, STICK];
        let (mut layouts, mut rows, mut supported, mut unsupported, mut errors) = (0, 0, 0, 0, 0);
        for line in txt.lines() {
            let p = line.split('\t').collect::<Vec<_>>();
            let n = |i: usize| p[i].parse::<usize>().map_err(|e| e.to_string());
            if p[0] == "L" {
                layouts += 1;
                errors += (table_slot_pos(n(1)?) != Some((n(2)? as i32, n(3)? as i32))) as usize;
                continue;
            }
            let mut g = [ItemStack::EMPTY; 9];
            for i in 0..9 {
                g[i] = ItemStack::new(ids[n(i + 1)?], 1);
            }
            let actual = self.recipes.iter().find(|r| Self::matches(r, &g));
            let expect = self.recipes.iter().find(|r| r.key == p[10]);
            if let Some(want) = expect {
                supported += 1;
                errors += (actual.map(|r| r.key.as_str()) != Some(want.key.as_str())
                    || item_id(p[11]) != Some(want.out.id)
                    || n(12)? as u8 != want.out.count) as usize;
            } else {
                unsupported += (p[10] != "-") as usize;
                errors += actual.is_some() as usize;
            }
            rows += 1;
        }
        if layouts != 46 || rows != 1536 || errors != 0 {
            return Err(format!("Table source {layouts}/{rows}, errors={errors}"));
        }
        Ok(format!(
            "source_table_slot_layouts={layouts}\nsource_table_grids={rows}\nsource_table_supported={supported}\nsource_table_unsupported={unsupported}\nsource_table_mismatches={errors}\n"
        ))
    }
}
pub fn table_slot_pos(slot: usize) -> Option<(i32, i32)> {
    Some(match slot {
        0 => (124, 35),
        1..=9 => (
            30 + 18 * ((slot - 1) % 3) as i32,
            17 + 18 * ((slot - 1) / 3) as i32,
        ),
        10..=36 => (
            8 + 18 * ((slot - 10) % 9) as i32,
            84 + 18 * ((slot - 10) / 9) as i32,
        ),
        37..=45 => (8 + 18 * (slot - 37) as i32, 142),
        _ => return None,
    })
}

use crate::world::NativeId;
