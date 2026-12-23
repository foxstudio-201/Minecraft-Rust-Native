use crate::{
    collision::{Bounds, sweep},
    world::*,
};
use std::path::Path;
#[derive(Debug, Clone, Copy)]
pub struct DropBody {
    pub pos: [f64; 3],
    pub velocity: [f64; 3],
    pub grounded: bool,
    pub age: u16,
    pub delay: u16,
    pub phase: u8,
}
impl DropBody {
    pub fn bounds(self) -> Bounds {
        let [x, y, z] = self.pos;
        Bounds {
            min: [x - 0.125, y, z - 0.125],
            max: [x + 0.125, y + 0.25, z + 0.125],
        }
    }
    // Exact dry full-block source fixture; liquids and arbitrary block interactions are not enabled here.
    pub fn dry_tick(&mut self, shapes: &[Bounds], friction: f32) {
        if self.delay > 0 && self.delay != 32767 {
            self.delay -= 1;
        }
        self.velocity[1] -= 0.04;
        let age = self.age + 1;
        if !self.grounded
            || self.velocity[0] * self.velocity[0] + self.velocity[2] * self.velocity[2]
                > 9.999999747378752e-6
            || (age + self.phase as u16) % 4 == 0
        {
            let requested = self.velocity;
            let mut moved = sweep(self.bounds(), requested, shapes);
            // Source shape collision skips the floor for horizontal sweeps when the
            // item bottom is at/above its top, even for sub-epsilon requested drift.
            let bottom = self.pos[1] + moved[1];
            if shapes.iter().all(|b| b.max[1] <= bottom + 1e-12) {
                moved[0] = requested[0];
                moved[2] = requested[2];
            }
            let len2 = |v: [f64; 3]| v.iter().map(|x| x * x).sum::<f64>();
            if len2(moved) > 1e-7 || len2(requested) - len2(moved) < 1e-7 {
                for i in 0..3 {
                    self.pos[i] += moved[i];
                }
            }
            self.grounded = requested[1] < 0. && moved[1] != requested[1];
            for i in 0..3 {
                if requested[i] != moved[i] {
                    self.velocity[i] = 0.;
                }
            }
            let horizontal = if self.grounded {
                0.98f32 * friction
            } else {
                0.98f32
            };
            self.velocity[0] *= horizontal as f64;
            self.velocity[2] *= horizontal as f64;
            self.velocity[1] *= 0.98f32 as f64;
            if self.grounded && self.velocity[1] < 0. {
                self.velocity[1] *= -0.5;
            }
        }
        self.age = age;
    }
}
#[derive(Debug, Clone, Copy)]
pub struct DropEntity {
    pub body: DropBody,
    pub stack: ItemStack,
    pub bob: f32,
}
pub fn supported_item(id: u8) -> bool {
    // Source ground cube model only in this checkpoint. Other item model types must
    // not be silently replaced with a cube.
    matches!(
        id,
        GRASS | DIRT | STONE | LOG | LEAVES | SAND | PLANK | BEDROCK
    ) || generic_cube_key(id).is_some()
}
pub fn spawn_block(pos: Pos, stack: ItemStack, sequence: u64, seed: u64) -> DropEntity {
    // Block.popResource position and ItemEntity constructor velocity distributions.
    // Native RNG stream is isolated; Java's world-wide RNG sequence is not yet reproduced.
    let mut random = seed ^ sequence.wrapping_mul(0x9e3779b97f4a7c15);
    let mut next = || {
        random = random.wrapping_add(0x9e3779b97f4a7c15);
        let mut x = random;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
        ((x ^ (x >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    };
    let [x, y, z] = [
        pos.0 as f64 + 0.25 + next() * 0.5,
        pos.1 as f64 + 0.125 + next() * 0.5,
        pos.2 as f64 + 0.25 + next() * 0.5,
    ];
    DropEntity {
        body: DropBody {
            pos: [x, y, z],
            velocity: [next() * 0.2 - 0.1, 0.2, next() * 0.2 - 0.1],
            grounded: false,
            age: 0,
            delay: 10,
            phase: (sequence % 4) as u8,
        },
        stack,
        bob: next() as f32 * std::f32::consts::TAU,
    }
}
impl DropEntity {
    pub fn encode(self) -> String {
        let b = self.body;
        format!(
            "drop {} {} {} {} {} {} {} {} {} {} {} {} {}",
            self.stack.id,
            self.stack.count,
            b.pos[0],
            b.pos[1],
            b.pos[2],
            b.velocity[0],
            b.velocity[1],
            b.velocity[2],
            b.grounded,
            b.age,
            b.delay,
            b.phase,
            self.bob
        )
    }
    pub fn decode(line: &str) -> Option<Self> {
        let v: Vec<_> = line.split_whitespace().collect();
        if v.len() != 14 || v[0] != "drop" {
            return None;
        }
        let id = v[1].parse::<u8>().ok()?;
        let count = v[2].parse::<u8>().ok()?;
        if !supported_item(id) || count == 0 || count > max_stack(id) {
            return None;
        }
        let n = |i: usize| v[i].parse::<f64>().ok().filter(|x| x.is_finite());
        let pos = [n(3)?, n(4)?, n(5)?];
        let velocity = [n(6)?, n(7)?, n(8)?];
        let grounded = v[9].parse().ok()?;
        let age = v[10].parse().ok()?;
        let delay = v[11].parse().ok()?;
        let phase = v[12].parse().ok()?;
        let bob = v[13].parse::<f32>().ok()?;
        if pos.iter().any(|x| x.abs() > 30_000_000.)
            || velocity.iter().any(|x| x.abs() > 1000.)
            || age >= 6000
            || delay > 10
            || phase > 3
            || !bob.is_finite()
        {
            return None;
        }
        Some(Self {
            body: DropBody {
                pos,
                velocity,
                grounded,
                age,
                delay,
                phase,
            },
            stack: ItemStack::new(id, count),
            bob,
        })
    }
}
pub fn try_pickup(body: DropBody, p: &mut Player, stack: ItemStack) -> ItemStack {
    if body.delay != 0 || p.health <= 0. {
        return stack;
    }
    let [x, y, z] = p.physical_position();
    let mut a = Bounds::player_pose(x, y, z, p.pose);
    for (i, f) in [1., 0.5, 1.].into_iter().enumerate() {
        a.min[i] -= f;
        a.max[i] += f;
    }
    let b = body.bounds();
    if (0..3).all(|i| a.min[i] < b.max[i] && a.max[i] > b.min[i]) {
        insert_stack(p, stack)
    } else {
        stack
    }
}
pub fn insert_stack(p: &mut Player, mut stack: ItemStack) -> ItemStack {
    // Source Inventory#getSlotWithRemainingSpace: selected, compatible offhand, then inventory order.
    for i in std::iter::once(27 + p.selected)
        .chain(std::iter::once(36))
        .chain(27..36)
        .chain(0..27)
    {
        let mut a = p.inventory_stack(i);
        if a.id == stack.id && stack.id != AIR {
            let n = (max_stack(a.id) - a.count).min(stack.count);
            a.count += n;
            stack.count -= n;
            p.set_inventory_stack(i, a);
            if stack.count == 0 {
                return ItemStack::EMPTY;
            }
        }
    }
    for i in (27..36).chain(0..27) {
        if p.inventory_stack(i).id == AIR {
            let n = max_stack(stack.id).min(stack.count);
            p.set_inventory_stack(i, ItemStack::new(stack.id, n));
            stack.count -= n;
            if stack.count == 0 {
                return ItemStack::EMPTY;
            }
        }
    }
    stack
}
pub fn verify(path: &Path) -> Result<String, String> {
    let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let ids = [AIR, DIRT, APPLE, BUCKET, WATER_BUCKET];
    let mut p = World::new(2641).spawn();
    let mut state = DropBody {
        pos: [0.; 3],
        velocity: [0.; 3],
        grounded: false,
        age: 0,
        delay: 10,
        phase: 0,
    };
    let mut plane = 0usize;
    let mut cases = 0;
    let mut ticks = 0;
    let mut pickup = 0;
    let mut diff = 0f64;
    let shapes = [Bounds {
        min: [1., 100., 1.],
        max: [15., 101., 15.],
    }];
    for line in source.lines() {
        let f: Vec<_> = line.split('\t').collect();
        let n = |i: usize| {
            f.get(i)
                .ok_or("missing row")?
                .parse::<f64>()
                .map_err(|_| "number")
        };
        let ix = |i| n(i).map(|x| x as usize);
        match f[0] {
            "H" => {
                if n(1)? != 0.25 || n(2)? != 0.25 {
                    return Err("Item bounds mismatch".into());
                }
            }
            "I" => {
                plane = ix(1)?;
                state = DropBody {
                    phase: ix(2)? as u8,
                    pos: [n(3)?, n(4)?, n(5)?],
                    velocity: [n(6)?, n(7)?, n(8)?],
                    grounded: false,
                    age: 0,
                    delay: 10,
                };
                cases += 1;
            }
            "T" => {
                state.dry_tick(&shapes, if plane >= 4 { 0.989f32 } else { 0.6f32 });
                let mut d = 0f64;
                for i in 0..3 {
                    d = d
                        .max((state.pos[i] - n(3 + i)?).abs())
                        .max((state.velocity[i] - n(6 + i)?).abs());
                }
                diff = diff.max(d);
                if d > 1e-9
                    || state.grounded != (f[9] == "true")
                    || state.delay as usize != ix(10)?
                    || state.age as usize != ix(11)?
                {
                    return Err(format!(
                        "Drop mismatch {plane}:{} {d} {state:?} source {line}",
                        ix(2)?
                    ));
                }
                ticks += 1;
            }
            "P" => {
                p.selected = ix(1)?;
                let decode = |f: &str| -> Result<ItemStack, String> {
                    let (i, c) = f.split_once(':').ok_or("slot")?;
                    Ok(ItemStack::new(
                        ids[i.parse::<usize>().map_err(|_| "id")?],
                        c.parse().map_err(|_| "count")?,
                    ))
                };
                for i in 0..37 {
                    p.set_inventory_stack(i, decode(f[4 + i])?);
                }
                let rem = insert_stack(&mut p, ItemStack::new(ids[ix(2)?], ix(3)? as u8));
                for i in 0..37 {
                    if p.inventory_stack(i) != decode(f[41 + i])? {
                        return Err(format!(
                            "Pickup mismatch {pickup} slot {i} actual {:?} expected {}",
                            p.inventory_stack(i),
                            f[41 + i]
                        ));
                    }
                }
                if rem != ItemStack::new(ids[ix(78)?], ix(79)? as u8) {
                    return Err(format!("Pickup remainder mismatch {pickup}"));
                }
                pickup += 1;
            }
            _ => return Err("Invalid drop oracle row".into()),
        }
    }
    if cases != 8 || ticks != 960 || pickup != 512 {
        return Err("Incomplete drop oracle".into());
    }
    Ok(format!(
        "source_item_entity_dry_trajectories={cases}\nsource_item_entity_ticks={ticks}\nsource_inventory_add_cases={pickup}\nsource_inventory_slots_compared={}\nsource_drop_mismatches=0\nmax_position_velocity_error={diff}\nlive_world_drops=false\nwet_physics=false\n",
        pickup * 37
    ))
}
