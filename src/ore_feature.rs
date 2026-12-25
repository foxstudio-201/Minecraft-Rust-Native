//! Vanilla 26.4.1 OreFeature span geometry, separate from placed-feature biome/decorator scheduling.
//! Source fixture covers stone/deepslate targets and cave air exposure; ice-host rules are not implemented.
use crate::worldgen::Xoroshiro;
pub trait OreRandom {
    fn next_int(&mut self, bound: u32) -> u32;
    fn next_float(&mut self) -> f32;
    fn next_double(&mut self) -> f64;
    fn next_long(&mut self) -> u64;
}
impl OreRandom for Xoroshiro {
    fn next_int(&mut self, b: u32) -> u32 {
        Xoroshiro::next_int(self, b)
    }
    fn next_float(&mut self) -> f32 {
        Xoroshiro::next_float(self)
    }
    fn next_double(&mut self) -> f64 {
        Xoroshiro::next_double(self)
    }
    fn next_long(&mut self) -> u64 {
        Xoroshiro::next_long(self)
    }
}
/// Vanilla WorldgenRandom wraps Xoroshiro in the BitRandomSource interface, so doubles
/// and bounded integers consume different draws compared to direct Xoroshiro.
pub struct DecorationRandom {
    source: Xoroshiro,
}
impl DecorationRandom {
    pub fn new(seed: u64) -> Self {
        Self {
            source: Xoroshiro::new(seed),
        }
    }
    fn bits(&mut self, n: u32) -> u32 {
        (self.source.next_long() >> (64 - n)) as u32
    }
    pub fn decoration_seed(&mut self, seed: u64, x: i32, z: i32) -> u64 {
        self.source = Xoroshiro::new(seed);
        let a = self.next_long() | 1;
        let b = self.next_long() | 1;
        let d = (x as i64 as u64)
            .wrapping_mul(a)
            .wrapping_add((z as i64 as u64).wrapping_mul(b))
            ^ seed;
        self.source = Xoroshiro::new(d);
        d
    }
    pub fn feature_seed(&mut self, d: u64, index: i32, step: i32) {
        self.source = Xoroshiro::new(
            d.wrapping_add(index as i64 as u64)
                .wrapping_add(step.wrapping_mul(10000) as i64 as u64),
        );
    }
}
impl OreRandom for DecorationRandom {
    fn next_int(&mut self, bound: u32) -> u32 {
        assert!(bound > 0 && bound <= i32::MAX as u32);
        if bound.is_power_of_two() {
            return ((bound as u64 * self.bits(31) as u64) >> 31) as u32;
        }
        loop {
            let i = self.bits(31);
            let n = i % bound;
            if (i.wrapping_sub(n).wrapping_add(bound - 1) as i32) >= 0 {
                return n;
            }
        }
    }
    fn next_float(&mut self) -> f32 {
        self.bits(24) as f32 * (1. / 16777216.)
    }
    fn next_double(&mut self) -> f64 {
        (((self.bits(26) as u64) << 27) + self.bits(27) as u64) as f64 * (1. / 9007199254740992.)
    }
    fn next_long(&mut self) -> u64 {
        let hi = self.bits(32) as i32 as i64;
        let lo = self.bits(32) as i32 as i64;
        (hi << 32).wrapping_add(lo) as u64
    }
}

