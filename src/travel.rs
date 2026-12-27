//! Unmodified standing/sprinting player travel in air, original gravity and drag per tick.
//! Fluid travel, effects, hunger and full client input/state transitions remain separate work.
use crate::world::*;
use std::path::Path;
#[derive(Debug, Clone, Copy)]
pub struct Travel {
    pub pos: [f64; 3],
    pub velocity: [f64; 3],
    pub grounded: bool,
    pub pose: PlayerPose,
    pub swimming: bool,
    pub fall_distance: f64,
    pub snow: crate::powder::SnowState,
}
pub(crate) fn trig(yaw: f32) -> (f64, f64) {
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
pub fn keyboard_input(forward: f32, side: f32, slow: bool) -> [f64; 2] {
    let l = (forward * forward + side * side).sqrt();
    if l < 0.0001 {
        return [0.; 2];
    }
    let mut x = -side / l * 0.98f32;
    let mut z = forward / l * 0.98f32;
    if slow {
        x *= 0.3;
        z *= 0.3;
    }
    let len = (x * x + z * z).sqrt();
    if len <= 0. {
        return [x as f64, z as f64];
    }
    let inv = 1. / len;
    let (nx, nz) = (x * inv, z * inv);
    let ratio = nx.abs().min(nz.abs()) / nx.abs().max(nz.abs());
    let scale = (len * (1. + ratio * ratio).sqrt()).min(1.);
    [(nx * scale) as f64, (nz * scale) as f64]
}
pub fn step(
    w: &World,
    state: &mut Travel,
    yaw: f32,
    input: [f64; 2],
    sprint: bool,
    jump: bool,
    authoritative: bool,
    shift: bool,
) -> [f64;3] {
    let speed = if state.snow.frozen == 0 {
        if sprint { 0.13000001f32 } else { 0.1f32 }
    } else {
        let base = 0.1f64 + (-0.05f32 * state.snow.percent()) as f64;
        (base * if sprint { 1.3 } else { 1. }) as f32
    };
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
        modified(crate::world::block_friction(b))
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
    move_entity(w, state, authoritative, shift);
    let motion_velocity=state.velocity;
    let horizontal = (friction * modified(0.91f32)) as f64;
    state.velocity[0] *= horizontal;
    state.velocity[1] = (state.velocity[1] - 0.08) * modified(0.98f32) as f64;
    state.velocity[2] *= horizontal;
    motion_velocity
}
fn move_entity(w: &World, state: &mut Travel, authoritative: bool, shift: bool) -> bool {
    let mut input = state.velocity;
    if state.snow.stuck {
        for i in 0..3 {
            input[i] *= crate::powder::STUCK[i];
        }
        state.velocity = [0.; 3];
        state.snow.stuck = false;
    }
    let d = crate::collision::sneak_backoff(
        w,
        state.pos,
        state.pose,
        input,
        shift,
        state.grounded,
        state.fall_distance,
    );
    let moved = crate::collision::resolve_snow(
        w,
        crate::collision::Bounds::player_pose(state.pos[0], state.pos[1], state.pos[2], state.pose),
        d,
        state.grounded,
        0.6,
        Some((state.pos[1], state.fall_distance, state.snow.walks, shift)),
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
/// EntityFluidInteraction original source body/eye contact and current, including supported waterlogged hosts.
#[derive(Default, Debug, Clone, Copy)]
pub struct Immersion {
    pub water: bool,
    pub lava: bool,
    pub eye_water: bool,
    pub eye_lava: bool,
    pub water_height: f64,
    pub water_cell: Option<crate::world::Pos>,
    pub water_surface: Option<f32>,
    pub lava_height: f64,
    pub impulse: [f64; 3],
}
pub fn immersion(w: &World, pos: [f64; 3], velocity: [f64; 3]) -> Immersion {
    immersion_pose(w, pos, velocity, PlayerPose::Standing)
}
pub fn immersion_pose(w: &World, pos: [f64; 3], velocity: [f64; 3], pose: PlayerPose) -> Immersion {
    let b = crate::collision::Bounds::player_pose(pos[0], pos[1], pos[2], pose);
    immersion_bounds(w, pos, velocity, b, pose.eye() as f64, false)
}
pub fn immersion_bounds(
    w: &World,
    pos: [f64; 3],
    velocity: [f64; 3],
    b: crate::collision::Bounds,
    eye_offset: f64,
    non_player: bool,
) -> Immersion {
    use crate::fluid::FluidKind;
    let min = b.min.map(|v| (v + 0.001).floor() as i32);
    let max = b.max.map(|v| (v - 0.001).ceil() as i32 - 1);
    // Original hasFluidAndLoaded checks all horizontal expanded section bounds
    // before reading any cell. Normal must never generate a missing neighbor.
    if w.has_source_terrain(){for cz in (min[2]-1).div_euclid(16)..=(max[2]+1).div_euclid(16){for cx in (min[0]-1).div_euclid(16)..=(max[0]+1).div_euclid(16){if !w.chunks.contains_key(&(cx,cz)){return Immersion::default()}}}}
    let mut h = [0f64; 2];
    let mut water_cell=None;let mut water_surface=None;
    let mut eye = [false; 2];
    let mut seen = [false; 2];
    let mut sum = [[0f64; 3]; 2];
    let mut count = [0u32; 2];
    let eye_y = pos[1] + eye_offset;
    for x in min[0]..=max[0] {
        for y in min[1]..=max[1] {
            for z in min[2]..=max[2] {
                let Some(sample) = crate::fluid_render_geometry::entity_fluid_sample(w,(x,y,z)) else {continue};
                let k=sample.kind;
                let i = if k == FluidKind::Water { 0 } else { 1 };
                let raw=sample.body_height as f64;
                let surface = y as f64 + raw;
                if surface < b.min[1] + 0.001 {
                    continue;
                }
                seen[i] = true;
                if i==0 {water_cell=Some((x,y,z));water_surface=Some(y as f32+sample.body_height);}
                h[i] = h[i].max(surface - b.min[1]);
                if x == pos[0].floor() as i32 && z == pos[2].floor() as i32 && eye_y >= y as f64 {
                    let camera_height=sample.camera_height as f64;
                    if eye_y <= y as f64 + camera_height {
                        eye[i] = true;
                    }
                }
                let current = sample.current;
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
                impulse[j] += sum[i][j]
                    * if non_player {
                        1. / len2(sum[i]).sqrt()
                    } else {
                        1. / count[i] as f64
                    }
                    * scale;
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
        water_cell,water_surface,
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
    pitch: f32,
    shift: bool,
) -> Immersion {fluid_or_air_with_motion(w,state,yaw,input,sprint,jump,ground_fire,authoritative,pitch,shift).0}
pub fn fluid_or_air_with_motion(
    w: &World,
    state: &mut Travel,
    yaw: f32,
    input: [f64; 2],
    sprint: bool,
    jump: bool,
    ground_fire: bool,
    authoritative: bool,
    pitch: f32,
    shift: bool,
) -> (Immersion,[f64;3]) {
    let wet = immersion_pose(w, state.pos, state.velocity, state.pose);
    for i in 0..3 {
        state.velocity[i] += wet.impulse[i];
    }
    if shift && wet.water {
        state.velocity[1] -= 0.04f32 as f64;
    }
    let threshold = if state.grounded && state.pose.eye() as f64 >= 0.4 {
        0.4
    } else {
        0.
    };
    let liquid_jump = jump && (wet.water_height > threshold || wet.lava_height > threshold);
    if liquid_jump {
        state.velocity[1] += 0.04f32 as f64;
    } else if ground_fire && state.grounded && (wet.water || wet.lava) {
        ground_jump(state, yaw, sprint);
    }
    if !wet.water && !wet.lava {
        let motion_velocity=step(
            w,
            state,
            yaw,
            input,
            sprint,
            ground_fire,
            authoritative,
            shift,
        );
        return (wet,motion_velocity);
    }
    if state.swimming {
        let look = trig(pitch).0;
        let rate = if look < -0.2 { 0.085 } else { 0.06 };
        let p = state.pos;
        if look <= 0.
            || jump
            || contained_fluid(w.get(
                p[0].floor() as i32,
                (p[1] + 1. - 0.1).floor() as i32,
                p[2].floor() as i32,
            ))
            .is_some()
        {
            state.velocity[1] += (look - state.velocity[1]) * rate;
        }
    }
    let falling = state.velocity[1] <= 0.;
    let before = state.pos[1];
    let a = add_input(input, 0.02f32, yaw);
    state.velocity[0] += a[0];
    state.velocity[2] += a[1];
    let horizontal = move_entity(w, state, authoritative, shift);
    let motion_velocity=state.velocity;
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
    if (jump || state.swimming) && horizontal {
        let v = state.velocity;
        let test_pos = [
            state.pos[0] + v[0],
            state.pos[1] + v[1] + 0.6f32 as f64 - state.pos[1] + before,
            state.pos[2] + v[2],
        ];
        if crate::collision::body_free(w, test_pos, state.pose) {
            state.velocity[1] = 0.3f32 as f64;
        }
    }
    (wet,motion_velocity)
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
        pose: PlayerPose::Standing,
        swimming: false,
        fall_distance: 0.,
        snow: Default::default(),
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
                                LAVA_START + level as NativeId
                            } else {
                                WATER_START + level as NativeId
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
                pose: PlayerPose::Standing,
                swimming: false,
                fall_distance: 0.,
                snow: Default::default(),
            };
            cases += 1;
        } else if p[0] == "T" {
            let jump = p[3] == "true";
            fluid_or_air(
                &w,
                &mut state,
                180.,
                [0., n(2)?],
                sprint,
                jump,
                jump,
                false,
                0.,
                false,
            );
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
pub fn swim_transition(
    w: &World,
    pos: [f64; 3],
    wet: Immersion,
    prior: bool,
    sprint: bool,
) -> bool {
    if prior {
        sprint && wet.water
    } else {
        sprint
            && wet.eye_water
            && contained_fluid(w.get(
                pos[0].floor() as i32,
                pos[1].floor() as i32,
                pos[2].floor() as i32,
            ))
            .is_some_and(|(k, _)| k == crate::fluid::FluidKind::Water)
    }
}
pub fn choose_pose(
    w: &World,
    pos: [f64; 3],
    old: PlayerPose,
    swim: bool,
    shift: bool,
) -> PlayerPose {
    use PlayerPose::*;
    if !crate::collision::pose_fits(w, pos, Swimming) {
        return old;
    }
    let desired = if swim {
        Swimming
    } else if shift {
        Crouching
    } else {
        Standing
    };
    if crate::collision::pose_fits(w, pos, desired) {
        desired
    } else if crate::collision::pose_fits(w, pos, Crouching) {
        Crouching
    } else {
        Swimming
    }
}
pub fn verify_pose(path: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut dims, mut rows, mut errs, mut swim_rows, mut crawl_rows, mut crouch_rows) =
        (0, 0, 0, 0, 0, 0);
    for l in text.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<f64>().map_err(|e| e.to_string());
        if p[0] == "D" {
            let pose = PlayerPose::parse(p[1]).ok_or("Bad pose")?;
            if n(2)? != 0.6f32 as f64 || n(3)? != pose.height() as f64 || n(4)? != pose.eye() as f64
            {
                return Err("Pose dimensions differ".into());
            }
            dims += 1;
        } else if p[0] == "C" {
            let old = PlayerPose::parse(p[2]).ok_or("Bad old pose")?;
            let pos = [n(6)?, n(7)?, n(8)?];
            let mut w = World::new_flat(
                2641,
                FlatSpec {
                    min: -64,
                    height: 384,
                    layers: vec![AIR],
                },
            );
            let mut i = 14;
            for x in -1..=1 {
                for y in 0..=2 {
                    for z in -1..=1 {
                        let b = match n(i)? as u8 {
                            0 => AIR,
                            1 => STONE,
                            2 => SLAB_BOTTOM,
                            3 => SLAB_TOP,
                            4 => WATER_START,
                            5 => WATER_START + 5,
                            6 => LAVA_START,
                            _ => return Err("Bad source pose grid".into()),
                        };
                        if b != AIR {
                            w.edits.insert((15 + x, 100 + y, 8 + z), b);
                        }
                        i += 1;
                    }
                }
            }
            let wet = immersion_pose(&w, pos, [0.; 3], old);
            let swim = swim_transition(&w, pos, wet, p[3] == "true", p[4] == "true");
            let pose = choose_pose(&w, pos, old, swim, p[5] == "true");
            let expected = PlayerPose::parse(p[10]).ok_or("Bad result pose")?;
            if swim != (p[9] == "true") || pose != expected || pos != [n(11)?, n(12)?, n(13)?] {
                errs += 1;
                if errs <= 8 {
                    eprintln!(
                        "pose case {rows} actual {swim} {pose:?} source {} {expected:?}",
                        p[9]
                    );
                }
            }
            swim_rows += swim as usize;
            crawl_rows += (pose == PlayerPose::Swimming && !swim) as usize;
            crouch_rows += (pose == PlayerPose::Crouching) as usize;
            rows += 1;
        } else {
            return Err("Invalid source pose row".into());
        }
    }
    if dims != 3 || rows != 1024 || errs != 0 {
        return Err(format!(
            "pose dims={dims} rows={rows} mismatch={errs} swim={swim_rows} crawl={crawl_rows} crouch={crouch_rows}"
        ));
    }
    Ok(format!(
        "source_pose_dimensions={dims}\nsource_pose_transition_cases={rows}\nsource_pose_mismatches={errs}\nsource_swimming_cases={swim_rows}\nsource_crawling_cases={crawl_rows}\nsource_crouch_cases={crouch_rows}\n"
    ))
}
/// Source Entity.updateFallDistanceAndCheckFallDamage accounting, before separate damage handling.
pub fn accumulate_fall(previous: f64, dy: f64, landed: bool, multiplier: f64) -> f64 {
    let d = (if dy < 0. { previous - dy } else { previous }) * multiplier;
    if landed { 0. } else { d }
}
pub fn verify_fall(path: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut rows, mut errors, mut landings, mut fluid_rows) = (0, 0, 0, 0);
    for l in text.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<f64>().map_err(|e| e.to_string());
        if p[0] == "H" {
            if n(1)? != 0. || n(2)? != 0.5 {
                return Err("Unexpected fluid fall modifier".into());
            }
        } else if p[0] == "C" {
            let f = n(1)? as usize;
            let mult = [1., 0., 0.5][f];
            let landed = p[4] == "true";
            let expected = n(6)?;
            let result = accumulate_fall(n(2)?, n(3)?, landed, mult);
            errors += (mult != n(5)? || result != expected) as usize;
            landings += landed as usize;
            fluid_rows += (f != 0) as usize;
            rows += 1;
        } else {
            return Err("Bad fall source row".into());
        }
    }
    if rows != 512 || errors != 0 {
        return Err(format!("fall rows={rows} mismatches={errors}"));
    }
    Ok(format!(
        "source_fall_cases={rows}\nsource_fall_mismatches={errors}\nsource_fall_landings={landings}\nsource_fall_fluid_cases={fluid_rows}\n"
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
                            2..=17 => WATER_START + v as NativeId - 2,
                            18..=33 => LAVA_START + v as NativeId - 18,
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
        pose: PlayerPose::Standing,
        swimming: false,
        fall_distance: 0.,
        snow: Default::default(),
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
                pose: PlayerPose::Standing,
                swimming: false,
                fall_distance: 0.,
                snow: Default::default(),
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
                death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
                death_cause: crate::death_rule::Cause::Unknown,
                fire_ticks:0,extinguish_sound_cooldown:0,water_effect_random:None,water_entry:Default::default(),void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                motion_position: Some([0.5, 101., 0.5]),
                motion_velocity: Some([0., -0.08 * (0.98f32 as f64), 0.]),
                jump_delay: 0,
                fall_distance: 0.,
                health: 20.,
                food: 20,
                air: 300,
                saturation: 5.,
                exhaustion: 0.,
                food_timer: 0,
                eye_water: false,
                pose: PlayerPose::Standing,
                swimming: false,
                snow: Default::default(),
                camera_eye_override: None,
                x: 0.5,
                y: 101.,
                z: 0.5,
                yaw: (n(2)? as f32 + 180.).rem_euclid(360.),
                pitch: 0.,
                vy: -0.0784,
                grounded: true,
                selected: 0,
                hotbar: HOTBAR,
                hotbar_counts: [1; 9],
                hotbar_damage: [0; 9],
                backpack: [crate::world::ItemStack::EMPTY; 27],
                carried: crate::world::ItemStack::EMPTY,
                offhand: crate::world::ItemStack::EMPTY,
                crafting: [crate::world::ItemStack::EMPTY; 4],
                table_crafting: [crate::world::ItemStack::EMPTY; 9],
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

pub fn verify_pose_travel(dir: &Path) -> Result<String, String> {
    let input = std::fs::read_to_string(dir.join("source-input.tsv")).map_err(|e| e.to_string())?;
    let mut input_cases = 0;
    for l in input.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let x = p[0].parse::<f32>().map_err(|e| e.to_string())?;
        let z = p[1].parse::<f32>().map_err(|e| e.to_string())?;
        let got = keyboard_input(z, -x, p[2] == "true");
        let e = [
            p[3].parse::<f64>().map_err(|e| e.to_string())?,
            p[4].parse::<f64>().map_err(|e| e.to_string())?,
        ];
        if got != e {
            return Err(format!("Input {x} {z} actual {got:?} source {e:?}"));
        }
        input_cases += 1;
    }
    let text =
        std::fs::read_to_string(dir.join("source-pose-travel.tsv")).map_err(|e| e.to_string())?;
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![AIR],
        },
    );
    let mut player = w.spawn();
    let (mut cases, mut ticks, mut errors, mut max_error) = (0, 0, 0, 0f64);
    for l in text.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<f64>().map_err(|e| e.to_string());
        if p[0] == "C" {
            let k = n(1)? as usize;
            w.edits.clear();
            for x in -12..=12 {
                for z in -12..=12 {
                    for y in 100..=104 {
                        let b = if y == 100 {
                            STONE
                        } else if k < 3 && y <= 103 {
                            WATER_START
                        } else if k == 4 && y == 102 && z <= 0 {
                            SLAB_BOTTOM
                        } else {
                            AIR
                        };
                        if b != AIR {
                            w.edits.insert((x, y, z), b);
                        }
                    }
                }
            }
            player = Player {
                x: 0.5,
                y: 101.,
                z: 0.5,
                death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
                death_cause: crate::death_rule::Cause::Unknown,
                fire_ticks:0,extinguish_sound_cooldown:0,water_effect_random:None,water_entry:Default::default(),void_damage: crate::void_source::IsolatedVoidCooldown::default(),
                motion_position: None,
                motion_velocity: Some([0., -0.08 * 0.98f32 as f64, 0.]),
                yaw: 0.,
                pitch: -(n(2)? as f32),
                grounded: true,
                pose: PlayerPose::Standing,
                swimming: false,
                jump_delay: 0,
                fall_distance: 0.,
                health: 20.,
                food: 20,
                air: 300,
                saturation: 5.,
                exhaustion: 0.,
                food_timer: 0,
                eye_water: false,
                ..player
            };
            cases += 1;
        } else if p[0] == "T" {
            w.travel_tick_controls(
                &mut player,
                n(2)? as f32,
                0.,
                p[5] == "true",
                p[3] == "true",
                p[4] == "true",
                false,
            );
            let pos = player.physical_position();
            let vel = player.motion_velocity.unwrap();
            for i in 0..6 {
                let got = if i < 3 { pos[i] } else { vel[i - 3] };
                let expected = n(i + 6)?;
                let err = (got - expected).abs();
                max_error = max_error.max(err);
                if err > 1e-9 {
                    errors += 1;
                    if errors <= 8 {
                        eprintln!(
                            "pose travel case {} tick {} value {i}: {got} != {expected}",
                            cases - 1,
                            p[1]
                        );
                    }
                }
            }
            if player.grounded != (p[12] == "true")
                || player.pose.name() != p[13]
                || player.swimming != (p[14] == "true")
            {
                errors += 1;
                if errors <= 8 {
                    eprintln!(
                        "pose travel {} {} {:?} {} {} expected {} {} {}",
                        cases - 1,
                        p[1],
                        player.pose,
                        player.swimming,
                        player.grounded,
                        p[13],
                        p[14],
                        p[12]
                    );
                }
            }
            ticks += 1;
        }
    }
    if (input_cases, cases, ticks, errors) != (18, 5, 175, 0) {
        return Err(format!(
            "pose travel input={input_cases} cases={cases} ticks={ticks} errors={errors} max_error={max_error}"
        ));
    }
    Ok(format!(
        "source_keyboard_cases={input_cases}\nsource_pose_travel_cases={cases}\nsource_pose_travel_ticks={ticks}\nsource_pose_travel_mismatches={errors}\nmax_error={max_error}\n"
    ))
}

// Original 26.4.1 default Player attributes: SAFE_FALL_DISTANCE=3, FALL_DAMAGE_MULTIPLIER=1.
pub fn fall_damage(distance: f64, multiplier: f32) -> i32 {
    ((distance + 1e-6 - 3.) * (multiplier as f64)).floor() as i32
}
pub fn verify_health(path: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut rows, mut mismatches) = (0, 0);
    for l in text.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<f64>().map_err(|e| e.to_string());
        if p[0] == "H" {
            if n(1)? != 20. || n(2)? != 3. || n(3)? != 1. {
                return Err("Unexpected default player attributes".into());
            }
        } else if p[0] == "C" {
            rows += 1;
            mismatches += (fall_damage(n(1)?, n(2)? as f32) != n(3)? as i32) as usize;
        }
    }
    if rows != 512 || mismatches != 0 {
        return Err(format!("Fall damage: {rows}, mismatch {mismatches}"));
    }
    Ok(format!(
        "source_fall_damage_cases={rows}\nsource_fall_damage_mismatches={mismatches}\n"
    ))
}

