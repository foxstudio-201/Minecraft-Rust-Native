use crate::{
    assets::{self, Image, Reference},
    world::*,
};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
pub const NAMES: [&str; 37] = [
    "bucket",
    "water_bucket",
    "lava_bucket",
    "apple",
    "bread",
    "cooked_beef",
    "stick",
    "wooden_pickaxe",
    "stone_pickaxe",
    "raw_copper",
    "flint",
    "glowstone_dust",
    "wheat_seeds",
    "oak_sapling",
    "wooden_hoe",
    "wheat",
    "copper_ingot",
    "coal",
    "charcoal",
    "raw_iron",
    "iron_ingot",
    "iron_pickaxe",
    "powder_snow_bucket",
    "raw_gold",
    "redstone",
    "diamond",
    "lapis_lazuli",
    "clay_ball",
    "emerald",
    "ice_crystal",
    "snowball","wooden_shovel","stone_shovel","iron_shovel","golden_shovel","diamond_shovel","netherite_shovel",
];
pub fn is_flat(id: NativeId) -> bool {
    (200..=236).contains(&id)||crate::forest_flower::item(id)||id==crate::cave_vines::BERRY_ITEM||id==crate::hanging_roots::ITEM||id==crate::sugar_cane::ITEM||id==crate::cactus::FLOWER_ITEM||crate::dry_vegetation::ITEMS.contains(&id)||matches!(id,SHORT_GRASS|crate::tall_grass::ITEM|crate::fern::FERN_ITEM|crate::fern::ITEM|crate::decorators::VINE_ITEM|crate::decorators::BROWN_ITEM|crate::decorators::RED_ITEM|crate::oak_sapling::POPPY_ITEM|crate::birch_tree::SAPLING_ITEM|crate::spruce_tree::SAPLING_ITEM|crate::acacia_tree::SAPLING_ITEM|crate::jungle_tree::SAPLING_ITEM|crate::cocoa::BEANS|crate::lichen::LICHEN_ITEM|crate::lichen::SHEARS|crate::lichen_interactions::BONE_MEAL|crate::pointed::ITEM)
}
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct Edge {
    pub dir: u8,
    pub x0: usize,
    pub y0: usize,
    pub x1: usize,
    pub y1: usize,
}
#[derive(Clone, Debug)]
pub struct Quad {
    pub side: u8,
    pub v: [[f32; 5]; 4],
}
pub struct FlatAsset {
    pub id: NativeId,
    pub image: Image,
    pub edges: Vec<Edge>,
    pub quads: Vec<Quad>,
    pub ground_scale: [f32; 3],
    pub ground_translation:[f32;3],
}
pub fn edges(img: &Image) -> Vec<Edge> {
    let (w, h) = (img.width, img.height);
    let opaque = |x: isize, y: isize| {
        x >= 0
            && y >= 0
            && (x as usize) < w
            && (y as usize) < h
            && img.rgba[(y as usize * w + x as usize) * 4 + 3] != 0
    };
    let mut out = Vec::new();
    for (dir, (dx, dy)) in [(0, (0, -1)), (1, (0, 1)), (2, (-1, 0)), (3, (1, 0))] {
        let horizontal = dy != 0;
        for p in 0..if horizontal { h } else { w } {
            let mut start = None;
            for t in 0..=if horizontal { w } else { h } {
                let (x, y) = if horizontal { (t, p) } else { (p, t) };
                let on =
                    opaque(x as isize, y as isize) && !opaque(x as isize + dx, y as isize + dy);
                if on && start.is_none() {
                    start = Some(t);
                }
                if !on {
                    if let Some(s) = start.take() {
                        let (x0, y0, x1, y1) = if horizontal {
                            (s, p, t - 1, p)
                        } else {
                            (p, s, p, t - 1)
                        };
                        out.push(Edge {
                            dir,
                            x0,
                            y0,
                            x1,
                            y1,
                        });
                    }
                }
            }
        }
    }
    out
}
pub fn quads(img: &Image, edges: &[Edge]) -> Vec<Quad> {
    let (w, h) = (img.width as f32, img.height as f32);
    let (z0, z1) = (7.5f32 / 16., 8.5f32 / 16.);
    let (fz0, fz1) = (7.51f32 / 16., 8.49f32 / 16.);
    let mut out = vec![
        Quad {
            side: 4,
            v: [
                [0., 1., fz1, 0., 0.],
                [0., 0., fz1, 0., 1.],
                [1., 0., fz1, 1., 1.],
                [1., 1., fz1, 1., 0.],
            ],
        },
        Quad {
            side: 5,
            v: [
                [1., 1., fz0, 1., 0.],
                [1., 0., fz0, 1., 1.],
                [0., 0., fz0, 0., 1.],
                [0., 1., fz0, 0., 0.],
            ],
        },
    ];
    for e in edges {
        let (x0, y0, x1, y1) = (e.x0 as f32, e.y0 as f32, e.x1 as f32, e.y1 as f32);
        let (ua, ub) = ((x0 + 0.01) / w, (x1 + 1. - 0.01) / w);
        let (va, vb) = ((y0 + 0.01) / h, (y1 + 1. - 0.01) / h);
        let (a, b) = (x0 / w, (x1 + 1.) / w);
        let (t, bt) = (1. - y0 / h, 1. - (y1 + 1.) / h);
        let quad = match e.dir {
            0 => Quad {
                side: 0,
                v: [
                    [a, t, z0, ua, va],
                    [a, t, z1, ua, vb],
                    [b, t, z1, ub, vb],
                    [b, t, z0, ub, va],
                ],
            },
            1 => Quad {
                side: 1,
                v: [
                    [a, bt, z1, ua, va],
                    [a, bt, z0, ua, vb],
                    [b, bt, z0, ub, vb],
                    [b, bt, z1, ub, va],
                ],
            },
            2 => Quad {
                side: 2,
                v: [
                    [a, t, z0, ub, va],
                    [a, bt, z0, ub, vb],
                    [a, bt, z1, ua, vb],
                    [a, t, z1, ua, va],
                ],
            },
            _ => Quad {
                side: 3,
                v: [
                    [b, t, z1, ub, va],
                    [b, bt, z1, ub, vb],
                    [b, bt, z0, ua, vb],
                    [b, t, z0, ua, va],
                ],
            },
        };
        out.push(quad);
    }
    out
}
fn asset_path(kind: &str, name: &str, extension: &str) -> String {
    let (ns, local) = name.split_once(':').unwrap_or(("minecraft", name));
    format!("assets/{ns}/{kind}/{local}.{extension}")
}
pub fn load(r: &mut Reference) -> Result<Vec<FlatAsset>, String> {
    let mut out = Vec::new();
    for (id, name) in NAMES.into_iter().enumerate().map(|(i,n)|(200+i as NativeId,n)).chain([(crate::sugar_cane::ITEM,"sugar_cane"),(crate::cactus::FLOWER_ITEM,"cactus_flower"),(crate::dry_vegetation::DEAD_ITEM,"dead_bush"),(crate::dry_vegetation::SHORT_ITEM,"short_dry_grass"),(crate::dry_vegetation::TALL_ITEM,"tall_dry_grass"),(crate::hanging_roots::ITEM,"hanging_roots"),(crate::cave_vines::BERRY_ITEM,"glow_berries"),(crate::lichen::LICHEN_ITEM,"glow_lichen"),(crate::lichen::SHEARS,"shears"),(crate::lichen_interactions::BONE_MEAL,"bone_meal"),(crate::pointed::ITEM,"pointed_dripstone"),(SHORT_GRASS,"short_grass"),(crate::tall_grass::ITEM,"tall_grass"),(crate::fern::FERN_ITEM,"fern"),(crate::fern::ITEM,"large_fern"),(crate::decorators::VINE_ITEM,"vine"),(crate::decorators::BROWN_ITEM,"brown_mushroom"),(crate::decorators::RED_ITEM,"red_mushroom"),(crate::oak_sapling::POPPY_ITEM,"poppy"),(crate::birch_tree::SAPLING_ITEM,"birch_sapling"),(crate::spruce_tree::SAPLING_ITEM,"spruce_sapling"),(crate::acacia_tree::SAPLING_ITEM,"acacia_sapling"),(crate::jungle_tree::SAPLING_ITEM,"jungle_sapling"),(crate::cocoa::BEANS,"cocoa_beans"),(crate::forest_flower::LILAC_ITEM,"lilac"),(crate::forest_flower::ROSE_ITEM,"rose_bush"),(crate::forest_flower::PEONY_ITEM,"peony"),(crate::forest_flower::LILY_ITEM,"lily_of_the_valley"),(crate::forest_flower::ALLIUM_ITEM,"allium"),(crate::forest_flower::AZURE_BLUET_ITEM,"azure_bluet"),(crate::forest_flower::RED_TULIP_ITEM,"red_tulip"),(crate::forest_flower::ORANGE_TULIP_ITEM,"orange_tulip"),(crate::forest_flower::WHITE_TULIP_ITEM,"white_tulip"),(crate::forest_flower::PINK_TULIP_ITEM,"pink_tulip"),(crate::forest_flower::OXEYE_DAISY_ITEM,"oxeye_daisy"),(crate::forest_flower::CORNFLOWER_ITEM,"cornflower")]) {
        let initial: Value =
            serde_json::from_slice(&r.read(&format!("assets/minecraft/items/{name}.json"))?)
                .map_err(|e| e.to_string())?;
        if initial["model"]["type"].as_str() != Some("minecraft:model") {
            return Err(format!("Unsupported item model dispatch {name}"));
        }
        let mut model = initial["model"]["model"]
            .as_str()
            .ok_or("Missing flat model location")?
            .to_owned();
        let mut layer = None;
        let mut ground = None;
        let mut generated = false;
        for _ in 0..16 {
            if model.strip_prefix("minecraft:").unwrap_or(&model) == "builtin/generated" {
                generated = true;
                break;
            }
            let json: Value =
                serde_json::from_slice(&r.read(&asset_path("models", &model, "json"))?)
                    .map_err(|e| e.to_string())?;
            if layer.is_none() {
                layer = json["textures"]["layer0"].as_str().map(str::to_owned);
            }
            if json["textures"]["layer1"].is_string() {
                return Err(format!("Multilayer item not yet supported {name}"));
            }
            if ground.is_none() && json["display"]["ground"].is_object() {
                ground = Some(json["display"]["ground"].clone());
            }
            if let Some(parent) = json["parent"].as_str() {
                model = parent.to_owned()
            } else {
                break;
            }
        }
        if !generated {
            return Err(format!("Not a generated sprite model: {name}"));
        }
        let layer = layer.ok_or("Missing layer0")?;
        let mut image = assets::png(r.read(&asset_path("textures", &layer, "png"))?)?;if matches!(id,SHORT_GRASS|crate::tall_grass::ITEM|crate::fern::FERN_ITEM|crate::fern::ITEM){if initial["model"]["tints"]!=serde_json::json!([{"type":"minecraft:grass","temperature":0.5,"downfall":1.0}]){return Err("Unexpected original grass item tint".into())}let tint=assets::tint_map(r,"assets/minecraft/textures/colormap/grass.png",0.5,1.0)?;for p in image.rgba.chunks_exact_mut(4){for i in 0..3{p[i]=(p[i]as u16*tint[i]as u16/255)as u8;}}}
        if id==crate::decorators::VINE_ITEM {if initial["model"]["tints"]!=serde_json::json!([{"type":"minecraft:constant","value":-12012264}]){return Err("Unexpected original vine item tint".into())}let v=-12012264i32 as u32;let tint=[((v>>16)&255)as u8,((v>>8)&255)as u8,(v&255)as u8];for p in image.rgba.chunks_exact_mut(4){for i in 0..3{p[i]=(p[i]as u16*tint[i]as u16/255)as u8;}}}
        let g = ground.ok_or("Missing source ground transform")?;
        let scale = g["scale"].as_array().ok_or("Missing ground scale")?;
        let ground_scale = [
            scale[0].as_f64().ok_or("scale")? as f32,
            scale[1].as_f64().ok_or("scale")? as f32,
            scale[2].as_f64().ok_or("scale")? as f32,
        ];
        if g["rotation"]
            .as_array()
            .is_some_and(|v| v.iter().any(|x| x.as_f64() != Some(0.)))
        {
            return Err("Ground rotation not supported for generated item".into());
        }
        let e = edges(&image);
        let quads = quads(&image, &e);
        out.push(FlatAsset {
            id,
            image,
            edges: e,
            quads,
            ground_scale,
            ground_translation:std::array::from_fn(|i|g["translation"][i].as_f64().unwrap_or(0.)as f32/16.),
        });
    }
    Ok(out)
}
fn seed(id: NativeId) -> Option<u64> {
    match id {
        200 => Some(1151),
        201 => Some(1152),
        202 => Some(1153),
        203 => Some(1030),
        204 => Some(1090),
        205 => Some(1285),
        206 => Some(1083),
        207 => Some(1050),
        208 => Some(1060),
        209 => Some(1042),
        210 => Some(1119),
        211 => Some(1213),
        212 => Some(1088),
        213 => Some(89),
        214 => Some(1052),
        215 => Some(1089),
        216 => Some(1043),
        217 => Some(1033),
        218 => Some(1034),
        219 => Some(1040),
        220 => Some(1041),
        221 => Some(1070),
        222 => Some(1154),
        223 => Some(1044),
        224 => Some(847),
        225 => Some(1035),
        226 => Some(1037),
        227 => Some(1167),
        228 => Some(1036),
        229 => Some(1597),
        230=>Some(1155),231=>Some(1049),232=>Some(1059),233=>Some(1069),234=>Some(1064),235=>Some(1074),236=>Some(1079),
        crate::sugar_cane::ITEM=>Some(339),crate::cactus::ITEM=>Some(429),crate::cactus::FLOWER_ITEM=>Some(430),crate::dry_vegetation::DEAD_ITEM=>Some(256),crate::dry_vegetation::SHORT_ITEM=>Some(258),crate::dry_vegetation::TALL_ITEM=>Some(259),crate::hanging_roots::ITEM=>Some(349),crate::cave_vines::BERRY_ITEM=>Some(1552),crate::lichen::LICHEN_ITEM=>Some(501),crate::lichen::SHEARS=>Some(1279),crate::lichen_interactions::BONE_MEAL=>Some(1239),crate::pointed::ITEM=>Some(1599),
        _ => None,
    }
}
pub fn offsets(stack: ItemStack, depth: f32) -> Vec<[f32; 3]> {
    let copies = crate::drops::rendered_amount(stack.count);
    let span = depth * 1.5;
    let initial = -span * (copies - 1) as f32 / 2.;
    let mut ret = vec![[0., 0., initial]];
    let Some(seed) = seed(stack.id) else {
        return ret;
    };
    let mut state = ((seed + stack.damage as u64) ^ 0x5deece66d) & ((1u64 << 48) - 1);
    let mut next = || {
        state = state.wrapping_mul(0x5deece66d).wrapping_add(11) & ((1u64 << 48) - 1);
        ((state >> 24) as f32 / (1u32 << 24) as f32 * 2. - 1.) * 0.15f32 * 0.5f32
    };
    for i in 1..copies {
        ret.push([next(), next(), initial + i as f32 * span]);
    }
    ret
}
pub fn verify(dir: &Path, items: &[FlatAsset]) -> Result<String, String> {
    let mut source = BTreeMap::<NativeId, BTreeSet<Edge>>::new();
    let mut id = 0;
    for l in std::fs::read_to_string(dir.join("source-flat.tsv"))
        .map_err(|e| e.to_string())?
        .lines()
    {
        let f = l.split_whitespace().collect::<Vec<_>>();
        if f[0] == "I" {
            id = f[1].parse().map_err(|_| "id")?;
            source.insert(id, BTreeSet::new());
        } else {
            let n = |i: usize| f[i].parse::<usize>().map_err(|_| "edge");
            let dir = match f[1] {
                "UP" => 0,
                "DOWN" => 1,
                "LEFT" => 2,
                "RIGHT" => 3,
                _ => return Err("direction".into()),
            };
            source.get_mut(&id).ok_or("missing item")?.insert(Edge {
                dir,
                x0: n(2)?,
                y0: n(3)?,
                x1: n(4)?,
                y1: n(5)?,
            });
        }
    }
    let mut edge_count = 0;
    for item in items.iter().filter(|i| source.contains_key(&i.id)) {
        let actual = item.edges.iter().copied().collect::<BTreeSet<_>>();
        if source.get(&item.id) != Some(&actual) {
            return Err(format!("Flat edges mismatch {}", item.id));
        }
        edge_count += actual.len();
    }
    let mut quad_count = 0;
    let mut max_error = 0f32;
    let mut model = Vec::<Quad>::new();
    let mut used = Vec::new();
    for l in std::fs::read_to_string(dir.join("source-quad.tsv"))
        .map_err(|e| e.to_string())?
        .lines()
    {
        let f = l.split_whitespace().collect::<Vec<_>>();
        if f[0] == "I" {
            if !used.iter().all(|&x: &bool| x) {
                return Err("Unmatched quad".into());
            }
            id = f[1].parse().map_err(|_| "id")?;
            model = items
                .iter()
                .find(|d| d.id == id)
                .ok_or("missing item")?
                .quads
                .clone();
            used = vec![false; model.len()];
            if model.len() != f[2].parse::<usize>().map_err(|_| "count")? {
                return Err("quad count mismatch".into());
            }
        } else {
            let side = match f[1] {
                "up" => 0,
                "down" => 1,
                "west" => 2,
                "east" => 3,
                "south" => 4,
                "north" => 5,
                _ => return Err("quad side".into()),
            };
            let mut expect = [[0f32; 5]; 4];
            for i in 0..4 {
                for j in 0..5 {
                    expect[i][j] = f[2 + 5 * i + j].parse().map_err(|_| "quad value")?;
                }
            }
            let mut found = None;
            let mut best = f32::INFINITY;
            for (i, m) in model.iter().enumerate() {
                if used[i] || m.side != side {
                    continue;
                }
                let mut d = 0f32;
                for k in 0..4 {
                    for j in 0..5 {
                        d = d.max((m.v[k][j] - expect[k][j]).abs());
                    }
                }
                if d < best {
                    best = d;
                    found = Some(i);
                }
            }
            if best > 1e-6 {
                return Err(format!(
                    "Flat quad mismatch id={id}, error={best}, source={l}"
                ));
            }
            used[found.ok_or("quad missing")?] = true;
            max_error = max_error.max(best);
            quad_count += 1;
        }
    }
    if !used.iter().all(|&x| x) {
        return Err("Last unmatched quad".into());
    }
    let mut cluster_count = 0;
    for l in std::fs::read_to_string(dir.join("source-flat-cluster.tsv"))
        .map_err(|e| e.to_string())?
        .lines()
    {
        let f = l.split_whitespace().collect::<Vec<_>>();
        match f[0] {
            "I" => {
                id = f[1].parse().map_err(|_| "id")?;
                if seed(id) != Some(f[3].parse().map_err(|_| "seed")?) {
                    return Err("Flat seed mismatch".into());
                }
            }
            "V" => {
                let k = f[2].parse::<usize>().map_err(|_| "index")?;
                let off = offsets(ItemStack::new(id, max_stack(id)), 0.03125);
                // Source oracle exercises all RNG samples even for nonstackable items:
                let mut state = (seed(id).unwrap() ^ 0x5deece66d) & ((1u64 << 48) - 1);
                let mut value = || {
                    state = state.wrapping_mul(0x5deece66d).wrapping_add(11) & ((1u64 << 48) - 1);
                    ((state >> 24) as f32 / (1u32 << 24) as f32 * 2. - 1.) * 0.15 * 0.5
                };
                let mut xy = [0.; 2];
                for _ in 0..k {
                    xy = [value(), value()]
                }
                for j in 0..2 {
                    let expected = f[3 + j].parse::<f32>().map_err(|_| "offset")?;
                    if (xy[j] - expected).abs() > 1e-8
                        || off.get(k).is_some_and(|o| (o[j] - expected).abs() > 1e-8)
                    {
                        return Err("Flat cluster offset mismatch".into());
                    }
                }
                cluster_count += 1;
            }
            _ => {}
        }
    }
    let expected = match source.len() {
        1 => (32, 34, 4),
        2 => (60, 64, 8),
        4 => (134, 142, 16),
        8 => (348,364,32),
        10 => (368, 388, 40),
        13 => (480, 506, 52),
        14 => (554, 582, 56),
        15 => (604, 634, 60),
        16 => (662, 694, 64),
        17 => (696, 730, 68),
        19 => (764, 802, 76),
        21 => (832, 874, 84),
        22 => (884, 928, 88),
        _ => return Err("Invalid flat source count".into()),
    };
    if (edge_count, quad_count, cluster_count) != expected {
        return Err(format!(
            "Incomplete flat source {edge_count}/{quad_count}/{cluster_count}"
        ));
    }
    Ok(format!(
        "source_flat_items={}\nsource_flat_edges={edge_count}\nsource_flat_quads={quad_count}\nmax_quad_error={max_error}\nsource_flat_cluster_offsets={cluster_count}\nsource_flat_mismatches=0\n",
        source.len()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn flat_oracle_when_supplied() {
        if let (Ok(dir), Ok(jar)) = (
            std::env::var("XYO_FLAT_PATH"),
            std::env::var("XYO_REFERENCE_JAR"),
        ) {
            let mut r = Reference::open(Path::new(&jar), None, &[]).unwrap();
            let items = load(&mut r).unwrap();
            // Original Java generated item routes: block/jungle_sapling and item/cocoa_beans.
            // Verify all source-generated catalog identities exactly once, and both new original
            // textures plus the original q413 generated quad counts before runtime startup.
            let flat_catalog=CATALOG.iter().copied().filter(|&id|is_flat(id)).collect::<BTreeSet<_>>();
            let ids=items.iter().map(|v|v.id).collect::<BTreeSet<_>>();
            assert_eq!(ids.len(),items.len());
            assert_eq!(ids,flat_catalog);
            for (id,path,count) in [(crate::jungle_tree::SAPLING_ITEM,"assets/minecraft/textures/block/jungle_sapling.png",56),(crate::cocoa::BEANS,"assets/minecraft/textures/item/cocoa_beans.png",66)] {
                let source=assets::png(r.read(path).unwrap()).unwrap();
                let actual=items.iter().find(|m|m.id==id).unwrap();
                assert_eq!((actual.image.width,actual.image.height),(source.width,source.height));
                assert_eq!(actual.image.rgba,source.rgba);
                assert_eq!(actual.quads.len(),count);
            }
            println!("source_jungle_cocoa_flat_icons_original_generated_rgba_and_quads56_66_exact=true all_generated_catalog_routes={}",ids.len());
            println!("{}", verify(Path::new(&dir), &items).unwrap());
            println!("{}", verify_throw(Path::new(&dir)).unwrap());
        }
    }
}

/// Source LivingEntity.createItemStackToDrop, normal throw (not death scatter).
/// Java RandomSource.create's 48-bit float stream with a supplied seed.
pub fn throw_velocity(yaw: f32, pitch: f32, seed: u64) -> [f64; 3] {
    let mut state = (seed ^ 0x5deece66d) & ((1u64 << 48) - 1);
    let mut r = || {
        state = state.wrapping_mul(0x5deece66d).wrapping_add(11) & ((1u64 << 48) - 1);
        (state >> 24) as f32 / (1u32 << 24) as f32
    };
    let (sx, cx) = crate::travel::trig(-pitch);
    let (sy, cy) = crate::travel::trig(yaw + 180.);
    let (sx, cx, sy, cy) = (sx as f32, cx as f32, sy as f32, cy as f32);
    let angle = r() * 6.2831855f32;
    let magnitude = 0.02f32 * r();
    [
        (-sy * cx * 0.3f32) as f64 + (angle as f64).cos() * magnitude as f64,
        ((-sx * 0.3f32 + 0.1f32) + (r() - r()) * 0.1f32) as f64,
        (cy * cx * 0.3f32) as f64 + (angle as f64).sin() * magnitude as f64,
    ]
}
pub fn verify_throw(dir: &Path) -> Result<String, String> {
    let mut count = 0;
    let mut max_error = 0f64;
    let source =
        std::fs::read_to_string(dir.join("source-throw.tsv")).map_err(|e| e.to_string())?;
    for l in source.lines() {
        let f = l.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| f[i].parse::<f64>().map_err(|e| e.to_string());
        let vel = throw_velocity(n(1)? as f32, n(2)? as f32, n(0)? as u64);
        let y = 101. + PlayerPose::Standing.eye() as f64 - 0.30000001192092896;
        if (y - n(4)?).abs() > 1e-10 || n(3)? != 8.5 || n(5)? != 8.5 || n(9)? != 40. {
            return Err("Source throw position/delay".into());
        }
        let mut err = 0f64;
        for i in 0..3 {
            err = err.max((vel[i] - n(6 + i)?).abs())
        }
        max_error = max_error.max(err);
        if err > 1e-8 {
            return Err(format!("Source throw mismatch {count}: {err} {vel:?} {l}"));
        }
        count += 1;
    }
    if count != 128 {
        return Err("Incomplete source throw oracle".into());
    }
    Ok(format!(
        "source_player_throw_cases={count}\nsource_throw_max_error={max_error}\nsource_throw_mismatches=0\n"
    ))
}

use crate::world::NativeId;






