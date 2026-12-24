// Original registry-backed dripstone full cube and its separate Item ID.
use crate::world::*;
pub const BLOCK: NativeId = crate::source_catalog::BLOCK_BASE + 35642;
pub const ITEM: NativeId = crate::source_catalog::ITEM_BASE + 65;
pub fn place(w: &mut World, p: &Player, clicked: Pos, face: Pos) -> bool {
    let replacing = crate::ice_placement::replaceable(w, clicked, ITEM, face, true);
    let q = if replacing {
        clicked
    } else {
        (clicked.0 + face.0, clicked.1 + face.1, clicked.2 + face.2)
    };
    if !replacing && !crate::ice_placement::replaceable(w, q, ITEM, face, false) {
        return false;
    }
    let old = w.get(q.0, q.1, q.2);
    if !w.set(q, BLOCK) {
        return false;
    }
    if !crate::collision::pose_fits(w, p.physical_position(), p.pose) {
        w.set(q, old);
        return false;
    }
    true
}
#[test]
fn source_dripstone_state_tool_and_model_when_supplied() {
    let Ok(dir) = std::env::var("XYO_DRIPSTONE_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::env::var("XYO_REFERENCE_JAR").unwrap();
    let mut source = crate::assets::Reference::open(std::path::Path::new(&jar), None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut source);
    let atlas = crate::assets::build_atlas(&mut source, false).unwrap();
    let model = &atlas.models["cube/dripstone_block"];
    assert_eq!(model.len(), 6);
    let cat = crate::source_catalog::installed().unwrap();
    assert_eq!(
        cat.source_block(BLOCK).unwrap().name,
        "minecraft:dripstone_block"
    );
    assert_eq!(cat.source_item(ITEM), Some("minecraft:dripstone_block"));
    assert_eq!(
        crate::palette::gameplay(crate::palette::game_state(BLOCK)),
        Some(BLOCK)
    );
    let txt = std::fs::read_to_string(dir.join("source-dripstone-block.tsv")).unwrap();
    let mut rows = txt.lines();
    let mut n = 0;
    while let Some(l) = rows.next() {
        let f = l.split('\t').collect::<Vec<_>>();
        match f[0] {
            "S" => {
                assert_eq!(
                    BLOCK - crate::source_catalog::BLOCK_BASE,
                    f[1].parse::<NativeId>().unwrap()
                );
                assert_eq!(
                    crate::mining::hardness("minecraft:dripstone_block"),
                    Some((f[2].parse().unwrap(), f[3] != "true"))
                );
                assert_eq!(block_friction(BLOCK), f[4].parse::<f32>().unwrap());
                assert_eq!(bounds(BLOCK), Some(([0.; 3], [1.; 3])));
                assert_eq!(&f[5..], &["true", "true", "true"]);
            }
            "I" => {
                assert_eq!(
                    ITEM - crate::source_catalog::ITEM_BASE,
                    f[1].parse::<NativeId>().unwrap()
                );
                assert_eq!(max_stack(ITEM), f[2].parse::<u8>().unwrap());
                assert_eq!(max_damage(ITEM), f[3].parse::<u16>().unwrap());
            }
            "T" => {
                let id = if f[1] == "minecraft:air" {
                    AIR
                } else {
                    crate::craft::item_id(f[1]).unwrap()
                };
                let count = f[5].parse::<usize>().unwrap();
                let mut want = Vec::new();
                for _ in 0..count {
                    let t = rows.next().unwrap().split('\t').collect::<Vec<_>>();
                    assert_eq!(t[0], "D");
                    assert_eq!(
                        t[1].parse::<NativeId>().unwrap(),
                        ITEM - crate::source_catalog::ITEM_BASE
                    );
                    want.push(ItemStack::new(ITEM, t[2].parse().unwrap()))
                }
                if id != AIR {
                    assert_eq!(
                        crate::tool::profile_for(id, "minecraft:dripstone_block"),
                        Some((f[2].parse().unwrap(), f[4] == "true"))
                    )
                }
                let actual = if id == AIR {
                    loot.drops(BLOCK)
                } else {
                    loot.tool_drops_for(BLOCK, id)
                };
                assert_eq!(actual, Some(want.as_slice()), "{l}");
                n += 1;
            }
            _ => panic!("Unknown {l}"),
        }
    }
    assert_eq!(n, 12);
    assert_eq!(lichen_host(), Some([true; 6]));
    println!(
        "source_dripstone_native_block={} source_item={} source_tool_cases={n} source_mesh_faces=6 support_all_faces=true",
        BLOCK, ITEM
    );
}
fn lichen_host() -> Option<[bool; 6]> {
    let mut a = [false; 6];
    for (i, v) in a.iter_mut().enumerate() {
        *v = crate::lichen::support_id(BLOCK, i)?;
    }
    Some(a)
}
#[test]
fn actual_dripstone_placement_mining_and_support_when_supplied() {
    let Ok(_) = std::env::var("XYO_DRIPSTONE_REFERENCE") else {
        return;
    };
    let jar = std::env::var("XYO_REFERENCE_JAR").unwrap();
    let mut source = crate::assets::Reference::open(std::path::Path::new(&jar), None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut source);
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    w.load_chunk((0, 0));
    let mut p = w.spawn();
    p.x = 0.5;
    p.y = 2.;
    p.z = 3.5;
    p.yaw = 0.;
    p.pitch = 0.;
    p.motion_position = None;
    p.motion_velocity = None;
    p.grounded = true;
    p.selected = 0;
    for i in 0..37 {
        p.set_inventory_stack(i, ItemStack::EMPTY)
    }
    p.set_inventory_stack(27, ItemStack::new(ITEM, 2));
    p.set_inventory_stack(28, ItemStack::new(WOODEN_PICKAXE, 1));
    p.set_inventory_stack(29, ItemStack::new(crate::lichen::LICHEN_ITEM, 1));
    w.set((0, 3, 0), STONE);
    assert!(w.interact_item(&mut p, true));
    let b = (0, 3, 1);
    assert_eq!(w.get(b.0, b.1, b.2), BLOCK);
    assert_eq!(p.hotbar_counts[0], 1);
    assert_eq!(w.collision_boxes(b)[0], Some(([0.; 3], [1.; 3])));
    assert!(crate::ice_placement::survive(&w, (0, 4, 1), SNOW_START));
    assert!(crate::ice_placement::survive(
        &w,
        (0, 4, 1),
        crystal_id(4, false)
    ));
    p.selected = 2;
    assert!(w.interact_item(&mut p, true));
    assert_eq!(w.get(0, 3, 2), crate::lichen::state(1, false));
    assert_eq!(p.hotbar_counts[2], 0);
    let path = std::env::temp_dir().join(format!(
        "xyocraft-dripstone-wide-{}.xyo",
        std::process::id()
    ));
    w.save(&path, &p).unwrap();
    let (mut w, mut p) = World::restore(&path).unwrap();
    assert_eq!(w.get(0, 3, 1), BLOCK);
    assert_eq!(p.hotbar[0], ITEM);
    // Remove lichen from the target face then mine the native full cube with original pickaxe.
    w.set((0, 3, 2), AIR);
    p.selected = 1;
    let mut m = crate::mining::Controller::default();
    assert!((0..60).any(|_| m.tick(&mut w, &mut p, true, &loot)));
    assert_eq!(w.get(0, 3, 1), AIR);
    assert_eq!(p.inventory_stack(28).damage, 1);
    assert!(
        w.drops
            .iter()
            .any(|d| d.stack.id == ITEM && d.stack.count == 1)
    );
    std::fs::remove_file(path).unwrap();
    println!(
        "actual_dripstone_place=true collision_full=true source_snow_ice_lichen_supported=true save_wide_ids=true mined_source_item=true"
    );
}