use std::{collections::BTreeMap, path::Path};
pub type Pos = (i32, i32, i32);
#[derive(Clone, Copy)]
pub struct Ore {
    pub name: &'static str,
    pub size: usize,
    pub discard: f32,
    pub stone: &'static str,
    pub deep: &'static str,
}
pub const ORES: [Ore; 6] = [
    Ore {
        name: "ore_coal",
        size: 17,
        discard: 0.,
        stone: "coal_ore",
        deep: "deepslate_coal_ore",
    },
    Ore {
        name: "ore_coal_buried",
        size: 17,
        discard: 0.5,
        stone: "coal_ore",
        deep: "deepslate_coal_ore",
    },
    Ore {
        name: "ore_iron",
        size: 9,
        discard: 0.,
        stone: "iron_ore",
        deep: "deepslate_iron_ore",
    },
    Ore {
        name: "ore_iron_small",
        size: 4,
        discard: 0.,
        stone: "iron_ore",
        deep: "deepslate_iron_ore",
    },
    Ore {
        name: "ore_copper_small",
        size: 10,
        discard: 0.,
        stone: "copper_ore",
        deep: "deepslate_copper_ore",
    },
    Ore {
        name: "ore_copper_large",
        size: 20,
        discard: 0.,
        stone: "copper_ore",
        deep: "deepslate_copper_ore",
    },
];
pub fn fixture_base(p: Pos, mode:u8) -> NativeId {
    let (x, y, z) = (p.0 - 15, p.1 - 101, p.2 - 15);
    if mode == 1 && x >= 1 && z <= 1 {
        return 0;
    }
    if mode == 2 && (x * 17 + y * 13 + z * 11) & 7 == 0 {
        return 0;
    }
    if y < 0 { 2 } else { 1 }
}
pub(crate) fn mth_sin(a: f64) -> f32 {
    let i = ((a * 10430.378350470453 + 0.5) as i64 & 65535) as f64;
    (i * std::f64::consts::TAU / 65536.).sin() as f32
}
pub fn ore_spans(
    kind: Ore,
    origin: Pos,
    r: &mut (impl OreRandom + ?Sized),
    y_range: (i32, i32),
    height_matches: impl Fn(i32, i32, i32, i32, i32) -> bool,
    base_at: impl Fn(Pos) -> NativeId,
    can_write: impl Fn(Pos) -> bool,
) -> BTreeMap<Pos, &'static str> {
    let n = kind.size;
    let angle = (r.next_float() * std::f32::consts::PI) as f64;
    let range = n as f32 / 8.;
    let extra = ((n as f32 / 16. * 2. + 1.) / 2.).ceil() as i32;
    let xs = origin.0 as f64 + angle.sin() * range as f64;
    let xe = origin.0 as f64 - angle.sin() * range as f64;
    let zs = origin.2 as f64 + angle.cos() * range as f64;
    let ze = origin.2 as f64 - angle.cos() * range as f64;
    let ys = (origin.1 + r.next_int(3) as i32 - 2) as f64;
    let ye = (origin.1 + r.next_int(3) as i32 - 2) as f64;
    let left = origin.0 - range.ceil() as i32 - extra;
    let front = origin.2 - range.ceil() as i32 - extra;
    let width = 2 * (range.ceil() as i32 + extra);
    if !height_matches(
        left,
        front,
        left + width - 1,
        front + width - 1,
        origin.1 - 2 - extra,
    ) {
        return BTreeMap::new();
    }
    let mut spheres = Vec::new();
    let mut maxrad = 0f64;
    for i in 0..n {
        let t = i as f32 / n as f32;
        let tf = t as f64;
        let x = xs + tf * (xe - xs);
        let y = ys + tf * (ye - ys);
        let z = zs + tf * (ze - zs);
        let raw = r.next_double() * n as f64 / 16.;
        let rad = ((mth_sin((std::f32::consts::PI * t) as f64) + 1.) as f64 * raw + 1.) / 2.;
        maxrad = maxrad.max(rad);
        spheres.push([x, y, z, rad]);
    }
    let step = ((xe - xs).powi(2) + (ye - ys).powi(2) + (ze - zs).powi(2)).sqrt() / n as f64;
    for i in 0..n - 1 {
        let a = spheres[i][3];
        if a <= 0. {
            continue;
        }
        for j in i + 1..n {
            let b = spheres[j][3];
            if b <= 0. {
                continue;
            }
            let d = (j - i) as f64 * step;
            let dr = a - b;
            if dr * dr > d * d {
                if dr > 0. {
                    spheres[j][3] = -1.;
                } else {
                    spheres[i][3] = -1.;
                    break;
                }
            }
            if d > maxrad {
                break;
            }
        }
    }
    let mut spans: BTreeMap<(i32, i32), (i32, i32)> = BTreeMap::new();
    for [x, y, z, rad] in spheres {
        if rad < 0. {
            continue;
        }
        let minx = ((x - rad).floor() as i32).max(left);
        let minz = ((z - rad).floor() as i32).max(front);
        let maxx = ((x + rad).floor() as i32).clamp(minx, left + width - 1);
        let maxz = ((z + rad).floor() as i32).clamp(minz, front + width - 1);
        for a in minx..=maxx {
            let dx = a as f64 + 0.5 - x;
            let ryz = rad * rad - dx * dx;
            if ryz <= 0. {
                continue;
            }
            for b in minz..=maxz {
                let dz = b as f64 + 0.5 - z;
                let ry = ryz - dz * dz;
                if ry <= 0. {
                    continue;
                }
                let ry = ry.sqrt();
                let lo = ((y - 0.5 - ry).floor() as i32 + 1).max(y_range.0);
                let hi = ((y - 0.5 + ry).ceil() as i32 - 1).min(y_range.1);
                if lo > hi {
                    continue;
                }
                spans
                    .entry((a, b))
                    .and_modify(|v| {
                        v.0 = v.0.min(lo);
                        v.1 = v.1.max(hi);
                    })
                    .or_insert((lo, hi));
            }
        }
    }
    let mut result = BTreeMap::new();
    for ((x, z), (lo, hi)) in spans {
        for y in lo..=hi {
            let p = (x, y, z);
            let base = base_at(p);
            if !can_write(p) || !matches!(base, 1 | 2) {
                continue;
            }
            let skip = kind.discard <= 0. || kind.discard < 1. && r.next_float() >= kind.discard;
            if !skip
                && [
                    (1, 0, 0),
                    (-1, 0, 0),
                    (0, 1, 0),
                    (0, -1, 0),
                    (0, 0, 1),
                    (0, 0, -1),
                ]
                .into_iter()
                .any(|d| base_at((x + d.0, y + d.1, z + d.2)) == 0)
            {
                continue;
            }
            result.insert(p, if base == 1 { kind.stone } else { kind.deep });
        }
    }
    result
}
pub fn fixture_ore(kind: Ore, mode: u8, seed: u64) -> (BTreeMap<Pos, &'static str>, u64) {
    let mut r = Xoroshiro::new(seed);
    let result = ore_spans(
        kind,
        (15, 101, 15),
        &mut r,
        (-64, 319),
        |_, _, _, _, _| true,
        |p| fixture_base(p, mode),
        |_| true,
    );
    (result, r.next_long())
}
pub fn verify(path: &Path) -> Result<String, String> {
    verify_with_rng(path, false)
}
pub fn verify_worldgen(path: &Path) -> Result<String, String> {
    verify_with_rng(path, true)
}
fn verify_with_rng(path: &Path, worldgen: bool) -> Result<String, String> {
    let (mut configs, mut fixtures, mut placed, mut both, mut exposed) = (0, 0, 0, 0, 0);
    for line in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = line.split_whitespace().collect::<Vec<_>>();
        let i = v[1].parse::<usize>().map_err(|e| e.to_string())?;
        let ore = ORES.get(i).ok_or("unknown ore")?;
        match v[0] {
            "F" => {
                if v[2] != ore.name
                    || v[3].parse::<usize>().ok() != Some(ore.size)
                    || v[4].parse::<f32>().ok() != Some(ore.discard)
                    || v[5] != format!("TagMatchTest:{}", ore.stone)
                    || v[6] != format!("TagMatchTest:{}", ore.deep)
                {
                    return Err(format!("ore config {line}"));
                }
                configs += 1;
            }
            "T" => {
                let mode = v[2].parse::<u8>().unwrap();
                let seed = v[3].parse::<i64>().unwrap() as u64;
                let (actual, next) = if worldgen {
                    let mut r = DecorationRandom::new(seed);
                    let result = ore_spans(
                        *ore,
                        (15, 101, 15),
                        &mut r,
                        (-64, 319),
                        |_, _, _, _, _| true,
                        |p| fixture_base(p, mode),
                        |_| true,
                    );
                    (result, r.next_long())
                } else {
                    fixture_ore(*ore, mode, seed)
                };
                let mut expected = BTreeMap::new();
                for s in &v[6..] {
                    let (p, name) = s.split_once(':').ok_or("ore record")?;
                    let p = p
                        .split(',')
                        .map(|v| v.parse::<i32>().unwrap())
                        .collect::<Vec<_>>();
                    expected.insert((p[0] + 15, p[1] + 101, p[2] + 15), name);
                }
                if actual != expected
                    || next != v[5].parse::<i64>().unwrap() as u64
                    || (!actual.is_empty()) != (v[4] == "true")
                {
                    return Err(format!(
                        "ore fixture {i}/{mode}/{seed}: got {} want {}, next={} expected={}, differences={:?}",
                        actual.len(),
                        expected.len(),
                        next as i64,
                        v[5],
                        actual
                            .iter()
                            .filter(|(p, b)| expected.get(*p) != Some(*b))
                            .take(10)
                            .collect::<Vec<_>>()
                    ));
                }
                fixtures += 1;
                placed += actual.len();
                if actual.keys().any(|p| p.0 < 16) && actual.keys().any(|p| p.0 >= 16) {
                    both += 1;
                }
                if mode > 0 {
                    exposed += 1;
                }
            }
            _ => return Err("unknown ore fixture row".into()),
        }
    }
    if configs != 6 || fixtures != 108 {
        return Err("incomplete ore reference".into());
    }
    Ok(format!(
        "source_ore_configured_features={configs}\nsource_ore_fixtures={fixtures}\nsource_ore_placed_cells={placed}\nsource_ore_cross_chunk_cases={both}\nsource_ore_cavity_cases={exposed}\nsource_ore_cell_rng_mismatches=0\n"
    ))
}
#[test]
fn source_ore_feature_if_supplied() {
    if let Ok(p) = std::env::var("XYO_ORE_FEATURE_REFERENCE") {
        println!("{}", verify(Path::new(&p)).unwrap());
    }
}