pub fn air_tick(air: i16, eye_water: bool) -> (i16, f32) {
    if eye_water {
        let next = air - 1;
        if next <= -20 { (0, 2.) } else { (next, 0.) }
    } else {
        ((air + 4).min(300), 0.)
    }
}
// Default maximum 300, source uses float ceil and offsets for bursting/delayed empty.
pub fn air_bubbles(air: i16, eye_water: bool) -> (i32, i32, i32) {
    let air = (air as i32).clamp(0, 300);
    let count = |offset| (((air + offset) * 10) as f32 / 300.).ceil() as i32;
    (
        count(-2),
        count(0),
        10 - count(if air == 0 || !eye_water { 0 } else { 1 }),
    )
}
pub fn verify_air(path: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut rows, mut bubbles, mut mismatch) = (0, 0, 0);
    for l in text.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<i32>().map_err(|e| e.to_string());
        match p[0] {
            "H" => {
                if n(1)? != 300 || p[2].parse::<f64>().map_err(|e| e.to_string())? != 0. {
                    return Err("Unexpected original air defaults".into());
                }
            }
            "C" => {
                rows += 1;
                let (dmg_air, dmg) = air_tick(n(1)? as i16, true);
                let (refill, _) = air_tick(n(1)? as i16, false);
                let hurt = p[4] == "true";
                mismatch += (dmg_air as i32 != if hurt { 0 } else { n(2)? }
                    || dmg != if hurt { 2. } else { 0. }
                    || refill as i32 != n(3)?) as usize;
            }
            "B" => {
                bubbles += 1;
                mismatch +=
                    (air_bubbles(n(1)? as i16, p[2] == "true") != (n(3)?, n(4)?, n(5)?)) as usize;
            }
            _ => return Err("Unknown air data".into()),
        }
    }
    if rows != 321 || bubbles != 642 || mismatch != 0 {
        return Err(format!("Air oracle: {rows}/{bubbles}, mismatch {mismatch}"));
    }
    Ok(format!(
        "source_air_cases={rows}\nsource_hud_bubble_cases={bubbles}\nsource_air_mismatches={mismatch}\n"
    ))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoodState {
    pub food: u8,
    pub saturation: f32,
    pub exhaustion: f32,
    pub timer: u8,
    pub health: f32,
}
impl FoodState {
    pub fn tick(&mut self, difficulty: &str) -> f32 {self.tick_with_regen(difficulty,true)}
    pub fn tick_with_regen(&mut self,difficulty:&str,regen:bool)->f32 {
        if self.exhaustion > 4. {
            self.exhaustion -= 4.;
            if self.saturation > 0. {
                self.saturation = (self.saturation - 1.).max(0.);
            } else if difficulty != "PEACEFUL" {
                self.food = self.food.saturating_sub(1);
            }
        }
        let can_heal = self.health > 0. && self.health < 20.;
        if regen && self.saturation > 0. && can_heal && self.food >= 20 {
            self.timer += 1;
            if self.timer >= 10 {
                let amount = self.saturation.min(6.);
                self.health = (self.health + amount / 6.).min(20.);
                self.exhaustion = (self.exhaustion + amount).min(40.);
                self.timer = 0;
            }
        } else if regen && self.food >= 18 && can_heal {
            self.timer += 1;
            if self.timer >= 80 {
                self.health = (self.health + 1.).min(20.);
                self.exhaustion = (self.exhaustion + 6.).min(40.);
                self.timer = 0;
            }
        } else if self.food == 0 {
            self.timer += 1;
            if self.timer >= 80 {
                let damage = self.health > 10.
                    || difficulty == "HARD"
                    || (self.health > 1. && difficulty == "NORMAL");
                self.timer = 0;
                if damage {
                    self.health = (self.health - 1.).max(0.);
                    return 1.;
                }
            }
        } else {
            self.timer = 0;
        }
        0.
    }
}
pub fn jump_exhaustion(sprint: bool) -> f32 {
    if sprint { 0.2 } else { 0.05 }
}
pub fn movement_exhaustion(
    delta: [f64; 3],
    swimming: bool,
    eye: bool,
    water: bool,
    ground: bool,
    sprint: bool,
) -> f32 {
    let [x, y, z] = delta;
    let three = swimming || eye;
    let cm = (((x * x + z * z + if three { y * y } else { 0. }).sqrt() as f32) * 100.).round();
    if swimming || eye || water {
        0.01f32 * cm * 0.01f32
    } else if ground && sprint {
        0.1f32 * cm * 0.01f32
    } else {
        0.
    }
}
pub fn verify_food(path: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut rows, mut movement, mut jumps, mut mismatch, mut starve) = (0, 0, 0, 0, 0);
    for l in text.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<f32>().map_err(|e| e.to_string());
        match p[0] {
            "H" => {
                if n(1)? != 20. || n(2)? != 5. || n(3)? != 0. || n(4)? != 0. {
                    return Err("Unexpected food defaults".into());
                }
            }
            "C" => {
                rows += 1;
                let mut s = FoodState {
                    food: n(2)? as u8,
                    saturation: n(3)?,
                    exhaustion: n(4)?,
                    timer: n(5)? as u8,
                    health: n(6)?,
                };
                let d = s.tick(p[1]);
                starve += (d > 0.) as usize;
                let want = FoodState {
                    food: n(7)? as u8,
                    saturation: n(8)?,
                    exhaustion: n(9)?,
                    timer: n(10)? as u8,
                    health: n(11)?,
                };
                mismatch += (s != want || d != n(12)?) as usize;
            }
            "M" => {
                movement += 1;
                let d = [
                    p[6].parse::<f64>().map_err(|e| e.to_string())?,
                    p[7].parse::<f64>().map_err(|e| e.to_string())?,
                    p[8].parse::<f64>().map_err(|e| e.to_string())?,
                ];
                mismatch += (movement_exhaustion(
                    d,
                    p[1] == "true",
                    p[2] == "true",
                    p[3] == "true",
                    p[4] == "true",
                    p[5] == "true",
                ) != n(9)?) as usize;
            }
            "J" => {
                jumps += 1;
                mismatch += (jump_exhaustion(p[1] == "true") != n(2)?) as usize;
            }
            _ => return Err("Invalid food oracle".into()),
        }
    }
    if rows != 1024 || movement != 512 || jumps != 2 || mismatch != 0 {
        return Err(format!(
            "Food oracle: {rows}/{movement}/{jumps}, mismatch {mismatch}"
        ));
    }
    Ok(format!(
        "source_food_cases={rows}\nsource_movement_exhaustion_cases={movement}\nsource_jump_cases={jumps}\nsource_starvation_damage_requests={starve}\nsource_food_mismatches={mismatch}\n"
    ))
}

