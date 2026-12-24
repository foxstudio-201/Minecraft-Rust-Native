// Source 26.4.1 ThrowableProjectile tick (subset: empty world, block collision, fully submerged water).
// No live integration yet; projectile entities, source launch randomness and partial fluid overlap pending.
#[derive(Clone, Copy, Debug)]
pub struct Snowball {
    pub pos: [f64; 3],
    pub velocity: [f64; 3],
    pub in_water: bool,
    pub removed: bool,
    pub age: u32,
}
impl Snowball {
    pub fn tick(
        &mut self,
        clip: impl FnOnce([f64; 3], [f64; 3]) -> Option<[f64; 3]>,
        water: impl FnOnce([f64; 3]) -> bool,
    ) {
        if self.removed {
            return;
        }
        self.velocity[1] -= 0.03f64;
        let drag = if self.in_water { 0.8f32 } else { 0.99f32 } as f64;
        for v in &mut self.velocity {
            *v *= drag
        }
        let end = std::array::from_fn(|i| self.pos[i] + self.velocity[i]);
        if let Some(hit) = clip(self.pos, end) {
            self.pos = hit;
            self.removed = true
        } else {
            self.pos = end
        }
        self.in_water = water(self.pos);
        self.age = self.age.saturating_add(1);
    }
}
#[test]
fn original_snowball_trajectory_if_supplied() {
    let Ok(path) = std::env::var("XYO_SNOWBALL_REFERENCE") else {
        return;
    };
    let data = std::fs::read_to_string(path).unwrap();
    let mut previous = None;
    let mut body = Snowball {
        pos: [0.; 3],
        velocity: [0.; 3],
        in_water: false,
        removed: false,
        age: 0,
    };
    let mut n = 0;
    let mut maximum = 0f64;
    for l in data.lines() {
        let v = l.split_whitespace().collect::<Vec<_>>();
        assert_eq!(v.len(), 10);
        let id = v[0].parse::<u8>().unwrap();
        let tick = v[1].parse::<u8>().unwrap();
        let pos = std::array::from_fn(|i| v[2 + i].parse::<f64>().unwrap());
        let velocity = std::array::from_fn(|i| v[5 + i].parse::<f64>().unwrap());
        let wet = v[8] == "true";
        let removed = v[9] == "true";
        if previous != Some(id) {
            assert_eq!(tick, 0);
            previous = Some(id);
            body = Snowball {
                pos,
                velocity,
                in_water: wet,
                removed,
                age: 0,
            };
        } else {
            body.tick(
                |a, b| {
                    let (axis, plane) = match id {
                        3 => (0, 5.),
                        4 => (1, 100.),
                        _ => return None,
                    };
                    let t = (plane - a[axis]) / (b[axis] - a[axis]);
                    ((0.0..=1.0).contains(&t))
                        .then(|| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t))
                },
                |_| id == 2,
            );
        }
        for (a, b) in body
            .pos
            .into_iter()
            .zip(pos)
            .chain(body.velocity.into_iter().zip(velocity))
        {
            maximum = maximum.max((a - b).abs());
            assert!((a - b).abs() < 1e-12, "{l}: {a} != {b}")
        }
        assert_eq!((body.in_water, body.removed), (wet, removed), "{l}");
        n += 1;
    }
    assert_eq!(n, 41);
    println!("source_snowball_trajectory_cases={n} max_error={maximum}");
}
fn mth_trig(x: f64, cos: bool) -> f32 {
    let offset = if cos { 16384. } else { 0. };
    let i = ((x.abs() * 10430.378350470453 + offset + 0.5) as u64 & 65535) as f64;
    let a = ((i * std::f64::consts::PI * 2. / 65536.).sin()) as f32;
    if x < 0. && !cos { -a } else { a }
}
struct Legacy {
    seed: u64,
}
impl Legacy {
    fn new(x: i64) -> Self {
        Self {
            seed: (x as u64 ^ 0x5deece66d) & ((1u64 << 48) - 1),
        }
    }
    fn next(&mut self, bits: u32) -> u64 {
        self.seed = (self.seed.wrapping_mul(0x5deece66d).wrapping_add(11)) & ((1 << 48) - 1);
        self.seed >> (48 - bits)
    }
    fn double(&mut self) -> f64 {
        ((self.next(26) << 27) | self.next(27)) as f64 / (1u64 << 53) as f64
    }
    fn triangle(&mut self) -> f64 {
        0.0172275 * (self.double() - self.double())
    }
}
pub fn source_launch(
    yaw_mc: f32,
    pitch_mc: f32,
    seed: i64,
    grounded: bool,
    movement: [f64; 3],
) -> [f64; 3] {
    let rad = 0.017453292f32;
    let yaw = (yaw_mc * rad) as f64;
    let pitch = (pitch_mc * rad) as f64;
    let cp = mth_trig(pitch, true);
    let mut dir = [
        (-mth_trig(yaw, false) * cp) as f64,
        (-mth_trig(pitch, false)) as f64,
        (mth_trig(yaw, true) * cp) as f64,
    ];
    let length = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    let mut r = Legacy::new(seed);
    for i in 0..3 {
        dir[i] = (dir[i] / length + r.triangle()) * 1.5;
        if i != 1 || !grounded {
            dir[i] += movement[i]
        }
    }
    dir
}
#[test]
fn source_snowball_launch_when_supplied() {
    let Ok(d) = std::env::var("XYO_SNOWBALL_LAUNCH_REFERENCE") else {
        return;
    };
    let d = std::path::PathBuf::from(d);
    let mut n = 0;
    let mut max = 0f64;
    for (name, movement) in [
        ("source-snowball-launch.tsv", [0.; 3]),
        ("source-snowball-launch-moving.tsv", [0.1, 0.2, -0.3]),
    ] {
        let txt = std::fs::read_to_string(d.join(name)).unwrap();
        for l in txt.lines() {
            let f = l.split_whitespace().collect::<Vec<_>>();
            let v = source_launch(
                f[0].parse().unwrap(),
                f[1].parse().unwrap(),
                f[3].parse().unwrap(),
                f[2] == "true",
                movement,
            );
            let pos_y = 101. + 1.62f32 as f64 - 0.1f32 as f64;
            assert_eq!(pos_y, f[5].parse::<f64>().unwrap());
            for i in 0..3 {
                let expected = f[i + 7].parse::<f64>().unwrap();
                max = max.max((v[i] - expected).abs());
                assert!((v[i] - expected).abs() < 1e-12, "{l}: {v:?}");
            }
            n += 1;
        }
    }
    assert_eq!(n, 180);
    println!("source_snowball_launch_cases={n} max_error={max}");
}