#[derive(Clone, Copy)]
pub enum Anchor {
    Absolute(i32),
    Bottom(i32),
    Top(i32),
}
impl Anchor {
    fn resolve(self, low: i32, height: i32) -> i32 {
        match self {
            Self::Absolute(y) => y,
            Self::Bottom(n) => low + n,
            Self::Top(n) => low + height - 1 - n,
        }
    }
}
#[derive(Clone, Copy)]
pub struct PlacedOre {
    pub name: &'static str,
    pub feature: usize,
    pub count: u32,
    pub min: Anchor,
    pub max: Anchor,
    pub triangle: bool,
}
pub const PLACED: [PlacedOre; 7] = [
    PlacedOre {
        name: "ore_coal_upper",
        feature: 0,
        count: 30,
        min: Anchor::Absolute(136),
        max: Anchor::Top(0),
        triangle: false,
    },
    PlacedOre {
        name: "ore_coal_lower",
        feature: 1,
        count: 20,
        min: Anchor::Absolute(0),
        max: Anchor::Absolute(192),
        triangle: true,
    },
    PlacedOre {
        name: "ore_iron_upper",
        feature: 2,
        count: 90,
        min: Anchor::Absolute(80),
        max: Anchor::Absolute(384),
        triangle: true,
    },
    PlacedOre {
        name: "ore_iron_middle",
        feature: 2,
        count: 10,
        min: Anchor::Absolute(-24),
        max: Anchor::Absolute(56),
        triangle: true,
    },
    PlacedOre {
        name: "ore_iron_small",
        feature: 3,
        count: 10,
        min: Anchor::Bottom(0),
        max: Anchor::Absolute(72),
        triangle: false,
    },
    PlacedOre {
        name: "ore_copper",
        feature: 4,
        count: 16,
        min: Anchor::Absolute(-16),
        max: Anchor::Absolute(112),
        triangle: true,
    },
    PlacedOre {
        name: "ore_copper_large",
        feature: 5,
        count: 16,
        min: Anchor::Absolute(-16),
        max: Anchor::Absolute(112),
        triangle: true,
    },
];
fn between(r: &mut (impl OreRandom + ?Sized), lo: i32, hi: i32) -> i32 {
    if lo >= hi {
        lo
    } else {
        lo + r.next_int((hi - lo + 1) as u32) as i32
    }
}
pub fn placed_ore_attempts(
    p: PlacedOre,
    x: i32,
    z: i32,
    low: i32,
    height: i32,
    r: &mut impl OreRandom,
    mut visit: impl FnMut(Pos, &mut dyn OreRandom),
) {
    let lo = p.min.resolve(low, height);
    let hi = p.max.resolve(low, height);
    for _ in 0..p.count {
        let xx = x + r.next_int(16) as i32;
        let zz = z + r.next_int(16) as i32;
        let yy = if p.triangle && lo < hi {
            let span = hi - lo;
            let a = span / 2;
            lo + between(r, 0, span - a) + between(r, 0, a)
        } else {
            between(r, lo, hi)
        };
        visit((xx, yy, zz), r);
    }
}
pub fn verify_placement(path: &Path) -> Result<String, String> {
    use serde_json::{Value, json};
    let (mut cfg, mut cases, mut points, mut normal) = (0, 0, 0, 0);
    for line in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = line.split_whitespace().collect::<Vec<_>>();
        if v[0] == "V" {
            if v[1..] != ["0", "384", "-63"] {
                return Err("source fixture vertical context".into());
            }
            continue;
        }
        let i = v[1].parse::<usize>().unwrap();
        let p = PLACED[i];
        if v[0] == "F" {
            let anchor = |a| match a {
                Anchor::Absolute(y) => json!({"absolute":y}),
                Anchor::Bottom(n) => json!({"above_bottom":n}),
                Anchor::Top(n) => json!({"below_top":n}),
            };
            let expected = [
                json!({"type":"minecraft:count","count":p.count}),
                json!({"type":"minecraft:in_square"}),
                json!({"type":"minecraft:height_range","height":{"type":if p.triangle{"minecraft:trapezoid"}else{"minecraft:uniform"},"min_inclusive":anchor(p.min),"max_inclusive":anchor(p.max)}}),
                json!({"type":"minecraft:biome"}),
            ];
            if v[2] != p.name
                || v[3] != ORES[p.feature].name
                || v.len() != 8
                || v[4..]
                    .iter()
                    .zip(expected)
                    .any(|(a, b)| serde_json::from_str::<Value>(a).ok() != Some(b))
            {
                return Err(format!("placement config {line}"));
            }
            cfg += 1;
            continue;
        }
        let seed = v[2].parse::<i64>().unwrap() as u64;
        let x = v[3].parse::<i32>().unwrap();
        let z = v[4].parse::<i32>().unwrap();
        let mut r = DecorationRandom::new(0);
        let ds = r.decoration_seed(seed, x, z);
        if ds != v[5].parse::<i64>().unwrap() as u64 {
            return Err(format!("decoration seed {line}"));
        }
        r.feature_seed(ds, i as i32 + 17, 6);
        let low = if v[0] == "N" {
            normal += 1;
            -64
        } else if v[0] == "T" {
            0
        } else {
            return Err("unknown placement case".into());
        };
        let mut observed = Vec::new();
        placed_ore_attempts(p, x, z, low, 384, &mut r, |q, r| {
            observed.push(format!("{},{},{}:{}", q.0, q.1, q.2, r.next_long()))
        });
        if r.next_long() != v[6].parse::<i64>().unwrap() as u64
            || observed.iter().map(String::as_str).collect::<Vec<_>>() != v[7..]
        {
            return Err(format!(
                "placed ore mismatch {} {i} {seed} ({x},{z}): got {:?} want {:?}",
                v[0],
                observed.first(),
                v.get(7)
            ));
        }
        points += observed.len();
        cases += 1;
    }
    if (cfg, cases, normal) != (7, 252, 126) {
        return Err(format!("placement counts {cfg}/{cases}/{normal}"));
    }
    Ok(format!(
        "source_ore_placed_configs={cfg}\nsource_ore_placement_fixtures={cases}\nsource_ore_normal_anchor_cases={normal}\nsource_ore_candidate_positions={points}\nsource_ore_placement_rng_mismatches=0\n"
    ))
}
#[test]
fn source_ore_placement_if_supplied() {
    if let Ok(p) = std::env::var("XYO_ORE_PLACEMENT_REFERENCE") {
        let path = Path::new(&p);
        println!(
            "{}",
            verify_placement(&path.join("source-ore-placement.tsv")).unwrap()
        );
        println!(
            "{}",
            verify_worldgen(&path.join("source-ore-worldgen.tsv")).unwrap()
        );
    }
}

