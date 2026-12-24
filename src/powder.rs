use std::path::Path;
// Source 26.4.1 PowderSnowBlock and InsideBlockEffectType.
pub const FALL_HEIGHT: f64 = 0.9f32 as f64;
pub const STUCK: [f64; 3] = [0.9f32 as f64, 1.5, 0.9f32 as f64];
pub const FULL_FREEZE: u16 = 140;
pub fn collision_height(
    fall: f64,
    relative_feet: f64,
    walks: bool,
    descending: bool,
    falling_block: bool,
    placement: bool,
) -> f64 {
    if placement {
        return 0.;
    }
    if fall > 2.5 {
        return FALL_HEIGHT;
    }
    if falling_block || (walks && relative_feet > 1. - 1e-5 && !descending) {
        1.
    } else {
        0.
    }
}
pub fn freeze(ticks: u16, in_snow: bool, can_freeze: bool) -> u16 {
    if in_snow && can_freeze {
        ticks.saturating_add(1).min(FULL_FREEZE)
    } else {
        ticks.saturating_sub(2)
    }
}
pub fn freeze_damage(ticks: u16, clock: u64, can_freeze: bool) -> f32 {
    if ticks >= FULL_FREEZE && clock % 40 == 0 && can_freeze {
        1.
    } else {
        0.
    }
}
pub fn verify(path: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut counts = [0; 4];
    let mut t = 0u16;
    for row in text.lines() {
        let v = row.split_whitespace().collect::<Vec<_>>();
        let f = |i: usize| v[i].parse::<f64>().unwrap();
        match v[0] {
            "C" => {
                let h = collision_height(
                    f(4),
                    f(3) - 101.,
                    v[1] == "true",
                    v[2] == "true",
                    false,
                    false,
                );
                if (h - f(5)).abs() > 1e-9 || (if h == 0. { 1. } else { h } - f(6)).abs() > 1e-9 {
                    return Err(format!("Powder snow shape mismatch: {row} native {h}"));
                }
                counts[0] += 1
            }
            "I" => {
                let inside = (f(2) as i32) == 101;
                let mul = if inside { STUCK } else { [0.; 3] };
                let frozen = if v[1] == "true" { 0 } else { 1 };
                if mul != [f(3), f(4), f(5)]
                    || f(6) != if inside { 0. } else { 4. }
                    || v[7] != frozen.to_string()
                    || v[8] != "true"
                    || (v[9] == "true") != (v[1] == "false")
                {
                    return Err(format!("Powder snow inside mismatch {row}"));
                }
                counts[1] += 1
            }
            "F" => {
                t = freeze(t, true, true);
                if t != v[2].parse::<u16>().unwrap()
                    || (t == FULL_FREEZE) != (v[3] == "true")
                    || (t as f32 / FULL_FREEZE as f32 - f(4) as f32).abs() > 1e-7
                {
                    return Err(format!("Powder snow freeze mismatch {row} native {t}"));
                }
                counts[2] += 1
            }
            "B" => {
                if v[1] != "minecraft:powder_snow_bucket" || v[2] != "minecraft:air" {
                    return Err("Powder snow source bucket mismatch".into());
                }
                counts[3] += 1
            }
            _ => return Err("Unknown powder snow source fixture row".into()),
        }
    }
    if counts != [96, 6, 160, 1] {
        return Err(format!("Incomplete powder snow fixture {counts:?}"));
    }
    Ok(format!(
        "source_powder_snow_shapes={}\nsource_powder_snow_inside={}\nsource_powder_snow_freeze_ticks={}\nsource_powder_snow_bucket_cases={}\nsource_powder_snow_mismatches=0\n",
        counts[0], counts[1], counts[2], counts[3]
    ))
}
#[test]
fn source_powder_snow_if_supplied() {
    let Ok(p) = std::env::var("XYO_POWDER_SNOW_REFERENCE") else {
        return;
    };
    println!("{}", verify(Path::new(&p)).unwrap())
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SnowState {
    pub frozen: u16,
    pub stuck: bool,
    pub inside: bool,
    pub clock: u64,
    // Current native survival has no armor-equipment UI yet. This context flag
    // is only used by the reference harness until the equipment system arrives.
    pub walks: bool,
}
impl SnowState {
    pub fn percent(self) -> f32 {
        self.frozen as f32 / FULL_FREEZE as f32
    }
    pub fn active(self) -> bool {
        self.frozen > 0 || self.stuck || self.inside || self.walks
    }
}
pub fn contact_steps(
    w: &crate::world::World,
    before: [f64; 3],
    end: [f64; 3],
    pose: crate::world::PlayerPose,
    fall: f64,
    walks: bool,
    descending: bool,
) -> u16 {
    use crate::world::POWDER_SNOW;
    // Source uses the movement's swept player AABB with a tiny inward epsilon.
    let eps = 1e-5f32 as f64;
    let radius = 0.3f32 as f64;
    let height = pose.height() as f64;
    let mins = [-radius + eps, eps, -radius + eps];
    let maxs = [radius - eps, height - eps, radius - eps];
    let d = std::array::from_fn::<_, 3, _>(|i| end[i] - before[i]);
    let lo = std::array::from_fn::<_, 3, _>(|i| (before[i].min(end[i]) + mins[i]).floor() as i32);
    let hi = std::array::from_fn::<_, 3, _>(|i| (before[i].max(end[i]) + maxs[i]).floor() as i32);
    let mut steps = Vec::<f64>::new();
    for x in lo[0]..=hi[0] {
        for y in lo[1]..=hi[1] {
            for z in lo[2]..=hi[2] {
                if w.get(x, y, z) != POWDER_SNOW {
                    continue;
                }
                let h = collision_height(fall, end[1] - y as f64, walks, descending, false, false);
                let h = if h == 0. { 1. } else { h };
                let a = [x as f64, y as f64, z as f64];
                let size = [1., h, 1.];
                let (mut enter, mut leave) = (0f64, 1f64);
                let mut hits = true;
                for i in 0..3 {
                    let lower = a[i] - maxs[i];
                    let upper = a[i] + size[i] - mins[i];
                    if d[i] == 0. {
                        if before[i] <= lower || before[i] >= upper {
                            hits = false;
                            break;
                        }
                    } else {
                        let t = (lower - before[i]) / d[i];
                        let u = (upper - before[i]) / d[i];
                        enter = enter.max(t.min(u));
                        leave = leave.min(t.max(u));
                        if enter >= leave {
                            hits = false;
                            break;
                        }
                    }
                }
                if hits && !steps.iter().any(|v| (*v - enter).abs() < 1e-8) {
                    steps.push(enter);
                }
            }
        }
    }
    steps.len().min(16) as u16
}
pub fn freeze_steps(ticks: u16, steps: u16, can_freeze: bool) -> u16 {
    if steps > 0 && can_freeze {
        ticks.saturating_add(steps).min(FULL_FREEZE)
    } else {
        ticks.saturating_sub(2)
    }
}
pub fn verify_travel(path: &Path) -> Result<String, String> {
    use crate::{
        travel::{self, Travel},
        world::*,
    };
    let mut world = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![AIR],
        },
    );
    for x in -3..=3 {
        for z in -4..=10 {
            world.edits.insert((x, 100, z), STONE);
            if (2..=8).contains(&z) {
                for y in 101..=102 {
                    world.edits.insert((x, y, z), POWDER_SNOW);
                }
            }
        }
    }
    let mut state = Travel {
        pos: [0.; 3],
        velocity: [0.; 3],
        grounded: false,
        pose: PlayerPose::Standing,
        swimming: false,
        fall_distance: 0.,
        snow: SnowState::default(),
    };
    let mut case = 0;
    let mut count = 0;
    let mut max = 0f64;
    for row in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = row.split_whitespace().collect::<Vec<_>>();
        let n = |i: usize| v[i].parse::<f64>().unwrap();
        match v[0] {
            "S" => {
                case = v[1].parse::<usize>().unwrap();
                state = Travel {
                    pos: [n(2), n(3), n(4)],
                    velocity: [0., -0.08 * 0.98f32 as f64, 0.],
                    grounded: case == 0,
                    pose: PlayerPose::Standing,
                    swimming: false,
                    fall_distance: 0.,
                    snow: SnowState {
                        walks: case == 2,
                        ..Default::default()
                    },
                }
            }
            "T" => {
                let tick = v[1].parse::<usize>().unwrap();
                let before = state.pos;
                travel::step(
                    &world,
                    &mut state,
                    0.,
                    [
                        0.,
                        if case == 0 && tick < 70 {
                            0.98f32 as f64
                        } else {
                            0.
                        },
                    ],
                    false,
                    false,
                    true,
                    false,
                );
                let steps = contact_steps(
                    &world,
                    before,
                    state.pos,
                    state.pose,
                    state.fall_distance,
                    state.snow.walks,
                    false,
                );
                state.snow.inside = steps > 0;
                state.snow.stuck = state.snow.inside
                    && world.get(
                        state.pos[0].floor() as i32,
                        state.pos[1].floor() as i32,
                        state.pos[2].floor() as i32,
                    ) == POWDER_SNOW;
                state.snow.frozen = freeze_steps(state.snow.frozen, steps, !state.snow.walks);
                let delta = state
                    .pos
                    .into_iter()
                    .chain(state.velocity)
                    .zip((2..8).map(n))
                    .map(|(a, b)| (a - b).abs())
                    .fold(0f64, f64::max);
                max = max.max(delta);
                if delta > 1e-6
                    || state.grounded != (v[8] == "true")
                    || state.snow.frozen != v[9].parse::<u16>().unwrap()
                    || state.snow.inside != (v[10] == "true")
                    || state.snow.stuck != (n(12) != 0.)
                {
                    return Err(format!(
                        "Powder snow source movement case={case} tick={tick} error={delta} native={state:?} source={row}"
                    ));
                }
                count += 1;
            }
            _ => return Err("Unknown snow travel record".into()),
        }
    }
    if count != 300 {
        return Err(format!("Incomplete powder travel samples {count}"));
    }
    Ok(format!(
        "source_powder_travel_ticks={count}\nsource_powder_travel_max_error={max}\nsource_powder_travel_mismatches=0\n"
    ))
}
#[test]
fn source_powder_travel_if_supplied() {
    let Ok(p) = std::env::var("XYO_POWDER_TRAVEL_REFERENCE") else {
        return;
    };
    println!("{}", verify_travel(Path::new(&p)).unwrap())
}
#[test]
fn actual_powder_snow_survival_bucket_and_save() {
    use crate::world::*;
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![STONE; 165],
        },
    );
    for x in -1..=1 {
        for z in -1..=1 {
            for y in 101..=102 {
                assert!(w.set((x, y, z), POWDER_SNOW));
            }
        }
    }
    let mut p = w.spawn();
    p.x = 0.5;
    p.y = 101.;
    p.z = 0.5;
    p.motion_position = Some([0.5, 101., 0.5]);
    p.motion_velocity = Some([0., -0.08 * 0.98f32 as f64, 0.]);
    p.grounded = true;
    p.food = 10;
    p.saturation = 0.;
    for _ in 0..160 {
        w.travel_tick_controls(&mut p, 0., 0., false, false, false, true);
    }
    assert_eq!(p.snow.frozen, FULL_FREEZE);
    assert!(p.snow.inside && p.snow.stuck);
    assert_eq!(p.health, 19.);
    let tmp = std::env::temp_dir().join(format!("xyocraft-powder-test-{}.xyo", std::process::id()));
    w.save(&tmp, &p).unwrap();
    let (mut loaded, mut q) = World::restore(&tmp).unwrap();
    assert_eq!(p.snow, q.snow);
    assert_eq!(q.health, 19.);
    assert_eq!(loaded.get(0, 101, 0), POWDER_SNOW);
    // Actual right-click bucket pickup and replacement, no direct inventory shortcut.
    q.x = 0.5;
    q.y = 103.;
    q.z = 0.5;
    q.motion_position = Some([0.5, 103., 0.5]);
    q.pitch = -90.;
    q.selected = 0;
    q.set_inventory_stack(27, ItemStack::new(BUCKET, 1));
    assert!(loaded.interact_item(&mut q, true));
    assert_eq!(q.hotbar[0], POWDER_SNOW_BUCKET);
    assert_eq!(loaded.get(0, 102, 0), AIR);
    assert!(loaded.interact_item(&mut q, true));
    assert_eq!(q.hotbar[0], BUCKET);
    assert_eq!(loaded.get(0, 102, 0), POWDER_SNOW);
    std::fs::remove_file(tmp).unwrap();
}
