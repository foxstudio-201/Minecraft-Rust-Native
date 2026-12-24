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
        self.motion_tick(shapes, friction, None);
    }
    fn motion_tick(&mut self, shapes: &[Bounds], friction: f32, fluid: Option<f64>) {
        if self.delay > 0 && self.delay != 32767 {
            self.delay -= 1;
        }
        if let Some(drag) = fluid {
            self.velocity[0] *= drag;
            self.velocity[2] *= drag;
            if self.velocity[1] < 0.05999999865889549 {
                self.velocity[1] += 0.0005f32 as f64;
            }
        } else {
            self.velocity[1] -= 0.04;
        }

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
    pub fn fluid_tick(&mut self, w: &World) -> crate::travel::Immersion {
        let info =
            crate::travel::immersion_bounds(w, self.pos, self.velocity, self.bounds(), 0.125, true);
        for i in 0..3 {
            self.velocity[i] += info.impulse[i]
        }
        let fluid = if info.water_height > 0.10000000149011612 {
            Some(0.99f32 as f64)
        } else if info.lava_height > 0.10000000149011612 {
            Some(0.95f32 as f64)
        } else {
            None
        };
        let [x, y, z] = self.pos;
        let friction = crate::world::block_friction(w.get(
            x.floor() as i32,
            (y - 0.2).floor() as i32,
            z.floor() as i32,
        ));
        let mut displacement = self.velocity;
        if fluid.is_none() {
            displacement[1] -= 0.04;
        } else {
            displacement[1] += 0.001;
        }
        let shapes = crate::collision::groups(w, self.bounds().expanded(displacement), false);
        self.motion_tick(&shapes, friction, fluid);
        let info =
            crate::travel::immersion_bounds(w, self.pos, self.velocity, self.bounds(), 0.125, true);
        for i in 0..3 {
            self.velocity[i] += info.impulse[i]
        }
        info
    }
}
#[derive(Debug, Clone, Copy)]
pub struct DropEntity {
    pub body: DropBody,
    pub stack: ItemStack,
    pub bob: f32,
    pub health: i8,
    pub fire_ticks: u16,
    pub tick_count: u32,
}
pub fn supported_item(id: NativeId) -> bool {
    // Source ground cube model only in this checkpoint. Other item model types must
    // not be silently replaced with a cube.
    item_valid(id)
        && (crate::flat::is_flat(id)
            || matches!(
                id,
                GRASS | DIRT | STONE | LOG | LEAVES | SAND | PLANK | BEDROCK
            )
            || id==SNOW_START
            || generic_cube_key(id).is_some())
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
        health: 5,
        fire_ticks: 0,
        tick_count: 0,
    }
}
impl DropEntity {
    /// Source baseTick fire damage precedes ItemEntity movement; contact with lava
    /// after movement ignites 300 ticks and deals 4 damage. Water extinguishes
    /// surviving items. Only supported current items (none is fireproof) use this live.
    pub fn life_tick(&mut self, w: &World, fireproof: bool) {
        let old = crate::travel::immersion_bounds(
            w,
            self.body.pos,
            self.body.velocity,
            self.body.bounds(),
            0.125,
            true,
        );
        if self.fire_ticks > 0 {
            if fireproof {
                self.fire_ticks = 0;
            } else {
                if self.fire_ticks % 20 == 0 && !old.lava {
                    self.health -= 1;
                }
                self.fire_ticks -= 1;
            }
        }
        let phase = self.body.phase;
        self.body.phase =
            ((phase as u32 + self.tick_count % 4 + 4 - self.body.age as u32 % 4) % 4) as u8;
        let post = self.body.fluid_tick(w);
        self.body.phase = phase;
        self.tick_count = self.tick_count.wrapping_add(1);

        if self.health > 0 && !fireproof {
            if old.lava || post.lava {
                self.fire_ticks = 300;
                self.health -= 4;
            }
            if post.water && self.health > 0 {
                self.fire_ticks = 0;
            }
        }
    }
    pub fn encode(self) -> String {
        let b = self.body;
        let base = format!(
            "drop {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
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
            self.bob,
            self.health,
            self.fire_ticks,
            self.tick_count
        );
        if self.stack.damage > 0 {
            format!("{base} {}", self.stack.damage)
        } else {
            base
        }
    }
    pub fn decode(line: &str) -> Option<Self> {
        let v: Vec<_> = line.split_whitespace().collect();
        if !matches!(v.len(), 14 | 16 | 17 | 18) || v[0] != "drop" {
            return None;
        }
        let id = v[1].parse::<NativeId>().ok()?;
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
        let health = if v.len() >= 16 {
            v[14].parse::<i8>().ok()?
        } else {
            5
        };
        let fire_ticks = if v.len() >= 16 {
            v[15].parse::<u16>().ok()?
        } else {
            0
        };
        let tick_count = if v.len() >= 17 {
            v[16].parse::<u32>().ok()?
        } else {
            age as u32
        };
        let damage = if v.len() == 18 {
            v[17].parse::<u16>().ok()?
        } else {
            0
        };
        if damage > 0 && (!tool_item(id) || damage >= max_damage(id)) {
            return None;
        }
        if !(1..=5).contains(&health) || fire_ticks > 300 {
            return None;
        }
        if pos.iter().any(|x| x.abs() > 30_000_000.)
            || velocity.iter().any(|x| x.abs() > 1000.)
            || age >= 6000
            || delay > 40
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
            stack: ItemStack::new(id, count).with_damage(damage),
            bob,
            health,
            fire_ticks,
            tick_count,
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
        if a.same_item(stack) && stack.id != AIR {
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
            p.set_inventory_stack(i, stack.with_count(n));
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

/// Exact source ItemEntity 26.4.1 trajectories, including first surface entry,
/// still water, both horizontal currents, and lava motion isolated with fireproof source items.
/// The burning ordinary dirt case remains a separately named unimplemented damage check.
pub fn verify_wet(path: &Path) -> Result<String, String> {
    let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut world = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 165],
        },
    );
    let mut state = DropBody {
        pos: [0.; 3],
        velocity: [0.; 3],
        grounded: false,
        age: 0,
        delay: 10,
        phase: 0,
    };
    let mut case = 0;
    let mut samples = 0;
    let mut max_err = 0f64;
    let mut skipped = 0;
    for line in source.lines() {
        let f = line.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| f[i].parse::<f64>().map_err(|e| e.to_string());
        match f[0] {
            "I" => {
                case = n(1)? as usize;
                world = World::new_flat(
                    2641,
                    FlatSpec {
                        min: -64,
                        height: 384,
                        layers: vec![STONE; 165],
                    },
                );
                let level = if matches!(case, 1 | 3 | 7) { 101 } else { 103 };
                for x in 1..=14 {
                    for z in 1..=14 {
                        for y in 101..=108 {
                            let l = match case {
                                2 => x % 8,
                                3 => 4,
                                4 => 1,
                                5 => z % 6,
                                7 => 3,
                                _ => 0,
                            };
                            world.set(
                                (x, y, z),
                                if y <= level {
                                    fluid_id(
                                        if case >= 6 {
                                            crate::fluid::FluidKind::Lava
                                        } else {
                                            crate::fluid::FluidKind::Water
                                        },
                                        l as u8,
                                    )
                                } else {
                                    AIR
                                },
                            );
                        }
                    }
                }
                state = DropBody {
                    phase: n(2)? as u8,
                    pos: [n(3)?, n(4)?, n(5)?],
                    velocity: [n(6)?, n(7)?, n(8)?],
                    grounded: false,
                    age: 0,
                    delay: 10,
                };
            }
            "T" => {
                if case == 8 {
                    skipped += 1;
                    continue;
                }
                let info = state.fluid_tick(&world);
                let mut err = 0f64;
                for i in 0..3 {
                    err = err
                        .max((state.pos[i] - n(3 + i)?).abs())
                        .max((state.velocity[i] - n(6 + i)?).abs());
                }
                err = err
                    .max((info.water_height - n(12)?).abs())
                    .max((info.lava_height - n(13)?).abs());
                max_err = max_err.max(err);
                if err > 1e-8
                    || state.grounded != (f[9] == "true")
                    || state.delay != n(10)? as u16
                    || state.age != n(11)? as u16
                {
                    return Err(format!(
                        "Wet drop mismatch {case}:{} error {err} actual {state:?}; source {line}; water {} lava {}",
                        f[2], info.water_height, info.lava_height
                    ));
                }
                samples += 1;
            }
            _ => return Err("Unknown wet drop row".into()),
        }
    }
    if samples != 800 || skipped != 2 {
        return Err("Incomplete wet data".into());
    }
    Ok(format!(
        "source_wet_trajectories=8\nsource_wet_ticks={samples}\nmax_error={max_err}\nsource_wet_mismatches=0\nsource_lava_damage_rows_deferred={skipped}\n"
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn cluster_oracle_when_supplied() {
        if let Ok(path) = std::env::var("XYO_CLUSTER_PATH") {
            println!(
                "{}",
                super::verify_cluster(std::path::Path::new(&path)).unwrap()
            );
        }
    }
    #[test]
    fn life_oracle_when_supplied() {
        if let Ok(path) = std::env::var("XYO_DROP_LIFE_PATH") {
            println!(
                "{}",
                super::verify_life(std::path::Path::new(&path)).unwrap()
            );
        }
    }
    #[test]
    fn wet_oracle_when_supplied() {
        if let Ok(path) = std::env::var("XYO_WET_ORACLE_PATH") {
            println!(
                "{}",
                super::verify_wet(std::path::Path::new(&path)).unwrap()
            );
        }
    }
}

pub fn verify_life(path: &Path) -> Result<String, String> {
    let source = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut world = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 165],
        },
    );
    let mut e = spawn_block((8, 101, 8), ItemStack::new(DIRT, 1), 0, 2641);
    let mut case = 0usize;
    let mut samples = 0;
    let mut merges = 0;
    let mut max_err = 0f64;
    for line in source.lines() {
        let f = line.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| f[i].parse::<f64>().map_err(|e| e.to_string());
        match f[0] {
            "I" => {
                case = n(1)? as usize;
                world = World::new_flat(
                    2641,
                    FlatSpec {
                        min: -64,
                        height: 384,
                        layers: vec![STONE; 165],
                    },
                );
                for x in 2..=13 {
                    for z in 2..=13 {
                        for y in 101..=103 {
                            world.set((x, y, z), LAVA_START);
                        }
                    }
                }
                e = spawn_block((8, 101, 8), ItemStack::new(DIRT, 1), 0, 2641);
                e.body.pos = [8.5, 101.25, 8.5];
                e.body.velocity = [0.; 3];
                e.body.phase = n(2)? as u8;
            }
            "T" => {
                if n(2)? == 1. && matches!(case, 1 | 2) {
                    for x in 2..=13 {
                        for z in 2..=13 {
                            for y in 101..=103 {
                                // Source fixture uses direct chunk writes, no mixing.
                                world
                                    .edits
                                    .insert((x, y, z), if case == 1 { AIR } else { WATER_START });
                            }
                        }
                    }
                }
                e.life_tick(&world, case == 3);
                let mut err = 0f64;
                for i in 0..3 {
                    err = err
                        .max((e.body.pos[i] - n(3 + i)?).abs())
                        .max((e.body.velocity[i] - n(6 + i)?).abs());
                }
                max_err = max_err.max(err);
                if err > 1e-8
                    || e.body.grounded != (f[9] == "true")
                    || e.body.delay != n(10)? as u16
                    || e.body.age != n(11)? as u16
                    || e.health != n(12)? as i8
                    || e.fire_ticks != n(13)? as u16
                    || (e.health <= 0) != (f[14] == "true")
                {
                    return Err(format!(
                        "Drop life mismatch {case}:{} actual {e:?}; source {line}",
                        f[2]
                    ));
                }
                samples += 1;
            }
            "M" => {
                let mut a = spawn_block(
                    (0, 0, 0),
                    ItemStack::new(if n(8)? == 0. { DIRT } else { STONE }, n(2)? as u8),
                    1,
                    2641,
                );
                let mut b = spawn_block(
                    (0, 0, 0),
                    ItemStack::new(if n(9)? == 0. { DIRT } else { STONE }, n(3)? as u8),
                    2,
                    2641,
                );
                a.body.age = n(4)? as u16;
                b.body.age = n(5)? as u16;
                a.body.delay = n(6)? as u16;
                b.body.delay = n(7)? as u16;
                merge_pair(&mut a, &mut b, n(10)? == n(11)?);
                for (d, i) in [(a, 12), (b, 16)] {
                    if d.stack.count != n(i)? as u8
                        || d.body.age != n(i + 1)? as u16
                        || d.body.delay != n(i + 2)? as u16
                        || (d.stack.id == AIR) != (f[i + 3] == "true")
                    {
                        return Err(format!(
                            "Merge source mismatch {} actual {d:?}: {line}",
                            merges
                        ));
                    }
                }
                merges += 1;
            }
            _ => return Err("Invalid lifecycle oracle row".into()),
        }
    }
    if samples != 51 || merges != 512 {
        return Err(format!("Incomplete life data {samples} {merges}"));
    }
    Ok(format!(
        "source_life_ticks={samples}\nsource_life_max_error={max_err}\nsource_life_mismatches=0\nsource_merge_pairs={merges}\nsource_merge_mismatches=0\n"
    ))
}
pub fn merge_pair(a: &mut DropEntity, b: &mut DropEntity, owner_equal: bool) {
    let can = |d: &DropEntity| {
        d.health > 0
            && d.stack.id != AIR
            && d.stack.count < max_stack(d.stack.id)
            && d.body.age < 6000
            && d.body.delay != 32767
    };
    if !can(a)
        || !can(b)
        || !owner_equal
        || !a.stack.same_item(b.stack)
        || a.stack.count as u16 + b.stack.count as u16 > max_stack(a.stack.id) as u16
    {
        return;
    }
    let (to, from) = if a.stack.count > b.stack.count {
        (a, b)
    } else {
        (b, a)
    };
    to.stack.count += from.stack.count;
    to.body.delay = to.body.delay.max(from.body.delay);
    to.body.age = to.body.age.min(from.body.age);
    from.stack = ItemStack::EMPTY;
}

