//! Collision geometry from source 26.4.1 axis sweep and ascending step-height evaluation.
//! This is not yet the complete original travel/input/gravity implementation.
use crate::world::*;
use std::path::Path;
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub min: [f64; 3],
    pub max: [f64; 3],
}
const EPS: f64 = 1e-7;
impl Bounds {
    pub fn player(x: f64, y: f64, z: f64) -> Self {
        Self::player_pose(x, y, z, PlayerPose::Standing)
    }
    pub fn player_pose(x: f64, y: f64, z: f64, pose: PlayerPose) -> Self {
        let half = (0.6f32 / 2.) as f64;
        Self {
            min: [x - half, y, z - half],
            max: [x + half, y + pose.height() as f64, z + half],
        }
    }
    fn moved(self, d: [f64; 3]) -> Self {
        Self {
            min: std::array::from_fn(|i| self.min[i] + d[i]),
            max: std::array::from_fn(|i| self.max[i] + d[i]),
        }
    }
    pub(crate) fn expanded(self, d: [f64; 3]) -> Self {
        Self {
            min: std::array::from_fn(|i| self.min[i] + d[i].min(0.)),
            max: std::array::from_fn(|i| self.max[i] + d[i].max(0.)),
        }
    }
    fn intersects(self, a: Self) -> bool {
        (0..3).all(|i| self.max[i] > a.min[i] + EPS && self.min[i] < a.max[i] - EPS)
    }
}
/// Source BlockItem.canPlace uses placement-entity obstruction BEFORE block
/// mutation. Current narrow redstone full-cube route checks this player AABB.
pub(crate) fn full_block_placement_unobstructed(pos:[f64;3],pose:PlayerPose,q:Pos)->bool{
    let actor=Bounds::player_pose(pos[0],pos[1],pos[2],pose);
    let min=[q.0 as f64,q.1 as f64,q.2 as f64];
    let block=Bounds{min,max:min.map(|v|v+1.)};
    !actor.intersects(block)
}
/// Source BlockItem placement checks the actual proposed collision shape,
/// not its selection box or a surrogate full cube. Scoped caller: big dripleaf
/// head and (future separately verified) cactus inset.
pub(crate) fn placement_shapes_unobstructed(pos:[f64;3],pose:PlayerPose,q:Pos,shapes:&[Box3])->bool{
    let actor=Bounds::player_pose(pos[0],pos[1],pos[2],pose);let offset=[q.0 as f64,q.1 as f64,q.2 as f64];
    shapes.iter().all(|(lo,hi)|!actor.intersects(Bounds{min:std::array::from_fn(|i|offset[i]+lo[i]as f64),max:std::array::from_fn(|i|offset[i]+hi[i]as f64)}))
}
pub fn sweep(b: Bounds, d: [f64; 3], boxes: &[Bounds]) -> [f64; 3] {
    if boxes.is_empty() {
        return d;
    }
    let mut moved = [0.; 3];
    let order = if d[0].abs() < d[2].abs() {
        [1, 2, 0]
    } else {
        [1, 0, 2]
    };
    for axis in order {
        let mut v = d[axis];
        if v == 0. {
            continue;
        }
        let bb = b.moved(moved);
        for shape in boxes {
            if v.abs() < EPS {
                v = 0.;
                break;
            }
            if !(0..3)
                .filter(|&i| i != axis)
                .all(|i| bb.max[i] > shape.min[i] + EPS && bb.min[i] < shape.max[i] - EPS)
            {
                continue;
            }
            if v > 0. {
                let gap = shape.min[axis] - bb.max[axis];
                if gap >= -EPS {
                    v = v.min(gap);
                }
            } else {
                let gap = shape.max[axis] - bb.min[axis];
                if gap <= EPS {
                    v = v.max(gap);
                }
            }
        }
        moved[axis] = v;
    }
    moved
}
pub(crate) fn groups(w: &World, b: Bounds, filter: bool) -> Vec<Bounds> {
    groups_snow(w, b, filter, None)
}
pub(crate) fn drop_groups(w: &World, b: Bounds, feet: f64, fall: f64) -> Vec<Bounds> {
    groups_snow(w, b, false, Some((feet, fall, false, false)))
}
fn groups_snow(
    w: &World,
    b: Bounds,
    filter: bool,
    context: Option<(f64, f64, bool, bool)>,
) -> Vec<Bounds> {
    let mut out = Vec::new();
    for z in (b.min[2].floor() as i32 - 1)..=(b.max[2].floor() as i32 + 1) {
        for x in (b.min[0].floor() as i32 - 1)..=(b.max[0].floor() as i32 + 1) {
            for y in (b.min[1].floor() as i32 - 1)..=(b.max[1].floor() as i32 + 1) {
                let v = w.get(x, y, z);
                if v == POWDER_SNOW {
                    let height = context.map_or(0., |(feet, fall, boots, descending)| {
                        crate::powder::collision_height(
                            fall,
                            feet - y as f64,
                            boots,
                            descending,
                            false,
                            false,
                        )
                    });
                    if height > 0. {
                        let a = Bounds {
                            min: [x as f64, y as f64, z as f64],
                            max: [x as f64 + 1., y as f64 + height, z as f64 + 1.],
                        };
                        if !filter || b.intersects(a) {
                            out.push(a)
                        }
                    }
                    continue;
                }
                if plant(v) && !crate::cactus::is_cactus(v) {
                    continue;
                }
                let g = w
                    .collision_boxes((x, y, z))
                    .into_iter()
                    .flatten()
                    .map(|(a, mut c)| {
                        if crate::wet_fence_stairs::is_fence(v) {
                            c[1] = 1.5;
                        } else if v == crate::world::MUD {
                            c[1] = 0.875;
                        }
                        let p = [x as f64, y as f64, z as f64];
                        Bounds {
                            min: std::array::from_fn(|i| p[i] + a[i] as f64),
                            max: std::array::from_fn(|i| p[i] + c[i] as f64),
                        }
                    })
                    .collect::<Vec<_>>();
                if !filter || g.iter().any(|s| b.intersects(*s)) {
                    out.extend(g);
                }
            }
        }
    }
    out
}
pub fn pose_fits(w: &World, pos: [f64; 3], pose: PlayerPose) -> bool {
    let mut b = Bounds::player_pose(pos[0], pos[1], pos[2], pose);
    for i in 0..3 {
        b.min[i] += EPS;
        b.max[i] -= EPS;
    }
    groups(w, b, true).is_empty()
}
pub fn body_free(w: &World, pos: [f64; 3], pose: PlayerPose) -> bool {
    let b = Bounds::player_pose(pos[0], pos[1], pos[2], pose);
    if !groups(w, b, true).is_empty() {
        return false;
    }
    for x in b.min[0].floor() as i32..b.max[0].ceil() as i32 {
        for y in b.min[1].floor() as i32..b.max[1].ceil() as i32 {
            for z in b.min[2].floor() as i32..b.max[2].ceil() as i32 {
                if contained_fluid(w.get(x, y, z)).is_some() {
                    return false;
                }
            }
        }
    }
    true
}
/// Source Player.maybeBackOffFromEdge: test support under the swept horizontal footprint,
/// reducing by 0.05 until movement stays on ground. This does not alter the stored input velocity.
pub fn sneak_backoff(
    w: &World,
    pos: [f64; 3],
    pose: PlayerPose,
    d: [f64; 3],
    shift: bool,
    grounded: bool,
    fall_distance: f64,
) -> [f64; 3] {
    let step = 0.6f32 as f64;
    if !shift || d[1] > 0. {
        return d;
    }
    let bbox = Bounds::player_pose(pos[0], pos[1], pos[2], pose);
    let can_fall = |x: f64, z: f64, depth: f64| {
        let b = Bounds {
            min: [
                bbox.min[0] + EPS + x,
                bbox.min[1] - depth - EPS,
                bbox.min[2] + EPS + z,
            ],
            max: [bbox.max[0] - EPS + x, bbox.min[1], bbox.max[2] - EPS + z],
        };
        groups(w, b, true).is_empty()
    };
    if !(grounded || fall_distance < step && !can_fall(0., 0., step - fall_distance)) {
        return d;
    }
    let (mut x, mut z) = (d[0], d[2]);
    let sx = x.signum() * 0.05;
    let sz = z.signum() * 0.05;
    while x != 0. && can_fall(x, 0., step) {
        if x.abs() <= 0.05 {
            x = 0.;
            break;
        }
        x -= sx;
    }
    while z != 0. && can_fall(0., z, step) {
        if z.abs() <= 0.05 {
            z = 0.;
            break;
        }
        z -= sz;
    }
    while x != 0. && z != 0. && can_fall(x, z, step) {
        x = if x.abs() <= 0.05 { 0. } else { x - sx };
        z = if z.abs() <= 0.05 { 0. } else { z - sz };
    }
    [x, d[1], z]
}
pub fn verify_sneak(path: &Path) -> Result<String, String> {
    let s = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut rows, mut mismatches, mut changed, mut air_changed, mut max_error) =
        (0, 0, 0, 0, 0f64);
    for l in s.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        if p.len() != 65 {
            return Err(format!("Bad sneak row length {}", p.len()));
        }
        let n = |i: usize| p[i].parse::<f64>().map_err(|e| e.to_string());
        let pose = PlayerPose::parse(p[2]).ok_or("Invalid pose")?;
        let pos = [n(6)?, n(7)?, n(8)?];
        let d = [n(9)?, n(10)?, n(11)?];
        let expected = [n(12)?, n(13)?, n(14)?];
        let mut w = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![AIR],
            },
        );
        let mut i = 15;
        for x in -2..=2 {
            for y in -1..=0 {
                for z in -2..=2 {
                    let id = match n(i)? as u8 {
                        0 => AIR,
                        1 => STONE,
                        2 => SLAB_BOTTOM,
                        3 => SLAB_TOP,
                        _ => return Err("Invalid sneak fixture block".into()),
                    };
                    if id != AIR {
                        w.edits.insert((x + 15, y + 101, z + 8), id);
                    }
                    i += 1;
                }
            }
        }
        let actual = sneak_backoff(&w, pos, pose, d, p[3] == "true", p[4] == "true", n(5)?);
        changed += (d != expected) as usize;
        air_changed += (d != expected && p[4] != "true") as usize;
        let err = (0..3)
            .map(|i| (actual[i] - expected[i]).abs())
            .fold(0f64, f64::max);
        max_error = max_error.max(err);
        if err > 1e-9 {
            mismatches += 1;
            if mismatches <= 8 {
                eprintln!("sneak row {rows} got={actual:?} expected={expected:?} motion={d:?}");
            }
        }
        rows += 1;
    }
    if rows != 2048 || mismatches != 0 {
        return Err(format!(
            "sneak rows={rows} mismatch={mismatches} changed={changed} airborne={air_changed} max_error={max_error}"
        ));
    }
    Ok(format!(
        "source_sneak_cases={rows}\nsource_sneak_mismatches={mismatches}\nsource_sneak_adjusted_cases={changed}\nsource_sneak_airborne_adjusted={air_changed}\nmax_error={max_error}\n"
    ))
}
pub fn resolve(w: &World, b: Bounds, d: [f64; 3], ground: bool, max_step: f32) -> [f64; 3] {
    resolve_snow(w, b, d, ground, max_step, None)
}
pub fn resolve_snow(
    w: &World,
    b: Bounds,
    d: [f64; 3],
    ground: bool,
    max_step: f32,
    context: Option<(f64, f64, bool, bool)>,
) -> [f64; 3] {
    if d == [0.; 3] {
        return d;
    }
    let boxes = groups_snow(w, b.expanded(d), true, context);
    let clip = sweep(b, d, &boxes);
    let landed = d[1] != clip[1] && d[1] < 0.;
    if max_step <= 0. || !landed && !ground || d[0] == clip[0] && d[2] == clip[2] {
        return clip;
    }
    let base = if landed {
        b.moved([0., clip[1], 0.])
    } else {
        b
    };
    let mut broad = base.expanded([d[0], max_step as f64, d[2]]);
    if !landed {
        broad = broad.expanded([0., -0.000009999999747378752, 0.]);
    }
    let step_boxes = groups_snow(w, broad, true, context);
    let mut heights = Vec::new();
    for s in &step_boxes {
        for coord in [s.min[1], s.max[1]] {
            let h = (coord - base.min[1]) as f32;
            if h >= 0. && h <= max_step && h != clip[1] as f32 {
                heights.push(h);
            }
        }
    }
    heights.sort_by(f32::total_cmp);
    heights.dedup();
    let dist = |v: [f64; 3]| v[0] * v[0] + v[2] * v[2];
    for h in heights {
        let step = sweep(base, [d[0], h as f64, d[2]], &step_boxes);
        if dist(step) > dist(clip) {
            return [step[0], step[1] - (b.min[1] - base.min[1]), step[2]];
        }
    }
    clip
}
pub fn verify(path: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut cases, mut pure_mis, mut step_mis, mut step_used, mut max_error) = (0, 0, 0, 0, 0f64);
    for line in text.lines() {
        let a = line.split('\t').collect::<Vec<_>>();
        if a.len() != 122 {
            return Err(format!("Invalid collision row {}", a.len()));
        }
        let n = |i: usize| a[i].parse::<f64>().map_err(|e| e.to_string());
        let b = Bounds {
            min: [n(6)?, n(7)?, n(8)?],
            max: [n(9)?, n(10)?, n(11)?],
        };
        let d = [n(12)?, n(13)?, n(14)?];
        let expected = [n(15)?, n(16)?, n(17)?];
        let expected_step = [n(18)?, n(19)?, n(20)?];
        let mut w = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![AIR],
            },
        );
        let mut i = 22;
        for y in -1..=2 {
            for z in -2..=2 {
                for x in -2..=2 {
                    let id = match n(i)? as u8 {
                        0 => AIR,
                        1 => STONE,
                        2 => SLAB_BOTTOM,
                        3 => SLAB_TOP,
                        4 => FENCE,
                        c @ 5..=12 => stair_id((c - 5) as usize % 4, c >= 9),
                        _ => return Err("Invalid collision block".into()),
                    };
                    if id != AIR {
                        w.set((15 + x, 100 + y, 8 + z), id);
                    }
                    i += 1;
                }
            }
        }
        let clip = sweep(
            b,
            d,
            &groups(
                &w,
                Bounds {
                    min: [13., 99., 6.],
                    max: [17.99, 102.99, 10.99],
                },
                false,
            ),
        );
        let step = resolve(&w, b, d, a[2] == "true", n(21)? as f32);
        step_used += (expected_step != expected) as usize;
        for (i, (got, want)) in [(clip, expected), (step, expected_step)]
            .into_iter()
            .enumerate()
        {
            let err = (0..3)
                .map(|k| (got[k] - want[k]).abs())
                .fold(0f64, f64::max);
            max_error = max_error.max(err);
            if err > 1e-9 {
                if i == 0 {
                    pure_mis += 1;
                } else {
                    step_mis += 1;
                }
                if pure_mis + step_mis <= 8 {
                    eprintln!(
                        "collision case {cases} part {i} got={got:?} expected={want:?} motion={d:?}"
                    );
                }
            }
        }
        cases += 1;
    }
    if cases != 2048 || pure_mis != 0 || step_mis != 0 {
        return Err(format!(
            "collision cases={cases} pure={pure_mis} step={step_mis} step_used={step_used} max_error={max_error}"
        ));
    }
    Ok(format!(
        "source_collision_cases={cases}\nsource_axis_sweep_mismatches={pure_mis}\nsource_step_up_mismatches={step_mis}\nsource_step_up_changed_cases={step_used}\nmax_error={max_error}\n"
    ))
}

