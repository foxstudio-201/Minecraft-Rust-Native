use crate::{assets::Reference, world::*};
use serde_json::Value;
use std::{collections::BTreeSet, path::Path};
type Result<T> = std::result::Result<T, String>;
#[derive(Clone)]
struct Recipe {
    key: String,
    out: ItemStack,
    shape: Option<(usize, usize)>,
    ingredients: Vec<BTreeSet<u8>>,
}
pub struct Recipes {
    recipes: Vec<Recipe>,
}
fn item_id(name: &str) -> Option<u8> {
    let key = name.strip_prefix("minecraft:")?;
    match key {
        "stick" => Some(STICK),
        "apple" => Some(APPLE),
        "bread" => Some(BREAD),
        "cooked_beef" => Some(COOKED_BEEF),
        "bucket" => Some(BUCKET),
        "water_bucket" => Some(WATER_BUCKET),
        "lava_bucket" => Some(LAVA_BUCKET),
        _ => CATALOG
            .iter()
            .copied()
            .filter(|&id| id <= MAX_STATE)
            .find(|&id| crate::palette::game_state(id).name == name),
    }
}
fn ingredient(r: &mut Reference, v: &Value) -> Result<BTreeSet<u8>> {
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
        for key in ["oak_planks", "stick", "crafting_table"] {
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
                    if width > 2 || height > 2 {
                        return Err("Not a 2x2 recipe".into());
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
    fn matches(recipe: &Recipe, g: &[ItemStack; 4]) -> bool {
        if let Some((w, h)) = recipe.shape {
            for y in 0..=2 - h {
                for x in 0..=2 - w {
                    for mirror in [false, true] {
                        let mut matched = true;
                        for j in 0..2 {
                            for i in 0..2 {
                                let id = g[j * 2 + i].id;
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
            fn assign(ids: &[u8], sets: &[BTreeSet<u8>], used: u8) -> bool {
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
    pub fn result(&self, g: &[ItemStack; 4]) -> ItemStack {
        self.recipes
            .iter()
            .find(|r| Self::matches(r, g))
            .map(|r| r.out)
            .unwrap_or(ItemStack::EMPTY)
    }
    pub fn take(&self, p: &mut Player) -> bool {
        let out = self.result(&p.crafting);
        if out.id == AIR {
            return false;
        }
        if p.carried.id != AIR
            && (p.carried.id != out.id || p.carried.count + out.count > max_stack(out.id))
        {
            return false;
        }
        p.carried = ItemStack::new(out.id, p.carried.count + out.count);
        for s in &mut p.crafting {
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
}
