//! Original SnowyBlock states, independent of pending stage10 natural ice feature.
use crate::world::*;
pub const GRASS_SNOWY: NativeId = crate::source_catalog::BLOCK_BASE + 8;
pub const PODZOL_SNOWY: NativeId = crate::source_catalog::BLOCK_BASE + 12;
pub const MYCELIUM_SNOWY: NativeId = crate::source_catalog::BLOCK_BASE + 11065;
pub const STATES: [NativeId; 3] = [GRASS_SNOWY, PODZOL_SNOWY, MYCELIUM_SNOWY];
pub fn dry(b: NativeId) -> NativeId {
    match b {
        GRASS_SNOWY => GRASS,
        PODZOL_SNOWY => terrain_id("podzol").unwrap(),
        MYCELIUM_SNOWY => terrain_id("mycelium").unwrap(),
        _ => b,
    }
}
pub fn state(b: NativeId, above: NativeId) -> NativeId {
    let base = dry(b);
    if snow_layer(above).is_none()
        && above != terrain_id("snow_block").unwrap()
        && above != POWDER_SNOW
    {
        return base;
    }
    match base {
        GRASS => GRASS_SNOWY,
        b if b == terrain_id("podzol").unwrap() => PODZOL_SNOWY,
        b if b == terrain_id("mycelium").unwrap() => MYCELIUM_SNOWY,
        _ => b,
    }
}
pub fn neighbor(w: &World, p: Pos, b: NativeId, changed: Pos) -> Option<NativeId> {
    if changed != (p.0, p.1 + 1, p.2) {
        return None;
    }
    let next = state(b, w.get(changed.0, changed.1, changed.2));
    (next != b).then_some(next)
}
#[test]
fn source_snowy_neighbor_and_save_when_supplied() {
    let Ok(_) = std::env::var("XYO_FREEZE_SURFACE_REFERENCE") else {
        return;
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
    let base = [
        GRASS,
        terrain_id("podzol").unwrap(),
        terrain_id("mycelium").unwrap(),
    ];
    for i in 0..3 {
        let p = (15, 5, i as i32 + 1);
        assert!(w.set(p, base[i]));
        for above in [SNOW_START, terrain_id("snow_block").unwrap(), POWDER_SNOW] {
            assert!(w.set((p.0, p.1 + 1, p.2), above));
            assert_eq!(w.get(p.0, p.1, p.2), STATES[[0, 1, 2][i]]);
            assert!(w.set((16, p.1, p.2), STONE));
            assert_eq!(w.get(p.0, p.1, p.2), STATES[i]);
            w.set((16, p.1, p.2), AIR);
            assert!(w.set((p.0, p.1 + 1, p.2), AIR));
            assert_eq!(w.get(p.0, p.1, p.2), base[i]);
        }
        w.set((p.0, p.1 + 1, p.2), SNOW_START);
    }
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let tag = r.base_json("data/minecraft/tags/block/snow.json").unwrap();
    assert_eq!(
        tag["values"],
        serde_json::json!([
            "minecraft:snow",
            "minecraft:snow_block",
            "minecraft:powder_snow"
        ])
    );
    let p = w.spawn();
    let path = std::env::temp_dir().join(format!("snowy-source-state-{}.xyo", std::process::id()));
    w.save(&path, &p).unwrap();
    let (w2, _) = World::restore(&path).unwrap();
    for i in 0..3 {
        let p = (15, 5, i as i32 + 1);
        assert_eq!(w2.get(p.0, p.1, p.2), STATES[i]);
        let s = crate::palette::game_state(STATES[i]);
        assert_eq!(s.properties["snowy"], "true");
        assert_eq!(crate::palette::gameplay(s), Some(STATES[i]));
    }
    std::fs::remove_file(path).unwrap();
    println!(
        "source_snowy_states=3 exact_snow_tag=true upper_neighbor_only=true wide_save_reopen=true"
    );
}
pub fn random_melt(level: u8) -> bool {
    level > 11
}
