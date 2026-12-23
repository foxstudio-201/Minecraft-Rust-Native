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
        state.velocity[1] = state.velocity[1].max(0.42f32 as f64);
        if sprint {
            let (s, c) = trig(yaw);
            state.velocity[0] += -s * 0.2;
            state.velocity[2] += c * 0.2;
        }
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
    if (d[0] - moved[0]).abs() >= 0.000009999999747378752 {
        state.velocity[0] = -d[0] * 0.;
    }
    if (d[2] - moved[2]).abs() >= 0.000009999999747378752 {
        state.velocity[2] = -d[2] * 0.;
    }
    if d[1] != moved[1] {
        state.velocity[1] = 0.;
    }
    let horizontal = (friction * modified(0.91f32)) as f64;
    state.velocity[0] *= horizontal;
    state.velocity[1] = (state.velocity[1] - 0.08) * modified(0.98f32) as f64;
    state.velocity[2] *= horizontal;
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