pub fn verify_walk(path: &Path, out: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut w = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![AIR],
        },
    );
    for x in -2..=5 {
        for z in -2..=2 {
            w.set((x, 100, z), STONE);
        }
    }
    w.set((1, 101, 0), SLAB_BOTTOM);
    w.set((2, 101, 0), STONE);
    w.set((2, 102, 0), STONE);
    let mut player = Player {
        death_view: crate::death_camera::DeathView::default(), death_camera_previous_position: None,
        death_cause: crate::death_rule::Cause::Unknown,
        fire_ticks:0,extinguish_sound_cooldown:0,water_effect_random:None,water_entry:Default::default(),void_damage: crate::void_source::IsolatedVoidCooldown::default(),
        motion_position: None,
        motion_velocity: None,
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
        yaw: 90.,
        pitch: 0.,
        vy: 0.,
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
    let (mut rows, mut mismatch, mut max_error) = (0, 0, 0f64);
    for line in text.lines() {
        let p = line.split('\t').collect::<Vec<_>>();
        if p.len() != 6 {
            return Err("Bad walk fixture".into());
        }
        w.step(&mut player, 1., 0., false, false, 0.016);
        let actual = player.physical_position();
        for i in 0..3 {
            let e = p[i + 1].parse::<f64>().map_err(|e| e.to_string())?;
            let err = (actual[i] - e).abs();
            max_error = max_error.max(err);
            if err > 1e-7 {
                mismatch += 1;
                if mismatch <= 4 {
                    eprintln!("walk frame {rows} axis {i} {} != {e}", actual[i]);
                }
            }
        }
        if rows == 29 {
            let save = out.join("collision-precision-save.xyo");
            w.save(&save, &player).map_err(|e| e.to_string())?;
            let (restored, mut loaded) = World::restore(&save).map_err(|e| e.to_string())?;
            if loaded.physical_position() != player.physical_position() {
                return Err("Position precision lost after save".into());
            }
            loaded.grounded = player.grounded;
            loaded.vy = player.vy;
            w = restored;
            player = loaded;
        }
        rows += 1;
    }
    if rows != 50 || mismatch != 0 {
        return Err(format!(
            "walk frames={rows} mismatch={mismatch} max error={max_error}"
        ));
    }
    Ok(format!(
        "source_walk_fixture_frames={rows}\nsource_walk_position_mismatches={mismatch}\nsource_walk_max_error={max_error}\nf64_position_save_reopen=true\n"
    ))
}
