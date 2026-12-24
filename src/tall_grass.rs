//! Original 26.4.1 DoublePlantBlock tall grass: two original registry states and one inventory item.
use crate::{source_catalog, world::*};
pub const LOWER: NativeId = source_catalog::BLOCK_BASE + 15596;
pub const UPPER: NativeId = source_catalog::BLOCK_BASE + 15595;
pub const ITEM: NativeId = source_catalog::ITEM_BASE + 625;
pub fn is_tall(b: NativeId) -> bool {
    matches!(b, LOWER | UPPER)
}
pub fn paired(w: &World, p: Pos, b: NativeId) -> bool {
    match b {
        LOWER => w.get(p.0, p.1 + 1, p.2) == UPPER,
        UPPER => w.get(p.0, p.1 - 1, p.2) == LOWER,
        _ => false,
    }
}
pub fn valid_lower(w: &World, p: Pos) -> bool {
    p.1 > w.min_y()
        && p.1 + 1 < w.max_y()
        && crate::grass_gen::supports_short_grass(w.get(p.0, p.1 - 1, p.2))
}
pub fn place(w: &mut World, clicked: Pos, face: Pos) -> bool {
    let c = w.get(clicked.0, clicked.1, clicked.2);
    let replacing = !is_tall(c) && crate::ice_placement::replaceable(w, clicked, ITEM, face, true);
    let p = if replacing {
        clicked
    } else {
        (clicked.0 + face.0, clicked.1 + face.1, clicked.2 + face.2)
    };
    let q = (p.0, p.1 + 1, p.2);
    if !valid_lower(w, p)
        || is_tall(w.get(p.0, p.1, p.2))
        || !crate::ice_placement::replaceable(w, p, ITEM, face, false)
        || !crate::ice_placement::replaceable(w, q, ITEM, face, false)
    {
        return false;
    }
    if !w.set(p, LOWER) {
        return false;
    }
    if w.get(q.0, q.1, q.2) != UPPER && !w.set(q, UPPER) {
        w.set(p, AIR);
        return false;
    }
    paired(w, p, LOWER)
}
/// (remove this half, source support-loss loot while upper is still present).
pub fn neighbor(w: &World, p: Pos, b: NativeId, changed: Pos) -> Option<bool> {
    if b == LOWER {
        if changed == (p.0, p.1 + 1, p.2) && !paired(w, p, b) {
            return Some(false);
        }
        if changed == (p.0, p.1 - 1, p.2) && !valid_lower(w, p) {
            return Some(paired(w, p, b));
        }
    } else if b == UPPER && changed == (p.0, p.1 - 1, p.2) && !paired(w, p, b) {
        return Some(false);
    }
    None
}
pub fn model_key(b: NativeId) -> Option<String> {
    match b {
        LOWER => Some("tall_grass/lower".into()),
        UPPER => Some("tall_grass/upper".into()),
        _ => None,
    }
}
pub fn source_loot(r: &mut crate::assets::Reference) -> bool {
    let Ok(v) = r.base_json("data/minecraft/loot_table/blocks/tall_grass.json") else {
        return false;
    };
    let pool = |half, other, offset| serde_json::json!({"condition":{"type":"minecraft:all_of","terms":[{"type":"minecraft:match_block","blocks":"minecraft:tall_grass","state":{"half":half}},{"type":"minecraft:location_check","offsetY":offset,"predicate":{"block":{"blocks":"minecraft:tall_grass","state":{"half":other}}}}]},"entries":[{"type":"minecraft:alternatives","children":[{"type":"minecraft:item","condition":"minecraft:tool/can_shear","modifier":{"type":"minecraft:set_count","count":2},"name":"minecraft:short_grass"},{"type":"minecraft:item","condition":{"type":"minecraft:all_of","terms":[{"type":"minecraft:survives_explosion"},{"type":"minecraft:random_chance","chance":0.125}]},"name":"minecraft:wheat_seeds"}]}],"rolls":1});
    v == serde_json::json!({"type":"minecraft:block","pools":[pool("lower","upper",1),pool("upper","lower",-1)],"random_sequence":"minecraft:blocks/tall_grass"})
}
pub fn drop_for_pair(w: &mut World, p: Pos, b: NativeId, shear: bool) -> ItemStack {
    if !paired(w, p, b) {
        return ItemStack::EMPTY;
    }
    if shear {
        ItemStack::new(SHORT_GRASS, 2)
    } else {
        w.random_loot(LOWER)
    }
}