/// Source FeatureSorter global indices for the complete Overworld biome source's feature step 6.
pub const FEATURE_INDICES: [i32; 13] = [30, 31, 32, 33, 34, 46, 45, 9, 10, 24, 11, 12, 13];
pub const BIOME_MASKS: [(&str, u16); 57] = [
    ("mushroom_fields", 63),
    ("deep_frozen_ocean", 63),
    ("frozen_ocean", 63),
    ("deep_cold_ocean", 63),
    ("cold_ocean", 63),
    ("deep_ocean", 63),
    ("ocean", 63),
    ("deep_lukewarm_ocean", 63),
    ("lukewarm_ocean", 63),
    ("warm_ocean", 63),
    ("stony_shore", 63),
    ("swamp", 63),
    ("mangrove_swamp", 63),
    ("snowy_slopes", 63),
    ("snowy_plains", 63),
    ("snowy_beach", 63),
    ("windswept_gravelly_hills", 63),
    ("grove", 63),
    ("windswept_hills", 63),
    ("snowy_taiga", 63),
    ("windswept_forest", 63),
    ("taiga", 63),
    ("plains", 63),
    ("meadow", 63),
    ("beach", 63),
    ("forest", 63),
    ("old_growth_spruce_taiga", 63),
    ("flower_forest", 63),
    ("birch_forest", 63),
    ("dark_forest", 63),
    ("pale_garden", 63),
    ("savanna_plateau", 63),
    ("savanna", 63),
    ("jungle", 63),
    ("badlands", 63),
    ("desert", 63),
    ("wooded_badlands", 63),
    ("jagged_peaks", 63),
    ("stony_peaks", 63),
    ("frozen_river", 63),
    ("river", 63),
    ("ice_spikes", 63),
    ("dappled_forest", 63),
    ("old_growth_pine_taiga", 63),
    ("sunflower_plains", 63),
    ("old_growth_birch_forest", 63),
    ("sparse_jungle", 63),
    ("bamboo_jungle", 63),
    ("eroded_badlands", 63),
    ("windswept_savanna", 63),
    ("cherry_grove", 63),
    ("frozen_peaks", 63),
    ("dripstone_caves", 95),
    ("lush_caves", 63),
    ("sulfur_caves", 63),
    ("deep_dark", 63),
    ("ice_caves", 8064),
];
pub fn biome_ore_mask(name: &str) -> Option<u16> {
    let key = name.strip_prefix("minecraft:").unwrap_or(name);
    BIOME_MASKS.iter().find(|(n, _)| *n == key).map(|(_, m)| *m)
}
pub fn enabled_ore_features<'a>(biomes: impl IntoIterator<Item = &'a str>) -> Vec<usize> {
    let mask = biomes
        .into_iter()
        .filter_map(biome_ore_mask)
        .fold(0, |a, b| a | b);
    let mut ids = (0..7)
        .filter(|&id| mask & (1 << id) != 0)
        .collect::<Vec<_>>();
    ids.sort_by_key(|&i| FEATURE_INDICES[i]);
    ids
}
pub fn verify_biomes(path: &Path) -> Result<String, String> {
    let (mut biomes, mut ids, mut memberships) = (0, 0, 0);
    for line in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = line.split_whitespace().collect::<Vec<_>>();
        match v[0] {
            "V" => {
                if v[1..] != ["57", "11"] {
                    return Err("biome registry count".into());
                }
            }
            "F" => {
                let i = v[1].parse::<usize>().unwrap();
                if v[2] != "6" || FEATURE_INDICES[i] != v[3].parse::<i32>().unwrap() {
                    return Err(format!("ore feature index {line}"));
                }
                ids += 1;
            }
            "B" => {
                let mask = biome_ore_mask(v[1]).ok_or("biome not registered")?;
                for i in 0..13 {
                    if ((mask >> i) & 1 != 0) != (v[i + 2] == "true") {
                        return Err(format!("ore eligibility {line}"));
                    }
                    memberships += 1;
                }
                biomes += 1;
            }
            _ => return Err("unknown biome fixture".into()),
        }
    }
    if (biomes, ids, memberships) != (57, 13, 741) {
        return Err("ore biome count".into());
    }
    Ok(format!(
        "source_ore_biomes={biomes}\nsource_ore_feature_indices={ids}\nsource_ore_membership_checks={memberships}\nsource_ore_biome_mismatches=0\n"
    ))
}
pub fn combined_base((x, y, z): Pos, mode:u8) -> NativeId {
    if !(0..=80).contains(&y)
        || mode == 1 && x >= 8 && z <= 8
        || mode == 2 && (x * 17 + y * 13 + z * 11) & 7 == 0
    {
        0
    } else if y < 32 {
        2
    } else {
        1
    }
}
pub fn combined_iron(mode: u8, seed: u64) -> (BTreeMap<Pos, &'static str>, u64) {
    let mut r = DecorationRandom::new(0);
    let d = r.decoration_seed(seed, 0, 0);
    r.feature_seed(d, FEATURE_INDICES[3], 6);
    let mut placed = BTreeMap::new();
    placed_ore_attempts(PLACED[3], 0, 0, 0, 384, &mut r, |pos, r| {
        let result = ore_spans(
            ORES[2],
            pos,
            r,
            (-64, 319),
            |_, _, _, _, y| y <= 81,
            |p| {
                if placed.contains_key(&p) {
                    3
                } else {
                    combined_base(p, mode)
                }
            },
            |_| true,
        );
        placed.extend(result);
    });
    (placed, r.next_long())
}
pub fn verify_combined(path: &Path) -> Result<String, String> {
    let (mut cases, mut cells, mut cross, mut heights) = (0, 0, 0, 0);
    for line in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = line.split_whitespace().collect::<Vec<_>>();
        if v[0] == "B" {
            if v[1..] != ["desert", "-64", "319"] {
                return Err("combined context".into());
            }
            continue;
        }
        if v[0] == "H" {
            if v.len() != 679 || v[3..].iter().any(|&h| h != "81") {
                return Err("unexpected source heightmap input".into());
            }
            heights += 676;
            continue;
        }
        let mode = v[1].parse::<u8>().unwrap();
        let seed = v[2].parse::<i64>().unwrap() as u64;
        let (actual, next) = combined_iron(mode, seed);
        let mut want = BTreeMap::new();
        for val in &v[5..] {
            let (p, n) = val.split_once(':').unwrap();
            let p = p
                .split(',')
                .map(|i| i.parse::<i32>().unwrap())
                .collect::<Vec<_>>();
            want.insert((p[0], p[1], p[2]), n);
        }
        if actual != want
            || next != v[4].parse::<i64>().unwrap() as u64
            || (!actual.is_empty()) != (v[3] == "true")
        {
            return Err(format!(
                "combined {mode}/{seed}: cells {} vs {} rng {} vs {}; diff {:?}",
                actual.len(),
                want.len(),
                next as i64,
                v[4],
                actual
                    .iter()
                    .filter(|(p, b)| want.get(*p) != Some(*b))
                    .take(8)
                    .collect::<Vec<_>>()
            ));
        }
        cases += 1;
        cells += actual.len();
        if actual
            .keys()
            .any(|p| p.0 < 0 || p.0 >= 16 || p.2 < 0 || p.2 >= 16)
        {
            cross += 1;
        }
    }
    if cases != 18 || heights != 12168 {
        return Err("combined fixture count".into());
    }
    Ok(format!(
        "source_ore_combined_fixtures={cases}\nsource_ore_combined_heightmap_cells={heights}\nsource_ore_combined_cells={cells}\nsource_ore_combined_cross_chunk={cross}\nsource_ore_combined_mismatches=0\n"
    ))
}
#[test]
fn source_ore_combined_if_supplied() {
    if let Ok(p) = std::env::var("XYO_ORE_BIOMES_REFERENCE") {
        let p = Path::new(&p);
        println!(
            "{}",
            verify_biomes(&p.join("source-ore-biomes.tsv")).unwrap()
        );
        println!(
            "{}",
            verify_combined(&p.join("source-ore-combined-no-biome.tsv")).unwrap()
        );
    }
}
pub const BLOB_NAMES: [&str; 9] = [
    "ore_dirt",
    "ore_gravel",
    "ore_granite_upper",
    "ore_granite_lower",
    "ore_diorite_upper",
    "ore_diorite_lower",
    "ore_andesite_upper",
    "ore_andesite_lower",
    "ore_tuff",
];
pub const FULL_ORE_NAMES: [&str; 16] = [
    "ore_dirt",
    "ore_gravel",
    "ore_granite_upper",
    "ore_granite_lower",
    "ore_diorite_upper",
    "ore_diorite_lower",
    "ore_andesite_upper",
    "ore_andesite_lower",
    "ore_tuff",
    "ore_coal_upper",
    "ore_coal_lower",
    "ore_iron_upper",
    "ore_iron_middle",
    "ore_iron_small",
    "ore_copper_large",
    "ore_copper",
];
pub const FULL_ORE_INDICES: [i32; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 30, 31, 32, 33, 34, 45, 46];
#[derive(Clone)]
pub struct BlobSet {
    ores: [(Ore, PlacedOre, u32); 9],
    masks: BTreeMap<String, u16>,
}
impl BlobSet {
    pub fn load(
        r: &mut crate::assets::Reference,
        biomes: impl IntoIterator<Item = String>,
    ) -> Result<Self, String> {
        use serde_json::{Value, json};
        let names = [
            "dirt", "gravel", "granite", "granite", "diorite", "diorite", "andesite", "andesite",
            "tuff",
        ];
        fn parse_anchor(v: &Value) -> Result<Anchor, String> {
            for (key, f) in [
                ("absolute", Anchor::Absolute as fn(i32) -> Anchor),
                ("above_bottom", Anchor::Bottom),
                ("below_top", Anchor::Top),
            ] {
                if let Some(y) = v
                    .get(key)
                    .and_then(Value::as_i64)
                    .and_then(|v| i32::try_from(v).ok())
                {
                    return Ok(f(y));
                }
            }
            Err("Unsupported source blob height".into())
        }
        let mut ores = Vec::new();
        for (i, name) in BLOB_NAMES.into_iter().enumerate() {
            let data: Value = serde_json::from_slice(&r.read(&format!(
                "data/minecraft/worldgen/placed_feature/{name}.json"
            ))?)
            .map_err(|e| e.to_string())?;
            let cfg = data["feature"]
                .as_str()
                .and_then(|s| s.strip_prefix("minecraft:"))
                .ok_or("Blob feature id")?;
            let ore: Value = serde_json::from_slice(
                &r.read(&format!("data/minecraft/worldgen/feature/{cfg}.json"))?,
            )
            .map_err(|e| e.to_string())?;
            let p = data["placement"]
                .as_array()
                .filter(|a| a.len() == 4)
                .ok_or("Source blob placement array")?;
            if p[1]["type"] != "minecraft:in_square"
                || p[2]["type"] != "minecraft:height_range"
                || p[2]["height"]["type"] != "minecraft:uniform"
                || p[3]["type"] != "minecraft:biome"
                || ore["type"] != "minecraft:ore"
                || ore["discard_chance_on_air_exposure"].as_f64() != Some(0.)
                || ore["targets"]
                    != json!([{"state":format!("minecraft:{}",names[i]),"target":{"predicate_type":"minecraft:tag_match","tag":"minecraft:base_stone_overworld"}}])
            {
                return Err(format!("Unsupported 26.4.1 blob {name}"));
            }
            let (count, chance) = match p[0]["type"].as_str() {
                Some("minecraft:count") => (
                    p[0]["count"]
                        .as_u64()
                        .filter(|&n| n <= 100)
                        .ok_or("source blob count")? as u32,
                    1,
                ),
                Some("minecraft:rarity_filter") => (
                    1,
                    p[0]["chance"]
                        .as_u64()
                        .filter(|&n| n > 0 && n <= 100)
                        .ok_or("source blob rarity")? as u32,
                ),
                _ => return Err("Unknown blob filter".into()),
            };
            let min = parse_anchor(&p[2]["height"]["min_inclusive"])?;
            let max = parse_anchor(&p[2]["height"]["max_inclusive"])?;
            let size = ore["size"]
                .as_u64()
                .filter(|&n| n > 0 && n <= 64)
                .ok_or("Blob size")? as usize;
            ores.push((
                Ore {
                    name,
                    size,
                    discard: 0.,
                    stone: names[i],
                    deep: names[i],
                },
                PlacedOre {
                    name,
                    feature: i,
                    count,
                    min,
                    max,
                    triangle: false,
                },
                chance,
            ));
        }
        let tag: Value =
            serde_json::from_slice(&r.read("data/minecraft/tags/block/base_stone_overworld.json")?)
                .map_err(|e| e.to_string())?;
        let v = tag["values"].as_array().ok_or("Source base stone tag")?;
        let set = v
            .iter()
            .filter_map(Value::as_str)
            .collect::<std::collections::BTreeSet<_>>();
        if set
            != [
                "minecraft:stone",
                "minecraft:granite",
                "minecraft:diorite",
                "minecraft:andesite",
                "minecraft:tuff",
                "minecraft:deepslate",
            ]
            .into_iter()
            .collect()
        {
            return Err("Unsupported base stone tag".into());
        }
        let mut masks = BTreeMap::new();
        for full in biomes {
            let biome = full.strip_prefix("minecraft:").unwrap_or(&full);
            if masks.contains_key(biome) {
                continue;
            }
            let data: Value = serde_json::from_slice(
                &r.read(&format!("data/minecraft/worldgen/biome/{biome}.json"))?,
            )
            .map_err(|e| e.to_string())?;
            let step = data["features"][6]
                .as_array()
                .ok_or("Missing source underground ore step")?;
            let mask = FULL_ORE_NAMES.iter().enumerate().fold(0, |m, (i, n)| {
                if step
                    .iter()
                    .any(|v| v.as_str() == Some(&format!("minecraft:{n}")))
                {
                    m | (1 << i)
                } else {
                    m
                }
            });
            masks.insert(biome.to_string(), mask);
        }
        Ok(Self {
            ores: ores.try_into().ok().ok_or("Missing blobs")?,
            masks,
        })
    }
    pub fn mask(&self, name: &str) -> Option<u16> {
        self.masks
            .get(name.strip_prefix("minecraft:").unwrap_or(name))
            .copied()
    }
    pub fn spec(&self, i: usize) -> (Ore, PlacedOre, u32) {
        if i < 9 {
            self.ores[i]
        } else {
            let j = [0, 1, 2, 3, 4, 6, 5][i - 9];
            (ORES[PLACED[j].feature], PLACED[j], 1)
        }
    }
}

