use crate::{palette, world};
use serde_json::json;
use sha1::{Digest, Sha1};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    path::Path,
};
type Result<T> = std::result::Result<T, String>;
const DIR: [(isize, isize, isize); 6] = [
    (1, 0, 0),
    (-1, 0, 0),
    (0, 1, 0),
    (0, -1, 0),
    (0, 0, 1),
    (0, 0, -1),
];
#[derive(Clone, Debug)]
pub struct Profile {
    state: palette::State,
    emission: u8,
    dampening: u8,
    sky_down: bool,
    can_occlude: bool,
    shape_occlusion: bool,
    solid_render: bool,
    air: bool,
    faces: [[u64; 4]; 6],
}
fn decode_mask(text: &str) -> Result<[u64; 4]> {
    if text.len() != 64 {
        return Err("Invalid face mask length".into());
    }
    let mut result = [0; 4];
    for (i, c) in text.chars().enumerate() {
        let n = c.to_digit(16).ok_or("Invalid face mask digit")? as u64;
        result[i / 16] |= n << (4 * (i % 16));
    }
    Ok(result)
}
pub(crate) fn parse_state(key: &str) -> Result<palette::State> {
    let mut props = BTreeMap::new();
    let name = if let Some((name, rest)) = key.split_once('[') {
        let list = rest.strip_suffix(']').ok_or("Invalid state key brackets")?;
        for item in list.split(',') {
            let (k, v) = item.split_once('=').ok_or("Invalid state property")?;
            if props.insert(k.to_owned(), v.to_owned()).is_some() {
                return Err("Duplicate property".into());
            }
        }
        name
    } else {
        key
    };
    let state = palette::State::new(name, props)?;
    if crate::registry::key(&state.name, &state.properties) != key {
        return Err("Noncanonical state key".into());
    }
    Ok(state)
}
fn parse_table(data: &str) -> Result<Vec<Profile>> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    let mut ids = BTreeSet::new();
    for l in data.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        if p.len() != 15 || p[0].parse::<usize>().ok() != Some(out.len()) {
            return Err("Invalid source block profile row".into());
        }
        let state = parse_state(p[1])?;
        if !seen.insert(p[1]) || !ids.insert(state.id) {
            return Err("Duplicate source state or hash collision".into());
        }
        let int = |i: usize| {
            p[i].parse::<u8>()
                .ok()
                .filter(|&n| n <= 15)
                .ok_or("Light level outside range")
        };
        let flag = |i: usize| {
            p[i].parse::<bool>()
                .map_err(|_| "Invalid light profile flag")
        };
        let mut faces = [[0; 4]; 6];
        for d in 0..6 {
            faces[d] = decode_mask(p[9 + d])?;
        }
        let profile = Profile {
            state,
            emission: int(2)?,
            dampening: int(3)?,
            sky_down: flag(4)?,
            can_occlude: flag(5)?,
            shape_occlusion: flag(6)?,
            solid_render: flag(7)?,
            air: flag(8)?,
            faces,
        };
        if (!profile.can_occlude || !profile.shape_occlusion)
            && faces.iter().any(|m| m.iter().any(|&n| n != 0))
        {
            return Err("Non-shape state has light occlusion mask".into());
        }
        out.push(profile);
        if out.len() > 4096 {
            return Err("Light profile limit".into());
        }
    }
    if out.is_empty() {
        return Err("Missing block profiles".into());
    }
    Ok(out)
}
fn occluded(a: &Profile, b: &Profile, d: usize) -> bool {
    a.faces[d]
        .iter()
        .zip(b.faces[d ^ 1])
        .all(|(a, b)| *a | b == u64::MAX)
}
fn cost(a: &Profile, b: &Profile, d: usize) -> u8 {
    if occluded(a, b, d) {
        16
    } else {
        b.dampening.max(1)
    }
}
fn sky_edge(a: &Profile, b: &Profile) -> bool {
    b.dampening != 0 || occluded(a, b, 3)
}
fn index(dim: usize, x: usize, y: usize, z: usize) -> usize {
    (y * dim + z) * dim + x
}
fn spread(
    profiles: &[Profile],
    cells: &[usize],
    dim: usize,
    height: usize,
    sources: &[u8],
) -> Vec<u8> {
    let mut levels = sources.to_vec();
    let mut q = VecDeque::new();
    for (i, &v) in levels.iter().enumerate() {
        if v > 0 {
            q.push_back(i);
        }
    }
    while let Some(i) = q.pop_front() {
        let x = (i % dim) as isize;
        let z = (i / dim % dim) as isize;
        let y = (i / (dim * dim)) as isize;
        for (d, (dx, dy, dz)) in DIR.into_iter().enumerate() {
            let (nx, ny, nz) = (x + dx, y + dy, z + dz);
            if nx < 0
                || ny < 0
                || nz < 0
                || nx >= dim as isize
                || ny >= height as isize
                || nz >= dim as isize
            {
                continue;
            }
            let j = index(dim, nx as usize, ny as usize, nz as usize);
            let v = levels[i].saturating_sub(cost(&profiles[cells[i]], &profiles[cells[j]], d));
            if v > levels[j] {
                levels[j] = v;
                q.push_back(j);
            }
        }
    }
    levels
}
fn read(path: &Path, max: usize) -> Result<Vec<u8>> {
    let size = std::fs::metadata(path).map_err(|e| e.to_string())?.len();
    if size > max as u64 {
        return Err("Reference fixture exceeds size limit".into());
    }
    std::fs::read(path).map_err(|e| e.to_string())
}
pub fn verify(dir: &Path, output: &Path) -> Result<String> {
    let state_bytes = read(&dir.join("states.tsv"), 2 * 1024 * 1024)?;
    let states = parse_table(std::str::from_utf8(&state_bytes).map_err(|e| e.to_string())?)?;
    let lookup = states
        .iter()
        .enumerate()
        .map(|(i, s)| (crate::registry::key(&s.state.name, &s.state.properties), i))
        .collect::<BTreeMap<_, _>>();
    let names = states
        .iter()
        .map(|p| p.state.name.as_str())
        .collect::<BTreeSet<_>>();
    let native_names = (0..=world::MAX_BLOCK)
        .map(|b| palette::game_state(b).name.as_str())
        .collect::<BTreeSet<_>>();
    for b in 0..=world::MAX_BLOCK {
        let s = palette::game_state(b);
        if !lookup.contains_key(&crate::registry::key(&s.name, &s.properties)) {
            return Err(format!("Missing native state {}", s.name));
        }
    }
    for facing in world::FACING {
        for half in ["top", "bottom"] {
            for shape in world::SHAPES {
                let k = format!(
                    "minecraft:oak_stairs[facing={facing},half={half},shape={shape},waterlogged=false]"
                );
                if !lookup.contains_key(&k) {
                    return Err("Missing stair state".into());
                }
            }
        }
    }
    for m in 0..16 {
        let flag = |i| if m & (1 << i) != 0 { "true" } else { "false" };
        let k = format!(
            "minecraft:oak_fence[east={},north={},south={},waterlogged=false,west={}]",
            flag(1),
            flag(0),
            flag(2),
            flag(3)
        );
        if !lookup.contains_key(&k) {
            return Err("Missing fence state".into());
        }
    }
    let pairs = read(&dir.join("pairs.bin"), 64 * 1024 * 1024)?;
    let expected = states.len() * states.len() * 6 * 3;
    if pairs.len() != expected {
        return Err("Invalid source pair oracle size".into());
    }
    let mut offset = 0;
    for a in &states {
        for b in &states {
            for d in 0..6 {
                let got = [
                    cost(a, b, d),
                    occluded(a, b, d) as u8,
                    (d == 3 && sky_edge(a, b)) as u8,
                ];
                if pairs[offset..offset + 3] != got {
                    return Err(format!(
                        "Source edge mismatch {} -> {} direction {d}: {:?} != {:?}",
                        crate::registry::key(&a.state.name, &a.state.properties),
                        crate::registry::key(&b.state.name, &b.state.properties),
                        got,
                        &pairs[offset..offset + 3]
                    ));
                }
                offset += 3;
            }
        }
    }
    let fixture = read(&dir.join("fixture.bin"), 1024 * 1024)?;
    if fixture.len() < 8 {
        return Err("Truncated propagation fixture".into());
    }
    let dim = u32::from_be_bytes(fixture[0..4].try_into().unwrap()) as usize;
    let height = u32::from_be_bytes(fixture[4..8].try_into().unwrap()) as usize;
    if dim == 0 || height == 0 || dim > 64 || height > 64 {
        return Err("Invalid propagation fixture dimensions".into());
    }
    let len = dim * dim * height;
    if fixture.len() != 8 + len * 10 {
        return Err("Invalid propagation fixture size".into());
    }
    let mut sections = Vec::new();
    for field in 0..5 {
        sections.push(
            fixture[8 + field * len * 2..8 + (field + 1) * len * 2]
                .chunks_exact(2)
                .map(|x| u16::from_be_bytes(x.try_into().unwrap()) as usize)
                .collect::<Vec<_>>(),
        );
    }
    let cells = &sections[0];
    if cells.iter().any(|&i| i >= states.len()) || sections[1..].iter().flatten().any(|&x| x > 15) {
        return Err("Invalid fixture cell/light value".into());
    }
    let block_sources = cells
        .iter()
        .map(|&i| states[i].emission)
        .collect::<Vec<_>>();
    let mut sky_sources = vec![0; len];
    let air = *lookup.get("minecraft:air").ok_or("Missing air")?;
    for x in 0..dim {
        for z in 0..dim {
            let mut above = air;
            for y in (0..height).rev() {
                let i = index(dim, x, y, z);
                let cur = cells[i];
                if sky_edge(&states[above], &states[cur]) {
                    break;
                }
                sky_sources[i] = 15;
                above = cur;
            }
        }
    }
    let check = |a: &[u8], b: &[usize]| a.iter().map(|&v| v as usize).eq(b.iter().copied());
    if !check(&block_sources, &sections[1]) || !check(&sky_sources, &sections[2]) {
        return Err("Source seed mismatch".into());
    }
    let block = spread(&states, cells, dim, height, &block_sources);
    let sky = spread(&states, cells, dim, height, &sky_sources);
    if !check(&block, &sections[3]) || !check(&sky, &sections[4]) {
        return Err("Bounded source transition fixture propagation mismatch".into());
    }
    let metadata=states.iter().map(|p|json!({"state":p.state.json(),"emission":p.emission,"dampening":p.dampening,"propagates_skylight_down":p.sky_down,"can_occlude":p.can_occlude,"shape_occlusion":p.shape_occlusion,"solid_render":p.solid_render,"air":p.air})).collect::<Vec<_>>();
    let out = json!({"width":dim,"height":height,"depth":dim,"states":metadata,"cells":cells,"block_sources":block_sources,"sky_sources":sky_sources,"block":block,"sky":sky,"live_world_integrated":false});
    std::fs::write(
        output.join("bounded-light-propagation.json"),
        serde_json::to_vec_pretty(&out).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(format!(
        "source_profiles={}\nsource_names={}\nplayable_names_plus_air={}\nstate_table_sha1={:x}\npair_oracle_sha1={:x}\ndirectional_pairs={} PASS\nsource_skylight_blocking=PASS\nfixture_dimensions={dim}x{height}x{dim}\nfixture_cells={len}\nblock_source_and_propagation=PASS\nsky_source_and_propagation=PASS\nfixture_scope=bounded_graph_with_original_java_transition_oracle_not_full_java_light_engine\nlive_world_light_propagation=not_integrated\n",
        states.len(),
        names.len(),
        native_names.len(),
        Sha1::digest(&state_bytes),
        Sha1::digest(&pairs),
        offset / 3
    ))
}
struct Volume {
    w: usize,
    h: usize,
    d: usize,
    min_x: i32,
    min_y: i32,
    min_z: i32,
}
impl Volume {
    fn len(&self) -> usize {
        self.w * self.h * self.d
    }
    fn at(&self, x: i32, y: i32, z: i32) -> Option<usize> {
        let x = x - self.min_x;
        let y = y - self.min_y;
        let z = z - self.min_z;
        if x < 0 || y < 0 || z < 0 || x >= self.w as i32 || y >= self.h as i32 || z >= self.d as i32
        {
            return None;
        }
        Some((y as usize * self.d + z as usize) * self.w + x as usize)
    }
    fn neighbors(&self, i: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
        let x = (i % self.w) as i32 + self.min_x;
        let z = (i / self.w % self.d) as i32 + self.min_z;
        let y = (i / (self.w * self.d)) as i32 + self.min_y;
        DIR.iter().enumerate().filter_map(move |(d, (dx, dy, dz))| {
            self.at(x + *dx as i32, y + *dy as i32, z + *dz as i32)
                .map(|j| (d, j))
        })
    }
}
fn source_layers(
    v: &Volume,
    profiles: &[Profile],
    cells: &[usize],
    air: usize,
) -> (Vec<u8>, Vec<u8>) {
    let block = cells.iter().map(|&i| profiles[i].emission).collect();
    let mut sky = vec![0; v.len()];
    for x in 0..v.w {
        for z in 0..v.d {
            let mut above = air;
            for y in (0..v.h).rev() {
                let i = (y * v.d + z) * v.w + x;
                let cur = cells[i];
                if sky_edge(&profiles[above], &profiles[cur]) {
                    break;
                }
                sky[i] = 15;
                above = cur;
            }
        }
    }
    (block, sky)
}
fn full_volume(v: &Volume, profiles: &[Profile], cells: &[usize], sources: &[u8]) -> Vec<u8> {
    let mut levels = sources.to_vec();
    let mut q = VecDeque::new();
    for (i, &l) in levels.iter().enumerate() {
        if l > 0 {
            q.push_back(i);
        }
    }
    while let Some(i) = q.pop_front() {
        for (d, j) in v.neighbors(i) {
            let level = levels[i].saturating_sub(cost(&profiles[cells[i]], &profiles[cells[j]], d));
            if level > levels[j] {
                levels[j] = level;
                q.push_back(j);
            }
        }
    }
    levels
}
fn update_volume(
    v: &Volume,
    profiles: &[Profile],
    cells: &[usize],
    sources: &[u8],
    before_cells: &[usize],
    before_sources: &[u8],
    levels: &mut [u8],
) -> Result<usize> {
    let mut q = VecDeque::new();
    let mut queued = vec![false; v.len()];
    let push = |i: usize, q: &mut VecDeque<usize>, queued: &mut [bool]| {
        if !queued[i] {
            queued[i] = true;
            q.push_back(i);
        }
    };
    for i in 0..v.len() {
        if cells[i] != before_cells[i] || sources[i] != before_sources[i] {
            push(i, &mut q, &mut queued);
            for (_, j) in v.neighbors(i) {
                push(j, &mut q, &mut queued);
            }
        }
    }
    let mut processed = 0;
    while let Some(i) = q.pop_front() {
        queued[i] = false;
        processed += 1;
        if processed > v.len() * 32 {
            return Err("Native light relaxation exceeded convergence limit".into());
        }
        let mut target = sources[i];
        for (d, j) in v.neighbors(i) {
            target = target.max(levels[j].saturating_sub(cost(
                &profiles[cells[j]],
                &profiles[cells[i]],
                d ^ 1,
            )));
        }
        if target != levels[i] {
            levels[i] = target;
            for (_, j) in v.neighbors(i) {
                push(j, &mut q, &mut queued);
            }
        }
    }
    Ok(processed)
}
fn central(v: &Volume, levels: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(512 * v.h);
    for y in 0..v.h as i32 {
        for z in 0..16 {
            for x in 0..32 {
                result.push(levels[v.at(x, y, z).unwrap()]);
            }
        }
    }
    result
}
fn central_raw(v: &Volume, levels: &[u8]) -> Result<Vec<u8>> {
    let mut result = Vec::with_capacity(4096);
    for cx in 0..2 {
        let mut layer = crate::lightdata::Layer::filled(0);
        for y in 0..16 {
            for z in 0..16 {
                for x in 0..16 {
                    let i = v.at(cx * 16 + x, y, z).unwrap();
                    layer.set(x as usize, y as usize, z as usize, levels[i])?;
                }
            }
        }
        result.extend_from_slice(layer.bytes());
    }
    Ok(result)
}
pub fn verify_queue(profile_dir: &Path, queue_dir: &Path, output: &Path) -> Result<String> {
    let profile_bytes = read(&profile_dir.join("states.tsv"), 2 * 1024 * 1024)?;
    let profiles = parse_table(std::str::from_utf8(&profile_bytes).map_err(|e| e.to_string())?)?;
    let air = profiles
        .iter()
        .position(|p| p.state.name == "minecraft:air")
        .ok_or("Missing air state")?;
    let data = read(&queue_dir.join("queue-stages.bin"), 2 * 1024 * 1024)?;
    if data.len() < 24 {
        return Err("Truncated queue reference".into());
    }
    let header = data[..24]
        .chunks_exact(4)
        .map(|a| i32::from_be_bytes(a.try_into().unwrap()))
        .collect::<Vec<_>>();
    if header != [64, 16, 48, -16, -16, 7] {
        return Err(format!("Unexpected queue fixture header {header:?}"));
    }
    let volume = Volume {
        w: 64,
        h: 16,
        d: 48,
        min_x: -16,
        min_y: 0,
        min_z: -16,
    };
    let count = volume.len();
    let stage_bytes = 4 + count * 2 + 2 * (8192 + 4096);
    if data.len() != 24 + 7 * stage_bytes {
        return Err("Invalid queue reference length".into());
    }
    let mut block = vec![0; count];
    let mut sky = vec![0; count];
    let mut prior_cells = vec![air; count];
    let mut prior_block = vec![0; count];
    let mut prior_sky = vec![0; count];
    let names = [
        "baseline",
        "torch_add_x15",
        "barrier_add_x16_sky_roof_close",
        "torch_remove",
        "glowstone_add_x16",
        "roof_reopen_x16",
        "glowstone_remove",
    ];
    let mut results = Vec::new();
    let mut report = String::new();
    for s in 0..7 {
        let start = 24 + s * stage_bytes;
        let id = u32::from_be_bytes(data[start..start + 4].try_into().unwrap()) as usize;
        if id != s {
            return Err("Queue stage order mismatch".into());
        }
        let cells = data[start + 4..start + 4 + count * 2]
            .chunks_exact(2)
            .map(|a| u16::from_be_bytes(a.try_into().unwrap()) as usize)
            .collect::<Vec<_>>();
        if cells.iter().any(|&i| i >= profiles.len()) {
            return Err("Invalid queue state index".into());
        }
        let (bs, ss) = source_layers(&volume, &profiles, &cells, air);
        let (b_ops, s_ops) = if s == 0 {
            block = full_volume(&volume, &profiles, &cells, &bs);
            sky = full_volume(&volume, &profiles, &cells, &ss);
            (0, 0)
        } else {
            let b = update_volume(
                &volume,
                &profiles,
                &cells,
                &bs,
                &prior_cells,
                &prior_block,
                &mut block,
            )?;
            let k = update_volume(
                &volume,
                &profiles,
                &cells,
                &ss,
                &prior_cells,
                &prior_sky,
                &mut sky,
            )?;
            if block != full_volume(&volume, &profiles, &cells, &bs)
                || sky != full_volume(&volume, &profiles, &cells, &ss)
            {
                return Err(format!(
                    "Native incremental/full recalculation mismatch stage {s}"
                ));
            }
            (b, k)
        };
        let field_start = start + 4 + count * 2;
        for (layer, levels) in [(0, &block), (1, &sky)] {
            let got = central(&volume, levels);
            let offset = field_start + layer * (8192 + 4096);
            let expected = &data[offset..offset + 8192];
            if got != expected {
                let first = got.iter().zip(expected).position(|(a, b)| a != b).unwrap();
                let mismatch = got.iter().zip(expected).filter(|(a, b)| a != b).count();
                return Err(format!(
                    "Original LevelLightEngine mismatch stage {s}, layer {layer}, {mismatch} cells, first x={} y={} z={} native={} source={}",
                    first % 32,
                    first / 512,
                    first / 32 % 16,
                    got[first],
                    expected[first]
                ));
            }
            if central_raw(&volume, levels)? != data[offset + 8192..offset + 8192 + 4096] {
                return Err(format!(
                    "Original raw section light bytes differ stage {s} layer {layer}"
                ));
            }
        }
        let bc = central(&volume, &block);
        let sc = central(&volume, &sky);
        results.push(json!({"stage":s,"name":names[s],"block":bc,"sky":sc,"block_queue_ops":b_ops,"sky_queue_ops":s_ops,"block_sum":bc.iter().map(|&n|n as u64).sum::<u64>(),"sky_sum":sc.iter().map(|&n|n as u64).sum::<u64>()}));
        report.push_str(&format!("stage={s} {} exact_cells_per_layer=8192 exact_raw_bytes_per_layer=4096 native_queue_visits={b_ops},{s_ops} PASS\n",names[s]));
        prior_cells = cells;
        prior_block = bs;
        prior_sky = ss;
    }
    std::fs::write(output.join("queue-stage-light-data.json"),serde_json::to_vec(&json!({"width":32,"height":16,"depth":16,"stages":results,"guard_chunk_columns":12,"live_world_integrated":false})).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    Ok(format!(
        "actual_source_engine=LevelLightEngine\nsource_oracle_sha1={:x}\ncentral_chunk_columns=2\nguard_columns_total=12\ncentral_lighting_values_compared=114688\nraw_nibble_bytes_compared=57344\n{report}native_algorithm=incremental_neighbor_relaxation_verified_against_full_recalculation_and_actual_java_final_arrays\nfull_source_queue_internal_order_parity=not_claimed\nlive_world_light_propagation=not_integrated\n",
        Sha1::digest(&data)
    ))
}

fn raw_section(v: &Volume, levels: &[u8], cx: i32, sy: i32) -> Result<crate::lightdata::Layer> {
    let mut layer = crate::lightdata::Layer::filled(0);
    for y in 0..16 {
        for z in 0..16 {
            for x in 0..16 {
                let i = v
                    .at(cx * 16 + x, sy * 16 + y, z)
                    .ok_or("Section outside light volume")?;
                layer.set(x as usize, y as usize, z as usize, levels[i])?;
            }
        }
    }
    Ok(layer)
}
pub fn verify_vertical(profile_dir: &Path, reference: &Path, output: &Path) -> Result<String> {
    let state_bytes = read(&profile_dir.join("states.tsv"), 2 * 1024 * 1024)?;
    let profiles = parse_table(std::str::from_utf8(&state_bytes).map_err(|e| e.to_string())?)?;
    let air = profiles.iter().position(|p| p.air).ok_or("Missing air")?;
    let data = read(&reference.join("vertical-stages.bin"), 4 * 1024 * 1024)?;
    if data.len() < 24 {
        return Err("Truncated vertical fixture".into());
    }
    let header = data[..24]
        .chunks_exact(4)
        .map(|a| i32::from_be_bytes(a.try_into().unwrap()))
        .collect::<Vec<_>>();
    if header != [64, 32, 48, -16, -16, 7] {
        return Err(format!("Invalid vertical fixture header {header:?}"));
    }
    let v = Volume {
        w: 64,
        h: 32,
        d: 48,
        min_x: -16,
        min_y: 0,
        min_z: -16,
    };
    let count = v.len();
    let central_count = 32 * 16 * v.h;
    let section_record = 2049;
    let layer_record = central_count + 4 * section_record;
    let record = 4 + count * 2 + 2 * layer_record;
    if data.len() != 24 + 7 * record {
        return Err("Invalid vertical oracle length".into());
    }
    let names = [
        "baseline_two_vertical_sections",
        "torch_add_at_y15_x15",
        "upper_section_y16_x16_activate_and_roof_close",
        "torch_remove_y15",
        "glowstone_add_y16",
        "roof_reopen",
        "glowstone_remove_upper_section_empty",
    ];
    let mut prior_cells = vec![air; count];
    let mut prior_b = vec![0; count];
    let mut prior_s = vec![0; count];
    let mut block = vec![0; count];
    let mut sky = vec![0; count];
    let mut report = String::new();
    let mut stages = Vec::new();
    let mut raw_total = 0;
    let mut absent_total = 0;
    for stage in 0..7 {
        let start = 24 + stage * record;
        if u32::from_be_bytes(data[start..start + 4].try_into().unwrap()) as usize != stage {
            return Err("Vertical stage mismatch".into());
        }
        let cells = data[start + 4..start + 4 + count * 2]
            .chunks_exact(2)
            .map(|a| u16::from_be_bytes(a.try_into().unwrap()) as usize)
            .collect::<Vec<_>>();
        if cells.iter().any(|&i| i >= profiles.len()) {
            return Err("Unknown vertical state".into());
        }
        let (bs, ss) = source_layers(&v, &profiles, &cells, air);
        let (b_ops, s_ops) = if stage == 0 {
            block = full_volume(&v, &profiles, &cells, &bs);
            sky = full_volume(&v, &profiles, &cells, &ss);
            (0, 0)
        } else {
            let b = update_volume(
                &v,
                &profiles,
                &cells,
                &bs,
                &prior_cells,
                &prior_b,
                &mut block,
            )?;
            let s = update_volume(&v, &profiles, &cells, &ss, &prior_cells, &prior_s, &mut sky)?;
            if block != full_volume(&v, &profiles, &cells, &bs)
                || sky != full_volume(&v, &profiles, &cells, &ss)
            {
                return Err(format!(
                    "Vertical native incremental/full mismatch stage {stage}"
                ));
            }
            (b, s)
        };
        let mut present = Vec::new();
        for (layer, levels) in [(0, &block), (1, &sky)] {
            let offset = start + 4 + count * 2 + layer * layer_record;
            let got = central(&v, levels);
            let expected = &data[offset..offset + central_count];
            if got != expected {
                let first = got.iter().zip(expected).position(|(a, b)| a != b).unwrap();
                let mismatch = got.iter().zip(expected).filter(|(a, b)| a != b).count();
                return Err(format!(
                    "Actual Java vertical mismatch stage {stage} layer {layer} {mismatch} cells first x={} y={} z={} native={} source={}",
                    first % 32,
                    first / 512,
                    first / 32 % 16,
                    got[first],
                    expected[first]
                ));
            }
            for cx in 0..2 {
                for sy in 0..2 {
                    let raw = offset + central_count + (cx * 2 + sy) * section_record;
                    let flag = data[raw];
                    if flag == 1 {
                        let actual = raw_section(&v, levels, cx as i32, sy as i32)?;
                        if actual.bytes() != &data[raw + 1..raw + 2049] {
                            return Err(format!(
                                "Original raw vertical nibble mismatch stage {stage} layer {layer} chunk {cx} section {sy}"
                            ));
                        }
                        raw_total += 2048;
                    } else if flag == 0 {
                        absent_total += 1;
                    } else {
                        return Err("Invalid source section data presence flag".into());
                    }
                    present.push(flag == 1);
                }
            }
        }
        let cb = central(&v, &block);
        let cs = central(&v, &sky);
        let mut occupancy = [false; 4];
        for cx in 0..2 {
            for sy in 0..2 {
                for y in sy * 16..sy * 16 + 16 {
                    for z in 0..16 {
                        for x in cx * 16..cx * 16 + 16 {
                            if !profiles[cells[v.at(x, y, z).unwrap()]].air {
                                occupancy[(cx * 2 + sy) as usize] = true;
                            }
                        }
                    }
                }
            }
        }
        report.push_str(&format!("stage={stage} {} central_cells_per_layer={central_count} queue_visits={b_ops},{s_ops} source_raw_presence={present:?} nonempty_sections={occupancy:?} PASS\n",names[stage]));
        stages.push(json!({"stage":stage,"name":names[stage],"block":cb,"sky":cs,"source_raw_presence":present,"nonempty_sections":occupancy}));
        prior_cells = cells;
        prior_b = bs;
        prior_s = ss;
    }
    std::fs::write(output.join("vertical-light-data.json"),serde_json::to_vec(&json!({"width":32,"height":32,"depth":16,"stages":stages,"live_world_integrated":false})).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    Ok(format!(
        "actual_source_engine=LevelLightEngine\nvertical_section_boundary=y15_y16\nsource_oracle_sha1={:x}\ncentral_chunk_columns=2\ncentral_sections=4\nguard_columns_total=12\nlogical_values_compared={}\nraw_nibble_bytes_compared={raw_total}\nsource_absent_raw_arrays={absent_total}\n{report}native_algorithm=incremental_neighbor_relaxation_verified_against_full_recalculation_and_actual_java_final_arrays\nsource_storage_presence_observed_not_claimed_as_native_parity\nlive_world_light_propagation=not_integrated\n",
        Sha1::digest(&data),
        7 * 2 * central_count
    ))
}

// Source SkyLightEngine recheck for a direct sky source in a padded loaded section.
fn recheck_direct_sky(
    v: &Volume,
    profiles: &[Profile],
    cells: &[usize],
    levels: &mut [u8],
    at: usize,
) -> Result<()> {
    if levels[at] != 15 {
        return Err("Expected direct sky source level 15".into());
    }
    let order = [3usize, 2, 5, 4, 1, 0];
    let all = 63u8;
    let skip_up = all & !(1 << 2);
    let mut down = VecDeque::from([(at, 15u8, skip_up)]);
    let mut up = VecDeque::from([(at, 15u8, skip_up)]);
    let mut visits = 0;
    while let Some((i, from, mask)) = down.pop_front() {
        visits += 1;
        if visits > v.len() * 16 {
            return Err("Source decrease queue convergence limit".into());
        }
        let neighbors = v.neighbors(i).collect::<BTreeMap<_, _>>();
        for d in order {
            if mask & (1 << d) == 0 {
                continue;
            }
            let Some(&j) = neighbors.get(&d) else {
                continue;
            };
            let old = levels[j];
            if old == 0 {
                continue;
            }
            if old <= from.saturating_sub(1) {
                levels[j] = 0;
                down.push_back((j, old, all & !(1 << (d ^ 1))));
            } else {
                up.push_back((j, old, 1 << (d ^ 1)));
            }
        }
    }
    while let Some((i, from, mask)) = up.pop_front() {
        visits += 1;
        if visits > v.len() * 32 {
            return Err("Source increase queue convergence limit".into());
        }
        if levels[i] != from {
            continue;
        }
        let neighbors = v.neighbors(i).collect::<BTreeMap<_, _>>();
        for d in order {
            if mask & (1 << d) == 0 {
                continue;
            }
            let Some(&j) = neighbors.get(&d) else {
                continue;
            };
            let val = from.saturating_sub(cost(&profiles[cells[i]], &profiles[cells[j]], d));
            if val > levels[j] {
                levels[j] = val;
                if val > 1 {
                    up.push_back((j, val, all & !(1 << (d ^ 1))));
                }
            }
        }
    }
    Ok(())
}
pub fn verify_lifecycle(profile_dir: &Path, reference: &Path, output: &Path) -> Result<String> {
    let states = read(&profile_dir.join("states.tsv"), 2 * 1024 * 1024)?;
    let profiles = parse_table(std::str::from_utf8(&states).map_err(|e| e.to_string())?)?;
    let air = profiles.iter().position(|p| p.air).ok_or("Missing air")?;
    let bedrock = profiles
        .iter()
        .position(|p| p.state.name == "minecraft:bedrock")
        .ok_or("Missing bedrock")?;
    let data = read(&reference.join("lifecycle-stages.bin"), 2 * 1024 * 1024)?;
    if data.len() < 24 {
        return Err("Truncated lifecycle fixture".into());
    }
    let header = data[..24]
        .chunks_exact(4)
        .map(|a| i32::from_be_bytes(a.try_into().unwrap()))
        .collect::<Vec<_>>();
    if header != [64, 16, 48, -16, -16, 7] {
        return Err(format!("Unexpected lifecycle header {header:?}"));
    }
    let v = Volume {
        w: 64,
        h: 16,
        d: 48,
        min_x: -16,
        min_y: 0,
        min_z: -16,
    };
    let count = v.len();
    let central_count = 8192;
    let layer_bytes = central_count + 2 * 2049;
    let stage_bytes = 5 + count * 2 + 2 * layer_bytes;
    if data.len() != 24 + 7 * stage_bytes {
        return Err("Invalid lifecycle fixture length".into());
    }
    let names = [
        "baseline",
        "glowstone_added_right",
        "right_unloaded_padded_data_retained",
        "left_torch_added_while_right_unloaded",
        "right_reloaded",
        "sources_removed",
        "dark_chunk_unload_reload",
    ];
    let mut block = vec![0; count];
    let mut sky = vec![0; count];
    let mut prior_cells = vec![air; count];
    let mut prior_b = vec![0; count];
    let mut prior_s = vec![0; count];
    let mut report = String::new();
    let mut stages = Vec::new();
    let mut raw_total = 0;
    let mut mismatch_total = 0;
    let mut exact_stages = 0;
    for stage in 0..7 {
        let start = 24 + stage * stage_bytes;
        if u32::from_be_bytes(data[start..start + 4].try_into().unwrap()) as usize != stage {
            return Err("Unexpected lifecycle stage index".into());
        }
        let loaded = match data[start + 4] {
            0 => false,
            1 => true,
            _ => return Err("Invalid chunk availability flag".into()),
        };
        let cells = data[start + 5..start + 5 + count * 2]
            .chunks_exact(2)
            .map(|a| u16::from_be_bytes(a.try_into().unwrap()) as usize)
            .collect::<Vec<_>>();
        if cells.iter().any(|&i| i >= profiles.len()) {
            return Err("Invalid lifecycle state palette index".into());
        }
        let (bs, ss) = source_layers(&v, &profiles, &cells, air);
        match stage {
            0 => {
                block = full_volume(&v, &profiles, &cells, &bs);
                sky = full_volume(&v, &profiles, &cells, &ss);
            }
            1 => {
                update_volume(
                    &v,
                    &profiles,
                    &cells,
                    &bs,
                    &prior_cells,
                    &prior_b,
                    &mut block,
                )?;
                update_volume(&v, &profiles, &cells, &ss, &prior_cells, &prior_s, &mut sky)?;
            }
            2 => {
                if loaded || cells != prior_cells {
                    return Err("Unexpected unload world edit".into());
                }
            }
            3 => {
                if loaded {
                    return Err("Expected unavailable right chunk".into());
                }
                let mut unavailable = cells.clone();
                for y in 0..v.h as i32 {
                    for z in 0..16 {
                        for x in 16..32 {
                            unavailable[v.at(x, y, z).unwrap()] = bedrock;
                        }
                    }
                }
                let i = v.at(15, 5, 8).unwrap();
                if bs[i] > block[i] {
                    return Err(
                        "Unexpected greater light emission during cached chunk fixture".into(),
                    );
                }
                recheck_direct_sky(&v, &profiles, &unavailable, &mut sky, i)?;
            }
            4 => {
                if !loaded || cells != prior_cells {
                    return Err("Unexpected reload edit".into());
                }
            }
            5 => {
                update_volume(
                    &v,
                    &profiles,
                    &cells,
                    &bs,
                    &prior_cells,
                    &prior_b,
                    &mut block,
                )?;
                update_volume(&v, &profiles, &cells, &ss, &prior_cells, &prior_s, &mut sky)?;
            }
            6 => {
                if !loaded || cells != prior_cells {
                    return Err("Unexpected clean unload/reload edit".into());
                }
            }
            _ => unreachable!(),
        }
        let mut differing = 0;
        let mut loaded_differing = 0;
        let mut present = Vec::new();
        for (layer, levels) in [(0, &block), (1, &sky)] {
            let offset = start + 5 + count * 2 + layer * layer_bytes;
            let got = central(&v, levels);
            let expected = &data[offset..offset + central_count];
            for (i, (a, b)) in got.iter().zip(expected).enumerate() {
                if a != b {
                    differing += 1;
                    if loaded || i % 32 < 16 {
                        loaded_differing += 1;
                    }
                }
            }
            for cx in 0..2 {
                let raw = offset + central_count + cx * 2049;
                let flag = data[raw];
                if flag == 1 {
                    let actual = raw_section(&v, levels, cx as i32, 0)?;
                    let diff = actual
                        .bytes()
                        .iter()
                        .zip(&data[raw + 1..raw + 2049])
                        .filter(|(a, b)| a != b)
                        .count();
                    if diff == 0 {
                        raw_total += 2048;
                    } else if differing == 0 {
                        return Err("Raw byte mismatch despite equal logical data".into());
                    }
                } else if flag != 0 {
                    return Err("Invalid source retained array flag".into());
                }
                present.push(flag == 1);
            }
        }
        if differing == 0 {
            exact_stages += 1;
        }
        mismatch_total += differing;
        report.push_str(&format!("stage={stage} {} right_loaded={loaded} source_raw_presence={present:?} differing_values={differing} loaded_differing_values={loaded_differing}\n",names[stage]));
        stages.push(json!({"stage":stage,"name":names[stage],"right_loaded":loaded,"block":central(&v,&block),"sky":central(&v,&sky),"differing_values":differing,"loaded_differing_values":loaded_differing,"source_raw_presence":present}));
        prior_cells = cells;
        prior_b = bs;
        prior_s = ss;
    }
    std::fs::write(output.join("lifecycle-light-data.json"),serde_json::to_vec(&json!({"width":32,"height":16,"depth":16,"stages":stages,"live_world_integrated":false})).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    if mismatch_total != 0 {
        return Err(format!(
            "Lifecycle source comparison not yet exact: {mismatch_total} mismatched values across stages. {report}"
        ));
    }
    Ok(format!(
        "actual_source_engine=LevelLightEngine\nsource_oracle_sha1={:x}\ncentral_chunk_columns=2\nlogical_values_compared=114688\nraw_nibble_bytes_exact={raw_total}\nexact_stages={exact_stages}\n{report}unloaded_chunk_storage_padding_retention=verified_fixture\nsource_sky_decrease_and_increase_during_unload=verified_fixture\nlive_world_light_propagation=not_integrated\n",
        Sha1::digest(&data)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn incremental_cross_boundary_add_remove_converges() {
        let mk = |dampening| Profile {
            state: palette::game_state(world::AIR).clone(),
            emission: 0,
            dampening,
            sky_down: dampening == 0,
            can_occlude: false,
            shape_occlusion: false,
            solid_render: dampening > 0,
            air: dampening == 0,
            faces: [[0; 4]; 6],
        };
        let profiles = [mk(0), mk(15)];
        let v = Volume {
            w: 32,
            h: 1,
            d: 1,
            min_x: 0,
            min_y: 0,
            min_z: 0,
        };
        let mut cells = vec![0; v.len()];
        let mut sources = vec![0; v.len()];
        let old = cells.clone();
        let prev = sources.clone();
        let mut light = vec![0; v.len()];
        sources[15] = 14;
        update_volume(&v, &profiles, &cells, &sources, &old, &prev, &mut light).unwrap();
        assert_eq!(light[16], 13);
        assert_eq!(light, full_volume(&v, &profiles, &cells, &sources));
        let old = cells.clone();
        cells[16] = 1;
        update_volume(&v, &profiles, &cells, &sources, &old, &sources, &mut light).unwrap();
        assert_eq!(light[16], 0);
        assert_eq!(light[17], 0);
        let prev = sources.clone();
        sources[15] = 0;
        update_volume(&v, &profiles, &cells, &sources, &cells, &prev, &mut light).unwrap();
        assert!(light.iter().all(|&n| n == 0));
    }
    #[test]
    fn face_union_and_cost() {
        let mk = |n: u64| Profile {
            state: palette::game_state(world::AIR).clone(),
            emission: 0,
            dampening: 0,
            sky_down: true,
            can_occlude: true,
            shape_occlusion: true,
            solid_render: false,
            air: false,
            faces: [[n; 4]; 6],
        };
        let a = mk(0xaaaaaaaaaaaaaaaa);
        let b = mk(0x5555555555555555);
        assert!(occluded(&a, &b, 0));
        assert_eq!(cost(&a, &b, 0), 16);
        assert!(!occluded(&a, &a, 0));
        assert_eq!(cost(&a, &a, 0), 1);
        assert!(decode_mask("bad").is_err());
    }
}

/// Finite source-profile lighting for the explicitly isolated native render fixture.
pub struct ProofLighting {
    v: Volume,
    block: Vec<u8>,
    sky: Vec<u8>,
    emission: Vec<u8>,
    pub table: [[u8; 3]; 256],
    ao_cells: Option<Vec<crate::ao::Cell>>,
    profiles: Vec<Profile>,
    by_state: BTreeMap<crate::registry::StateId, usize>,
    by_id: Vec<usize>,
    cells: Vec<usize>,
    block_sources: Vec<u8>,
    sky_sources: Vec<u8>,
    ao_profiles: Option<Vec<(f32, bool, bool)>>,
}
impl ProofLighting {
    pub fn build(
        w: &world::World,
        dir: &Path,
        table: [[u8; 3]; 256],
        ao_dir: Option<&Path>,
        center: world::Key,
    ) -> Result<Self> {
        let bytes = read(&dir.join("states.tsv"), 2 * 1024 * 1024)?;
        let profiles = parse_table(std::str::from_utf8(&bytes).map_err(|e| e.to_string())?)?;
        let by_state: BTreeMap<_, _> = profiles
            .iter()
            .enumerate()
            .map(|(i, p)| (p.state.id, i))
            .collect();
        let by_id = (0..=world::MAX_STATE)
            .map(|b| {
                by_state
                    .get(&palette::game_state(b).id)
                    .copied()
                    .unwrap_or(usize::MAX)
            })
            .collect::<Vec<_>>();
        for b in 0..=world::MAX_BLOCK {
            if by_id[b as usize] == usize::MAX {
                return Err(format!("Missing source light state id {b}"));
            }
        }
        let air = by_id[0];
        let v = Volume {
            w: 112,
            h: (w.max_y() - w.min_y()) as usize,
            min_y: w.min_y(),
            d: 112,
            min_x: (center.0 - 3) * world::CHUNK,
            min_z: (center.1 - 3) * world::CHUNK,
        };
        let mut cells = Vec::with_capacity(v.len());
        for y in v.min_y..v.min_y + v.h as i32 {
            for z in v.min_z..v.min_z + v.d as i32 {
                for x in v.min_x..v.min_x + v.w as i32 {
                    let b = w.client_render_get(x, y, z);
                    let i = if crate::wet_fence_stairs::is_fence(b)
                        || world::stair_state(b).is_some()
                        || (b > world::MAX_STATE && world::block_valid(b))
                    {
                        *by_state
                            .get(&palette::client_effective_state(w, (x, y, z), b).id)
                            .ok_or("Missing dynamic light profile")?
                    } else {
                        by_id
                            .get(b as usize)
                            .copied()
                            .filter(|&i| i != usize::MAX)
                            .ok_or_else(|| {
                                format!(
                                    "Missing exact light profile for {}",
                                    palette::game_state(b).name
                                )
                            })?
                    };
                    cells.push(i);
                }
            }
        }
        let (block_sources, sky_sources) = source_layers(&v, &profiles, &cells, air);
        let block = full_volume(&v, &profiles, &cells, &block_sources);
        let sky = full_volume(&v, &profiles, &cells, &sky_sources);
        let emission = cells.iter().map(|&i| profiles[i].emission).collect();
        let mut ao_profiles = None;
        let ao_cells = if let Some(dir) = ao_dir {
            let text =
                std::fs::read_to_string(dir.join("ao-states.tsv")).map_err(|e| e.to_string())?;
            let mut source = BTreeMap::new();
            for row in text.lines() {
                let p = row.split('\t').collect::<Vec<_>>();
                if p.len() != 4 {
                    return Err("Invalid AO state profile".into());
                }
                let shade = p[1].parse::<f32>().map_err(|e| e.to_string())?;
                let permeable = p[2].parse::<bool>().map_err(|e| e.to_string())?;
                let emissive = p[3].parse::<bool>().map_err(|e| e.to_string())?;
                source.insert(parse_state(p[0])?.id, (shade, permeable, emissive));
            }
            let profile_ao = profiles
                .iter()
                .map(|p| {
                    source
                        .get(&p.state.id)
                        .copied()
                        .ok_or("Missing source AO profile".into())
                })
                .collect::<Result<Vec<_>>>()?;
            ao_profiles = Some(profile_ao.clone());
            Some(
                cells
                    .iter()
                    .enumerate()
                    .map(|(i, &c)| {
                        let (shade, permeable, emissive) = profile_ao[c];
                        let packed = if emissive {
                            crate::lightdata::pack(15, 15)
                        } else {
                            crate::lightdata::pack(
                                block[i].max(profiles[c].emission) as u32,
                                sky[i] as u32,
                            )
                        };
                        crate::ao::Cell {
                            shade,
                            permeable,
                            packed,
                        }
                    })
                    .collect(),
            )
        } else {
            None
        };
        Ok(Self {
            v,
            block,
            sky,
            emission,
            table,
            ao_cells,
            profiles,
            by_state,
            by_id,
            cells,
            block_sources,
            sky_sources,
            ao_profiles,
        })
    }
    /// Update the same 7x7-column finite domain using the source-verified queue relaxer.
    /// Return every mesh chunk touched by changed cells and the one-cell AO halo.
    pub fn update(
        &mut self,
        w: &world::World,
        verify: bool,
    ) -> Result<(std::collections::HashSet<world::Key>, usize, usize)> {
        let v = &self.v;
        let mut cells = Vec::with_capacity(v.len());
        for y in v.min_y..v.min_y + v.h as i32 {
            for z in v.min_z..v.min_z + v.d as i32 {
                for x in v.min_x..v.min_x + v.w as i32 {
                    let b = w.client_render_get(x, y, z);
                    let i = if crate::wet_fence_stairs::is_fence(b)
                        || world::stair_state(b).is_some()
                        || (b > world::MAX_STATE && world::block_valid(b))
                    {
                        *self
                            .by_state
                            .get(&palette::client_effective_state(w, (x, y, z), b).id)
                            .ok_or("Missing dynamic light profile")?
                    } else {
                        self.by_id
                            .get(b as usize)
                            .copied()
                            .filter(|&i| i != usize::MAX)
                            .ok_or_else(|| {
                                format!(
                                    "Missing exact light profile for {}",
                                    palette::game_state(b).name
                                )
                            })?
                    };
                    cells.push(i);
                }
            }
        }
        let (block_sources, sky_sources) = source_layers(v, &self.profiles, &cells, self.by_id[0]);
        let old_block = self.block.clone();
        let old_sky = self.sky.clone();
        let block_visits = update_volume(
            v,
            &self.profiles,
            &cells,
            &block_sources,
            &self.cells,
            &self.block_sources,
            &mut self.block,
        )?;
        let sky_visits = update_volume(
            v,
            &self.profiles,
            &cells,
            &sky_sources,
            &self.cells,
            &self.sky_sources,
            &mut self.sky,
        )?;
        if verify
            && (self.block != full_volume(v, &self.profiles, &cells, &block_sources)
                || self.sky != full_volume(v, &self.profiles, &cells, &sky_sources))
        {
            return Err("Live incremental propagation mismatches full source recompute".into());
        }
        let mut dirty = std::collections::HashSet::new();
        for i in 0..v.len() {
            if self.cells[i] == cells[i]
                && self.block[i] == old_block[i]
                && self.sky[i] == old_sky[i]
            {
                continue;
            }
            let x = (i % v.w) as i32 + v.min_x;
            let z = (i / v.w % v.d) as i32 + v.min_z;
            // A vertex on the adjacent block may access the diagonal cell.
            for dx in -2..=2 {
                for dz in -2..=2 {
                    dirty.insert(world::World::key(x + dx, z + dz));
                }
            }
            let c = cells[i];
            self.emission[i] = self.profiles[c].emission;
            if let (Some(profiles), Some(out)) = (self.ao_profiles.as_ref(), self.ao_cells.as_mut())
            {
                let (shade, permeable, emissive) = profiles[c];
                let packed = if emissive {
                    crate::lightdata::pack(15, 15)
                } else {
                    crate::lightdata::pack(
                        self.block[i].max(self.emission[i]) as u32,
                        self.sky[i] as u32,
                    )
                };
                out[i] = crate::ao::Cell {
                    packed,
                    shade,
                    permeable,
                };
            }
        }
        self.cells = cells;
        self.block_sources = block_sources;
        self.sky_sources = sky_sources;
        Ok((dirty, block_visits, sky_visits))
    }
    pub fn levels(&self, p: world::Pos) -> (u8, u8) {
        self.v
            .at(p.0, p.1, p.2)
            .map(|i| (self.block[i], self.sky[i]))
            .unwrap_or((
                0,
                if p.1 >= self.v.min_y + self.v.h as i32 {
                    15
                } else {
                    0
                },
            ))
    }
    /// FluidRenderer uses original LightCoordsUtil cells, not flat face or
    /// smooth AO. Emission raises block light only, independent sky retained.
    pub fn fluid_light(&self, p:world::Pos)->u32 {
        let (block,sky)=self.levels(p);
        if let Some(i)=self.v.at(p.0,p.1,p.2){
            let emissive=self.ao_profiles.as_ref().is_some_and(|a|a[self.cells[i]].2);
            crate::fluid_visual::packed_cell(block,sky,self.emission[i],emissive)
        }else{crate::fluid_visual::packed_cell(block,sky,0,false)}
    }
    /// Vanilla Particle.getLightCoords reads LightCoordsUtil, no face/AO brightness.
    pub fn particle_light(&self, p: world::Pos, loaded: bool) -> u32 {
        if !loaded {
            return crate::lightdata::pack(0, 15);
        }
        if let Some(i) = self.v.at(p.0, p.1, p.2) {
            if let Some(cells) = &self.ao_cells {
                return cells[i].packed;
            }
            return crate::lightdata::pack(
                self.block[i].max(self.emission[i]) as u32,
                self.sky[i] as u32,
            );
        }
        let (b, s) = self.levels(p);
        crate::lightdata::pack(b as u32, s as u32)
    }
    pub fn source_nonemissive(&self, p: world::Pos) -> bool {
        self.v
            .at(p.0, p.1, p.2)
            .is_some_and(|i| self.emission[i] == 0)
    }
    pub fn smooth_sample(
        &self,
        p: world::Pos,
        face: usize,
        pos: [f32; 3],
        shade: f32,
    ) -> Option<(u32, f32, f32)> {
        let cells = self.ao_cells.as_ref()?;
        let info = crate::ao::full_cube(
            face,
            p,
            pos,
            |p| {
                self.v
                    .at(p.0, p.1, p.2)
                    .map(|i| cells[i])
                    .unwrap_or(crate::ao::Cell {
                        packed: crate::lightdata::pack(
                            0,
                            if p.1 >= self.v.min_y + self.v.h as i32 {
                                15
                            } else {
                                0
                            },
                        ),
                        shade: 1.,
                        permeable: true,
                    })
            },
            shade < 0.999 || face == 2,
        );
        Some((info.light, info.brightness as f32, 255.))
    }
    pub fn smooth_cube(
        &self,
        p: world::Pos,
        face: usize,
        pos: [f32; 3],
        shade: f32,
    ) -> Option<[f32; 3]> {
        self.smooth_sample(p, face, pos, shade)
            .map(|(packed, num, den)| self.sample_color(packed, num, den))
    }
    pub fn sample_color(&self, packed: u32, num: f32, den: f32) -> [f32; 3] {
        crate::ao::sample_table(&self.table, packed).map(|v| v * num / den)
    }
    pub fn flat_sample(&self, p: world::Pos, neighbor: world::Pos, shade: f32) -> (u32, f32, f32) {
        let (b, s) = self.levels(neighbor);
        let b = b.max(
            self.v
                .at(p.0, p.1, p.2)
                .map(|i| self.emission[i])
                .unwrap_or(0),
        );
        (
            crate::lightdata::pack(b as u32, s as u32),
            (shade * 255.) as u8 as f32,
            255.,
        )
    }
    pub fn flat(&self, p: world::Pos, neighbor: world::Pos, shade: f32) -> [f32; 3] {
        let (packed, num, den) = self.flat_sample(p, neighbor, shade);
        self.sample_color(packed, num, den)
    }
}

#[test]
fn original_runtime_light_profiles_if_supplied() {
    let Ok(dir) = std::env::var("XYO_RUNTIME_LIGHT_PROFILES") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let output =
        std::env::temp_dir().join(format!("xyocraft-runtime-light-{}", std::process::id()));
    std::fs::create_dir_all(&output).unwrap();
    println!("{}", verify(&dir, &output).unwrap());
    let states = parse_table(&std::fs::read_to_string(dir.join("states.tsv")).unwrap()).unwrap();
    for b in 0..=world::MAX_STATE {
        let key = palette::game_state(b);
        assert!(
            states.iter().any(|s| s.state.id == key.id),
            "missing source profile {} {:?}",
            key.name,
            key.properties
        );
    }
    let mut w = world::World::new_flat(
        2641,
        world::FlatSpec {
            min: -64,
            height: 384,
            layers: vec![world::STONE; 65],
        },
    );
    w.stream(8., 8., 3);
    let p = (15, -16, 8);
    // Make a tiny cavity below sea level; check real full-height indices, not translated local y.
    for x in 12..=19 {
        for z in 5..=11 {
            for y in -19..=-13 {
                w.set((x, y, z), world::AIR);
            }
        }
    }
    w.set(p, world::REDSTONE_ORE);
    let mut light = ProofLighting::build(&w, &dir, [[0; 3]; 256], Some(&dir), (0, 0)).unwrap();
    assert_eq!(light.levels((16, -16, 8)).0, 0);
    let negative_dir=std::path::PathBuf::from(std::env::var("XYO_NEGATIVE_REDSTONE_LIGHT_DIR").expect("Exact original negative redstone source directory"));let oracle = std::fs::read_to_string(negative_dir.join("source-negative-redstone-light.tsv")).unwrap();
    let check = |stage: i32, light: &ProofLighting| {
        let mut rows = 0;
        for l in oracle.lines() {
            let v = l
                .split_whitespace()
                .map(|s| s.parse::<i32>().unwrap())
                .collect::<Vec<_>>();
            if v[0] != stage {
                continue;
            }
            assert_eq!(
                light.levels((v[1], v[2], v[3])).0,
                v[4] as u8,
                "actual source negative-Y redstone {l}"
            );
            rows += 1;
        }
        assert_eq!(rows, 392);
    };
    check(0, &light);
    w.activate_redstone(p);
    let (_dirty, _, _) = light.update(&w, true).unwrap();
    assert_eq!(light.levels(p).0, 9);
    assert_eq!(light.levels((16, -16, 8)).0, 8);
    assert_eq!(light.levels((17, -16, 8)).0, 7);
    check(1, &light);
    w.set(p, world::REDSTONE_ORE);
    light.update(&w, true).unwrap();
    assert_eq!(light.levels((16, -16, 8)).0, 0);
    check(2, &light);
    std::fs::remove_file(output.join("bounded-light-propagation.json")).unwrap();
    std::fs::remove_dir(output).unwrap();
}

/// Actual Normal/Flat game uses the exact installed source profiles, never a guessed block opacity.
pub fn installed_profiles() -> Result<std::path::PathBuf> {
    use sha2::{Digest as _, Sha256};
    let path = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .parent()
        .ok_or("No game directory")?
        .join("source-data")
        .join("light-2641");
    for (file, expected) in [
        (
            "states.tsv",
            "f9c93ff5921e71854debdbe9157dc8286e7a0d3c955808d46b1431294eca626a",
        ),
        (
            "ao-states.tsv",
            "f6e79a5b45285286c146f84d0d6868479f4344eb4be95d423f719cfaa272cedf",
        ),
    ] {
        let bytes = std::fs::read(path.join(file))
            .map_err(|e| format!("Original local light profile {file} unavailable: {e}"))?;
        if format!("{:x}", Sha256::digest(&bytes)) != expected {
            return Err(format!("Original local light profile {file} hash mismatch"));
        }
    }
    Ok(path)
}

/// Source block-light query for simulation, independent of the graphics camera.
/// Reverse Dijkstra uses the exact directed attenuation/occlusion already verified against Java.
/// A missing 14-block halo is explicit, never silently treated as darkness.
pub struct LocalBlockLight {
    profiles: Vec<Profile>,
    by_state: BTreeMap<crate::registry::StateId, usize>,
    by_id: BTreeMap<world::NativeId, usize>,
}
impl LocalBlockLight {
    pub fn load(dir: &Path) -> Result<Self> {
        use sha2::{Digest, Sha256};
        let bytes = read(&dir.join("states.tsv"), 2 * 1024 * 1024)?;
        if format!("{:x}", Sha256::digest(&bytes))
            != "f9c93ff5921e71854debdbe9157dc8286e7a0d3c955808d46b1431294eca626a"
        {
            return Err("Source local block-light profile hash".into());
        }
        let profiles = parse_table(std::str::from_utf8(&bytes).map_err(|e| e.to_string())?)?;
        let by_state = profiles
            .iter()
            .enumerate()
            .map(|(i, p)| (p.state.id, i))
            .collect::<BTreeMap<_, _>>();
        let mut by_id = BTreeMap::new();
        for b in world::playable_block_ids() {
            let s = palette::game_state(b);
            let i = *by_state
                .get(&s.id)
                .ok_or_else(|| format!("Missing local light profile {b} {}", s.name))?;
            by_id.insert(b, i);
        }
        Ok(Self {
            profiles,
            by_state,
            by_id,
        })
    }
    fn index(&self, w: &world::World, p: world::Pos) -> Result<usize> {
        let b = w.get(p.0, p.1, p.2);
        if crate::wet_fence_stairs::is_fence(b) || world::stair_state(b).is_some() {
            let st = palette::effective_state(w, p, b);
            return self
                .by_state
                .get(&st.id)
                .copied()
                .ok_or_else(|| format!("Unknown local light state {b} {p:?}"));
        }
        self.by_id
            .get(&b)
            .copied()
            .ok_or_else(|| format!("Unknown local light state {b} {p:?}"))
    }
    pub fn level(&self, w: &world::World, p: world::Pos) -> Result<Option<u8>> {
        if p.1 < w.min_y() || p.1 >= w.max_y() {
            return Ok(None);
        }
        for x in (p.0 - 14).div_euclid(16)..=(p.0 + 14).div_euclid(16) {
            for z in (p.2 - 14).div_euclid(16)..=(p.2 + 14).div_euclid(16) {
                if !w.chunks.contains_key(&(x, z)) {
                    return Ok(None);
                }
            }
        }
        let dirs = [
            (1, 0, 0),
            (-1, 0, 0),
            (0, 1, 0),
            (0, -1, 0),
            (0, 0, 1),
            (0, 0, -1),
        ];
        let mut seen = BTreeMap::new();
        let mut cells = BTreeMap::new();
        let mut queue = std::collections::BinaryHeap::new();
        use std::cmp::Reverse;
        seen.insert(p, 0u8);
        queue.push(Reverse((0u8, p)));
        let mut best = 0u8;
        while let Some(Reverse((dist, q))) = queue.pop() {
            if seen.get(&q) != Some(&dist) {
                continue;
            }
            if best >= 15 - dist {
                break;
            }
            let i = if let Some(&i) = cells.get(&q) {
                i
            } else {
                let i = self.index(w, q)?;
                cells.insert(q, i);
                i
            };
            best = best.max(self.profiles[i].emission.saturating_sub(dist));
            if dist >= 14 {
                continue;
            }
            for (d, (dx, dy, dz)) in dirs.into_iter().enumerate() {
                let n = (q.0 + dx, q.1 + dy, q.2 + dz);
                if n.1 < w.min_y() || n.1 >= w.max_y() {
                    continue;
                }
                let j = if let Some(&j) = cells.get(&n) {
                    j
                } else {
                    let j = self.index(w, n)?;
                    cells.insert(n, j);
                    j
                };
                let next = dist + cost(&self.profiles[j], &self.profiles[i], d ^ 1);
                if next >= 15 || best >= 15 - next {
                    continue;
                }
                if seen.get(&n).is_none_or(|&old| next < old) {
                    seen.insert(n, next);
                    queue.push(Reverse((next, n)));
                }
            }
        }
        Ok(Some(best))
    }
}
#[test]
fn source_local_block_light_for_ice_when_supplied() {
    let Ok(d) = std::env::var("XYO_ICE_RANDOM_REFERENCE") else {
        return;
    };
    let _ = d;
    let dir = std::path::PathBuf::from(std::env::var("XYO_RUNTIME_LIGHT_PROFILES").unwrap());
    let m = LocalBlockLight::load(&dir).unwrap();
    let mut w = world::World::new_flat(
        2641,
        world::FlatSpec {
            min: -64,
            height: 384,
            layers: vec![world::STONE; 65],
        },
    );
    w.stream(8., 8., 3);
    w.set((0, 8, 0), world::GLOWSTONE);
    w.set((4, 8, 0), crate::ice_block::BLOCK);
    w.set((5, 8, 0), crate::ice_block::BLOCK);
    let volume = ProofLighting::build(&w, &dir, [[0; 3]; 256], None, (0, 0)).unwrap();
    for x in -12..=12 {
        for z in [0, 2, -2] {
            let q = (x, 8, z);
            assert_eq!(m.level(&w, q).unwrap(), Some(volume.levels(q).0), "{q:?}");
        }
    }
    assert_eq!(m.level(&w, (4, 8, 0)).unwrap(), Some(11));
    assert_eq!(m.level(&w, (5, 8, 0)).unwrap(), Some(10));
    assert_eq!(m.level(&w, (63, 8, 0)).unwrap(), None);
    println!(
        "source_local_block_light_cases=75 ice_11_10_threshold_exact=true unloaded_halo_explicit=true"
    );
}

// Reverse source sky query: full-brightness vertical sources follow the same
// source_layers/sky_edge rules used by the verified native world light volume.
impl LocalBlockLight {
    pub fn sky_level(&self, w: &world::World, p: world::Pos) -> Result<Option<u8>> {
        if p.1 >= w.max_y() {
            return Ok(Some(15));
        }
        if p.1 < w.min_y() {
            return Ok(None);
        }
        for x in (p.0 - 14).div_euclid(16)..=(p.0 + 14).div_euclid(16) {
            for z in (p.2 - 14).div_euclid(16)..=(p.2 + 14).div_euclid(16) {
                if !w.chunks.contains_key(&(x, z)) {
                    return Ok(None);
                }
            }
        }
        let mut cutoffs = BTreeMap::new();
        let mut cells = BTreeMap::new();
        let mut seen = BTreeMap::new();
        let mut queue = std::collections::BinaryHeap::new();
        use std::cmp::Reverse;
        seen.insert(p, 0u8);
        queue.push(Reverse((0u8, p)));
        let mut best = 0u8;
        let dirs = [
            (1, 0, 0),
            (-1, 0, 0),
            (0, 1, 0),
            (0, -1, 0),
            (0, 0, 1),
            (0, 0, -1),
        ];
        while let Some(Reverse((dist, q))) = queue.pop() {
            if seen.get(&q) != Some(&dist) {
                continue;
            }
            if best >= 15 - dist {
                break;
            }
            let k = (q.0, q.2);
            let cutoff = if let Some(&v) = cutoffs.get(&k) {
                v
            } else {
                let mut above = *self
                    .by_id
                    .get(&world::AIR)
                    .ok_or("Missing source air light")?;
                let mut low = w.max_y();
                for y in (w.min_y()..w.max_y()).rev() {
                    let pos = (q.0, y, q.2);
                    let i = if let Some(&i) = cells.get(&pos) {
                        i
                    } else {
                        let i = self.index(w, pos)?;
                        cells.insert(pos, i);
                        i
                    };
                    if sky_edge(&self.profiles[above], &self.profiles[i]) {
                        break;
                    }
                    low = y;
                    above = i;
                }
                cutoffs.insert(k, low);
                low
            };
            if q.1 >= cutoff {
                best = best.max(15 - dist);
                continue;
            }
            if dist >= 14 {
                continue;
            }
            let i = if let Some(&i) = cells.get(&q) {
                i
            } else {
                let i = self.index(w, q)?;
                cells.insert(q, i);
                i
            };
            for (d, (dx, dy, dz)) in dirs.into_iter().enumerate() {
                let n = (q.0 + dx, q.1 + dy, q.2 + dz);
                if n.1 < w.min_y() || n.1 >= w.max_y() {
                    continue;
                }
                let j = if let Some(&j) = cells.get(&n) {
                    j
                } else {
                    let j = self.index(w, n)?;
                    cells.insert(n, j);
                    j
                };
                let next = dist + cost(&self.profiles[j], &self.profiles[i], d ^ 1);
                if next >= 15 || best >= 15 - next {
                    continue;
                }
                if seen.get(&n).is_none_or(|&old| next < old) {
                    seen.insert(n, next);
                    queue.push(Reverse((next, n)));
                }
            }
        }
        Ok(Some(best))
    }
    pub fn raw_brightness(
        &self,
        w: &world::World,
        p: world::Pos,
        darken: u8,
    ) -> Result<Option<u8>> {
        if p.0 < -30_000_000 || p.0 >= 30_000_000 || p.2 < -30_000_000 || p.2 >= 30_000_000 {
            return Ok(Some(15));
        }
        let Some(s) = self.sky_level(w, p)? else {
            return Ok(None);
        };
        if s == 15 && darken == 0 {
            return Ok(Some(15));
        }
        let Some(b) = self.level(w, p)? else {
            if p.1 >= w.max_y() {
                return Ok(Some(s.saturating_sub(darken)));
            }
            return Ok(None);
        };
        Ok(Some(b.max(s.saturating_sub(darken))))
    }
}
#[test]
fn source_local_sky_light_when_supplied() {
    let Ok(_) = std::env::var("XYO_SAPLING_RANDOM_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(std::env::var("XYO_RUNTIME_LIGHT_PROFILES").unwrap());
    let local = LocalBlockLight::load(&dir).unwrap();
    let mut w = world::World::new_flat(
        2641,
        world::FlatSpec {
            min: -64,
            height: 384,
            layers: vec![world::STONE; 65],
        },
    );
    w.stream(8., 8., 3);
    for x in -5..=8 {
        for z in -5..=8 {
            w.set((x, 12, z), world::STONE);
        }
    }
    for x in 12..=16 {
        for z in -3..=3 {
            w.set((x, 12, z), crate::ice_block::BLOCK);
        }
    }
    w.set((0, 8, 0), world::GLOWSTONE);
    w.set((9, 12, 0), world::LEAVES);
    w.set((17, 12, 0), world::WATER_START);
    let volume = ProofLighting::build(&w, &dir, [[0; 3]; 256], None, (0, 0)).unwrap();
    let mut count = 0;
    for x in [-7, -4, 0, 4, 8, 9, 13, 15, 16, 17, 19] {
        for z in [-2, 0, 2] {
            for y in [8, 11, 12, 13] {
                let p = (x, y, z);
                let (b, s) = volume.levels(p);
                assert_eq!(
                    local.sky_level(&w, p).unwrap(),
                    Some(s),
                    "source local sky {p:?}"
                );
                for dark in [0, 4, 11] {
                    assert_eq!(
                        local.raw_brightness(&w, p, dark).unwrap(),
                        Some(b.max(s.saturating_sub(dark))),
                        "raw light {p:?} {dark}"
                    );
                }
                count += 1;
            }
        }
    }
    assert_eq!(local.sky_level(&w, (63, 8, 0)).unwrap(), None);
    println!(
        "source_local_sky_cases={count} exact_raw_brightness_with_weather_darkness=true loaded_halo_required=true"
    );
}
/// Shared production startup and CPU preflight: require all newly expanded installed data.
const SOURCE_RUNTIME_LIGHT_ROWS: usize = 1109;
pub fn preflight_installed_runtime_profiles() -> Result<std::path::PathBuf> {
    let path = installed_profiles()?;
    let states =
        parse_table(&std::fs::read_to_string(path.join("states.tsv")).map_err(|e| e.to_string())?)?;
    if states.len() != SOURCE_RUNTIME_LIGHT_ROWS {
        return Err("Exact source runtime light profile count mismatch".into());
    }
    let local = LocalBlockLight::load(&path)?;
    if local.profiles.len() != states.len() {
        return Err("Local block-light profile count mismatch".into());
    }
    crate::lichen::valid_source()?;
    crate::weather::WeatherAssets::source_file()?;
    for id in [
        crate::world::STONE,
        crate::moss::BLOCKS[0],
        crate::moss::BLOCKS[1],
    ] {
        for i in 0..6 {
            if !crate::decorators::source_sturdy_face_checked(id, i)?
                || crate::ice_placement::source_sturdy_face(id, i) != Some(true)
            {
                return Err(format!(
                    "Original installed support profile missing {id} face{i}"
                ));
            }
        }
    }
    Ok(path)
}
#[test]
fn source_installed_runtime_all_profiles_when_supplied() {
    if std::env::var_os("XYO_INSTALLED_RUNTIME_PROFILE_PREFLIGHT").is_none() {
        return;
    }
    let path = preflight_installed_runtime_profiles().unwrap();
    assert!(std::env::var_os("XYO_SOURCE_FLUID_COMPACT_PROFILE").is_none(),"Installed fluid profile must not use test override");assert_eq!(crate::fluid_render_geometry::installed_profile_counts(),(37840,636));println!("actual_production_installed_fluid_render_profiles=37840 unique636 exact_source_hash=true");assert!(std::env::var_os("XYO_SOURCE_FLUID_RUNTIME_PROFILE").is_none()&&std::env::var_os("XYO_SOURCE_FLUID_BOUNDARY_SLICE").is_none(),"Installed source runtime must not use test override");assert_eq!(crate::fluid_runtime::installed_profile_counts(),(1109,110,5376,207936));println!("actual_production_installed_fluid_runtime_profiles=1109 shapes110 dynamic5376 facepairs207936 exact_source_hash=true");
    assert!(std::env::var_os("XYO_SOURCE_MANUAL_BUCKET_PROFILE").is_none());assert_eq!(crate::manual_bucket::installed_profile_count(),1109);println!("actual_production_installed_manual_bucket_profiles=1109 exact_source_hash=true");
    assert!(std::env::var_os("XYO_HANGING_ROOTS_REFERENCE").is_none());assert_eq!(crate::hanging_roots::installed_profile_count().unwrap(),37840);println!("actual_production_hanging_roots_support_profiles=37840 exact_source_hash=true");
    assert!(std::env::var_os("XYO_SPORE_BLOSSOM_REFERENCE").is_none(),"Installed spore support must not use test override");assert_eq!(crate::spore_blossom::installed_profile_count().unwrap(),37840);println!("actual_production_spore_support_profiles=37840 exact_source_hash=true");
    assert!(
        std::env::var_os("XYO_PLACED_MOSS_PATCH_REFERENCE").is_none(),
        "Installed preflight cannot resolve a test-only moss profile override"
    );
    let jar = std::path::PathBuf::from(
        std::env::var("XYO_REFERENCE_JAR")
            .expect("Original local JAR required for installed moss loader"),
    );
    let mut reference = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let p = crate::precipitation_tick::Runtime::installed(&mut reference).unwrap();
    assert_eq!(
        p.loaded_profile_counts(),
        (SOURCE_RUNTIME_LIGHT_ROWS, SOURCE_RUNTIME_LIGHT_ROWS)
    );
    println!(
        "actual_production_precipitation_motion_and_support_profiles=1109,1109 original_subsets_861_retained=true"
    );
    let moss = crate::moss_feature::MossGen::load(&mut reference)
        .unwrap()
        .enable_ceiling(&mut reference)
        .unwrap();
    assert!(moss.ceiling_enabled());
    println!("actual_production_ceiling_source_config_enabled=true");
    assert!(std::env::var_os("XYO_DRY_VEGETATION_REFERENCE").is_none());assert_eq!(crate::dry_vegetation::installed().unwrap().len(),37840);println!("actual_production_dry_vegetation_support_profiles=37840 exact_source_hash=true");let cactus=crate::cactus::installed().unwrap();assert_eq!(cactus.len(),37840);println!("actual_production_cactus_support_profiles=37840 exact_source_hash=true");let shadows=crate::shadow_support::ShadowProfiles::installed().unwrap();assert_eq!(shadows.len(),1109);let ground=crate::assets::load_ground_catalog(&mut reference).unwrap();assert_eq!(ground.len(),crate::world::CATALOG.len());println!("actual_production_installed_ground_shadow_profiles=1109 original_catalog_models={} exact=true",ground.len());
    let original = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .join("source-data/moss-gen-2641/source-placed-moss-profiles.tsv");
    let source_rows = std::fs::read_to_string(original).unwrap().lines().count();
    assert_eq!(source_rows, 37840);
    assert!(moss.mapped_source_profiles() > 0);
    println!(
        "actual_production_installed_moss_profile_rows={source_rows} native_mapped_profiles={} original_placed_config_and_profile_hash_exact=true",
        moss.mapped_source_profiles()
    );
    let n = parse_table(&std::fs::read_to_string(path.join("states.tsv")).unwrap())
        .unwrap()
        .len();
    assert_eq!(n, SOURCE_RUNTIME_LIGHT_ROWS);
    println!(
        "actual_production_installed_runtime_light_local_decorator_lichen_ice_weather_profiles_exact=true states={n}"
    );
}




