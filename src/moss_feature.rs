use crate::ore_feature::{OreRandom, Pos};
use crate::world::*;
use std::collections::{BTreeMap, BTreeSet};
struct Spec {
    ground: NativeId,
    tag: BTreeSet<String>,
    weighted: Vec<(NativeId, u32)>,
    min_radius: i32,
    max_radius: i32,
    edge: f32,
    vegetation: f32,
}
fn tag(
    r: &mut crate::assets::Reference,
    k: &str,
    out: &mut BTreeSet<String>,
    seen: &mut BTreeSet<String>,
) -> Result<(), String> {
    if !seen.insert(k.into()) {
        return Ok(());
    }
    let j = r.base_json(&format!("data/minecraft/tags/block/{k}.json"))?;
    for v in j["values"].as_array().ok_or("Source tag values")? {
        let n = v
            .as_str()
            .or_else(|| v["id"].as_str())
            .ok_or("Source tag row")?;
        if let Some(t) = n.strip_prefix("#minecraft:") {
            tag(r, t, out, seen)?;
        } else {
            out.insert(n.to_owned());
        }
    }
    Ok(())
}
impl Spec {
    fn load(r: &mut crate::assets::Reference, pale: bool) -> Result<Self, String> {
        Self::load_kind(r, pale, false)
    }
    fn load_kind(
        r: &mut crate::assets::Reference,
        pale: bool,
        natural: bool,
    ) -> Result<Self, String> {
        let n = if pale { "pale_moss" } else { "moss" };
        let (min_radius, max_radius, edge, vegetation) = if !natural {
            (1, 2, 0.75, 0.6)
        } else if pale {
            (2, 4, 0.75, 0.3)
        } else {
            (4, 7, 0.3, 0.8)
        };
        let suffix = if natural { "" } else { "_bonemeal" };
        let feature = r.base_json(&format!(
            "data/minecraft/worldgen/feature/{n}_patch{suffix}.json"
        ))?;
        if feature["type"] != "minecraft:vegetation_patch"
            || feature["depth"] != 1
            || feature["extra_bottom_block_chance"] != 0.0
            || feature["extra_edge_column_chance"] != edge
            || feature["vegetation_chance"] != vegetation
            || feature["vertical_range"] != 5
            || feature["surface"] != "floor"
            || feature["xz_radius"]["type"] != "minecraft:uniform"
            || feature["xz_radius"]["min_inclusive"] != min_radius
            || feature["xz_radius"]["max_inclusive"] != max_radius
            || feature["replaceable"] != "#minecraft:moss_replaceable"
            || feature["vegetation_feature"]["feature"] != format!("minecraft:{n}_vegetation")
            || !feature["vegetation_feature"]["placement"]
                .as_array()
                .is_some_and(Vec::is_empty)
            || feature["ground_state"]["id"] != format!("minecraft:{n}_block")
        {
            return Err("Unexpected original moss patch configuration".into());
        }
        let mut names = BTreeSet::new();
        tag(r, "moss_replaceable", &mut names, &mut BTreeSet::new())?;
        let v = r.base_json(&format!(
            "data/minecraft/worldgen/feature/{n}_vegetation.json"
        ))?;
        if v["type"] != "minecraft:simple_block" || v["to_place"]["type"] != "minecraft:weighted" {
            return Err("Original moss vegetation provider".into());
        }
        let mut weighted = Vec::new();
        for e in v["to_place"]["entries"]
            .as_array()
            .ok_or("Source moss vegetation entries")?
        {
            let name = e["data"].as_str().ok_or("Original plant state")?;
            let b = match name {
                "minecraft:short_grass" => SHORT_GRASS,
                "minecraft:tall_grass" => crate::tall_grass::LOWER,
                "minecraft:pale_moss_carpet" => crate::pale_carpet::START,
                _ => crate::moss_veg::id(name).ok_or("Missing source moss vegetation state")?,
            };
            weighted.push((b, e["weight"].as_u64().ok_or("Source weight")? as u32));
        }
        Ok(Self {
            ground: crate::moss::id(&format!("{n}_block")).unwrap(),
            tag: names,
            weighted,
            min_radius,
            max_radius,
            edge: edge as f32,
            vegetation: vegetation as f32,
        })
    }
    fn pick(&self, r: &mut impl OreRandom) -> NativeId {
        let mut n = r.next_int(self.weighted.iter().map(|v| v.1).sum());
        for &(b, w) in &self.weighted {
            if n < w {
                return b;
            }
            n -= w;
        }
        unreachable!()
    }
}
type Writes = Vec<(Pos, NativeId)>;
fn add(p: Pos, q: Pos) -> Pos {
    (p.0 + q.0, p.1 + q.1, p.2 + q.2)
}
fn read(c: &BTreeMap<Pos, NativeId>, base: &impl Fn(Pos) -> NativeId, p: Pos) -> NativeId {
    c.get(&p).copied().unwrap_or_else(|| base(p))
}
fn write(c: &mut BTreeMap<Pos, NativeId>, writes: &mut Writes, p: Pos, b: NativeId) {
    c.insert(p, b);
    writes.push((p, b))
}
fn masks(
    c: &BTreeMap<Pos, NativeId>,
    base: &impl Fn(Pos) -> NativeId,
    p: Pos,
) -> Result<[bool; 4], String> {
    let mut a = [false; 4];
    for (i, d) in crate::lichen::DIRS[..4].iter().enumerate() {
        a[i] = crate::lichen::support_id(read(c, base, add(p, *d)), i)
            .ok_or("Missing original moss carpet support profile")?;
    }
    Ok(a)
}
fn place(
    spec: &Spec,
    origin: Pos,
    r: &mut impl OreRandom,
    base: &impl Fn(Pos) -> NativeId,
) -> Result<(bool, BTreeMap<Pos, NativeId>, Writes), String> {
    place_with_region(spec, origin, r, base, None)
}
fn place_with_region(
    spec: &Spec,
    origin: Pos,
    r: &mut impl OreRandom,
    base: &impl Fn(Pos) -> NativeId,
    mut region: Option<&mut crate::worldgen::Xoroshiro>,
) -> Result<(bool, BTreeMap<Pos, NativeId>, Writes), String> {
    let mut c = BTreeMap::new();
    let mut writes = Vec::new();
    let mut ground = Vec::new();
    let range = (spec.max_radius - spec.min_radius + 1) as u32;
    let xrad = 1 + spec.min_radius + r.next_int(range) as i32;
    let zrad = 1 + spec.min_radius + r.next_int(range) as i32;
    for x in -xrad..=xrad {
        for z in -zrad..=zrad {
            let edge_x = x.abs() == xrad;
            let edge_z = z.abs() == zrad;
            if edge_x && edge_z {
                continue;
            }
            if (edge_x || edge_z) && r.next_float() > spec.edge {
                continue;
            }
            let mut p = add(origin, (x, 0, z));
            for _ in 0..5 {
                if read(&c, base, p) != AIR {
                    break;
                }
                p.1 -= 1;
            }
            for _ in 0..5 {
                if read(&c, base, p) == AIR {
                    break;
                }
                p.1 += 1;
            }
            let q = add(p, (0, -1, 0));
            let old = read(&c, base, q);
            if read(&c, base, p) != AIR
                || !crate::ice_placement::source_sturdy_face(old, 4)
                    .ok_or("Missing original vegetation ground support")?
            {
                continue;
            }
            if old == spec.ground {
                ground.push(q);
                continue;
            }
            if !spec.tag.contains(&crate::palette::game_state(old).name) {
                continue;
            }
            write(&mut c, &mut writes, q, spec.ground);
            ground.push(q);
        }
    }
    let ok = !ground.is_empty();
    for q in crate::java_moss_set::order(ground)? {
        if r.next_float() >= spec.vegetation {
            continue;
        }
        let p = add(q, (0, 1, 0));
        let plant = spec.pick(r);
        let below = read(&c, base, q);
        if plant == crate::tall_grass::LOWER {
            if !crate::grass_gen::supports_short_grass(below) {
                continue;
            }
            let above = add(p, (0, 1, 0));
            let top = read(&c, base, above);
            if top != AIR
                && (!crate::ice_placement::source_replaceable_id(top).unwrap_or(false)
                    || fluid_state(top).is_some())
            {
                continue;
            }
            write(&mut c, &mut writes, p, plant);
            write(&mut c, &mut writes, above, crate::tall_grass::UPPER);
        } else if plant == crate::pale_carpet::START {
            if below == AIR {
                continue;
            }
            let old_top = crate::pale_carpet::decode(read(&c, base, add(p, (0, 1, 0))));
            let low = crate::pale_carpet::update(
                crate::pale_carpet::Carpet {
                    bottom: true,
                    sides: [0; 4],
                },
                masks(&c, base, p)?,
                old_top,
                crate::pale_carpet::decode(below),
                true,
            );
            write(&mut c, &mut writes, p, crate::pale_carpet::encode(low));
            let q = add(p, (0, 1, 0));
            let qid = read(&c, base, q);
            let next = crate::pale_carpet::topper(
                low,
                masks(&c, base, q)?,
                crate::pale_carpet::decode(read(&c, base, add(q, (0, 1, 0)))),
                crate::pale_carpet::decode(qid),
                crate::ice_placement::source_replaceable_id(qid)
                    .ok_or("Missing source topper replaceability")?,
                || match region.as_deref_mut() {
                    Some(region_rng) => region_rng.next_long() & 1 != 0,
                    None => r.next_int(2) != 0,
                },
            );
            if let Some(t) = next {
                write(&mut c, &mut writes, q, crate::pale_carpet::encode(t));
                let updated = crate::pale_carpet::update(
                    low,
                    masks(&c, base, p)?,
                    Some(t),
                    crate::pale_carpet::decode(below),
                    true,
                );
                write(&mut c, &mut writes, p, crate::pale_carpet::encode(updated));
            }
        } else if plant == SHORT_GRASS && crate::grass_gen::supports_short_grass(below)
            || crate::moss_veg::is_vegetation(plant) && crate::moss_veg::supports(plant, below)
        {
            write(&mut c, &mut writes, p, plant);
        }
    }
    Ok((ok, c, writes))
}
fn fixture(p: Pos, scene: i32, ox: i32, oz: i32, moss: NativeId) -> NativeId {
    let dx = p.0 - ox;
    let dz = p.2 - oz;
    let y = p.1;
    let h = if scene == 1 {
        63 + (dx + dz).rem_euclid(4)
    } else {
        63
    };
    if dx == 0 && dz == 0 && y == 63 {
        return moss;
    }
    if y < h {
        return STONE;
    }
    if y == h {
        if scene == 2 {
            return match (dx + dz).rem_euclid(8) {
                0 => DIRT,
                1 => SAND,
                2 => STONE,
                3 => FARMLAND_START,
                4 => CLAY,
                5 => terrain_id("mud").unwrap(),
                6 => BEDROCK,
                _ => GRASS,
            };
        }
        return GRASS;
    }
    if scene == 3 && y == h + 1 && (dx + dz).rem_euclid(5) == 0 {
        return WATER_START;
    }
    if scene == 4 && (dx == 1 || dz == -2) && y <= h + 3 {
        return STONE;
    }
    if scene == 5 && y == h + 2 && (dx + dz).rem_euclid(3) == 0 {
        return STONE;
    }
    AIR
}
#[test]
fn source_moss_bonemeal_feature_when_supplied() {
    let Ok(d) = std::env::var("XYO_MOSS_BONEMEAL_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let specs = [
        Spec::load(&mut r, false).unwrap(),
        Spec::load(&mut r, true).unwrap(),
    ];
    let (mut n, mut writes) = (0, 0);
    let mut expected = Vec::new();
    let mut got = Vec::new();
    let mut prev = String::new();
    for l in
        std::fs::read_to_string(std::path::Path::new(&d).join("source-moss-bonemeal-feature.tsv"))
            .unwrap()
            .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        if v[0] == "F" {
            assert_eq!(got, expected, "Previous source writes {prev}");
            got.clear();
            expected.clear();
            let spec = &specs[usize::from(v[1].starts_with("pale"))];
            let scene = v[2].parse().unwrap();
            let seed = v[3].parse().unwrap();
            let ox = v[4].parse().unwrap();
            let oz = v[5].parse().unwrap();
            let mut r = crate::farm::FarmRandom::new(seed);
            let (ok, c, w) = place(spec, (ox, 64, oz), &mut r, &|p| {
                fixture(p, scene, ox, oz, spec.ground)
            })
            .unwrap();
            assert_eq!(ok, v[6].parse::<bool>().unwrap(), "{l}");
            assert_eq!(r.next_long() as i64, v[7].parse::<i64>().unwrap(), "{l}");
            assert_eq!(
                (c.len(), w.len()),
                (v[8].parse().unwrap(), v[9].parse().unwrap()),
                "{l}"
            );
            got = w;
            n += 1;
            prev = l.to_owned();
        } else {
            let name = v[4].strip_prefix("Block{").unwrap().replace('}', "");
            let s = crate::lightblocks::parse_state(&name).unwrap();
            let b = crate::palette::gameplay(&s).unwrap();
            expected.push((
                (
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                ),
                b,
            ));
            writes += 1;
        }
    }
    assert_eq!(got, expected, "{prev}");
    assert_eq!((n, writes), (1536, 74934));
    println!(
        "source_moss_bonemeal_runs={n} ordered_source_writes={writes} exact_rng=true exact_tag_and_weighted_provider=true"
    );
}