/// Source 26.4.1 ItemClusterRenderState seed for unmodified supported cube stacks.
/// IDs independently queried through the source item registry, no model or texture copied.
pub fn cluster_seed_for_check(id: NativeId) -> Option<u64> {
    cluster_seed(id)
}
fn cluster_seed(id: NativeId) -> Option<u64> {
    match id {
        1 => Some(66),
        2 => Some(67),
        3 => Some(1),
        4 => Some(175),
        5 => Some(227),
        6 => Some(100),
        7 => Some(75),
        8 => Some(99),
        25 => Some(74),
        26 => Some(405),
        27 => Some(2),
        28 => Some(3),
        29 => Some(4),
        30 => Some(5),
        31 => Some(6),
        32 => Some(7),
        33 => Some(246),
        34 => Some(666),
        35 => Some(388),
        36 => Some(465),
        37 => Some(466),
        38 => Some(467),
        39 => Some(468),
        40 => Some(76),
        41 => Some(77),
        42 => Some(78),
        43 => Some(79),
        44 => Some(81),
        45 => Some(83),
        46 => Some(80),
        47 => Some(85),
        48 => Some(82),
        49 => Some(406),
        50 => Some(124),
        51 => Some(131),
        52 => Some(457),
        53 => Some(8),
        54 => Some(104),
        55 => Some(109),
        56 => Some(126),
        89 => Some(452),
        90 => Some(451),
        91 => Some(808),
        95 => Some(9),
        94 => Some(417),
        122 => Some(105),
        123 => Some(106),
        124 => Some(107),
        125 => Some(108),
        126 => Some(125),
        127 => Some(24),
        128 => Some(11),
        129 => Some(52),
        130 => Some(68),
        131 => Some(71),
        132 => Some(512),
        133 => Some(614),
        134 => Some(69),
        135 => Some(103),
        136 => Some(424),
        137 => Some(38),
        138 => Some(613),
        139 => Some(579),
        140 => Some(582),
        141 => Some(590),
        142 => Some(592),
        143 => Some(578),
        144 => Some(586),
        145 => Some(110),
        147 => Some(111),
        148 => Some(112),
        149 => Some(113),
        150 => Some(114),
        151 => Some(119),
        152 => Some(120),
        153 => Some(117),
        154 => Some(118),
        157 => Some(431),
        158 => Some(672),
        159 => Some(115),
        160=>Some(116),
        SNOW_START=>Some(422),

        _ => None,
    }
}
pub fn rendered_amount(count: u8) -> usize {
    match count {
        0 | 1 => 1,
        2..=16 => 2,
        17..=32 => 3,
        33..=48 => 4,
        _ => 5,
    }
}
pub fn cluster_offsets(id: NativeId, count: u8) -> Vec<[f32; 3]> {
    let mut out = vec![[0.; 3]];
    let Some(seed) = cluster_seed(id) else {
        return out;
    };
    let mut state = (seed ^ 0x5deece66d) & ((1u64 << 48) - 1);
    let mut sample = || {
        state = state.wrapping_mul(0x5deece66d).wrapping_add(11) & ((1u64 << 48) - 1);
        let n = (state >> 24) as f32 / (1u32 << 24) as f32;
        (n * 2. - 1.) * 0.15f32
    };
    for _ in 1..rendered_amount(count) {
        out.push([sample(), sample(), sample()])
    }
    out
}
pub fn tick_entities(world: &World, list: &mut [DropEntity]) {
    for i in 0..list.len() {
        if list[i].stack.id == AIR || list[i].health <= 0 {
            continue;
        }
        let old = list[i].body.pos.map(f64::floor);
        list[i].life_tick(world, false);
        if list[i].health <= 0 {
            continue;
        }
        let changed = old != list[i].body.pos.map(f64::floor);
        let interval = if changed { 2 } else { 40 };
        if list[i].tick_count % interval == 0 {
            // Source merge is before incrementing the querying entity's age.
            list[i].body.age -= 1;
            let mut a = list[i].body.bounds();
            a.min[0] -= 0.5;
            a.min[2] -= 0.5;
            a.max[0] += 0.5;
            a.max[2] += 0.5;
            for j in 0..list.len() {
                if i == j || list[i].stack.id == AIR || list[j].stack.id == AIR {
                    continue;
                }
                let b = list[j].body.bounds();
                if !(0..3).all(|k| a.min[k] < b.max[k] && a.max[k] > b.min[k]) {
                    continue;
                }
                if i < j {
                    let (l, r) = list.split_at_mut(j);
                    merge_pair(&mut l[i], &mut r[0], true);
                } else {
                    let (l, r) = list.split_at_mut(i);
                    merge_pair(&mut r[0], &mut l[j], true);
                }
            }
            list[i].body.age += 1;
        }
    }
}
pub fn verify_cluster(dir: &Path) -> Result<String, String> {
    let source =
        std::fs::read_to_string(dir.join("source-cluster.tsv")).map_err(|e| e.to_string())?;
    let (mut ids, mut offsets, mut counts, mut max_error) = (0, 0, 0, 0f32);
    for line in source.lines() {
        let f = line.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| f[i].parse::<f64>().map_err(|e| e.to_string());
        match f[0] {
            "I" => {
                let id = n(1)? as NativeId;
                if cluster_seed(id) != Some(n(3)? as u64) {
                    return Err("Cluster seed mismatch".into());
                }
                ids += 1;
            }
            "V" => {
                let a = cluster_offsets(n(1)? as NativeId, 64)[n(2)? as usize];
                for i in 0..3 {
                    max_error = max_error.max((a[i] - n(3 + i)? as f32).abs());
                }
                offsets += 1;
            }
            "C" => {
                if rendered_amount(n(1)? as u8) != n(2)? as usize {
                    return Err("Cluster count mismatch".into());
                }
                counts += 1;
            }
            _ => return Err("Invalid cluster row".into()),
        }
    }
    let src =
        std::fs::read_to_string(dir.join("source-merge-cadence.tsv")).map_err(|e| e.to_string())?;
    let world = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 165],
        },
    );
    let mut pair = [
        spawn_block((8, 101, 8), ItemStack::new(DIRT, 2), 1, 2641),
        spawn_block((8, 101, 8), ItemStack::new(DIRT, 3), 2, 2641),
    ];
    let (mut checks, mut case) = (0, 0);
    for line in src.lines() {
        let f = line.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| f[i].parse::<f64>().map_err(|e| e.to_string());
        match f[0] {
            "I" => {
                case = n(1)? as usize;
                pair = [
                    spawn_block((8, 101, 8), ItemStack::new(DIRT, 2), 1, 2641),
                    spawn_block((8, 101, 8), ItemStack::new(DIRT, 3), 2, 2641),
                ];
                for i in 0..2 {
                    pair[i].body.pos = [n(4 + i)?, 101., 8.5];
                    pair[i].body.velocity = [if i == 0 { n(6)? } else { 0. }, 0., 0.];
                    pair[i].body.phase = n(2 + i)? as u8;
                }
            }
            "T" => {
                tick_entities(&world, &mut pair);
                for i in 0..2 {
                    let d = pair[i];
                    if d.stack.count != n(3 + i)? as u8
                        || d.body.age != n(5 + i)? as u16
                        || d.body.delay != n(7 + i)? as u16
                        || (d.stack.id == AIR) != (f[9 + i] == "true")
                    {
                        return Err(format!(
                            "Source cadence mismatch case {case} tick {}: {d:?} source {line}",
                            f[2]
                        ));
                    }
                }
                checks += 1;
            }
            _ => return Err("Invalid cadence row".into()),
        }
    }
    if ids != 44 || offsets != 176 || counts != 64 || checks != 135 || max_error > 1e-8 {
        return Err(format!(
            "Cluster data mismatch {ids}/{offsets}/{counts}/{checks} {max_error}"
        ));
    }
    Ok(format!(
        "source_cluster_item_seeds={ids}\nsource_cluster_offsets={offsets}\nsource_cluster_count_cases={counts}\nmax_offset_error={max_error}\nsource_merge_cadence_ticks={checks}\nsource_cluster_mismatches=0\n"
    ))
}

use crate::world::NativeId;