fn clip_box(a: [f64; 3], b: [f64; 3], lo: [f64; 3], hi: [f64; 3]) -> Option<f64> {
    let mut enter = 0f64;
    let mut exit = 1f64;
    for i in 0..3 {
        let d = b[i] - a[i];
        if d.abs() < 1e-12 {
            if a[i] < lo[i] || a[i] > hi[i] {
                return None;
            }
        } else {
            let p = (lo[i] - a[i]) / d;
            let q = (hi[i] - a[i]) / d;
            enter = enter.max(p.min(q));
            exit = exit.min(p.max(q));
            if enter > exit {
                return None;
            }
        }
    }
    Some(enter)
}
// Source ClipContext.COLLIDER: only shapes belonging to ray-traversed cells,
// not an expanded body box. Partial overlaps and inside-start cases still need separate oracle.
pub fn clip_world(w: &crate::world::World, a: [f64; 3], b: [f64; 3]) -> Option<[f64; 3]> {
    let lo: [i32; 3] = std::array::from_fn(|i| a[i].min(b[i]).floor() as i32);
    let hi: [i32; 3] = std::array::from_fn(|i| a[i].max(b[i]).floor() as i32);
    let mut best = 1.0000001f64;
    for x in lo[0]..=hi[0] {
        for y in lo[1]..=hi[1] {
            for z in lo[2]..=hi[2] {
                let o = [x as f64, y as f64, z as f64];
                if clip_box(a, b, o, std::array::from_fn(|i| o[i] + 1.)).is_none() {
                    continue;
                }
                for (l, h) in w.collision_boxes((x, y, z)).into_iter().flatten() {
                    if let Some(t) = clip_box(
                        a,
                        b,
                        std::array::from_fn(|i| o[i] + l[i] as f64),
                        std::array::from_fn(|i| o[i] + h[i] as f64),
                    ) {
                        if t < best {
                            best = t
                        }
                    }
                }
            }
        }
    }
    (best <= 1.).then(|| std::array::from_fn(|i| a[i] + (b[i] - a[i]) * best))
}
#[test]
fn source_snowball_shape_when_supplied() {
    use crate::world::*;
    let Ok(d) = std::env::var("XYO_SNOWBALL_LAUNCH_REFERENCE") else {
        return;
    };
    let txt =
        std::fs::read_to_string(std::path::PathBuf::from(d).join("source-snowball-shape.tsv"))
            .unwrap();
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let states = [
        STONE,
        SLAB_BOTTOM,
        SLAB_TOP,
        stair_id(0, false),
        FENCE,
        SNOW_START + 3,
        crystal_id(4, false),
    ];
    let at = (8, 101, 8);
    for x in -3..=3 {
        for y in -3..=3 {
            for z in -3..=3 {
                w.set((at.0 + x, at.1 + y, at.2 + z), AIR);
            }
        }
    }
    let mut n = 0;
    let mut max = 0f64;
    for l in txt.lines() {
        let f = l.split_whitespace().collect::<Vec<_>>();
        let state = states[f[0].parse::<usize>().unwrap()];
        w.set(at, state);
        let mut p = Snowball {
            pos: std::array::from_fn(|i| f[1 + i].parse().unwrap()),
            velocity: std::array::from_fn(|i| f[4 + i].parse().unwrap()),
            in_water: false,
            removed: false,
            age: 0,
        };
        p.tick(|a, b| clip_world(&w, a, b), |_| false);
        for i in 0..3 {
            let expected = f[7 + i].parse::<f64>().unwrap();
            max = max.max((p.pos[i] - expected).abs());
            assert!((p.pos[i] - expected).abs() < 1e-10, "{l}: {p:?}")
        }
        assert_eq!(p.removed, f[10] == "true", "{l}");
        n += 1;
    }
    assert_eq!(n, 126);
    println!("source_snowball_collision_cases={n} max_error={max}");
}
pub fn spawn_from_player(p: &crate::world::Player, seed: i64) -> Snowball {
    let actual = p.physical_position();
    let pos = [
        actual[0],
        actual[1] + p.pose.eye() as f64 - 0.1f32 as f64,
        actual[2],
    ];
    let v = source_launch(
        p.yaw + 180.,
        -p.pitch,
        seed,
        p.grounded,
        p.motion_velocity.unwrap_or([0.; 3]),
    );
    Snowball {
        pos,
        velocity: v,
        in_water: false,
        removed: false,
        age: 0,
    }
}
pub fn unique_seed() -> i64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static U: AtomicU64 = AtomicU64::new(8682522807148012);
    static T: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    let old = U
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |x| {
            Some(x.wrapping_mul(1181783497276652981))
        })
        .unwrap();
    (old.wrapping_mul(1181783497276652981)
        ^ T.get_or_init(std::time::Instant::now).elapsed().as_nanos() as u64) as i64
}
impl Snowball {
    pub fn tick_world(&mut self, w: &crate::world::World) {
        self.tick(|a, b| clip_world(w, a, b), |_| false);
        let pos = self.pos;
        let b = crate::collision::Bounds {
            min: [pos[0] - 0.125, pos[1], pos[2] - 0.125],
            max: [pos[0] + 0.125, pos[1] + 0.25, pos[2] + 0.125],
        };
        let f = crate::travel::immersion_bounds(w, pos, self.velocity, b, 0.2125f32 as f64, true);
        self.in_water = f.water_height > 0.;
        for i in 0..3 {
            self.velocity[i] += f.impulse[i]
        }
    }
    pub fn encode(&self) -> String {
        format!(
            "snowball {} {} {} {} {} {} {} {}",
            self.pos[0],
            self.pos[1],
            self.pos[2],
            self.velocity[0],
            self.velocity[1],
            self.velocity[2],
            self.in_water,
            self.age
        )
    }
    pub fn decode(row: &str) -> Option<Self> {
        let f = row.split_whitespace().collect::<Vec<_>>();
        if f.len() != 9 || f[0] != "snowball" {
            return None;
        }
        let mut pos = [0.; 3];
        let mut velocity = [0.; 3];
        for i in 0..3 {
            pos[i] = f[1 + i].parse::<f64>().ok()?;
            velocity[i] = f[4 + i].parse::<f64>().ok()?;
        }
        if pos.iter().any(|x| !x.is_finite() || x.abs() > 30_000_001.)
            || velocity.iter().any(|x| !x.is_finite() || x.abs() > 100.)
        {
            return None;
        }
        Some(Self {
            pos,
            velocity,
            in_water: f[7].parse().ok()?,
            removed: false,
            age: f[8].parse().ok()?,
        })
    }
}
#[test]
fn actual_snowball_use_save_and_impact() {
    use crate::world::*;
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let mut p = w.spawn();
    p.x = 0.5;
    p.y = 1.;
    p.z = 0.5;
    p.yaw = 90.;
    p.pitch = 0.;
    p.motion_position = None;
    p.motion_velocity = None;
    p.selected = 0;
    p.set_inventory_stack(27, ItemStack::new(SNOWBALL, 2));
    for y in 1..=4 {
        for z in -2..=2 {
            w.set((5, y, z), STONE);
        }
    }
    assert!(w.interact_item(&mut p, true));
    assert_eq!(p.hotbar_counts[0], 1);
    assert_eq!(w.snowballs.len(), 1);
    w.tick_snowballs();
    assert_eq!(w.snowballs[0].age, 1);
    let folder = std::env::temp_dir();
    let path = folder.join(format!("xyo-native-snowball-{}.xyo", std::process::id()));
    w.save(&path, &p).unwrap();
    let (mut reopened, p2) = World::restore(&path).unwrap();
    assert_eq!(p2.hotbar_counts[0], 1);
    assert_eq!(reopened.snowballs[0].encode(), w.snowballs[0].encode());
    for _ in 0..10 {
        reopened.tick_snowballs();
    }
    assert!(reopened.snowballs.is_empty());
    assert_eq!(reopened.get(5, 2, 0), STONE);
    std::fs::remove_file(path).unwrap();
    println!(
        "actual_snowball_rightclick_consume=true active_projectile_save_reopen=true wall_hit_remove=true"
    );
}
impl Snowball {
    pub fn visible(&self, d2: f64) -> bool {
        !(self.age < 2 && d2 < 12.25) && d2 < 4096.
    }
    pub fn light_probe(&self) -> crate::world::Pos {
        (
            self.pos[0].floor() as i32,
            (self.pos[1] + 0.2125f32 as f64).floor() as i32,
            self.pos[2].floor() as i32,
        )
    }
}
#[test]
fn source_snowball_render_when_supplied() {
    let Ok(d) = std::env::var("XYO_SNOWBALL_LAUNCH_REFERENCE") else {
        return;
    };
    let txt =
        std::fs::read_to_string(std::path::PathBuf::from(d).join("source-snowball-render.tsv"))
            .unwrap();
    let mut n = 0;
    let mut b = Snowball {
        pos: [8.5, 110.9, 8.5],
        velocity: [0.; 3],
        in_water: false,
        removed: false,
        age: 0,
    };
    assert_eq!(b.light_probe(), (8, 111, 8));
    for l in txt.lines() {
        let f = l.split_whitespace().collect::<Vec<_>>();
        if f[0] == "dimensions" {
            assert_eq!(
                (
                    f[1].parse::<f64>().unwrap(),
                    f[2].parse::<f64>().unwrap(),
                    f[3].parse::<f64>().unwrap(),
                    f[5].parse::<f64>().unwrap()
                ),
                (0.25, 0.25, 0.2125f32 as f64, 0.2125f32 as f64)
            );
            continue;
        }
        b.age = f[1].parse().unwrap();
        assert_eq!(b.visible(f[2].parse().unwrap()), f[3] == "true", "{l}");
        n += 1;
    }
    assert_eq!(n, 32);
    println!("source_snowball_render_cull_cases={n} probe_y_exact=true");
}
#[test]
fn source_snowball_current_when_supplied() {
    use crate::world::*;
    let Ok(d) = std::env::var("XYO_SNOWBALL_LAUNCH_REFERENCE") else {
        return;
    };
    let txt = std::fs::read_to_string(std::path::PathBuf::from(d).join("source-snowball-flow.tsv"))
        .unwrap();
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 65],
        },
    );
    let mut prev = None;
    let mut prev_g = None;
    let mut n = 0;
    let mut max = 0f64;
    let mut p = Snowball {
        pos: [0.; 3],
        velocity: [0.; 3],
        in_water: false,
        removed: false,
        age: 0,
    };
    for l in txt.lines() {
        let f = l.split_whitespace().collect::<Vec<_>>();
        let g = f[0].parse::<u8>().unwrap();
        let k = f[1].parse::<u8>().unwrap();
        let t = f[2].parse::<u8>().unwrap();
        let pos = std::array::from_fn(|i| f[3 + i].parse::<f64>().unwrap());
        let velocity = std::array::from_fn(|i| f[6 + i].parse::<f64>().unwrap());
        let water = f[9] == "true";
        let removed = f[10] == "true";
        if prev_g != Some(g) {
            prev_g = Some(g);
            for x in 0..=12 {
                for z in 0..=12 {
                    for y in 100..=105 {
                        let b = if y == 100 {
                            STONE
                        } else if y == 101 {
                            WATER_START
                                + if g == 1 {
                                    8
                                } else {
                                    (x - 3i32).clamp(0, 7) as NativeId
                                }
                        } else if g == 2 && y == 102 {
                            WATER_START
                        } else {
                            AIR
                        };
                        w.set((x, y, z), b);
                    }
                }
            }
        }
        if prev != Some((g, k)) {
            prev = Some((g, k));
            assert_eq!(t, 0);
            p = Snowball {
                pos,
                velocity,
                in_water: water,
                removed,
                age: 0,
            };
        } else {
            p.tick_world(&w);
        }
        for i in 0..3 {
            max = max
                .max((p.pos[i] - pos[i]).abs())
                .max((p.velocity[i] - velocity[i]).abs());
            assert!(
                (p.pos[i] - pos[i]).abs() < 1e-10 && (p.velocity[i] - velocity[i]).abs() < 1e-10,
                "{l}: {p:?}"
            )
        }
        assert_eq!((p.in_water, p.removed), (water, removed), "{l}");
        n += 1;
    }
    assert!(n > 40);
    println!("source_snowball_flow_cases={n} max_error={max}");
}