static SPEC: std::sync::OnceLock<Result<[Spec; 2], String>> = std::sync::OnceLock::new();
fn installed() -> Result<&'static [Spec; 2], String> {
    SPEC.get_or_init(|| {
        #[cfg(test)]
        let jar = std::env::var_os("XYO_REFERENCE_JAR")
            .map(std::path::PathBuf::from)
            .or_else(crate::assets::default_reference)
            .ok_or("Missing source moss feature reference")?;
        #[cfg(not(test))]
        let jar =
            crate::assets::default_reference().ok_or("Missing source moss feature reference")?;
        let mut r = crate::assets::Reference::open(&jar, None, &[])?;
        Ok([Spec::load(&mut r, false)?, Spec::load(&mut r, true)?])
    })
    .as_ref()
    .map_err(Clone::clone)
}
pub fn fertilize(w: &mut World, p: Pos) -> bool {
    let id = w.get(p.0, p.1, p.2);
    if !crate::moss::is_moss(id) || w.get(p.0, p.1 + 1, p.2) != AIR {
        return false;
    }
    let Ok(specs) = installed() else { return false };
    let mut rng = w
        .farm_random
        .unwrap_or_else(|| crate::farm::FarmRandom::new(w.seed));
    let plan = place(
        &specs[usize::from(id == crate::moss::BLOCKS[1])],
        add(p, (0, 1, 0)),
        &mut rng,
        &|q| w.get(q.0, q.1, q.2),
    );
    let Ok((_, _, writes)) = plan else {
        return false;
    };
    if writes.iter().any(|(_, b)| !block_valid(*b)) {
        return false;
    }
    w.farm_random = Some(rng);
    for (q, b) in writes {
        if q.1 >= w.min_y() && q.1 < w.max_y() && w.get(q.0, q.1, q.2) != b {
            w.set(q, b);
        }
    }
    true
}
fn actual_fixture(p: Pos, scene: i32, moss: NativeId) -> NativeId {
    let x = p.0 - 8;
    let z = p.2 - 8;
    let y = p.1;
    let h = if scene == 1 {
        110 + (x + z).rem_euclid(4)
    } else {
        110
    };
    if x == 0 && z == 0 && y == 110 {
        return moss;
    }
    if x == 0 && z == 0 && y == 111 && scene >= 3 {
        return if scene == 3 { STONE } else { WATER_START };
    }
    if y < h {
        return STONE;
    }
    if y == h {
        return if scene == 2 { BEDROCK } else { GRASS };
    }
    AIR
}
#[test]
fn source_moss_bonemeal_actual_when_supplied() {
    let Ok(d) = std::env::var("XYO_MOSS_BONEMEAL_REFERENCE") else {
        return;
    };
    let (mut got, mut expected) = (BTreeMap::new(), BTreeMap::new());
    let (mut n, mut cells, mut accepted) = (0, 0, 0);
    let mut prev = String::new();
    for l in
        std::fs::read_to_string(std::path::Path::new(&d).join("source-moss-bonemeal-actual.tsv"))
            .unwrap()
            .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        if v[0] == "F" {
            assert_eq!(got, expected, "{prev}");
            got.clear();
            expected.clear();
            let moss = crate::moss::id(v[1]).unwrap();
            let scene = v[2].parse::<i32>().unwrap();
            let seed = v[3].parse::<i64>().unwrap() as u64;
            let mut w = World::new_flat(
                2641,
                FlatSpec {
                    min: -64,
                    height: 384,
                    layers: vec![STONE; 65],
                },
            );
            let mut before = BTreeMap::new();
            for y in 104..=119 {
                for x in 3..=13 {
                    for z in 3..=13 {
                        let p = (x, y, z);
                        w.set(p, actual_fixture(p, scene, moss));
                    }
                }
            }
            for y in 104..=119 {
                for x in 3..=13 {
                    for z in 3..=13 {
                        let p = (x, y, z);
                        before.insert(p, w.get(x, y, z));
                    }
                }
            }
            w.farm_random = Some(crate::farm::FarmRandom::new(seed));
            let mut player = w.spawn();
            player.x = 8.5;
            player.z = 8.5;
            player.y = 113.;
            player.pitch = -89.;
            player.yaw = 0.;
            player.selected = 0;
            player
                .set_inventory_stack(27, ItemStack::new(crate::lichen_interactions::BONE_MEAL, 2));
            let ok = if scene < 3 {
                w.interact_item(&mut player, true)
            } else {
                fertilize(&mut w, (8, 110, 8))
            };
            assert_eq!(ok, v[4].parse::<bool>().unwrap(), "{l}");
            assert_eq!(
                player.inventory_stack(27).count,
                v[5].parse::<u8>().unwrap(),
                "{l}"
            );
            assert_eq!(
                w.farm_random.unwrap().next_long() as i64,
                v[6].parse::<i64>().unwrap(),
                "{l}"
            );
            for (p, old) in before {
                let id = w.get(p.0, p.1, p.2);
                if id != old {
                    got.insert(p, id);
                }
            }
            assert_eq!(got.len(), v[7].parse::<usize>().unwrap(), "{l}");
            n += 1;
            accepted += usize::from(ok);
            prev = l.to_owned();
            if ok && seed == 0 && scene == 0 {
                let path = std::env::temp_dir()
                    .join(format!("moss-bonemeal-{}-{moss}.xyo", std::process::id()));
                let state = w.farm_random;
                w.save(&path, &player).unwrap();
                let (mut w, player) = World::restore(&path).unwrap();
                w.load_chunk((0, 0));
                for (&p, &b) in &got {
                    assert_eq!(w.get(p.0, p.1, p.2), b);
                }
                assert_eq!(w.farm_random, state);
                assert_eq!(player.inventory_stack(27).count, 1);
                std::fs::remove_file(path).unwrap();
            }
        } else {
            let p = v[1]
                .split(',')
                .map(|n| n.parse::<i32>().unwrap())
                .collect::<Vec<_>>();
            let name = v[2].strip_prefix("Block{").unwrap().replace('}', "");
            let id =
                crate::palette::gameplay(&crate::lightblocks::parse_state(&name).unwrap()).unwrap();
            expected.insert((p[0], p[1], p[2]), id);
            cells += 1;
        }
    }
    assert_eq!(got, expected, "{prev}");
    assert_eq!((n, accepted), (80, 48));
    println!(
        "source_moss_bonemeal_actual_cases={n} valid_item_consumptions={accepted} exact_changed_cells={cells} original_rng_and_save_reopen=true"
    );
}