pub fn blob_output(name: &str) -> Option<NativeId> {
    use crate::world::*;
    Some(match name {
        "stone" => STONE,
        "deepslate" => DEEPSLATE,
        "dirt" => DIRT,
        "gravel" => GRAVEL,
        "granite" => 27,
        "diorite" => 29,
        "andesite" => 31,
        "tuff" => 127,
        "iron_ore" => IRON_ORE,
        "deepslate_iron_ore" => DEEPSLATE_IRON_ORE,
        "copper_ore" => COPPER_ORE,
        "deepslate_copper_ore" => DEEPSLATE_COPPER_ORE,
        "coal_ore" => COAL_ORE,
        "deepslate_coal_ore" => DEEPSLATE_COAL_ORE,
        "gold_ore" => GOLD_ORE,
        "deepslate_gold_ore" => DEEPSLATE_GOLD_ORE,
        "redstone_ore" => REDSTONE_ORE,
        "deepslate_redstone_ore" => DEEPSLATE_REDSTONE_ORE,
        "diamond_ore" => DIAMOND_ORE,
        "deepslate_diamond_ore" => DEEPSLATE_DIAMOND_ORE,
        "clay" => CLAY,
        "emerald_ore" => EMERALD_ORE,
        "deepslate_emerald_ore" => DEEPSLATE_EMERALD_ORE,
        "lapis_ore" => LAPIS_ORE,
        "deepslate_lapis_ore" => DEEPSLATE_LAPIS_ORE,
        _ => return None,
    })
}
pub const DEEP_NAMES: [&str; 10] = [
    "ore_gold",
    "ore_gold_lower",
    "ore_redstone",
    "ore_redstone_lower",
    "ore_diamond",
    "ore_diamond_medium",
    "ore_diamond_large",
    "ore_diamond_buried",
    "ore_lapis",
    "ore_lapis_buried",
];
pub const DEEP_FULL_NAMES: [&str; 26] = [
    "ore_dirt",
    "ore_gravel",
    "ore_granite_upper",
    "ore_granite_lower",
    "ore_diorite_upper",
    "ore_diorite_lower",
    "ore_andesite_upper",
    "ore_andesite_lower",
    "ore_tuff",
    "ore_coal_upper",
    "ore_coal_lower",
    "ore_iron_upper",
    "ore_iron_middle",
    "ore_iron_small",
    "ore_gold",
    "ore_gold_lower",
    "ore_redstone",
    "ore_redstone_lower",
    "ore_diamond",
    "ore_diamond_medium",
    "ore_diamond_large",
    "ore_diamond_buried",
    "ore_lapis",
    "ore_lapis_buried",
    "ore_copper_large",
    "ore_copper",
];
pub const DEEP_FULL_INDICES: [i32; 26] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46,
];
#[derive(Clone)]
pub struct DeepSet {
    ores: Vec<(Ore, PlacedOre, u32, Option<(u32, u32)>)>,
    masks: BTreeMap<String, u32>,
}
impl DeepSet {
    pub fn load(
        r: &mut crate::assets::Reference,
        biomes: impl IntoIterator<Item = String>,
    ) -> Result<Self, String> {
        use serde_json::{Value, json};
        let names = [
            ("gold_ore", "deepslate_gold_ore"),
            ("gold_ore", "deepslate_gold_ore"),
            ("redstone_ore", "deepslate_redstone_ore"),
            ("redstone_ore", "deepslate_redstone_ore"),
            ("diamond_ore", "deepslate_diamond_ore"),
            ("diamond_ore", "deepslate_diamond_ore"),
            ("diamond_ore", "deepslate_diamond_ore"),
            ("diamond_ore", "deepslate_diamond_ore"),
            ("lapis_ore", "deepslate_lapis_ore"),
            ("lapis_ore", "deepslate_lapis_ore"),
        ];
        fn anchor(v: &Value) -> Result<Anchor, String> {
            for (key, f) in [
                ("absolute", Anchor::Absolute as fn(i32) -> Anchor),
                ("above_bottom", Anchor::Bottom),
                ("below_top", Anchor::Top),
            ] {
                if let Some(y) = v
                    .get(key)
                    .and_then(Value::as_i64)
                    .and_then(|v| i32::try_from(v).ok())
                {
                    return Ok(f(y));
                }
            }
            Err("Unknown deep ore anchor".into())
        }
        let mut ores = Vec::new();
        for (i, name) in DEEP_NAMES.into_iter().enumerate() {
            let p: Value = serde_json::from_slice(&r.read(&format!(
                "data/minecraft/worldgen/placed_feature/{name}.json"
            ))?)
            .map_err(|e| e.to_string())?;
            let cfg = p["feature"]
                .as_str()
                .and_then(|s| s.strip_prefix("minecraft:"))
                .ok_or("Deep ore feature id")?;
            let ore: Value = serde_json::from_slice(
                &r.read(&format!("data/minecraft/worldgen/feature/{cfg}.json"))?,
            )
            .map_err(|e| e.to_string())?;
            let (stone, deep) = names[i];
            let p = p["placement"]
                .as_array()
                .filter(|a| a.len() == 4)
                .ok_or("Deep ore placement")?;
            let height = &p[2]["height"];
            let triangle = height["type"] == "minecraft:trapezoid";
            if p[1]["type"] != "minecraft:in_square"
                || p[2]["type"] != "minecraft:height_range"
                || p[3]["type"] != "minecraft:biome"
                || (!triangle && height["type"] != "minecraft:uniform")
                || (triangle && height.get("plateau").and_then(Value::as_i64).unwrap_or(0) != 0)
                || ore["type"] != "minecraft:ore"
                || ore["targets"]
                    != json!([
                    {"state":format!("minecraft:{stone}"),"target":{"predicate_type":"minecraft:tag_match","tag":"minecraft:stone_ore_replaceables"}},
                    {"state":format!("minecraft:{deep}"),"target":{"predicate_type":"minecraft:tag_match","tag":"minecraft:deepslate_ore_replaceables"}},
                    {"state":format!("minecraft:{stone}"),"target":{"predicate_type":"minecraft:all_of","rules":[{"max_inclusive":2031,"min_inclusive":4,"predicate_type":"minecraft:height_match"},{"predicate_type":"minecraft:tag_match","tag":"minecraft:height_specific_ore_replaceables"}]}},
                    {"state":format!("minecraft:{deep}"),"target":{"predicate_type":"minecraft:tag_match","tag":"minecraft:height_specific_ore_replaceables"}}])
            {
                return Err(format!("Unsupported 26.4.1 deep ore {name}"));
            }
            let small = |v: &Value| {
                v.as_u64()
                    .filter(|&n| n <= 100)
                    .map(|n| n as u32)
                    .ok_or("Deep ore count".to_string())
            };
            let (count, chance, range) = match p[0]["type"].as_str() {
                Some("minecraft:count") => {
                    let c = &p[0]["count"];
                    if c["type"] == "minecraft:uniform" {
                        let a = small(&c["min_inclusive"])?;
                        let b = small(&c["max_inclusive"])?;
                        if a > b {
                            return Err("Deep ore count range".into());
                        }
                        (0, 1, Some((a, b)))
                    } else {
                        (small(c)?, 1, None)
                    }
                }
                Some("minecraft:rarity_filter") => (1, small(&p[0]["chance"])?.max(1), None),
                _ => return Err("Unknown deep ore count provider".into()),
            };
            let discard = ore["discard_chance_on_air_exposure"]
                .as_f64()
                .filter(|n| (0. ..=1.).contains(n))
                .ok_or("Deep ore exposure")? as f32;
            let size = ore["size"]
                .as_u64()
                .filter(|&n| n > 0 && n <= 64)
                .ok_or("Deep ore size")? as usize;
            ores.push((
                Ore {
                    name,
                    size,
                    discard,
                    stone,
                    deep,
                },
                PlacedOre {
                    name,
                    feature: i,
                    count,
                    min: anchor(&height["min_inclusive"])?,
                    max: anchor(&height["max_inclusive"])?,
                    triangle,
                },
                chance,
                range,
            ));
        }
        let mut masks = BTreeMap::new();
        for full in biomes {
            let biome = full.strip_prefix("minecraft:").unwrap_or(&full);
            if masks.contains_key(biome) {
                continue;
            }
            let data: Value = serde_json::from_slice(
                &r.read(&format!("data/minecraft/worldgen/biome/{biome}.json"))?,
            )
            .map_err(|e| e.to_string())?;
            let step = data["features"][6]
                .as_array()
                .ok_or("Source deep ore biome step")?;
            let mask = DEEP_FULL_NAMES.iter().enumerate().fold(0u32, |m, (i, n)| {
                if step
                    .iter()
                    .any(|v| v.as_str() == Some(&format!("minecraft:{n}")))
                {
                    m | (1 << i)
                } else {
                    m
                }
            });
            masks.insert(biome.to_owned(), mask);
        }
        Ok(Self { ores, masks })
    }
    pub fn mask(&self, name: &str) -> Option<u32> {
        self.masks
            .get(name.strip_prefix("minecraft:").unwrap_or(name))
            .copied()
    }
    pub fn spec(&self, base: &BlobSet, i: usize) -> (Ore, PlacedOre, u32, Option<(u32, u32)>) {
        if (14..24).contains(&i) {
            self.ores[i - 14]
        } else {
            let (o, p, c) = base.spec(if i >= 24 { i - 10 } else { i });
            (o, p, c, None)
        }
    }
}

