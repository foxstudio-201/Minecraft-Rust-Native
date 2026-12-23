//! Vanilla 26.4.1 OreFeature span geometry, separate from placed-feature biome/decorator scheduling.
//! Source fixture covers stone/deepslate targets and cave air exposure; ice-host rules are not implemented.
use crate::worldgen::Xoroshiro;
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
pub fn fixture_base(p: Pos, mode: u8) -> u8 {
    let (x, y, z) = (p.0 - 15, p.1 - 101, p.2 - 15);
    if mode == 1 && x >= 1 && z <= 1 {
        return 0;
    }
    if mode == 2 && (x * 17 + y * 13 + z * 11) & 7 == 0 {
        return 0;
    }
    if y < 0 { 2 } else { 1 }
}
fn mth_sin(a: f64) -> f32 {
    let i = ((a * 10430.378350470453 + 0.5) as i64 & 65535) as f64;
    (i * std::f64::consts::TAU / 65536.).sin() as f32
}
pub fn ore_spans(
    kind: Ore,
    origin: Pos,
    r: &mut Xoroshiro,
    y_range: (i32, i32),
    height_matches: impl Fn(i32, i32, i32, i32, i32) -> bool,
    base_at: impl Fn(Pos) -> u8,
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
                let (actual, next) = fixture_ore(*ore, mode, seed);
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