#[test]
fn source_natural_moss_patch_when_supplied() {
    let Ok(d) = std::env::var("XYO_NATURAL_MOSS_PATCH_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let specs = [
        Spec::load_kind(&mut r, false, true).unwrap(),
        Spec::load_kind(&mut r, true, true).unwrap(),
    ];
    let (mut n, mut writes) = (0, 0);
    let mut expected = Vec::new();
    let mut got = Vec::new();
    let mut prev = String::new();
    for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-natural-moss-patch.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        if v[0] == "F" {
            assert_eq!(got, expected, "Previous source writes {prev}");
            got.clear();
            expected.clear();
            let spec = &specs[usize::from(v[1].starts_with("pale"))];
            let scene = v[2].parse().unwrap();
            let seed = v[3].parse().unwrap();
            let ox = v[4].parse().unwrap();
            let oz = v[5].parse().unwrap();
            let mut r = crate::farm::FarmRandom::new(seed);
            let (ok, c, w) = place(spec, (ox, 64, oz), &mut r, &|p| {
                fixture(p, scene, ox, oz, spec.ground)
            })
            .unwrap();
            assert_eq!(ok, v[6].parse::<bool>().unwrap(), "{l}");
            assert_eq!(r.next_long() as i64, v[7].parse::<i64>().unwrap(), "{l}");
            assert_eq!(
                (c.len(), w.len()),
                (v[8].parse().unwrap(), v[9].parse().unwrap()),
                "{l}"
            );
            got = w;
            n += 1;
            prev = l.to_owned();
        } else {
            let name = v[4].strip_prefix("Block{").unwrap().replace('}', "");
            let s = crate::lightblocks::parse_state(&name).unwrap();
            let b = crate::palette::gameplay(&s).unwrap();
            expected.push((
                (
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                ),
                b,
            ));
            writes += 1;
        }
    }
    assert_eq!(got, expected, "{prev}");
    assert_eq!((n, writes), (1536, 279494));
    println!(
        "source_natural_moss_patch_runs={n} ordered_source_writes={writes} exact_rng=true exact_tag_and_weighted_provider=true"
    );
}

#[test]
fn source_placed_moss_patch_when_supplied() {
    let Ok(d) = std::env::var("XYO_PLACED_MOSS_PATCH_REFERENCE") else {
        return;
    };
    let path = std::path::Path::new(&d);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut reference = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let specs = [
        Spec::load_kind(&mut reference, false, true).unwrap(),
        Spec::load_kind(&mut reference, true, true).unwrap(),
    ];
    let mut profiles = BTreeMap::new();
    let p = std::fs::read_to_string(path.join("source-placed-moss-profiles.tsv")).unwrap();
    for l in p.lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        let name = v[0].strip_prefix("Block{").unwrap().replace('}', "");
        if let Ok(s) = crate::lightblocks::parse_state(&name) {
            if let Some(id) = crate::palette::gameplay(&s) {
                let entry = (v[1] == "true", v[2] == "true");
                if let Some(old) = profiles.insert(id, entry) {
                    assert_eq!(old, entry, "source conflicting ID {id}");
                }
            }
        }
    }
    assert_eq!(profiles.get(&STONE), Some(&(true, true)));
    assert_eq!(profiles.get(&AIR), Some(&(false, false)));
    fn fixture((x, y, z): Pos, scene: i32) -> NativeId {
        let h = if scene == 1 {
            63 + (x + z).rem_euclid(4)
        } else {
            63
        };
        if scene == 4 && (32..48).contains(&y) {
            return AIR;
        }
        if y < h {
            return STONE;
        }
        if y == h {
            return if scene == 2 {
                match (x + z).rem_euclid(5) {
                    0 => DIRT,
                    1 => SAND,
                    2 => STONE,
                    3 => FARMLAND_START,
                    _ => GRASS,
                }
            } else {
                GRASS
            };
        }
        if scene == 3 && y == h + 1 && (x + z).rem_euclid(5) == 0 {
            return WATER_START;
        }
        if scene == 4 && y == h + 2 && (x + z).rem_euclid(5) == 0 {
            return STONE;
        }
        AIR
    }
    let (mut n, mut cells, mut success) = (0, 0, 0);
    let mut expected = BTreeMap::new();
    let mut got = BTreeMap::new();
    let mut previous = String::new();
    for l in std::fs::read_to_string(path.join("source-placed-moss-patch.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        if v[0] == "F" {
            assert_eq!(got, expected, "{previous}");
            got.clear();
            expected.clear();
            let pale = v[1] == "pale_moss_patch";
            let spec = &specs[usize::from(pale)];
            let scene = v[3].parse::<i32>().unwrap();
            let seed = v[4].parse::<u64>().unwrap();
            let ox = v[5].parse::<i32>().unwrap();
            let oz = v[6].parse::<i32>().unwrap();
            let mut r = crate::ore_feature::DecorationRandom::new(seed);
            let mut ok = false;
            for _ in 0..if pale { 1 } else { 125 } {
                let x = ox + r.next_int(16) as i32;
                let z = oz + r.next_int(16) as i32;
                let base = |p| read(&got, &|p| fixture(p, scene), p);
                let y = if pale {
                    (-64..320)
                        .rev()
                        .find(|&y| {
                            profiles
                                .get(&base((x, y, z)))
                                .expect("source height profile")
                                .1
                        })
                        .map(|y| y + 1)
                        .unwrap_or(-64)
                } else {
                    let y = -64 + r.next_int(321) as i32;
                    let mut q = (x, y, z);
                    if base(q) != AIR {
                        continue;
                    }
                    for _ in 0..12 {
                        if profiles.get(&base(q)).expect("source solid profile").0 {
                            break;
                        }
                        q.1 -= 1;
                        if q.1 < -64 {
                            break;
                        }
                        if base(q) != AIR {
                            break;
                        }
                    }
                    if q.1 < -64 || !profiles.get(&base(q)).expect("source solid target").0 {
                        continue;
                    }
                    q.1 + 1
                };
                let (found, changes, _) = place(spec, (x, y, z), &mut r, &base).unwrap();
                ok |= found;
                got.extend(changes);
            }
            assert_eq!(ok, v[7] == "true", "{l}");
            assert_eq!(
                r.next_long() as i64,
                v[8].parse::<i64>().unwrap(),
                "rng {l}"
            );
            assert_eq!(got.len(), v[9].parse::<usize>().unwrap(), "count {l}");
            n += 1;
            success += usize::from(ok);
            previous = l.to_owned();
        } else {
            let name = v[4].strip_prefix("Block{").unwrap().replace('}', "");
            let s = crate::lightblocks::parse_state(&name).unwrap();
            let b = crate::palette::gameplay(&s).unwrap();
            expected.insert(
                (
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                ),
                b,
            );
            cells += 1;
        }
    }
    assert_eq!(got, expected, "{previous}");
    assert_eq!((n, cells), (240, 95064));
    println!(
        "source_placed_moss_cases={n} successes={success} final_cells={cells} exact_rng=true profiles={} exact_source_scan_and_heightmap=true",
        profiles.len()
    );
}

