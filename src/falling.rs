use crate::world::*;
use std::collections::BTreeMap;
pub fn gravity_block(b: NativeId) -> bool {
    matches!(b, SAND | GRAVEL | RED_SAND)
}
pub fn free(b: NativeId) -> bool {
    b == AIR || b == SHORT_GRASS || fluid_state(b).is_some()
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub b: NativeId,
    pub x: i32,
    pub z: i32,
    pub y: f64,
    pub velocity: f64,
    pub time: u16,
}
impl Body {
    pub fn new(p: Pos, b: NativeId) -> Self {
        Self {
            b,
            x: p.0,
            z: p.2,
            y: p.1 as f64,
            velocity: 0.,
            time: 0,
        }
    }
    pub fn tick(&mut self, collision: impl Fn(f64, f64) -> Option<f64>) -> bool {
        self.time += 1;
        self.velocity -= 0.04;
        let end = self.y + self.velocity;
        if let Some(y) = collision(self.y, end) {
            self.y = y;
            self.velocity = -0.;
            true
        } else {
            self.y = end;
            self.velocity *= 0.9800000190734863;
            false
        }
    }
}
#[derive(Default, Debug, PartialEq)]
pub struct Falling {
    pub tick: u64,
    pub sequence: u64,
    pub pending: BTreeMap<(u64, u64), (Pos, NativeId)>,
    pub bodies: Vec<Body>,
}
impl Falling {
    pub fn schedule(&mut self, p: Pos, b: NativeId) {
        if !gravity_block(b) || self.pending.values().any(|e| *e == (p, b)) {
            return;
        }
        self.sequence += 1;
        self.pending.insert((self.tick + 2, self.sequence), (p, b));
    }
    pub fn has_pointed_pending(&self,p:Pos)->bool{self.pending.values().any(|&(q,b)|p==q&&crate::pointed::profile(b).is_some())}
    pub fn schedule_pointed(&mut self,p:Pos,b:NativeId,delay:u8){if self.has_pointed_pending(p){return} self.sequence+=1;self.pending.insert((self.tick+delay as u64,self.sequence),(p,b));}
    pub fn active(&self) -> bool {
        !self.pending.is_empty() || !self.bodies.is_empty() || self.tick != 0
    }
}
pub fn support(w: &World, b: Body, from: f64, to: f64) -> Option<f64> {
    let mut top = None;
    for y in (to.floor() as i32 - 2)..=from.floor() as i32 {
        let id = w.get(b.x, y, b.z);
        if plant(id) || fluid_state(id).is_some() || id == AIR {
            continue;
        }
        for (_, mut hi) in w.collision_boxes((b.x, y, b.z)).into_iter().flatten() {
            if crate::wet_fence_stairs::is_fence(id) {
                hi[1] = 1.5;
            } else if id == MUD {
                hi[1] = 0.875;
            }
            let h = y as f64 + hi[1] as f64;
            if h <= from + 1e-9 && h >= to - 1e-9 && top.is_none_or(|v| h > v) {
                top = Some(h);
            }
        }
    }
    top
}
pub fn verify(path: &std::path::Path) -> Result<String, String> {
    let (mut f, mut d, mut n) = (0, 0, 0);
    let mut b = Body::new((0, 0, 0), SAND);
    let mut landed = false;
    for l in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = l.split_whitespace().collect::<Vec<_>>();
        match v[0] {
            "F" => {
                let key = v[1];
                let id = match key {
                    "air" => AIR,
                    "water" => WATER_START,
                    "lava" => LAVA_START,
                    "oak_sapling" => SAPLING_STAGE0,
                    "wheat" => WHEAT_START,
                    "farmland" => FARMLAND_START,
                    _ => crate::craft::item_id(&format!("minecraft:{key}"))
                        .ok_or("unmapped falling base")?,
                };
                if free(id) != (v[2] == "true") {
                    return Err(format!("fall free mismatch {l}"));
                }
                f += 1;
            }
            "D" => {
                if v[1] != "2" || v[2] != "2" {
                    return Err("source delay changed".into());
                }
                d += 1;
            }
            "T" => {
                let t = v[4].parse::<u16>().map_err(|e| e.to_string())?;
                if t == 0 {
                    b = Body::new(
                        (0, v[2].parse::<i32>().map_err(|e| e.to_string())?, 0),
                        if v[1] == "sand" { SAND } else { GRAVEL },
                    );
                    landed = false;
                } else {
                    landed = b.tick(|_, end| if end <= 1. { Some(1.) } else { None });
                }
                let y = v[5].parse::<f64>().map_err(|e| e.to_string())?;
                let vel = v[6].parse::<f64>().map_err(|e| e.to_string())?;
                if (b.y - y).abs() > 2e-12
                    || (b.velocity - vel).abs() > 2e-12
                    || landed != (v[7] == "true")
                    || landed != (v[8] == "true")
                    || landed && v[9] != v[1]
                {
                    return Err(format!("fall body mismatch {l}: {b:?}"));
                }
                n += 1;
            }
            _ => return Err("unknown falling source".into()),
        }
    }
    if (f, d, n) != (56, 1, 408) {
        return Err("incomplete falling source".into());
    }
    Ok(format!(
        "source_falling_free={f}\nsource_delay_ticks=2\nsource_falling_body_rows={n}\nsource_falling_mismatches=0\n"
    ))
}

