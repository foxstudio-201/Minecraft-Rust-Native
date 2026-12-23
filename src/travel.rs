//! Unmodified standing/sprinting player travel in air, original gravity and drag per tick.
//! Fluid travel, effects, hunger and full client input/state transitions remain separate work.
use crate::world::*;
use std::path::Path;
#[derive(Debug, Clone, Copy)]
pub struct Travel {
    pub pos: [f64; 3],
    pub velocity: [f64; 3],
    pub grounded: bool,
}
fn trig(yaw: f32) -> (f64, f64) {
    let a = (yaw * 0.017453292f32) as f64;
    let t = a.abs() * 10430.378350470453;
    let sin = |i: u32| -> f64 {
        (match i & 65535 {
            0 | 32768 => 0f32,
            16384 => 1.,
            49152 => -1.,
            i => (i as f64 / 10430.378350470453).sin() as f32,
        }) as f64
    };
    (
        sin((t + 0.5) as u32) * if a < 0. { -1. } else { 1. },
        sin((t + 16384. + 0.5) as u32),
    )
}
fn modified(v: f32) -> f32 {
    (1. - (1. - v) * 1.).clamp(0., 1.)
}
fn add_input(input: [f64; 2], speed: f32, yaw: f32) -> [f64; 2] {
    let l = input[0] * input[0] + input[1] * input[1];
    if l < 1e-7 {
        return [0.; 2];
    }
    let input = if l > 1. {
        let t = l.sqrt();
        [input[0] / t, input[1] / t]
    } else {
        input
    };
    let x = input[0] * speed as f64;
    let z = input[1] * speed as f64;
    let (s, c) = trig(yaw);
    [x * c - z * s, z * c + x * s]
}
pub fn step(
    w: &World,
    state: &mut Travel,
    yaw: f32,
    input: [f64; 2],
    sprint: bool,
    jump: bool,
    authoritative: bool,
) {
    let speed = if sprint { 0.13000001f32 } else { 0.1f32 };
    if jump && state.grounded {
        ground_jump(state, yaw, sprint);
    }
    let friction = if state.grounded {
        let p = state.pos;
        let b = w.get(
            p[0].floor() as i32,
            (p[1] - 0.500001f32 as f64).floor() as i32,
            p[2].floor() as i32,
        );
        modified(if b == BLUE_ICE { 0.989f32 } else { 0.6f32 })
    } else {
        1.
    };
    let accel = if state.grounded {
        if friction as f64 > 0.6 {
            speed * (0.21600002f32 / (friction * friction * friction))
        } else {
            speed
        }
    } else {
        if sprint { 0.025999999f32 } else { 0.02f32 }
    };
    let a = add_input(input, accel, yaw);
    state.velocity[0] += a[0];
    state.velocity[2] += a[1];
    move_entity(w, state, authoritative);
    let horizontal = (friction * modified(0.91f32)) as f64;
    state.velocity[0] *= horizontal;
    state.velocity[1] = (state.velocity[1] - 0.08) * modified(0.98f32) as f64;
    state.velocity[2] *= horizontal;
}
fn move_entity(w: &World, state: &mut Travel, authoritative: bool) -> bool {
    let d = state.velocity;
    let moved = crate::collision::resolve(
        w,
        crate::collision::Bounds::player(state.pos[0], state.pos[1], state.pos[2]),
        d,
        state.grounded,
        0.6,
    );
    let len2 = |v: [f64; 3]| v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    let len = len2(moved);
    if len > 1e-7 || len2(d) - len < 1e-7 {
        for i in 0..3 {
            state.pos[i] += moved[i];
        }
    }
    if d[1] != 0. || authoritative {
        state.grounded = d[1] < 0. && d[1] != moved[1];
    }
    let horizontal_collision = (d[0] - moved[0]).abs() >= 0.000009999999747378752
        || (d[2] - moved[2]).abs() >= 0.000009999999747378752;
    if (d[0] - moved[0]).abs() >= 0.000009999999747378752 {
        state.velocity[0] = -d[0] * 0.;
    }
    if (d[2] - moved[2]).abs() >= 0.000009999999747378752 {
        state.velocity[2] = -d[2] * 0.;
    }
    if d[1] != moved[1] {
        state.velocity[1] = 0.;
    }
    horizontal_collision
}
fn ground_jump(state: &mut Travel, yaw: f32, sprint: bool) {
    state.velocity[1] = state.velocity[1].max(0.42f32 as f64);
    if sprint {
        let (s, c) = trig(yaw);
        state.velocity[0] += -s * 0.2;
        state.velocity[2] += c * 0.2;
    }
}
/// EntityFluidInteraction's 26.4.1 source body/eye contact and current impulse for pure water/lava and oak slabs.
#[derive(Default, Debug, Clone, Copy)]
pub struct Immersion {
    pub water: bool,
    pub lava: bool,
    pub eye_water: bool,
    pub eye_lava: bool,
    pub water_height: f64,
    pub lava_height: f64,
    pub impulse: [f64; 3],
}
fn motion_cell(b: u8) -> crate::fluid::Cell {
    use crate::fluid::Cell;
    if let Some((k, l)) = contained_fluid(b) {
        Cell::Fluid(k, l)
    } else if b == AIR || plant(b) {
        Cell::Air
    } else {
        Cell::Solid
    }
}
fn flow(w: &World, x: i32, y: i32, z: i32) -> [f64; 3] {
    let mut cells = [crate::fluid::Cell::Air; 27];
    let mut shapes = [0u8; 27];
    let mut i = 0;
    for dy in -1..=1 {
        for dz in -1..=1 {
            for dx in -1..=1 {
                let b = w.get(x + dx, y + dy, z + dz);
                cells[i] = motion_cell(b);
                shapes[i] = slab_shape(b);
                i += 1;
            }
        }
    }
    crate::fluid::flow_vector_shaped(cells, shapes)
}
pub fn immersion(w: &World, pos: [f64; 3], velocity: [f64; 3]) -> Immersion {
    use crate::fluid::FluidKind;
    let b = crate::collision::Bounds::player(pos[0], pos[1], pos[2]);
    let min = b.min.map(|v| (v + 0.001).floor() as i32);
    let max = b.max.map(|v| (v - 0.001).ceil() as i32 - 1);
    let mut h = [0f64; 2];
    let mut eye = [false; 2];
    let mut seen = [false; 2];
    let mut sum = [[0f64; 3]; 2];
    let mut count = [0u32; 2];
    let eye_y = pos[1] + 1.62f32 as f64;
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let b = w.get(x, y, z);
                let Some((k, l)) = contained_fluid(b) else {
                    continue;
                };
                let i = if k == FluidKind::Water { 0 } else { 1 };
                let above = w.get(x, y + 1, z);
                let raw = if contained_fluid(above).is_some_and(|(ak, _)| ak == k) {
                    1.
                } else {
                    crate::fluid::own_height(l) as f64
                };
                let surface = y as f64 + raw;
                if surface < pos[1] + 0.001 {
                    continue;
                }
                seen[i] = true;
                h[i] = h[i].max(surface - pos[1]);
                if x == pos[0].floor() as i32 && z == pos[2].floor() as i32 && eye_y >= y as f64 {
                    let camera_height = if l == 0
                        && (slab_shape(above) == 1
                            || slab_shape(above) == 0
                                && above != AIR
                                && contained_fluid(above).is_none()
                                && !plant(above))
                    {
                        1.
                    } else {
                        raw
                    };
                    if eye_y <= y as f64 + camera_height {
                        eye[i] = true;
                    }
                }
                let current = flow(w, x, y, z);
                for j in 0..3 {
                    sum[i][j] += current[j] * if h[i] < 0.4 { h[i] } else { 1. };
                }
                count[i] += 1;
            }
        }
    }
    let mut impulse = [0.; 3];
    let len2 = |v: [f64; 3]| v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    for i in 0..2 {
        if count[i] > 0 && len2(sum[i]) >= 0.000009999999747378752 {
            let scale = if i == 0 { 0.014 } else { 0.0023333333333333335 };
            for j in 0..3 {
                impulse[j] += sum[i][j] * (1. / count[i] as f64) * scale;
            }
        }
    }
    let hvx = velocity[0] + impulse[0];
    let hvz = velocity[2] + impulse[2];
    let len = len2(impulse).sqrt();
    if hvx * hvx + hvz * hvz < 9e-6 && len > 0.000009999999747378752 && len < 0.0045000000000000005
    {
        impulse = impulse.map(|x| x / len * 0.0045000000000000005);
    }
    Immersion {
        water: seen[0],
        lava: seen[1],
        eye_water: eye[0],
        eye_lava: eye[1],
        water_height: h[0],
        lava_height: h[1],
        impulse,
    }
}
fn falling_adjust(y: f64, falling: bool, sprint: bool) -> f64 {
    if sprint {
        return y;
    }
    if falling && (y - 0.005).abs() >= 0.003 && (y - 0.08 / 16.).abs() < 0.003 {
        -0.003
    } else {
        y - 0.08 / 16.
    }
}
/// Source standing fluid travel, no potion/armour enchantment or swimming pose modifiers.
pub fn fluid_or_air(
    w: &World,
    state: &mut Travel,
    yaw: f32,
    input: [f64; 2],
    sprint: bool,
    jump: bool,
    ground_fire: bool,
    authoritative: bool,
) -> Immersion {
    let wet = immersion(w, state.pos, state.velocity);
    for i in 0..3 {
        state.velocity[i] += wet.impulse[i];
    }
    let threshold = if state.grounded { 0.4 } else { 0. };
    let liquid_jump = jump && (wet.water_height > threshold || wet.lava_height > threshold);
    if liquid_jump {
        state.velocity[1] += 0.04f32 as f64;
    } else if ground_fire && state.grounded && (wet.water || wet.lava) {
        ground_jump(state, yaw, sprint);
    }
    if !wet.water && !wet.lava {
        step(w, state, yaw, input, sprint, ground_fire, authoritative);
        return wet;
    }
    let falling = state.velocity[1] <= 0.;
    let before = state.pos[1];
    let a = add_input(input, 0.02f32, yaw);
    state.velocity[0] += a[0];
    state.velocity[2] += a[1];
    let horizontal = move_entity(w, state, authoritative);
    if wet.water {
        let drag = if sprint { 0.9f32 } else { 0.8f32 };
        state.velocity[0] *= drag as f64;
        state.velocity[2] *= drag as f64;
        state.velocity[1] *= 0.8f32 as f64;
        state.velocity[1] = falling_adjust(state.velocity[1], falling, sprint);
    } else {
        state.velocity[0] *= 0.5;
        state.velocity[2] *= 0.5;
        if wet.lava_height > 0.4 {
            state.velocity[1] *= 0.5;
        } else {
            state.velocity[1] *= 0.8f32 as f64;
            state.velocity[1] = falling_adjust(state.velocity[1], falling, sprint);
        }
        state.velocity[1] -= 0.08 / 4.;
    }
    if jump && horizontal {
        let v = state.velocity;
        let test_pos = [
            state.pos[0] + v[0],
            state.pos[1] + v[1] + 0.6f32 as f64 - state.pos[1] + before,
            state.pos[2] + v[2],
        ];
        if crate::collision::body_free(w, test_pos) {
            state.velocity[1] = 0.3f32 as f64;
        }
    }
    wet
}
pub fn verify_fluid_travel(path: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut cases, mut ticks, mut errors, mut max_error, mut sprint) = (0, 0, 0, 0f64, false);
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![AIR],
        },
    );
    let mut state = Travel {
        pos: [0.; 3],
        velocity: [0.; 3],
        grounded: false,
    };
    for l in text.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<f64>().map_err(|e| e.to_string());
        if p[0] == "C" {
            let k = n(1)? as usize;
            sprint = p[2] == "true";
            w.edits.clear();
            for x in -12..=12 {
                for z in -12..=12 {
                    for y in 100..=104 {
                        let b = if y == 100 {
                            STONE
                        } else if y <= if k == 3 || k == 7 { 101 } else { 103 } {
                            let level = if k == 3 {
                                4
                            } else if k == 4 {
                                ((x + 12) % 8) as u8
                            } else {
                                0
                            };
                            if k >= 6 {
                                LAVA_START + level
                            } else {
                                WATER_START + level
                            }
                        } else {
                            AIR
                        };
                        if b != AIR {
                            w.edits.insert((x, y, z), b);
                        }
                    }
                }
            }
            state = Travel {
                pos: [0.5, 101., 0.5],
                velocity: [0., -0.08 * 0.98f32 as f64, 0.],
                grounded: true,
            };
            cases += 1;
        } else if p[0] == "T" {
            let jump = p[3] == "true";
            fluid_or_air(&w, &mut state, 180., [0., n(2)?], sprint, jump, jump, false);
            for i in 0..6 {
                let got = if i < 3 {
                    state.pos[i]
                } else {
                    state.velocity[i - 3]
                };
                let want = n(i + 4)?;
                let e = (got - want).abs();
                max_error = max_error.max(e);
                if e > 1e-9 {
                    errors += 1;
                    if errors <= 10 {
                        eprintln!(
                            "fluid travel case {} tick {} field {i}: {got} != {want}",
                            cases - 1,
                            p[1]
                        );
                    }
                }
            }
            errors += (state.grounded != (p[10] == "true")) as usize;
            ticks += 1;
        } else {
            return Err("Invalid source fluid travel".into());
        }
    }
    if cases != 8 || ticks != 400 || errors != 0 {
        return Err(format!(
            "fluid travel cases={cases} ticks={ticks} errors={errors} max_error={max_error}"
        ));
    }
    Ok(format!(
        "source_fluid_travel_cases={cases}\nsource_fluid_travel_ticks={ticks}\nsource_fluid_travel_mismatches={errors}\nmax_error={max_error}\nstanding_pose_only=true\n"
    ))
}
pub fn verify_immersion(path: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut cases, mut errs, mut max_error, mut water, mut lava, mut eye_water, mut currents) =
        (0, 0, 0f64, 0, 0, 0, 0);
    let mut header = None;
    for l in text.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        if p[0] == "H" {
            let v = p[1..]
                .iter()
                .map(|s| s.parse::<f64>().unwrap_or(f64::NAN))
                .collect::<Vec<_>>();
            if v != [0.014, 0.0023333333333333335, 0.8f32 as f64, 0.5] {
                return Err("Bad source flow constants".into());
            }
        } else if p[0] == "C" {
            header = Some(p.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        } else {
            let a = header.take().ok_or("Missing source motion header")?;
            if a.len() != 17 || p.len() != 126 {
                return Err(format!("Bad source fixture {} {}", a.len(), p.len()));
            }
            let n = |i: usize| a[i].parse::<f64>().map_err(|e| e.to_string());
            let mut w = World::new_flat(
                2641,
                FlatSpec {
                    min: -64,
                    height: 384,
                    layers: vec![AIR],
                },
            );
            let mut i = 0;
            for x in -2..=2 {
                for y in -1..=3 {
                    for z in -2..=2 {
                        let v = p[i].parse::<u8>().map_err(|e| e.to_string())?;
                        let b = match v {
                            0 => AIR,
                            1 => STONE,
                            2..=17 => WATER_START + v - 2,
                            18..=33 => LAVA_START + v - 18,
                            34 => SLAB_BOTTOM,
                            35 => SLAB_WET_BOTTOM,
                            36 => SLAB_TOP,
                            37 => SLAB_WET_TOP,
                            _ => return Err("Invalid source motion state".into()),
                        };
                        if b != AIR {
                            w.edits.insert((15 + x, 100 + y, 8 + z), b);
                        }
                        i += 1;
                    }
                }
            }
            let pos = [n(2)?, n(3)?, n(4)?];
            let vel = [n(5)?, n(6)?, n(7)?];
            let v = immersion(&w, pos, vel);
            for (i, b) in [v.water, v.lava, v.eye_water, v.eye_lava]
                .into_iter()
                .enumerate()
            {
                if b != (a[i + 8] == "true") {
                    errs += 1;
                    if errs <= 8 {
                        eprintln!(
                            "fluid motion {cases} flag {i} actual {b} source {}",
                            a[i + 8]
                        );
                    }
                }
            }
            for (i, b) in [
                v.water_height,
                v.lava_height,
                vel[0] + v.impulse[0],
                vel[1] + v.impulse[1],
                vel[2] + v.impulse[2],
            ]
            .into_iter()
            .enumerate()
            {
                let e = n(i + 12)?;
                let err = (b - e).abs();
                max_error = max_error.max(err);
                if err > 1e-9 {
                    errs += 1;
                    if errs <= 8 {
                        eprintln!("fluid motion {cases} value {i} {b} != {e}");
                    }
                }
            }
            water += v.water as usize;
            lava += v.lava as usize;
            eye_water += v.eye_water as usize;
            currents += (v.impulse != [0.; 3]) as usize;
            cases += 1;
        }
    }
    if cases != 1024 || errs != 0 {
        return Err(format!(
            "fluid motion cases={cases} mismatch={errs} max_error={max_error} water={water} lava={lava} eye_water={eye_water} currents={currents}"
        ));
    }
    Ok(format!(
        "source_fluid_motion_cases={cases}\nsource_fluid_motion_mismatches={errs}\nmax_error={max_error}\nwater_body_cases={water}\nlava_body_cases={lava}\nwater_eye_cases={eye_water}\ncurrent_impulse_cases={currents}\n"
    ))
}
pub fn verify(path: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![AIR],
        },
    );
    let mut state = Travel {
        pos: [0.; 3],
        velocity: [0.; 3],
        grounded: false,
    };
    let (mut cases, mut ticks, mut errors, mut max_error, mut sprint, mut yaw) =
        (0, 0, 0, 0f64, false, 0f32);
    for l in text.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<f64>().map_err(|e| e.to_string());
        if p[0] == "C" {
            if p.len() != 10 {
                return Err("Invalid travel fixture header".into());
            }
            let friction = n(9)? as f32;
            let block = if friction == 0.989f32 {
                BLUE_ICE
            } else {
                STONE
            };
            for x in -20..=20 {
                for z in -20..=20 {
                    w.set((x, 100, z), block);
                }
            }
            state = Travel {
                pos: [0.5, 101., 0.5],
                velocity: [0.; 3],
                grounded: true,
            };
            sprint = p[3] == "true";
            yaw = n(2)? as f32;
            if n(4)? as f32 != if sprint { 0.13000001f32 } else { 0.1f32 }
                || n(5)? != 0.08
                || n(6)? != 1.
                || n(7)? != 1.
                || n(8)? as f32 != 0.42f32
            {
                return Err("Unexpected movement attributes".into());
            }
            cases += 1;
        } else if p[0] == "T" {
            if p.len() != 12 {
                return Err("Invalid travel tick row".into());
            }
            step(
                &w,
                &mut state,
                yaw,
                [n(2)?, n(3)?],
                sprint,
                p[4] == "true",
                false,
            );
            for i in 0..6 {
                let actual = if i < 3 {
                    state.pos[i]
                } else {
                    state.velocity[i - 3]
                };
                let want = n(i + 5)?;
                let e = (actual - want).abs();
                max_error = max_error.max(e);
                if e > 1e-9 {
                    errors += 1;
                    if errors <= 8 {
                        eprintln!(
                            "travel case {} tick {} field {i}: {actual} != {want}",
                            cases - 1,
                            p[1]
                        );
                    }
                }
            }
            errors += (state.grounded != (p[11] == "true")) as usize;
            ticks += 1;
        } else {
            return Err("Bad travel source row".into());
        }
    }
    if cases != 10 || ticks != 500 || errors != 0 {
        return Err(format!(
            "travel cases={cases} ticks={ticks} errors={errors} max_error={max_error}"
        ));
    }
    Ok(format!(
        "source_travel_cases={cases}\nsource_travel_ticks={ticks}\nposition_velocity_mismatches={errors}\nmax_error={max_error}\nsource_stone_blue_ice_ground_and_air=true\nsource_fluid_travel=false\n"
    ))
}