#[test]
fn source_moss_region_rng_when_supplied() {
    let Ok(d) = std::env::var("XYO_MOSS_REGION_RNG_REFERENCE") else {
        return;
    };
    let path = std::path::Path::new(&d);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut reference = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let specs = [
        Spec::load_kind(&mut reference, false, true).unwrap(),
        Spec::load_kind(&mut reference, true, true).unwrap(),
    ];
    let mut profiles = BTreeMap::new();
    let p = std::fs::read_to_string(
        std::path::Path::new(&std::env::var("XYO_PLACED_MOSS_PATCH_REFERENCE").unwrap())
            .join("source-placed-moss-profiles.tsv"),
    )
    .unwrap();
    for l in p.lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        let name = v[0].strip_prefix("Block{").unwrap().replace('}', "");
        if let Ok(s) = crate::lightblocks::parse_state(&name) {
            if let Some(id) = crate::palette::gameplay(&s) {
                let entry = (v[1] == "true", v[2] == "true");
                if let Some(old) = profiles.insert(id, entry) {
                    assert_eq!(old, entry, "source conflicting ID {id}");
                }
            }
        }
    }
    assert_eq!(profiles.get(&STONE), Some(&(true, true)));
    assert_eq!(profiles.get(&AIR), Some(&(false, false)));
    fn fixture((x, y, z): Pos, scene: i32) -> NativeId {
        let h = if scene == 1 {
            63 + (x + z).rem_euclid(4)
        } else {
            63
        };
        if scene == 4 && (32..48).contains(&y) {
            return AIR;
        }
        if y < h {
            return STONE;
        }
        if y == h {
            return if scene == 2 {
                match (x + z).rem_euclid(5) {
                    0 => DIRT,
                    1 => SAND,
                    2 => STONE,
                    3 => FARMLAND_START,
                    _ => GRASS,
                }
            } else {
                GRASS
            };
        }
        if scene == 3 && y == h + 1 && (x + z).rem_euclid(5) == 0 {
            return WATER_START;
        }
        if scene == 4 && y == h + 2 && (x + z).rem_euclid(5) == 0 {
            return STONE;
        }
        AIR
    }
    let (mut n, mut cells, mut success) = (0, 0, 0);
    let mut expected = BTreeMap::new();
    let mut got = BTreeMap::new();
    let mut previous = String::new();
    for l in std::fs::read_to_string(path.join("source-moss-region-rng.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        if v[0] == "F" {
            assert_eq!(got, expected, "{previous}");
            got.clear();
            expected.clear();
            let pale = v[1] == "pale_moss_patch";
            let spec = &specs[usize::from(pale)];
            let scene = v[3].parse::<i32>().unwrap();
            let seed = v[4].parse::<u64>().unwrap();
            let ox = v[5].parse::<i32>().unwrap();
            let oz = v[6].parse::<i32>().unwrap();
            let mut r = crate::ore_feature::DecorationRandom::new(seed);
            let mut region = crate::worldgen::region_random(2641, [ox, 0, oz]);
            let mut ok = false;
            for _ in 0..if pale { 1 } else { 125 } {
                let x = ox + r.next_int(16) as i32;
                let z = oz + r.next_int(16) as i32;
                let base = |p| read(&got, &|p| fixture(p, scene), p);
                let y = if pale {
                    (-64..320)
                        .rev()
                        .find(|&y| {
                            profiles
                                .get(&base((x, y, z)))
                                .expect("source height profile")
                                .1
                        })
                        .map(|y| y + 1)
                        .unwrap_or(-64)
                } else {
                    let y = -64 + r.next_int(321) as i32;
                    let mut q = (x, y, z);
                    if base(q) != AIR {
                        continue;
                    }
                    for _ in 0..12 {
                        if profiles.get(&base(q)).expect("source solid profile").0 {
                            break;
                        }
                        q.1 -= 1;
                        if q.1 < -64 {
                            break;
                        }
                        if base(q) != AIR {
                            break;
                        }
                    }
                    if q.1 < -64 || !profiles.get(&base(q)).expect("source solid target").0 {
                        continue;
                    }
                    q.1 + 1
                };
                let (found, changes, _) =
                    place_with_region(spec, (x, y, z), &mut r, &base, Some(&mut region)).unwrap();
                ok |= found;
                got.extend(changes);
            }
            assert_eq!(ok, v[7] == "true", "{l}");
            assert_eq!(
                r.next_long() as i64,
                v[8].parse::<i64>().unwrap(),
                "rng {l}"
            );
            assert_eq!(got.len(), v[9].parse::<usize>().unwrap(), "count {l}");
            assert_eq!(
                region.next_long() as i64,
                v[10].parse::<i64>().unwrap(),
                "region rng {l}"
            );
            n += 1;
            success += usize::from(ok);
            previous = l.to_owned();
        } else {
            let name = v[4].strip_prefix("Block{").unwrap().replace('}', "");
            let s = crate::lightblocks::parse_state(&name).unwrap();
            let b = crate::palette::gameplay(&s).unwrap();
            expected.insert(
                (
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                ),
                b,
            );
            cells += 1;
        }
    }
    assert_eq!(got, expected, "{previous}");
    assert_eq!((n, cells), (240, 95058));
    println!(
        "source_moss_region_rng_cases={n} successes={success} final_cells={cells} exact_both_rng=true profiles={} exact_source_scan_and_heightmap=true",
        profiles.len()
    );
}