pub const ICE_NAMES: [&str; 21] = [
    "ice_cave_ore_coal_upper",
    "ice_cave_ore_coal_lower",
    "ice_cave_ore_iron_upper",
    "ice_cave_ore_iron_middle",
    "ice_cave_ore_iron_small",
    "ice_cave_ore_gold",
    "ice_cave_ore_gold_lower",
    "ice_cave_ore_redstone",
    "ice_cave_ore_redstone_lower",
    "ice_cave_ore_diamond",
    "ice_cave_ore_diamond_medium",
    "ice_cave_ore_diamond_large",
    "ice_cave_ore_diamond_buried",
    "ice_cave_ore_lapis",
    "ice_cave_ore_lapis_buried",
    "ice_cave_ore_copper",
    "ice_cave_ore_gravel",
    "ice_cave_ore_diorite_upper",
    "ice_cave_ore_diorite_lower",
    "ice_cave_ore_andesite_upper",
    "ice_cave_ore_andesite_lower",
];
#[derive(Clone, Copy)]
pub struct IceSpec {
    pub ore: Ore,
    pub normalizer: Option<Ore>,
    pub placement: PlacedOre,
    pub chance: u32,
    pub range: Option<(u32, u32)>,
}
#[derive(Clone)]
pub struct IceSet {
    specs: Vec<IceSpec>,
    masks: BTreeMap<String, u64>,
}
impl IceSet {
    pub fn load(
        r: &mut crate::assets::Reference,
        biomes: impl IntoIterator<Item = String>,
    ) -> Result<Self, String> {
        use serde_json::{Value, json};
        fn tag(s: &str) -> Value {
            json!({"predicate_type":"minecraft:tag_match","tag":format!("minecraft:{s}")})
        }
        fn any(a: Value, b: Value) -> Value {
            json!({"predicate_type":"minecraft:any_of","rules":[a,b]})
        }
        fn targets(stone: &str, deep: &str, ice: bool) -> Value {
            let h = if ice {
                any(
                    tag("height_specific_ore_replaceables"),
                    tag("ice_cave_ore_replaceables"),
                )
            } else {
                tag("height_specific_ore_replaceables")
            };
            json!([
             {"state":format!("minecraft:{stone}"),"target":tag("stone_ore_replaceables")},
             {"state":format!("minecraft:{deep}"),"target":tag("deepslate_ore_replaceables")},
             {"state":format!("minecraft:{stone}"),"target":{"predicate_type":"minecraft:all_of","rules":[{"predicate_type":"minecraft:height_match","min_inclusive":4,"max_inclusive":2031},h.clone()]}},
             {"state":format!("minecraft:{deep}"),"target":h}
            ])
        }
        fn ore(
            name: &'static str,
            v: &Value,
            stone: &'static str,
            deep: &'static str,
            t: Value,
        ) -> Result<Ore, String> {
            if v["type"] != "minecraft:ore" || v["targets"] != t {
                return Err(format!("Unexpected original ore target: {name}"));
            }
            let size = v["size"]
                .as_u64()
                .filter(|n| (1..=64).contains(n))
                .ok_or("Ice ore size")? as usize;
            let discard = v["discard_chance_on_air_exposure"]
                .as_f64()
                .filter(|n| (0. ..=1.).contains(n))
                .ok_or("Ice ore discard")? as f32;
            Ok(Ore {
                name,
                size,
                discard,
                stone,
                deep,
            })
        }
        fn anchor(v: &Value) -> Result<Anchor, String> {
            for (k, f) in [
                ("absolute", Anchor::Absolute as fn(i32) -> Anchor),
                ("above_bottom", Anchor::Bottom),
                ("below_top", Anchor::Top),
            ] {
                if let Some(y) = v
                    .get(k)
                    .and_then(Value::as_i64)
                    .and_then(|n| i32::try_from(n).ok())
                {
                    return Ok(f(y));
                }
            }
            Err("Unknown ice ore anchor".into())
        }
        for (tagname, want) in [
            (
                "ice_cave_ore_replaceables",
                vec!["minecraft:calcite", "minecraft:packed_ice"],
            ),
            (
                "base_stone_overworld",
                vec![
                    "minecraft:stone",
                    "minecraft:granite",
                    "minecraft:diorite",
                    "minecraft:andesite",
                    "minecraft:tuff",
                    "minecraft:deepslate",
                ],
            ),
            ("height_specific_ore_replaceables", vec!["minecraft:tuff"]),
            (
                "stone_ore_replaceables",
                vec![
                    "minecraft:stone",
                    "minecraft:granite",
                    "minecraft:diorite",
                    "minecraft:andesite",
                ],
            ),
            ("deepslate_ore_replaceables", vec!["minecraft:deepslate"]),
        ] {
            let v: Value = serde_json::from_slice(
                &r.read(&format!("data/minecraft/tags/block/{tagname}.json"))?,
            )
            .map_err(|e| e.to_string())?;
            let mut actual = v["values"]
                .as_array()
                .ok_or("Ice source tag")?
                .iter()
                .map(|v| v.as_str().unwrap_or("?"))
                .collect::<Vec<_>>();
            actual.sort_unstable();
            let mut expected = want;
            expected.sort_unstable();
            if actual != expected {
                return Err(format!("Unexpected 26.4.1 tag {tagname}"));
            }
        }
        let mut specs = Vec::new();
        for (i, name) in ICE_NAMES.into_iter().enumerate() {
            let p: Value = serde_json::from_slice(&r.read(&format!(
                "data/minecraft/worldgen/placed_feature/{name}.json"
            ))?)
            .map_err(|e| e.to_string())?;
            let id = p["feature"]
                .as_str()
                .and_then(|s| s.strip_prefix("minecraft:"))
                .ok_or("Ice placed feature reference")?;
            let v: Value = serde_json::from_slice(
                &r.read(&format!("data/minecraft/worldgen/feature/{id}.json"))?,
            )
            .map_err(|e| e.to_string())?;
            let (o, normalizer) = if i < 16 {
                let names = match i {
                    0 | 1 => ("coal_ore", "deepslate_coal_ore"),
                    2..=4 => ("iron_ore", "deepslate_iron_ore"),
                    5 | 6 => ("gold_ore", "deepslate_gold_ore"),
                    7 | 8 => ("redstone_ore", "deepslate_redstone_ore"),
                    9..=12 => ("diamond_ore", "deepslate_diamond_ore"),
                    13 | 14 => ("lapis_ore", "deepslate_lapis_ore"),
                    15 => ("copper_ore", "deepslate_copper_ore"),
                    _ => unreachable!(),
                };
                let a = v["features"]
                    .as_array()
                    .filter(|a| a.len() == 2)
                    .ok_or("Ice sequence count")?;
                if v["type"] != "minecraft:sequence"
                    || a.iter().any(|x| x["placement"] != json!([]))
                {
                    return Err("Ice sequence placement".into());
                }
                let restore = ore(
                    name,
                    &a[0]["feature"],
                    "stone",
                    "deepslate",
                    targets("stone", "deepslate", true),
                )?;
                if restore.size != 20 || restore.discard != 0. {
                    return Err("Ice normalizer pattern".into());
                }
                (
                    ore(
                        name,
                        &a[1]["feature"],
                        names.0,
                        names.1,
                        targets(names.0, names.1, false),
                    )?,
                    Some(restore),
                )
            } else {
                let out = match i {
                    16 => "gravel",
                    17 | 18 => "diorite",
                    _ => "andesite",
                };
                (
                    ore(
                        name,
                        &v,
                        out,
                        out,
                        json!([{"state":format!("minecraft:{out}"),"target":any(tag("base_stone_overworld"),tag("ice_cave_ore_replaceables"))}]),
                    )?,
                    None,
                )
            };
            let p = p["placement"]
                .as_array()
                .filter(|a| a.len() == 4)
                .ok_or("Ice placement count")?;
            let h = &p[2]["height"];
            let tri = h["type"] == "minecraft:trapezoid";
            if p[1]["type"] != "minecraft:in_square"
                || p[2]["type"] != "minecraft:height_range"
                || p[3]["type"] != "minecraft:biome"
                || (!tri && h["type"] != "minecraft:uniform")
                || h.get("plateau").and_then(Value::as_i64).unwrap_or(0) != 0
            {
                return Err(format!("Unexpected ice placement {name}"));
            }
            let small = |v: &Value| {
                v.as_u64()
                    .filter(|n| *n <= 100)
                    .map(|n| n as u32)
                    .ok_or("Ice ore count".to_owned())
            };
            let (count, chance, range) = match p[0]["type"].as_str() {
                Some("minecraft:count") => {
                    let c = &p[0]["count"];
                    if c["type"] == "minecraft:uniform" {
                        let a = small(&c["min_inclusive"])?;
                        let b = small(&c["max_inclusive"])?;
                        if a > b {
                            return Err("Ice count range".into());
                        }
                        (0, 1, Some((a, b)))
                    } else {
                        (small(c)?, 1, None)
                    }
                }
                Some("minecraft:rarity_filter") => (1, small(&p[0]["chance"])?.max(1), None),
                _ => return Err("Unknown ice count provider".into()),
            };
            specs.push(IceSpec {
                ore: o,
                normalizer,
                placement: PlacedOre {
                    name,
                    feature: i,
                    count,
                    min: anchor(&h["min_inclusive"])?,
                    max: anchor(&h["max_inclusive"])?,
                    triangle: tri,
                },
                chance,
                range,
            });
        }
        let mut masks = BTreeMap::new();
        for name in biomes {
            let biome = name.strip_prefix("minecraft:").unwrap_or(&name);
            if masks.contains_key(biome) {
                continue;
            }
            let mut full = 0u64;
            let data: Value = serde_json::from_slice(
                &r.read(&format!("data/minecraft/worldgen/biome/{biome}.json"))?,
            )
            .map_err(|e| e.to_string())?;
            let features = data["features"][6]
                .as_array()
                .ok_or("Ice biome underground features")?;
            for (i, n) in ICE_NAMES.iter().enumerate() {
                if features
                    .iter()
                    .any(|v| v.as_str() == Some(&format!("minecraft:{n}")))
                {
                    full |= 1 << (i + 9)
                }
            }
            for (i, n) in DEEP_FULL_NAMES.iter().enumerate() {
                if features
                    .iter()
                    .any(|v| v.as_str() == Some(&format!("minecraft:{n}")))
                {
                    full |= 1 << DEEP_FULL_INDICES[i]
                }
            }
            masks.insert(biome.to_owned(), full);
        }
        Ok(Self { specs, masks })
    }
    pub fn mask(&self, name: &str) -> Option<u64> {
        self.masks
            .get(name.strip_prefix("minecraft:").unwrap_or(name))
            .copied()
    }
    pub fn spec(&self, blobs: &BlobSet, deep: &DeepSet, i: usize) -> IceSpec {
        if (9..30).contains(&i) {
            self.specs[i - 9]
        } else {
            let (ore, placement, chance, range) =
                deep.spec(blobs, if i >= 30 { i - 21 } else { i });
            IceSpec {
                ore,
                normalizer: None,
                placement,
                chance,
                range,
            }
        }
    }
}

use crate::world::NativeId;