#[cfg(test)]
#[test]
fn source_falling_if_supplied() {
    if let Ok(p) = std::env::var("XYO_FALLING_REFERENCE") {
        println!("{}", verify(std::path::Path::new(&p)).unwrap());
    }
}

pub const SHAPE_FLOORS: [NativeId; 6] = [
    STONE,
    SLAB_BOTTOM,
    SLAB_TOP,
    FENCE,
    STAIR_START,
    FARMLAND_START,
];
pub fn drop_position(b: Body) -> [f64; 3] {
    [b.x as f64 + 0.5, b.y, b.z as f64 + 0.5]
}
pub fn verify_shapes(path: &std::path::Path) -> Result<String, String> {
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let mut b = Body::new((0, 6, 0), SAND);
    let (mut count, mut drops) = (0, 0);
    for l in std::fs::read_to_string(path.join("source-falling-shapes.tsv"))
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = l.split_whitespace().collect::<Vec<_>>();
        let f = v[1].parse::<usize>().map_err(|e| e.to_string())?;
        let t = v[3].parse::<u16>().map_err(|e| e.to_string())?;
        let landed = if t == 0 {
            w.set((0, 0, 0), SHAPE_FLOORS[f]);
            b = Body::new((0, 6, 0), if v[2] == "sand" { SAND } else { GRAVEL });
            false
        } else {
            let copy = b;
            b.tick(|a, z| support(&w, copy, a, z))
        };
        let y = v[4].parse::<f64>().map_err(|e| e.to_string())?;
        let vel = v[5].parse::<f64>().map_err(|e| e.to_string())?;
        if (b.y - y).abs() > 2e-12
            || (b.velocity - vel).abs() > 2e-12
            || landed != (v[6] == "true")
            || landed != (v[7] == "true")
        {
            return Err(format!("partial collision mismatch {l}: {b:?}"));
        }
        if landed {
            let p = (0, b.y.floor() as i32, 0);
            let places = free(w.get(p.0, p.1, p.2)) && !free(w.get(p.0, p.1 - 1, p.2));
            if places != (v[8] == v[2]) {
                return Err(format!("partial landing mismatch {l}"));
            }
            drops += usize::from(!places);
        }
        count += 1;
    }
    let mut item_rows = 0;
    for l in std::fs::read_to_string(path.join("source-falling-drops.tsv"))
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = l.split_whitespace().collect::<Vec<_>>();
        let mut b = Body::new((0, 0, 0), if v[2] == "sand" { SAND } else { GRAVEL });
        b.y = if v[1] == "0" { 0.5 } else { 0.9375 };
        let pos = drop_position(b);
        for i in 0..3 {
            if v[4 + i].parse::<f64>().ok() != Some(pos[i]) {
                return Err(format!("source drop position {l}"));
            }
        }
        let vx = v[7].parse::<f64>().map_err(|e| e.to_string())?;
        let vy = v[8].parse::<f64>().map_err(|e| e.to_string())?;
        let vz = v[9].parse::<f64>().map_err(|e| e.to_string())?;
        if !(-0.1..0.1).contains(&vx)
            || !(-0.1..0.1).contains(&vz)
            || vy != 0.2
            || v[10] != "10"
            || v[11] != "1"
        {
            return Err(format!("source drop distribution {l}"));
        }
        item_rows += 1;
    }
    if (count, drops, item_rows) != (214, 4, 64) {
        return Err(format!(
            "incomplete shape reference {count}/{drops}/{item_rows}"
        ));
    }
    Ok(format!(
        "source_partial_fall_rows={count}\nsource_partial_failed_placements={drops}\nsource_drop_position_distribution_cases={item_rows}\nsource_shape_mismatches=0\n"
    ))
}

#[cfg(test)]
#[test]
fn source_falling_shapes_if_supplied() {
    if let Ok(p) = std::env::var("XYO_FALL_SHAPES_REFERENCE") {
        println!("{}", verify_shapes(std::path::Path::new(&p)).unwrap());
    }
}

use crate::world::NativeId;