pub struct MossGen {
    specs: [Spec; 2],
    profiles: BTreeMap<NativeId, (bool, bool)>,
    ceiling: Option<CeilingMoss>,
    spore: bool,
    standalone: bool,
    classic: bool,
    rooted: Option<crate::rooted_azalea::RootSpec>,
}
impl MossGen {
    pub fn load(reference: &mut crate::assets::Reference) -> Result<Self, String> {
        let lush = serde_json::json!({"feature":"minecraft:moss_patch","placement":[{"type":"minecraft:count","count":125},{"type":"minecraft:in_square"},{"type":"minecraft:height_range","height":{"type":"minecraft:uniform","max_inclusive":{"absolute":256},"min_inclusive":{"above_bottom":0}}},{"type":"minecraft:environment_scan","allowed_search_condition":{"type":"minecraft:matching_block_tag","tag":"minecraft:air"},"direction_of_search":"down","max_steps":12,"target_condition":{"type":"minecraft:solid"}},{"type":"minecraft:offset","x":0,"y":1,"z":0},{"type":"minecraft:biome"}]});
        let pale = serde_json::json!({"feature":"minecraft:pale_moss_patch","placement":[{"type":"minecraft:count","count":1},{"type":"minecraft:in_square"},{"type":"minecraft:heightmap","heightmap":"MOTION_BLOCKING_NO_LEAVES"},{"type":"minecraft:biome"}]});
        if reference
            .base_json("data/minecraft/worldgen/placed_feature/lush_caves_vegetation.json")?
            != lush
            || reference.base_json("data/minecraft/worldgen/placed_feature/pale_moss_patch.json")?
                != pale
        {
            return Err("Original moss placement changed".into());
        }
        #[cfg(test)]
        let path = std::env::var_os("XYO_PLACED_MOSS_PATCH_REFERENCE")
            .map(|p| std::path::PathBuf::from(p).join("source-placed-moss-profiles.tsv"));
        #[cfg(not(test))]
        let path: Option<std::path::PathBuf> = None;
        let path = path.unwrap_or(
            std::env::current_exe()
                .map_err(|e| e.to_string())?
                .parent()
                .ok_or("Executable path")?
                .join("source-data/moss-gen-2641/source-placed-moss-profiles.tsv"),
        );
        let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
        use sha2::{Digest, Sha256};
        if format!("{:x}", Sha256::digest(&bytes))
            != "9a8673a44c23fc7de13282f6fd863f9dc476d5fc3943191469ae20967b5a599e"
        {
            return Err("Original source moss profile hash".into());
        }
        let mut profiles = BTreeMap::new();
        for l in std::str::from_utf8(&bytes)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let v = l.split('\t').collect::<Vec<_>>();
            if v.len() != 3 {
                return Err("Source profile malformed".into());
            }
            let name = v[0]
                .strip_prefix("Block{")
                .ok_or("Source profile state")?
                .replace('}', "");
            if let Ok(s) = crate::lightblocks::parse_state(&name) {
                if let Some(id) = crate::palette::gameplay(&s) {
                    let entry = (v[1] == "true", v[2] == "true");
                    if let Some(old) = profiles.insert(id, entry) {
                        if old != entry {
                            return Err(format!("Conflicting original profile {id}"));
                        }
                    }
                }
            }
        }
        if profiles.get(&STONE) != Some(&(true, true))
            || profiles.get(&AIR) != Some(&(false, false))
        {
            return Err("Source profile registry tags not loaded".into());
        }
        Ok(Self {
            specs: [
                Spec::load_kind(reference, false, true)?,
                Spec::load_kind(reference, true, true)?,
            ],
            profiles,
            ceiling: None,
            spore: false,
            standalone: false,
            classic: false,
            rooted: None,
        })
    }
    #[cfg(test)]
    pub(crate) fn mapped_source_profiles(&self) -> usize {
        self.profiles.len()
    }
    pub fn enable_ceiling(
        mut self,
        reference: &mut crate::assets::Reference,
    ) -> Result<Self, String> {
        CeilingMoss::validate_placed(reference)?;
        self.ceiling = Some(CeilingMoss::load(reference)?);
        Ok(self)
    }
    pub fn ceiling_enabled(&self) -> bool {
        self.ceiling.is_some()
    }
 pub fn enable_spore(mut self,reference:&mut crate::assets::Reference)->Result<Self,String>{if !self.ceiling_enabled(){return Err("Spore needs v32".into())}validate_spore_placed(reference)?;self.spore=true;Ok(self)}
 pub fn spore_enabled(&self)->bool{self.spore}
 pub fn enable_standalone(mut self,reference:&mut crate::assets::Reference)->Result<Self,String>{if !self.spore_enabled(){return Err("Standalone cave vines need v33".into())}validate_standalone_vines(reference)?;self.standalone=true;Ok(self)}
 pub fn standalone_enabled(&self)->bool{self.standalone}
 pub fn enable_classic(mut self,reference:&mut crate::assets::Reference)->Result<Self,String>{if !self.standalone_enabled(){return Err("Classic vines need v34".into())}validate_classic_vines(reference)?;self.classic=true;Ok(self)}
 pub fn classic_enabled(&self)->bool{self.classic}
 pub fn enable_rooted(mut self,reference:&mut crate::assets::Reference)->Result<Self,String>{if !self.classic_enabled(){return Err("Rooted azalea needs v35".into())}crate::rooted_azalea::RootSpec::validate_placed(reference)?;self.rooted=Some(crate::rooted_azalea::RootSpec::load(reference)?);Ok(self)}
 pub fn rooted_enabled(&self)->bool{self.rooted.is_some()}
 pub fn rooted_placed(&self,k:Key,r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,mut biome:impl FnMut(Pos)->bool)->Result<(bool,BTreeMap<Pos,NativeId>,Vec<(Pos,NativeId)>),String>{let spec=self.rooted.as_ref().ok_or("Rooted azalea not enabled")?;let missing=std::cell::RefCell::new(None);let solid=|b|if let Some(v)=self.profiles.get(&b){v.0}else{*missing.borrow_mut()=Some(b);false};let(ok,mut cells,mut ticks)=spec.placed_edges((k.0*16,k.1*16),r,base,&solid,&mut biome,-64,320,true)?;if let Some(b)=missing.into_inner(){return Err(format!("Original rooted azalea solid profile missing {b}"))}let owned=|p:Pos|(-64..320).contains(&p.1)&&(p.0.div_euclid(16)-k.0).abs()<=1&&(p.2.div_euclid(16)-k.1).abs()<=1;cells.retain(|p,_|owned(*p));ticks.retain(|(p,_)|owned(*p));Ok((ok,cells,ticks))}
 pub fn spore_placed(&self,k:Key,r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,mut biome:impl FnMut(Pos)->bool)->Result<(bool,BTreeMap<Pos,NativeId>),String>{if !self.spore{return Err("Spore feature not enabled".into())}spore_placed((k.0*16,k.1*16),r,base,&|b|self.profiles.get(&b).map(|v|v.0),&mut biome)}
    pub fn ceiling_placed(
        &self,
        k: Key,
        r: &mut impl OreRandom,
        base: &impl Fn(Pos) -> NativeId,
        mut biome: impl FnMut(Pos) -> bool,
    ) -> Result<(bool, BTreeMap<Pos, NativeId>), String> {
        let spec = self.ceiling.as_ref().ok_or("Ceiling feature not enabled")?;
        let (ok, mut cols) = spec.placed(
            (k.0 * 16, k.1 * 16),
            r,
            base,
            &|b| self.profiles.get(&b).map(|v| v.0),
            &mut biome,
        )?;
        cols.retain(|p, _| {
            (-64..320).contains(&p.1)
                && (p.0.div_euclid(16) - k.0).abs() <= 1
                && (p.2.div_euclid(16) - k.1).abs() <= 1
        });
        Ok((ok, cols))
    }
    pub fn placed(
        &self,
        pale: bool,
        k: Key,
        r: &mut impl OreRandom,
        region: &mut crate::worldgen::Xoroshiro,
        base: &impl Fn(Pos) -> NativeId,
        mut biome: impl FnMut(Pos) -> bool,
    ) -> Result<(bool, BTreeMap<Pos, NativeId>), String> {
        let spec = &self.specs[usize::from(pale)];
        let mut out = BTreeMap::new();
        let mut ok = false;
        let profile = |b: NativeId| {
            self.profiles.get(&b).copied().ok_or_else(|| {
                format!(
                    "Missing original moss solid/height profile {b} {:?}",
                    crate::palette::game_state(b)
                )
            })
        };
        for _ in 0..if pale { 1 } else { 125 } {
            let x = k.0 * 16 + r.next_int(16) as i32;
            let z = k.1 * 16 + r.next_int(16) as i32;
            let read = |p| read(&out, base, p);
            let y = if pale {
                let mut height = -64;
                for yy in (-64..320).rev() {
                    if profile(read((x, yy, z)))?.1 {
                        height = yy + 1;
                        break;
                    }
                }
                height
            } else {
                let y = -64 + r.next_int(321) as i32;
                let mut q = (x, y, z);
                if read(q) != AIR {
                    continue;
                }
                for _ in 0..12 {
                    if profile(read(q))?.0 {
                        break;
                    }
                    q.1 -= 1;
                    if q.1 < -64 || read(q) != AIR {
                        break;
                    }
                }
                if q.1 < -64 || !profile(read(q))?.0 {
                    continue;
                }
                q.1 + 1
            };
            if !biome((x, y, z)) {
                continue;
            }
            let (found, changes, _) = place_with_region(spec, (x, y, z), r, &read, Some(region))?;
            ok |= found;
            for (p, b) in changes {
                if (-64..320).contains(&p.1)
                    && (p.0.div_euclid(16) - k.0).abs() <= 1
                    && (p.2.div_euclid(16) - k.1).abs() <= 1
                {
                    out.insert(p, b);
                }
            }
        }
        Ok((ok, out))
    }
}

