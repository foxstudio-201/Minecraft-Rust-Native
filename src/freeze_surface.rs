//! Source SnowAndFreezeFeature: column-local transition, no invented RNG or snow threshold.
#[cfg(test)]
use crate::ore_feature::OreRandom;
use crate::worldgen::{Precipitation, PrecipitationProfiles};
use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceResult {
    pub below: String,
    pub top: String,
    pub writes: Vec<([i32; 3], String)>,
}
pub fn column(
    profiles: &PrecipitationProfiles,
    biome: &str,
    p: [i32; 3],
    below: &str,
    top: &str,
    below_block_light: u8,
    top_block_light: u8,
    support: &BTreeMap<String, bool>,
) -> Result<SurfaceResult, String> {
    let q = [p[0], p[1] - 1, p[2]];
    let inside = |y| (-64..320).contains(&y);
    let (t, _) = profiles.sample(biome, q)?;
    let (_, precip) = profiles.sample(biome, p)?;
    let mut below = below.to_owned();
    let mut top = top.to_owned();
    let mut writes = Vec::new();
    if t < 0.15 && inside(q[1]) && below_block_light < 10 && below == "water[level=0]" {
        below = "ice".into();
        writes.push((q, below.clone()));
    }
    if precip == Precipitation::Snow
        && inside(p[1])
        && top_block_light < 10
        && (top == "air" || top.starts_with("snow[layers="))
    {
        let can = *support
            .get(&below)
            .ok_or_else(|| format!("Unknown original snow support at {q:?}: {below}"))?;
        if can {
            top = "snow[layers=1]".into();
            writes.push((p, top.clone()));
            if below.ends_with("[snowy=false]") || below.ends_with("[snowy=true]") {
                below = below.replace("snowy=false", "snowy=true");
                writes.push((q, below.clone()));
            }
        }
    }
    Ok(SurfaceResult { below, top, writes })
}
#[test]
fn source_freeze_surface_when_supplied() {
    let Ok(d) = std::env::var("XYO_FREEZE_SURFACE_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let climate = PrecipitationProfiles::load(&mut r).unwrap();
    let data = std::fs::read_to_string(
        std::path::Path::new(&d).join("source-freeze-surface-direct-v2.tsv"),
    )
    .unwrap();
    let mut support = BTreeMap::new();
    for l in data.lines().filter(|l| l.starts_with("S\t")) {
        let v = l.split('\t').collect::<Vec<_>>();
        let b = v[2] == "true";
        if let Some(old) = support.insert(v[1].to_owned(), b) {
            assert_eq!(old, b, "{l}")
        }
    }
    let mut counts = (0, 0, 0);
    let mut biome = "";
    let mut expected = BTreeMap::new();
    let mut got = BTreeMap::new();
    let mut expected_count = 0;
    let finish =
        |expected: &BTreeMap<[i32; 3], String>, got: &BTreeMap<[i32; 3], String>, n: usize| {
            assert_eq!(expected.len(), n);
            assert_eq!(got, expected);
        };
    for l in data.lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        match v[0] {
            "F" => {
                if counts.0 != 0 {
                    finish(&expected, &got, expected_count)
                }
                expected.clear();
                got.clear();
                biome = v[1];
                assert_eq!(v[2], "true");
                let mut rng = crate::ore_feature::DecorationRandom::new(2641);
                assert_eq!(rng.next_long() as i64, v[3].parse::<i64>().unwrap());
                expected_count = v[4].parse::<usize>().unwrap();
                counts.0 += 1;
            }
            "C" => {
                let p = [
                    v[1].parse::<i32>().unwrap(),
                    v[2].parse::<i32>().unwrap(),
                    v[3].parse::<i32>().unwrap(),
                ];
                let light = if (p[0] + p[2]).rem_euclid(5) == 0 {
                    10
                } else {
                    0
                };
                let (_, precip) = climate.sample(biome, p).unwrap();
                assert_eq!(format!("{precip:?}").to_uppercase(), v[5], "{l}");
                let result =
                    column(&climate, biome, p, v[6], v[7], light, light, &support).unwrap();
                assert_eq!(result.below, v[8], "{biome} {l}");
                assert_eq!(result.top, v[9], "{biome} {l}");
                for (p, b) in result.writes {
                    got.insert(p, b);
                }
                counts.1 += 1;
            }
            "B" => {
                let p = [
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                ];
                assert!(expected.insert(p, v[4].to_owned()).is_none());
                counts.2 += 1;
            }
            "S" => {}
            _ => panic!("{l}"),
        }
    }
    finish(&expected, &got, expected_count);
    assert_eq!(counts, (8, 2048, 1103));
    println!(
        "source_freeze_biomes={} source_columns={} source_writes={} exact_no_rng=true source_snow_support={}",
        counts.0,
        counts.1,
        counts.2,
        support.len()
    );
}