pub fn verify_runtime(path: &Path, out: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![AIR],
        },
    );
    let mut player = w.spawn();
    let (mut cases, mut ticks, mut errors, mut max_error, mut reopens, mut sprint) =
        (0, 0, 0, 0f64, 0, false);
    for l in text.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<f64>().map_err(|e| e.to_string());
        if p[0] == "C" {
            let block = if n(9)? as f32 == 0.989f32 {
                BLUE_ICE
            } else {
                STONE
            };
            for x in -20..=20 {
                for z in -20..=20 {
                    w.set((x, 100, z), block);
                }
            }
            player = Player {
                motion_position: Some([0.5, 101., 0.5]),
                motion_velocity: Some([0., -0.08 * (0.98f32 as f64), 0.]),
                jump_delay: 0,
                x: 0.5,
                y: 101.,
                z: 0.5,
                yaw: (n(2)? as f32 + 180.).rem_euclid(360.),
                pitch: 0.,
                vy: -0.0784,
                grounded: true,
                selected: 0,
                hotbar: HOTBAR,
            };
            sprint = p[3] == "true";
            cases += 1;
        } else if p[0] == "T" {
            w.travel_tick(
                &mut player,
                if n(3)? > 0. {
                    1.
                } else if n(3)? < 0. {
                    -1.
                } else {
                    0.
                },
                if n(2)? < 0. {
                    1.
                } else if n(2)? > 0. {
                    -1.
                } else {
                    0.
                },
                p[4] == "true",
                sprint,
            );
            let pos = player.physical_position();
            let vel = player.motion_velocity.unwrap();
            for i in 0..6 {
                let got = if i < 3 { pos[i] } else { vel[i - 3] };
                let error = (got - n(i + 5)?).abs();
                max_error = max_error.max(error);
                if error > 1e-9 {
                    errors += 1;
                    if errors <= 8 {
                        eprintln!(
                            "native travel case {} tick {} field {i}: {} != {}",
                            cases - 1,
                            p[1],
                            got,
                            n(i + 5)?
                        );
                    }
                }
            }
            errors += (player.grounded != (p[11] == "true")) as usize;
            if p[1] == "20" {
                let save = out.join(format!("native-travel-save-{cases}.xyo"));
                w.save(&save, &player).map_err(|e| e.to_string())?;
                let (r, restored) = World::restore(&save).map_err(|e| e.to_string())?;
                if restored.physical_position() != pos
                    || restored.motion_velocity != Some(vel)
                    || restored.grounded != player.grounded
                    || restored.jump_delay != player.jump_delay
                {
                    return Err("Native motion save/reopen differs".into());
                }
                w = r;
                player = restored;
                reopens += 1;
            }
            ticks += 1;
        } else {
            return Err("Invalid runtime travel fixture".into());
        }
    }
    if cases != 10 || ticks != 500 || errors != 0 || reopens != 10 {
        return Err(format!(
            "native runtime travel cases={cases} ticks={ticks} mismatch={errors} max_error={max_error} reopens={reopens}"
        ));
    }
    Ok(format!(
        "native_runtime_travel_cases={cases}\nnative_runtime_travel_ticks={ticks}\nnative_runtime_position_velocity_mismatches={errors}\nnative_runtime_max_error={max_error}\nnative_motion_save_reopens={reopens}\n"
    ))
}