pub struct CeilingMoss {
    tag: BTreeSet<String>,
}
impl CeilingMoss {
    pub fn load(reference: &mut crate::assets::Reference) -> Result<Self, String> {
        let j = reference.base_json("data/minecraft/worldgen/feature/moss_patch_ceiling.json")?;
        if j != serde_json::json!({"type":"minecraft:vegetation_patch","depth":{"type":"minecraft:uniform","max_inclusive":2,"min_inclusive":1},"extra_bottom_block_chance":0.0,"extra_edge_column_chance":0.3,"ground_state":{"id":"minecraft:moss_block"},"replaceable":"#minecraft:moss_replaceable","surface":"ceiling","vegetation_chance":0.08,"vegetation_feature":{"feature":"minecraft:cave_vine_in_moss","placement":[]},"vertical_range":5,"xz_radius":{"type":"minecraft:uniform","max_inclusive":7,"min_inclusive":4}})
        {
            return Err("Original ceiling patch config changed".into());
        }
        let mut names = BTreeSet::new();
        tag(
            reference,
            "moss_replaceable",
            &mut names,
            &mut BTreeSet::new(),
        )?;
        Ok(Self { tag: names })
    }
    pub fn direct(
        &self,
        origin: Pos,
        r: &mut impl OreRandom,
        base: &impl Fn(Pos) -> NativeId,
    ) -> Result<(bool, BTreeMap<Pos, NativeId>, Writes), String> {
        let mut c = BTreeMap::new();
        let mut writes = Vec::new();
        let mut anchors = Vec::new();
        let xrad = 5 + r.next_int(4) as i32;
        let zrad = 5 + r.next_int(4) as i32;
        let ground = crate::moss::BLOCKS[0];
        for x in -xrad..=xrad {
            for z in -zrad..=zrad {
                let edge_x = x.abs() == xrad;
                let edge_z = z.abs() == zrad;
                if edge_x && edge_z {
                    continue;
                }
                if (edge_x || edge_z) && r.next_float() > 0.3 {
                    continue;
                }
                let mut p = add(origin, (x, 0, z));
                for _ in 0..5 {
                    if read(&c, base, p) != AIR {
                        break;
                    }
                    p.1 += 1;
                }
                for _ in 0..5 {
                    if read(&c, base, p) == AIR {
                        break;
                    }
                    p.1 -= 1;
                }
                let q = add(p, (0, 1, 0));
                let old = read(&c, base, q);
                if read(&c, base, p) != AIR
                    || !crate::ice_placement::source_sturdy_face(old, 5)
                        .ok_or("Missing original ceiling support")?
                {
                    continue;
                }
                let depth = 1 + r.next_int(2);
                let mut t = q;
                let mut success = true;
                for i in 0..depth {
                    let b = read(&c, base, t);
                    if b == ground {
                        continue;
                    }
                    if !self.tag.contains(&crate::palette::game_state(b).name) {
                        success = i != 0;
                        break;
                    }
                    write(&mut c, &mut writes, t, ground);
                    t.1 += 1;
                }
                if success {
                    anchors.push(q);
                }
            }
        }
        let ok = !anchors.is_empty();
        for q in crate::java_moss_set::order(anchors)? {
            if r.next_float() >= 0.08 {
                continue;
            }
            let p = add(q, (0, -1, 0));
            let vine = crate::cave_vines::cave_vine_column(p, r, &|p| read(&c, base, p) == AIR);
            for (p, b) in vine {
                write(&mut c, &mut writes, p, b);
            }
        }
        Ok((ok, c, writes))
    }
}
#[test]
fn source_ceiling_moss_when_supplied() {
    let Ok(d) = std::env::var("XYO_CEILING_MOSS_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let spec = CeilingMoss::load(&mut r).unwrap();
    let catalog = crate::source_catalog::installed().unwrap();
    let fixture = |(x, y, z): Pos, scene: i32, ox: i32, oz: i32| {
        let dx = x - ox;
        let dz = z - oz;
        let h = if scene == 1 {
            65 - (dx + dz).rem_euclid(4)
        } else {
            65
        };
        if dx == 0 && dz == 0 && y == 65 {
            return crate::moss::BLOCKS[0];
        }
        if y > h {
            return STONE;
        }
        if y == h {
            return if scene == 2 {
                match (dx + dz).rem_euclid(8) {
                    0 => DIRT,
                    1 => SAND,
                    2 => STONE,
                    3 => FARMLAND_START,
                    4 => CLAY,
                    5 => terrain_id("mud").unwrap(),
                    6 => BEDROCK,
                    _ => GRASS,
                }
            } else {
                STONE
            };
        }
        if scene == 3 && y == h - 1 && (dx + dz).rem_euclid(5) == 0 {
            return WATER_START;
        }
        if scene == 4 && (dx == 1 || dz == -2) && y >= h - 3 {
            return STONE;
        }
        if scene == 5 && y == h - 2 && (dx + dz).rem_euclid(3) == 0 {
            return STONE;
        }
        AIR
    };
    let (mut n, mut writes, mut vines) = (0, 0, 0);
    let mut expected = Vec::new();
    let mut got = Vec::new();
    let mut prev = String::new();
    for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-ceiling-moss-patch.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        if v[0] == "F" {
            assert_eq!(got, expected, "{prev}");
            expected.clear();
            let scene = v[2].parse().unwrap();
            let seed = v[3].parse().unwrap();
            let ox = v[4].parse().unwrap();
            let oz = v[5].parse().unwrap();
            let mut r = crate::farm::FarmRandom::new(seed);
            let (ok, c, rows) = spec
                .direct((ox, 64, oz), &mut r, &|p| fixture(p, scene, ox, oz))
                .unwrap();
            assert_eq!(ok, v[6] == "true", "{l}");
            assert_eq!(r.next_long() as i64, v[7].parse::<i64>().unwrap(), "{l}");
            assert_eq!(
                (c.len(), rows.len()),
                (v[8].parse().unwrap(), v[9].parse().unwrap()),
                "{l}"
            );
            got = rows;
            n += 1;
            prev = l.to_owned();
        } else {
            let name = v[4].strip_prefix("Block{").unwrap().replace('}', "");
            let state = crate::lightblocks::parse_state(&name).unwrap();
            let b = if matches!(
                state.name.as_str(),
                "minecraft:cave_vines" | "minecraft:cave_vines_plant"
            ) {
                vines += 1;
                catalog.source_block_id(&state).unwrap()
            } else {
                crate::palette::gameplay(&state).unwrap()
            };
            expected.push((
                (
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                ),
                b,
            ));
            writes += 1;
        }
    }
    assert_eq!(got, expected, "{prev}");
    assert_eq!((n, writes), (768, 200145));
    println!(
        "source_ceiling_moss_runs={n} ordered_writes={writes} cave_vine_cells={vines} exact_rng_and_depth=true"
    );
}

impl CeilingMoss {
    pub fn validate_placed(reference: &mut crate::assets::Reference) -> Result<(), String> {
        let j = reference.base_json(
            "data/minecraft/worldgen/placed_feature/lush_caves_ceiling_vegetation.json",
        )?;
        if j != serde_json::json!({"feature":"minecraft:moss_patch_ceiling","placement":[{"type":"minecraft:count","count":125},{"type":"minecraft:in_square"},{"type":"minecraft:height_range","height":{"type":"minecraft:uniform","max_inclusive":{"absolute":256},"min_inclusive":{"above_bottom":0}}},{"type":"minecraft:environment_scan","allowed_search_condition":{"type":"minecraft:matching_block_tag","tag":"minecraft:air"},"direction_of_search":"up","max_steps":12,"target_condition":{"type":"minecraft:solid"}},{"type":"minecraft:offset","x":0,"y":-1,"z":0},{"type":"minecraft:biome"}]})
        {
            return Err("Original ceiling placed config changed".into());
        }
        Ok(())
    }
    pub fn placed(
        &self,
        origin: (i32, i32),
        r: &mut impl OreRandom,
        base: &impl Fn(Pos) -> NativeId,
        solid: &impl Fn(NativeId) -> Option<bool>,
        biome: &mut impl FnMut(Pos) -> bool,
    ) -> Result<(bool, BTreeMap<Pos, NativeId>), String> {
        let mut all = BTreeMap::new();
        let mut success = false;
        for _ in 0..125 {
            let x = origin.0 + r.next_int(16) as i32;
            let z = origin.1 + r.next_int(16) as i32;
            let y = -64 + r.next_int(321) as i32;
            let get = |p| read(&all, base, p);
            let mut p = (x, y, z);
            if get(p) != AIR {
                continue;
            }
            for _ in 0..12 {
                if solid(get(p)).ok_or("Missing original ceiling solid profile")? {
                    break;
                }
                p.1 += 1;
                if p.1 >= 320 || get(p) != AIR {
                    break;
                }
            }
            if p.1 >= 320 || !solid(get(p)).ok_or("Missing original ceiling target profile")? {
                continue;
            }
            p.1 -= 1;
            if !biome(p) {
                continue;
            }
            let (ok, changes, _) = self.direct(p, r, &get)?;
            success |= ok;
            all.extend(changes);
        }
        Ok((success, all))
    }
}
#[test]
fn source_ceiling_moss_placed_when_supplied() {
    let Ok(d) = std::env::var("XYO_CEILING_MOSS_PLACED_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut reference = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let spec = CeilingMoss::load(&mut reference).unwrap();
    CeilingMoss::validate_placed(&mut reference).unwrap();
    let catalog = crate::source_catalog::installed().unwrap();
    let mut profiles = BTreeMap::new();
    for l in std::fs::read_to_string(
        std::path::Path::new(&std::env::var("XYO_PLACED_MOSS_PATCH_REFERENCE").unwrap())
            .join("source-placed-moss-profiles.tsv"),
    )
    .unwrap()
    .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        let name = v[0].strip_prefix("Block{").unwrap().replace('}', "");
        if let Ok(s) = crate::lightblocks::parse_state(&name) {
            if let Some(id) = crate::palette::gameplay(&s).or_else(|| {
                if matches!(
                    s.name.as_str(),
                    "minecraft:cave_vines" | "minecraft:cave_vines_plant"
                ) {
                    catalog.source_block_id(&s)
                } else {
                    None
                }
            }) {
                let entry = v[1] == "true";
                if let Some(old) = profiles.insert(id, entry) {
                    assert_eq!(old, entry, "source conflicting solid ID {id}");
                }
            }
        }
    }
    fn fixture((x, y, z): Pos, scene: i32) -> NativeId {
        let h = if scene == 1 {
            65 - (x + z).rem_euclid(4)
        } else {
            65
        };
        if y > h {
            return STONE;
        }
        if y == h {
            return if scene == 2 {
                match (x + z).rem_euclid(5) {
                    0 => DIRT,
                    1 => SAND,
                    2 => STONE,
                    3 => FARMLAND_START,
                    _ => GRASS,
                }
            } else {
                STONE
            };
        }
        if scene == 3 && y == h - 1 && (x + z).rem_euclid(5) == 0 {
            return WATER_START;
        }
        if scene == 4 && y == h - 2 && (x + z).rem_euclid(5) == 0 {
            return STONE;
        }
        if y < 40 {
            return STONE;
        }
        AIR
    }
    let (mut n, mut cells, mut vines) = (0, 0, 0);
    let mut expected = BTreeMap::new();
    let mut got = BTreeMap::new();
    let mut prev = String::new();
    for l in
        std::fs::read_to_string(std::path::Path::new(&d).join("source-ceiling-moss-placed.tsv"))
            .unwrap()
            .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        if v[0] == "F" {
            assert_eq!(got, expected, "{prev}");
            expected.clear();
            let scene = v[3].parse().unwrap();
            let seed = v[4].parse().unwrap();
            let ox = v[5].parse().unwrap();
            let oz = v[6].parse().unwrap();
            let mut r = crate::ore_feature::DecorationRandom::new(seed);
            let mut region = crate::worldgen::region_random(2641, [ox, 0, oz]);
            let (ok, changes) = spec
                .placed(
                    (ox, oz),
                    &mut r,
                    &|p| fixture(p, scene),
                    &|b| profiles.get(&b).copied(),
                    &mut |_| true,
                )
                .unwrap();
            assert_eq!(ok, v[7] == "true", "{l}");
            assert_eq!(r.next_long() as i64, v[8].parse::<i64>().unwrap(), "{l}");
            assert_eq!(changes.len(), v[9].parse::<usize>().unwrap(), "{l}");
            assert_eq!(
                region.next_long() as i64,
                v[10].parse::<i64>().unwrap(),
                "{l}"
            );
            got = changes;
            n += 1;
            prev = l.to_owned();
        } else {
            let name = v[4].strip_prefix("Block{").unwrap().replace('}', "");
            let state = crate::lightblocks::parse_state(&name).unwrap();
            let b = if matches!(
                state.name.as_str(),
                "minecraft:cave_vines" | "minecraft:cave_vines_plant"
            ) {
                vines += 1;
                catalog.source_block_id(&state).unwrap()
            } else {
                crate::palette::gameplay(&state).unwrap()
            };
            expected.insert(
                (
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                ),
                b,
            );
            cells += 1;
        }
    }
    assert_eq!(got, expected, "{prev}");
    assert_eq!((n, cells, vines), (120, 81240, 16333));
    println!(
        "source_ceiling_placed_cases={n} final_cells={cells} cave_vine_states={vines} source_scan_stage9_index30_exact_both_rng=true"
    );
}