pub fn food_info(id: NativeId) -> Option<(u8, f32, u8, u8)> {
    match id {
        crate::world::APPLE => Some((4, 2.4, 64, 32)),
        crate::world::BREAD => Some((5, 6., 64, 32)),
        crate::world::COOKED_BEEF => Some((8, 12.8, 64, 32)), crate::cave_vines::BERRY_ITEM=>Some((2,0.4,64,32)),
        _ => None,
    }
}
pub fn food_eat(food: u8, sat: f32, nutrition: u8, value: f32) -> (u8, f32) {
    let food = (food as u16 + nutrition as u16).min(20) as u8;
    (food, (value + sat).clamp(0., food as f32))
}
pub fn stack_split(count: u8, amount: u8) -> (u8, u8) {
    let n = count.min(amount);
    (count - n, n)
}
#[derive(Default, Debug)]
pub struct FoodUse {
    slot: Option<(usize, NativeId)>,
    pub ticks: u8,
}
impl FoodUse {
    pub fn tick(&mut self, p: &mut Player, held: bool) -> bool {
        let id = p.hotbar[p.selected];
        if !held
            || p.food >= 20
            || p.health <= 0.
            || !crate::world::food_item(id)
            || p.hotbar_counts[p.selected] == 0
        {
            self.slot = None;
            self.ticks = 0;
            return false;
        }
        let slot = Some((p.selected, id));
        if self.slot != slot {
            self.slot = slot;
            self.ticks = 0;
        }
        self.ticks += 1;
        let (nutrition, value, _max, duration) = food_info(id).unwrap();
        if self.ticks < duration {
            return false;
        }
        self.ticks = 0;
        (p.food, p.saturation) = food_eat(p.food, p.saturation, nutrition, value);
        let (remain, _) = stack_split(p.hotbar_counts[p.selected], 1);
        p.hotbar_counts[p.selected] = remain;
        if remain == 0 {
            p.hotbar[p.selected] = crate::world::AIR;
            self.slot = None;
        }
        true
    }
}
pub fn verify_food_stack(path: &Path) -> Result<String, String> {
    let s = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut defs, mut eating, mut split, mut mismatches) = (0, 0, 0, 0);
    for l in s.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<f32>().map_err(|e| e.to_string());
        match p[0] {
            "H" => {
                defs += 1;
                let id = crate::world::APPLE + n(1)? as NativeId;
                let (a, b, c, d) = food_info(id).ok_or("Unknown food")?;
                mismatches += (a != n(2)? as u8
                    || b != n(3)?
                    || p[4] != "false"
                    || c != n(5)? as u8
                    || d != n(6)? as u8
                    || p[7] != "EAT") as usize;
            }
            "F" => {
                eating += 1;
                let (a, b, _, _) = food_info(crate::world::APPLE + n(1)? as NativeId).unwrap();
                mismatches += (food_eat(n(2)? as u8, n(3)?, a, b) != (n(4)? as u8, n(5)?)) as usize;
            }
            "S" => {
                split += 1;
                mismatches +=
                    (stack_split(n(2)? as u8, n(3)? as u8) != (n(4)? as u8, n(5)? as u8)) as usize;
            }
            _ => return Err("Unknown food stack row".into()),
        }
    }
    if defs != 3 || eating != 384 || split != 384 || mismatches != 0 {
        return Err(format!(
            "Food stacks: {defs}/{eating}/{split}, mismatch {mismatches}"
        ));
    }
    Ok(format!(
        "source_food_components={defs}\nsource_food_eat_cases={eating}\nsource_stack_split_cases={split}\nsource_food_stack_mismatches={mismatches}\n"
    ))
}

use crate::world::NativeId;


#[cfg(test)]
mod source_hosted_fluid_interaction_tests;