/// Original spore_blossom SimpleBlockFeature and placed feature, Stage 9 index 35.
pub fn validate_spore_placed(reference:&mut crate::assets::Reference)->Result<(),String>{
 let placed=serde_json::json!({"feature":"minecraft:spore_blossom","placement":[{"type":"minecraft:count","count":25},{"type":"minecraft:in_square"},{"type":"minecraft:height_range","height":{"type":"minecraft:uniform","max_inclusive":{"absolute":256},"min_inclusive":{"above_bottom":0}}},{"type":"minecraft:environment_scan","allowed_search_condition":{"type":"minecraft:matching_block_tag","tag":"minecraft:air"},"direction_of_search":"up","max_steps":12,"target_condition":{"type":"minecraft:solid"}},{"type":"minecraft:offset","x":0,"y":-1,"z":0},{"type":"minecraft:biome"}]});
 if reference.base_json("data/minecraft/worldgen/placed_feature/spore_blossom.json")?!=placed{return Err("Original spore placed feature changed".into())}
 let feature=reference.base_json("data/minecraft/worldgen/feature/spore_blossom.json")?;
 if feature!=serde_json::json!({"type":"minecraft:simple_block","to_place":{"id":"minecraft:spore_blossom"}}){return Err(format!("Original spore feature changed: {feature}"))} Ok(())
}
pub fn spore_placed(origin:(i32,i32),r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,solid:&impl Fn(NativeId)->Option<bool>,biome:&mut impl FnMut(Pos)->bool)->Result<(bool,BTreeMap<Pos,NativeId>),String>{
 let mut all=BTreeMap::new();for _ in 0..25{
 let x=origin.0+r.next_int(16)as i32;let z=origin.1+r.next_int(16)as i32;let y=-64+r.next_int(321)as i32;
 let get=|p|read(&all,base,p);let mut p=(x,y,z);if get(p)!=AIR{continue}
 for _ in 0..12{if solid(get(p)).ok_or("Missing original spore solid profile")?{break}p.1+=1;if p.1>=320||get(p)!=AIR{break}}
 if p.1>=320||!solid(get(p)).ok_or("Missing original spore target profile")?{continue}
 let above=get(p);p.1-=1;if !biome(p)||get(p)!=AIR||!crate::spore_blossom::can_survive(above,false)?{continue}all.insert(p,crate::spore_blossom::BLOCK);
 }Ok((!all.is_empty(),all))
}
#[test]fn source_spore_placed_when_supplied(){
 let Ok(d)=std::env::var("XYO_SPORE_PLACED_REFERENCE")else{return};let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let mut reference=crate::assets::Reference::open(&jar,None,&[]).unwrap();validate_spore_placed(&mut reference).unwrap();let catalog=crate::source_catalog::installed().unwrap();
 let mut profiles=BTreeMap::new();for l in std::fs::read_to_string(std::path::Path::new(&std::env::var("XYO_PLACED_MOSS_PATCH_REFERENCE").unwrap()).join("source-placed-moss-profiles.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();let name=v[0].strip_prefix("Block{").unwrap().replace('}',"");if let Ok(s)=crate::lightblocks::parse_state(&name){if let Some(id)=crate::palette::gameplay(&s).or_else(||catalog.source_block_id(&s)){let entry=v[1]=="true";if let Some(old)=profiles.insert(id,entry){assert_eq!(old,entry,"source conflicting solid ID {id}");}}}}
 fn fixture((x,y,z):Pos,scene:i32)->NativeId{let h=if scene==1{65-(x+z).rem_euclid(4)}else{65};if y>h{return STONE}if y==h{return if scene==2{match(x+z).rem_euclid(5){0=>DIRT,1=>SAND,2=>STONE,3=>FARMLAND_START,_=>GRASS}}else{STONE}}if scene==3&&y==h-1&&(x+z).rem_euclid(5)==0{return WATER_START}if scene==4&&y==h-2&&(x+z).rem_euclid(5)==0{return STONE}if y<40{return STONE}AIR}
 let(mut n,mut cells)=(0,0);let mut expected=BTreeMap::new();let mut got=BTreeMap::new();let mut prev=String::new();
 for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-spore-placed.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();if v[0]=="F"{assert_eq!(got,expected,"{prev}");expected.clear();let scene=v[3].parse().unwrap();let seed=v[4].parse().unwrap();let ox=v[5].parse().unwrap();let oz=v[6].parse().unwrap();let mut r=crate::ore_feature::DecorationRandom::new(seed);let mut region=crate::worldgen::region_random(2641,[ox,0,oz]);
 let(ok,changes)=spore_placed((ox,oz),&mut r,&|p|fixture(p,scene),&|b|profiles.get(&b).copied(),&mut |_|true).unwrap();assert_eq!(ok,v[7]=="true","{l}");assert_eq!(r.next_long()as i64,v[8].parse::<i64>().unwrap(),"{l}");assert_eq!(changes.len(),v[9].parse::<usize>().unwrap(),"{l}");assert_eq!(region.next_long()as i64,v[10].parse::<i64>().unwrap(),"{l}");got=changes;n+=1;prev=l.to_owned();
 }else{assert_eq!(v[4],"Block{minecraft:spore_blossom}");expected.insert((v[1].parse().unwrap(),v[2].parse().unwrap(),v[3].parse().unwrap()),crate::spore_blossom::BLOCK);cells+=1;}}
 assert_eq!(got,expected,"{prev}");assert_eq!((n,cells),(640,512));println!("source_spore_placed_cases={n} final_cells={cells} source_scan_stage9_index35_exact_both_rng=true");
}

pub fn validate_standalone_vines(reference:&mut crate::assets::Reference)->Result<(),String>{let j=reference.base_json("data/minecraft/worldgen/placed_feature/cave_vines.json")?;if j!=serde_json::json!({"feature":"minecraft:cave_vine","placement":[{"type":"minecraft:count","count":188},{"type":"minecraft:in_square"},{"type":"minecraft:height_range","height":{"type":"minecraft:uniform","max_inclusive":{"absolute":256},"min_inclusive":{"above_bottom":0}}},{"type":"minecraft:environment_scan","allowed_search_condition":{"type":"minecraft:matching_block_tag","tag":"minecraft:air"},"direction_of_search":"up","max_steps":12,"target_condition":{"type":"minecraft:has_sturdy_face","direction":"down"}},{"type":"minecraft:offset","x":0,"y":-1,"z":0},{"type":"minecraft:biome"}]}){return Err("Original standalone cave vines placement changed".into())}let j=reference.base_json("data/minecraft/worldgen/feature/cave_vine.json")?;if j!=serde_json::json!({"type":"minecraft:block_column","allowed_placement":{"type":"minecraft:matching_block_tag","tag":"minecraft:air"},"direction":"down","layers":[{"height":{"type":"minecraft:weighted_list","distribution":[{"data":{"type":"minecraft:uniform","max_inclusive":19,"min_inclusive":0},"weight":2},{"data":{"type":"minecraft:uniform","max_inclusive":2,"min_inclusive":0},"weight":3},{"data":{"type":"minecraft:uniform","max_inclusive":6,"min_inclusive":0},"weight":10}]},"provider":"minecraft:cave_vines_body"},{"height":1,"provider":"minecraft:cave_vines_head"}],"prioritize_tip":true}){return Err("Original cave vine column changed".into())}Ok(())}
pub fn standalone_cave_vines_placed(origin:(i32,i32),r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,biome:&mut impl FnMut(Pos)->bool)->Result<(bool,BTreeMap<Pos,NativeId>),String>{let mut all=BTreeMap::new();let mut success=false;for _ in 0..188{
 let x=origin.0+r.next_int(16)as i32;let z=origin.1+r.next_int(16)as i32;let y=-64+r.next_int(321)as i32;let get=|p|read(&all,base,p);let mut p=(x,y,z);if get(p)!=AIR{continue}
 for _ in 0..12 {if crate::ice_placement::source_sturdy_face(get(p),5).ok_or("Missing original cave vine sturdy face")?{break}p.1+=1;if p.1>=320||get(p)!=AIR{break}}
 if p.1>=320||!crate::ice_placement::source_sturdy_face(get(p),5).ok_or("Missing original cave vine target sturdy face")?{continue}p.1-=1;if !biome(p){continue}success=true;let changes=crate::cave_vines::standalone_column(p,r,&|q|get(q)==AIR);all.extend(changes);
 }Ok((success,all))}
#[test]fn source_standalone_cave_vine_placed_when_supplied(){let Ok(d)=std::env::var("XYO_STANDALONE_CAVE_VINE_PLACED_REFERENCE")else{return};let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let mut reference=crate::assets::Reference::open(&jar,None,&[]).unwrap();validate_standalone_vines(&mut reference).unwrap();let catalog=crate::source_catalog::installed().unwrap();
 fn fixture((x,y,z):Pos,scene:i32)->NativeId{let h=if scene==1{65-(x+z).rem_euclid(4)}else{65};if y>h{return STONE}if y==h{return if scene==2{match(x+z).rem_euclid(5){0=>DIRT,1=>SAND,2=>STONE,3=>FARMLAND_START,_=>GRASS}}else{STONE}}if scene==3&&y==h-1&&(x+z).rem_euclid(5)==0{return WATER_START}if scene==4&&y==h-2&&(x+z).rem_euclid(5)==0{return STONE}if y<40{return STONE}AIR}
 let(mut n,mut cells)=(0,0);let mut expected=BTreeMap::new();let mut got=BTreeMap::new();let mut prev=String::new();for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-standalone-cave-vine-placed.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();if v[0]=="F"{assert_eq!(got,expected,"{prev}");expected.clear();let scene=v[3].parse().unwrap();let seed=v[4].parse().unwrap();let ox=v[5].parse().unwrap();let oz=v[6].parse().unwrap();let mut r=crate::ore_feature::DecorationRandom::new(seed);let mut region=crate::worldgen::region_random(2641,[ox,0,oz]);let(ok,changes)=standalone_cave_vines_placed((ox,oz),&mut r,&|p|fixture(p,scene),&mut |_|true).unwrap();assert_eq!(ok,v[7]=="true","{l}");assert_eq!(r.next_long()as i64,v[8].parse::<i64>().unwrap(),"{l}");assert_eq!(changes.len(),v[9].parse::<usize>().unwrap(),"{l}");assert_eq!(region.next_long()as i64,v[10].parse::<i64>().unwrap(),"{l}");got=changes;n+=1;prev=l.to_owned();}else{let name=v[4].strip_prefix("Block{").unwrap().replace('}',"");let st=crate::lightblocks::parse_state(&name).unwrap();assert!(matches!(st.name.as_str(),"minecraft:cave_vines"|"minecraft:cave_vines_plant"));expected.insert((v[1].parse().unwrap(),v[2].parse().unwrap(),v[3].parse().unwrap()),catalog.source_block_id(&st).unwrap());cells+=1;}}assert_eq!(got,expected,"{prev}");assert_eq!((n,cells),(320,10189));println!("source_standalone_cave_vine_placed_cases={n} final_cells={cells} exact_stage9_index31_both_rng=true");}

pub fn validate_classic_vines(reference:&mut crate::assets::Reference)->Result<(),String>{let placed=serde_json::json!({"feature":"minecraft:vines","placement":[{"type":"minecraft:count","count":256},{"type":"minecraft:in_square"},{"type":"minecraft:height_range","height":{"type":"minecraft:uniform","max_inclusive":{"absolute":256},"min_inclusive":{"above_bottom":0}}},{"type":"minecraft:biome"}]});if reference.base_json("data/minecraft/worldgen/placed_feature/classic_vines_cave_feature.json")?!=placed||reference.base_json("data/minecraft/worldgen/feature/vines.json")?!=serde_json::json!({"type":"minecraft:vines"}){return Err("Original classic vine placement changed".into())}Ok(())}
pub fn classic_vines_placed(origin:(i32,i32),r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,biome:&mut impl FnMut(Pos)->bool)->Result<(bool,BTreeMap<Pos,NativeId>),String>{let mut all=BTreeMap::new();for _ in 0..256{let x=origin.0+r.next_int(16)as i32;let z=origin.1+r.next_int(16)as i32;let y=-64+r.next_int(321)as i32;let p=(x,y,z);if !biome(p){continue}if let Some(id)=crate::decorators::classic_vine_feature(p,&|p|read(&all,base,p))?{all.insert(p,id);}}Ok((!all.is_empty(),all))}
#[test]fn source_classic_vine_placed_when_supplied(){let Ok(d)=std::env::var("XYO_CLASSIC_VINE_PLACED_REFERENCE")else{return};let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let mut reference=crate::assets::Reference::open(&jar,None,&[]).unwrap();validate_classic_vines(&mut reference).unwrap();let catalog=crate::source_catalog::installed().unwrap();
 fn fixture((x,y,z):Pos,scene:i32)->NativeId{let h=if scene==1{65-(x+z).rem_euclid(4)}else{65};if y>h{return STONE}if y==h{return if scene==2{match(x+z).rem_euclid(5){0=>DIRT,1=>SAND,2=>STONE,3=>FARMLAND_START,_=>GRASS}}else{STONE}}if scene==3&&y==h-1&&(x+z).rem_euclid(5)==0{return WATER_START}if scene==4&&y==h-2&&(x+z).rem_euclid(5)==0{return STONE}if scene==5&&y>=40&&y<=65&&(x.rem_euclid(4)==0||z.rem_euclid(5)==0){return STONE}if y<40{return STONE}AIR}
 let(mut n,mut cells)=(0,0);let mut expected=BTreeMap::new();let mut got=BTreeMap::new();let mut prev=String::new();for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-classic-vine-placed.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();if v[0]=="F"{assert_eq!(got,expected,"{prev}");expected.clear();let scene=v[3].parse().unwrap();let seed=v[4].parse().unwrap();let ox=v[5].parse().unwrap();let oz=v[6].parse().unwrap();let mut r=crate::ore_feature::DecorationRandom::new(seed);let mut region=crate::worldgen::region_random(2641,[ox,0,oz]);let(ok,changes)=classic_vines_placed((ox,oz),&mut r,&|p|fixture(p,scene),&mut |_|true).unwrap();assert_eq!(ok,v[7]=="true","{l}");assert_eq!(r.next_long()as i64,v[8].parse::<i64>().unwrap(),"{l}");assert_eq!(changes.len(),v[9].parse::<usize>().unwrap(),"{l}");assert_eq!(region.next_long()as i64,v[10].parse::<i64>().unwrap(),"{l}");got=changes;n+=1;prev=l.to_owned();}else{let name=v[4].strip_prefix("Block{").unwrap().replace('}',"");let st=crate::lightblocks::parse_state(&name).unwrap();assert_eq!(st.name,"minecraft:vine");expected.insert((v[1].parse().unwrap(),v[2].parse().unwrap(),v[3].parse().unwrap()),catalog.source_block_id(&st).unwrap());cells+=1;}}assert_eq!(got,expected,"{prev}");assert_eq!((n,cells),(384,969));println!("source_classic_vine_placed_cases={n} final_cells={cells} exact_stage9_index36_both_rng=true");}
