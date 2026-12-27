//! Original 26.4.1 fluid-state heights and renderer corner sampling.
//! Geometry and texture animation data are independent of the unfinished live fluid simulation.
use std::path::Path;
type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidKind {
    Water,
    Lava,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Air,
    Solid,
    Glass,
    Fluid(FluidKind, u8),
}
impl Cell {
    fn kind(self) -> Option<FluidKind> {
        if let Self::Fluid(k, _) = self {
            Some(k)
        } else {
            None
        }
    }
}
pub fn amount(level: u8) -> u8 {
    assert!(level <= 15);
    if level >= 8 { 8 } else { 8 - level }
}
pub fn source(level: u8) -> bool {
    level == 0
}
pub fn own_height(level: u8) -> f32 {
    amount(level) as f32 / 9.
}
pub fn height(cell: Cell, above: Cell, kind: FluidKind) -> f32 {
    match cell {
        Cell::Fluid(k, l) if k == kind => {
            if above.kind() == Some(kind) {
                1.
            } else {
                own_height(l)
            }
        }
        Cell::Solid | Cell::Glass => -1.,
        _ => 0.,
    }
}
pub(crate) fn average(center: f32, first: f32, second: f32, diagonal: f32) -> f32 {
    if second >= 1. || first >= 1. {
        return 1.;
    }
    let mut sum = 0f32;
    let mut count = 0f32;
    let mut add = |h: f32| {
        if h >= 0.8 {
            sum += h * 10.;
            count += 10.;
        } else if h >= 0. {
            sum += h;
            count += 1.;
        }
    };
    if second > 0. || first > 0. {
        if diagonal >= 1. {
            return 1.;
        }
        add(diagonal);
    }
    add(center);
    add(second);
    add(first);
    sum / count
}
/// NW, SW, SE, NE in source tesselation vertex order. `cells` is 3x3 lower then 3x3 upper.
pub fn corners(cells: [Cell; 18], kind: FluidKind) -> [f32; 4] {
    let h = |i: usize| height(cells[i], cells[9 + i], kind);
    let c = h(4);
    if c >= 1. {
        return [1.; 4];
    }
    let (n, s, e, w) = (h(1), h(7), h(5), h(3));
    [
        average(c, n, w, h(0)),
        average(c, s, w, h(6)),
        average(c, s, e, h(8)),
        average(c, n, e, h(2)),
    ]
}
fn oracle_cell(n: u8) -> Result<Cell> {
    match n {
        0 => Ok(Cell::Air),
        1 => Ok(Cell::Solid),
        2 => Ok(Cell::Glass),
        3..=18 => Ok(Cell::Fluid(FluidKind::Water, n - 3)),
        19..=34 => Ok(Cell::Fluid(FluidKind::Lava, n - 19)),
        _ => Err("Invalid fluid fixture cell".into()),
    }
}
/// Source block-local surface geometry for pure fluids with air, stone and glass neighbours.
/// Texture coordinates for flowing tops still require the source flow-vector transform.
#[derive(Clone, Debug)]
pub struct SurfaceFace {
    pub normal: &'static str,
    pub vertices: [[f32; 3]; 4],
    pub shade: u8,
    pub overlay: bool,
    pub reversed: bool,
}
pub fn surface_faces(cells: [Cell; 27]) -> Vec<SurfaceFace> {
    surface_faces_shaped(cells, [0; 27])
}
/// Shapes: 0 ordinary, 1 bottom slab, 2 top slab. Source face-occlusion tests use the full
/// fluid quad bounds; opaque slab geometry masks the occupied half in the depth pass.
pub fn surface_faces_shaped(cells: [Cell; 27], shapes: [u8; 27]) -> Vec<SurfaceFace> {
    let kind = cells[13].kind().expect("central fluid required");
    let mut samples = [Cell::Air; 18];
    samples.copy_from_slice(&cells[9..]);
    for i in 0..18 {
        if shapes[i + 9] != 0 && samples[i].kind() != Some(kind) {
            samples[i] = Cell::Solid;
        }
    }
    let mut h = corners(samples, kind);
    let same = |i: usize| cells[i].kind() == Some(kind);
    let solid = |i: usize| cells[i] == Cell::Solid && shapes[i] == 0;
    let top = !same(22) && !((solid(22) || shapes[22] == 1) && h.iter().all(|v| *v == 1.));
    let bottom = !same(4) && !solid(4) && shapes[4] != 2 && shapes[13] != 1;
    let bottom_y = if bottom { 0.001 } else { 0. };
    let mut out = Vec::new();
    let mut emit = |normal, reverse, vertices, shade, overlay, back| {
        out.push(SurfaceFace {
            normal,
            vertices,
            shade,
            overlay,
            reversed: false,
        });
        if back {
            out.push(SurfaceFace {
                normal: reverse,
                vertices: [vertices[0], vertices[3], vertices[2], vertices[1]],
                shade,
                overlay,
                reversed: true,
            });
        }
    };
    if top {
        for v in &mut h {
            *v -= 0.001;
        }
        emit(
            "UP",
            "DOWN",
            [
                [0., h[0], 0.],
                [0., h[1], 1.],
                [1., h[2], 1.],
                [1., h[3], 0.],
            ],
            255,
            false,
            (18..27).any(|i| !same(i) && cells[i] != Cell::Solid),
        );
    }
    if bottom {
        emit(
            "DOWN",
            "UP",
            [
                [0., bottom_y, 0.],
                [1., bottom_y, 0.],
                [1., bottom_y, 1.],
                [0., bottom_y, 1.],
            ],
            128,
            false,
            false,
        );
    }
    for (i, n, r, a, b, xz, shade) in [
        (10, "NORTH", "SOUTH", 0, 3, [[0., 0.001], [1., 0.001]], 204),
        (
            14,
            "EAST",
            "WEST",
            3,
            2,
            [[1. - 0.001, 0.], [1. - 0.001, 1.]],
            153,
        ),
        (
            16,
            "SOUTH",
            "NORTH",
            2,
            1,
            [[1., 1. - 0.001], [0., 1. - 0.001]],
            204,
        ),
        (12, "WEST", "EAST", 1, 0, [[0.001, 1.], [0.001, 0.]], 153),
    ] {
        if same(i) || solid(i) || (shapes[i] == 1 && h[a].max(h[b]) <= 0.5) {
            continue;
        }
        let overlay = kind == FluidKind::Water && cells[i] == Cell::Glass;
        emit(
            n,
            r,
            [
                [xz[0][0], h[a], xz[0][1]],
                [xz[1][0], h[b], xz[1][1]],
                [xz[1][0], bottom_y, xz[1][1]],
                [xz[0][0], bottom_y, xz[0][1]],
            ],
            shade,
            overlay,
            !overlay,
        );
    }
    out
}
/// Local flow vector used by source fluid surface UVs and current physics.
/// This scope includes pure fluids, air, stone and glass, not arbitrary waterlogged shapes.
pub fn flow_vector(cells: [Cell; 27]) -> [f64; 3] {
    flow_vector_shaped(cells, [0; 27])
}
pub fn flow_vector_shaped(cells: [Cell; 27], shapes: [u8; 27]) -> [f64; 3] {
    let Cell::Fluid(kind, level) = cells[13] else {
        return [0.; 3];
    };
    let own = own_height(level);
    let mut out = [0.; 3];
    for (i, x, z) in [(10, 0., -1.), (14, 1., 0.), (16, 0., 1.), (12, -1., 0.)] {
        let h = match cells[i] {
            Cell::Fluid(k, l) if k == kind => own_height(l),
            Cell::Fluid(..) => continue,
            _ => 0.,
        };
        let delta = if h > 0. {
            own - h
        } else if cells[i] == Cell::Air {
            match cells[i - 9] {
                Cell::Fluid(k, l) if k == kind => own - (own_height(l) - 8. / 9.),
                _ => 0.,
            }
        } else {
            0.
        };
        if delta != 0. {
            out[0] += (x * delta) as f64;
            out[2] += (z * delta) as f64;
        }
    }
    let normalize = |v: [f64; 3]| {
        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if len < 0.000009999999747378752 {
            [0.; 3]
        } else {
            [v[0] / len, v[1] / len, v[2] / len]
        }
    };
    if level >= 8
        && [10, 14, 16, 12, 19, 23, 25, 21]
            .iter()
            .any(|&i| shapes[i] == 0 && matches!(cells[i], Cell::Solid | Cell::Glass))
    {
        out = normalize(out);
        out[1] -= 6.;
    }
    normalize(out)
}
fn source_atan2(mut y: f64, mut x: f64) -> f64 {
    let len = x * x + y * y;
    let ny = y < 0.;
    let nx = x < 0.;
    if ny {
        y = -y;
    }
    if nx {
        x = -x;
    }
    let swap = y > x;
    if swap {
        std::mem::swap(&mut x, &mut y);
    }
    let inv = f64::from_bits(6910469410427058090 - (len.to_bits() >> 1));
    let inv = inv * (1.5 - (0.5 * len * inv) * inv);
    x *= inv;
    y *= inv;
    let bias = f64::from_bits(4805340802404319232);
    let rounded = bias + y;
    let i = rounded.to_bits() as u32;
    let frac = rounded - bias;
    let asin = (i as f64 / 256.).asin();
    let cos = asin.cos();
    let error = y * cos - x * frac;
    let mut a = asin + ((6. + error * error) * error) * (1. / 6.);
    if swap {
        a = std::f64::consts::FRAC_PI_2 - a;
    }
    if nx {
        a = std::f64::consts::PI - a;
    }
    if ny {
        a = -a;
    }
    a
}
fn source_sincos(a: f64) -> (f32, f32) {
    let t = a.abs() * 10430.378350470453;
    let sin = |i: u32| -> f32 {
        match i & 65535 {
            0 | 32768 => 0.,
            16384 => 1.,
            49152 => -1.,
            i => (i as f64 / 10430.378350470453).sin() as f32,
        }
    };
    (
        sin((t + 0.5) as u32) * if a < 0. { -1. } else { 1. },
        sin((t + 16384. + 0.5) as u32),
    )
}
/// Normalized top UV, plus true when the original flowing rather than still texture is selected.
pub fn top_uv(flow: [f64; 3]) -> ([[f32; 2]; 4], bool) {
    if flow[0] == 0. && flow[2] == 0. {
        return ([[0., 0.], [0., 1.], [1., 1.], [1., 0.]], false);
    }
    let angle = source_atan2(flow[2], flow[0]) as f32 - std::f32::consts::FRAC_PI_2;
    let (s, c) = source_sincos(angle as f64);
    let (s, c) = (s * 0.25, c * 0.25);
    (
        [
            [0.5 + (-c - s), 0.5 + (-c + s)],
            [0.5 + (-c + s), 0.5 + (c + s)],
            [0.5 + (c + s), 0.5 + (c - s)],
            [0.5 + (c - s), 0.5 + (-c - s)],
        ],
        true,
    )
}
/// Material index and normalized UV for a verified surface face, independent from atlas placement.
pub fn face_texture(face: &SurfaceFace, kind: FluidKind, flow: [f64; 3]) -> (usize, [[f32; 2]; 4]) {
    let (material, mut uv) = if face.shade == 255 {
        let (uv, flowing) = top_uv(flow);
        (if flowing { 1 } else { 0 }, uv)
    } else if face.shade == 128 {
        (0, [[0., 0.], [1., 0.], [1., 1.], [0., 1.]])
    } else {
        let mut uv = [[0.; 2]; 4];
        for i in 0..4 {
            let k = if face.reversed { [0, 3, 2, 1][i] } else { i };
            uv[i] = [
                if k == 1 || k == 2 { 0.5 } else { 0. },
                if k < 2 {
                    (1. - face.vertices[i][1]) * 0.5
                } else {
                    0.5
                },
            ];
        }
        return (
            if face.overlay {
                2
            } else if kind == FluidKind::Lava {
                4
            } else {
                1
            },
            uv,
        );
    };
    if face.reversed {
        uv = [uv[0], uv[3], uv[2], uv[1]];
    }
    (
        if kind == FluidKind::Lava {
            material + 3
        } else {
            material
        },
        uv,
    )
}
/// Collision-wall test for source block shapes expressed in eighth-block octants.
/// Each of the four face quadrants must have a passage remaining; a fully covered union blocks flow.
pub fn pass_wall(a: u8, b: u8, axis: usize, positive: bool) -> bool {
    if a == 255 || b == 255 {
        return false;
    }
    let axes: Vec<_> = (0..3).filter(|&i| i != axis).collect();
    let bit = |p: [usize; 3]| 1u8 << (p[0] + 2 * p[2] + 4 * p[1]);
    for i in 0..2 {
        for j in 0..2 {
            let mut p = [0; 3];
            p[axes[0]] = i;
            p[axes[1]] = j;
            p[axis] = positive as usize;
            let covered_a = a & bit(p) != 0;
            p[axis] = (!positive) as usize;
            let covered_b = b & bit(p) != 0;
            if !covered_a && !covered_b {
                return true;
            }
        }
    }
    false
}
pub fn can_replace_fluid(current: Cell, incoming: Cell, above: Cell, down: bool) -> bool {
    match current {
        Cell::Fluid(FluidKind::Water, _) => down && incoming.kind() != Some(FluidKind::Water),
        Cell::Fluid(FluidKind::Lava, _) => {
            height(current, above, FluidKind::Lava) >= 4. / 9.
                && incoming.kind() == Some(FluidKind::Water)
        }
        _ => false,
    }
}
pub fn delay_and_drop(kind: FluidKind, fast_lava: bool) -> (u8, u8) {
    match (kind, fast_lava) {
        (FluidKind::Water, _) => (5, 1),
        (FluidKind::Lava, true) => (10, 1),
        (FluidKind::Lava, false) => (30, 2),
    }
}
/// Source getNewLiquid decision for centre, north/east/south/west, above, below in pure-fluid worlds.
/// Scheduler, side slope search and reactions are deliberately not part of this primitive.
pub fn new_liquid(kind: FluidKind, convert: bool, drop: u8, cells: [Cell; 7]) -> Cell {
    let mask = |c| {
        if matches!(c, Cell::Solid | Cell::Glass) {
            255
        } else {
            0
        }
    };
    let mut max = 0;
    let mut count = 0;
    for (i, axis, pos) in [(1, 2, false), (2, 0, true), (3, 2, true), (4, 0, false)] {
        if let Cell::Fluid(k, l) = cells[i] {
            if k == kind && pass_wall(mask(cells[0]), mask(cells[i]), axis, pos) {
                max = max.max(amount(l));
                count += source(l) as u8;
            }
        }
    }
    if convert
        && count >= 2
        && (matches!(cells[6], Cell::Solid | Cell::Glass) || cells[6] == Cell::Fluid(kind, 0))
    {
        return Cell::Fluid(kind, 0);
    }
    if cells[5].kind() == Some(kind) && pass_wall(mask(cells[0]), mask(cells[5]), 1, true) {
        return Cell::Fluid(kind, 8);
    }
    if max <= drop {
        Cell::Air
    } else {
        Cell::Fluid(kind, 8 - (max - drop))
    }
}
const HORIZONTAL: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
/// Source min-slope side spread; pure-fluid and full solid scope only.
pub fn spread_sides(
    kind: FluidKind,
    convert: bool,
    drop: u8,
    slope: u8,
    get: &impl Fn(i32, i32, i32) -> Cell,
) -> [Option<Cell>; 4] {
    let pass = |a: Cell, b: Cell| {
        !matches!(a, Cell::Solid | Cell::Glass)
            && !matches!(b, Cell::Solid | Cell::Glass)
            && b != Cell::Fluid(kind, 0)
    };
    let hole = |x, z| {
        !matches!(get(x, 0, z), Cell::Solid | Cell::Glass)
            && !matches!(get(x, -1, z), Cell::Solid | Cell::Glass)
    };
    fn distance(
        kind: FluidKind,
        slope: u8,
        get: &impl Fn(i32, i32, i32) -> Cell,
        x: i32,
        z: i32,
        depth: u8,
        ignore: usize,
    ) -> u16 {
        let here = get(x, 0, z);
        let mut best = 1000;
        for (i, (dx, dz)) in HORIZONTAL.iter().copied().enumerate() {
            if i == ignore {
                continue;
            }
            let (nx, nz) = (x + dx, z + dz);
            let other = get(nx, 0, nz);
            if matches!(here, Cell::Solid | Cell::Glass)
                || matches!(other, Cell::Solid | Cell::Glass)
                || other == Cell::Fluid(kind, 0)
            {
                continue;
            }
            if !matches!(get(nx, -1, nz), Cell::Solid | Cell::Glass) {
                return depth as u16;
            }
            if depth < slope {
                best = best.min(distance(kind, slope, get, nx, nz, depth + 1, (i + 2) % 4));
            }
        }
        best
    }
    let mut best = 1000;
    let mut result = [None; 4];
    for (i, (x, z)) in HORIZONTAL.iter().copied().enumerate() {
        let target = get(x, 0, z);
        if !pass(get(0, 0, 0), target) {
            continue;
        }
        let n = new_liquid(
            kind,
            convert,
            drop,
            [
                target,
                get(x, 0, z - 1),
                get(x + 1, 0, z),
                get(x, 0, z + 1),
                get(x - 1, 0, z),
                get(x, 1, z),
                get(x, -1, z),
            ],
        );
        let d = if hole(x, z) {
            0
        } else {
            distance(kind, slope, get, x, z, 1, (i + 2) % 4)
        };
        if d < best {
            result = [None; 4];
        }
        if d <= best {
            if target == Cell::Air || can_replace_fluid(target, n, get(x, 1, z), false) {
                result[i] = Some(n);
            }
            best = d;
        }
    }
    result
}
/// Pure-fluid single scheduled event. Writes are returned in source execution order:
/// centre recomputation, down flow, then enum-ordered side flows. Clock/scheduling and reactions are separate.
pub fn tick_pure(
    kind: FluidKind,
    convert: bool,
    drop: u8,
    slope: u8,
    get: &impl Fn(i32, i32, i32) -> Cell,
) -> Vec<((i32, i32, i32), Cell)> {
    let mut writes = Vec::new();
    let current = get(0, 0, 0);
    let Cell::Fluid(k, l) = current else {
        return writes;
    };
    if k != kind {
        return writes;
    }
    let new_at = |x, y, z, g: &dyn Fn(i32, i32, i32) -> Cell| {
        new_liquid(
            kind,
            convert,
            drop,
            [
                g(x, y, z),
                g(x, y, z - 1),
                g(x + 1, y, z),
                g(x, y, z + 1),
                g(x - 1, y, z),
                g(x, y + 1, z),
                g(x, y - 1, z),
            ],
        )
    };
    let changed = if source(l) {
        current
    } else {
        new_at(0, 0, 0, get)
    };
    if changed != current {
        writes.push(((0, 0, 0), changed));
    }
    let Cell::Fluid(_, new_level) = changed else {
        return writes;
    };
    let g = |x, y, z| {
        if (x, y, z) == (0, 0, 0) {
            changed
        } else {
            get(x, y, z)
        }
    };
    let below = g(0, -1, 0);
    let hole = !matches!(below, Cell::Solid | Cell::Glass);
    let mut down = None;
    if hole && below != Cell::Fluid(kind, 0) {
        let n = new_at(0, -1, 0, &g);
        if below == Cell::Air || can_replace_fluid(below, n, g(0, 0, 0), true) {
            down = Some(n);
            if n != below {
                writes.push(((0, -1, 0), n));
            }
        }
    }
    let after = |x, y, z| {
        if (x, y, z) == (0, -1, 0) {
            down.unwrap_or(below)
        } else {
            g(x, y, z)
        }
    };
    let count = HORIZONTAL
        .iter()
        .filter(|&&(x, z)| after(x, 0, z) == Cell::Fluid(kind, 0))
        .count();
    let side = if down.is_some() {
        count >= 3
    } else {
        source(new_level) || !hole
    };
    if side && (new_level >= 8 || amount(new_level) > drop) {
        let choices = spread_sides(kind, convert, drop, slope, &after);
        for i in [0, 2, 3, 1] {
            if let Some(c) = choices[i] {
                let (x, z) = HORIZONTAL[i];
                if after(x, 0, z) != c {
                    writes.push(((x, 0, z), c));
                }
            }
        }
    }
    writes
}
/// Source water update for air/full solids, water and dry/waterlogged oak slab states.
/// Flowing water cannot enter a dry slab; a newly converted source can.
pub fn tick_slab_water(
    convert: bool,
    get: &impl Fn(i32, i32, i32) -> NativeId,
) -> Vec<((i32, i32, i32), NativeId)> {
    use crate::world::*;
    fn is_water(b: NativeId) -> Option<u8> {
        contained_fluid(b).and_then(|(k, l)| (k == FluidKind::Water).then_some(l))
    }
    fn mask(b: NativeId) -> u8 {
        if crate::oak_leaves::is_leaf(b){return 255}match slab_shape(b) {
            1 => 15,
            2 => 240,
            _ => {
                if b == AIR || is_water(b).is_some() {
                    0
                } else {
                    255
                }
            }
        }
    }
    fn pass(a: NativeId, b: NativeId, axis: usize, positive: bool) -> bool {
        pass_wall(mask(a), mask(b), axis, positive)
    }
    fn may_hold(b: NativeId) -> bool {
        b == AIR || is_water(b).is_some() || slab_shape(b) != 0 || b == SLAB_DOUBLE||crate::oak_leaves::is_leaf(b)
    }
    fn specific(b: NativeId, n: NativeId) -> bool {
        if b == SLAB_DOUBLE {
            return false;
        }
        if slab_shape(b) != 0||crate::oak_leaves::is_leaf(b) {
            return n == WATER_START;
        }
        true
    }
    fn may_pass(a: NativeId, b: NativeId, axis: usize, pos: bool) -> bool {
        is_water(b) != Some(0) && may_hold(b) && pass(a, b, axis, pos)
    }
    fn hole(a: NativeId, b: NativeId) -> bool {
        pass(a, b, 1, false)
            && (is_water(b).is_some() || may_hold(b) && specific(b, WATER_START + 1))
    }
    fn update(old: NativeId, new: NativeId) -> NativeId {
        if crate::oak_leaves::is_leaf(old)&&new==WATER_START{crate::oak_leaves::with_water(old,true).unwrap()}else if slab_shape(old) == 1 && new == WATER_START {
            SLAB_WET_BOTTOM
        } else if slab_shape(old) == 2 && new == WATER_START {
            SLAB_WET_TOP
        } else {
            new
        }
    }
    fn new_at(pos: (i32, i32, i32), convert: bool, g: &dyn Fn(i32, i32, i32) -> NativeId) -> NativeId {
        let (x, y, z) = pos;
        let c = g(x, y, z);
        let mut max = 0;
        let mut count = 0;
        for (dx, dz, axis, positive) in [
            (0, -1, 2, false),
            (1, 0, 0, true),
            (0, 1, 2, true),
            (-1, 0, 0, false),
        ] {
            let b = g(x + dx, y, z + dz);
            if let Some(l) = is_water(b) {
                if pass(c, b, axis, positive) {
                    max = max.max(amount(l));
                    count += (l == 0) as u8;
                }
            }
        }
        let below = g(x, y - 1, z);
        if convert && count >= 2 && (mask(below) != 0 || is_water(below) == Some(0)) {
            return WATER_START;
        }
        let above = g(x, y + 1, z);
        if is_water(above).is_some() && pass(c, above, 1, true) {
            return WATER_START + 8;
        }
        if max <= 1 {
            AIR
        } else {
            WATER_START + 8 - (max - 1)as NativeId
        }
    }
    fn distance(g: &dyn Fn(i32, i32, i32) -> NativeId, x: i32, z: i32, depth: u8, ignore: usize) -> u16 {
        let here = g(x, 0, z);
        let mut best = 1000;
        for (i, (dx, dz)) in HORIZONTAL.iter().copied().enumerate() {
            if i == ignore {
                continue;
            }
            let (nx, nz) = (x + dx, z + dz);
            let n = g(nx, 0, nz);
            let axis = if dx == 0 { 2 } else { 0 };
            if !may_pass(here, n, axis, dx + dz > 0) || !specific(n, WATER_START + 1) {
                continue;
            }
            if hole(n, g(nx, -1, nz)) {
                return depth as u16;
            }
            if depth < 4 {
                best = best.min(distance(g, nx, nz, depth + 1, (i + 2) % 4));
            }
        }
        best
    }
    let mut writes = Vec::new();
    let current = get(0, 0, 0);
    let Some(l) = is_water(current) else {
        return writes;
    };
    let changed = if l == 0 {
        current
    } else {
        new_at((0, 0, 0), convert, get)
    };
    if changed != current {
        writes.push(((0, 0, 0), changed));
    }
    let Some(level) = is_water(changed) else {
        return writes;
    };
    let g = |x, y, z| {
        if (x, y, z) == (0, 0, 0) {
            changed
        } else {
            get(x, y, z)
        }
    };
    let below = g(0, -1, 0);
    let n = new_at((0, -1, 0), convert, &g);
    let down =
        may_pass(changed, below, 1, false) && is_water(below).is_none() && specific(below, n);
    let after_down = if down { update(below, n) } else { below };
    if down && after_down != below {
        writes.push(((0, -1, 0), after_down));
    }
    let h = |x, y, z| {
        if (x, y, z) == (0, -1, 0) {
            after_down
        } else {
            g(x, y, z)
        }
    };
    let src_count = HORIZONTAL
        .iter()
        .filter(|&&(x, z)| is_water(h(x, 0, z)) == Some(0))
        .count();
    let side = if down {
        src_count >= 3
    } else {
        level == 0 || !hole(changed, below)
    };
    if side && (level >= 8 || amount(level) > 1) {
        let mut best = 1000;
        let mut choices = [None; 4];
        for (i, (x, z)) in HORIZONTAL.iter().copied().enumerate() {
            let b = h(x, 0, z);
            let axis = if x == 0 { 2 } else { 0 };
            if !may_pass(changed, b, axis, x + z > 0) {
                continue;
            }
            let n = new_at((x, 0, z), convert, &h);
            if !specific(b, n) {
                continue;
            }
            let d = if hole(b, h(x, -1, z)) {
                0
            } else {
                distance(&h, x, z, 1, (i + 2) % 4)
            };
            if d < best {
                choices = [None; 4];
            }
            if d <= best {
                if is_water(b).is_none() {
                    choices[i] = Some(update(b, n));
                }
                best = d;
            }
        }
        for i in [0, 2, 3, 1] {
            if let Some(n) = choices[i] {
                let (x, z) = HORIZONTAL[i];
                if h(x, 0, z) != n {
                    writes.push(((x, 0, z), n));
                }
            }
        }
    }
    writes
}
pub fn verify_slab_tick(path: &Path) -> Result<String> {
    use crate::world::*;
    let s = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let decode = |n: u8| match n {
        0 => Ok(AIR),
        1 | 2 => Ok(STONE),
        3..=18 => Ok(WATER_START + n as NativeId - 3),
        35 => Ok(SLAB_BOTTOM),
        36 => Ok(SLAB_WET_BOTTOM),
        37 => Ok(SLAB_TOP),
        38 => Ok(SLAB_WET_TOP),
        39 => Ok(SLAB_DOUBLE),
        _ => Err(format!("Unexpected block {n}")),
    };
    let mut grid = std::collections::BTreeMap::new();
    let (mut cases, mut cells, mut mismatch, mut changed, mut wet_centers, mut converted) =
        (0, 0, 0, 0, 0, 0);
    let mut writes = Vec::new();
    let mut before = grid.clone();
    for l in s.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        if p[0] == "C" {
            if p.len() != 681 {
                return Err(format!("bad fixture row {}", p.len()));
            }
            grid.clear();
            let mut i = 5;
            for y in -2..=1 {
                for z in -6..=6 {
                    for x in -6..=6 {
                        grid.insert((x, y, z), decode(p[i].parse().map_err(|_| "Bad cell")?)?);
                        i += 1;
                    }
                }
            }
            before = grid.clone();
            wet_centers += wet_slab(grid[&(0, 0, 0)]) as usize;
            writes = tick_slab_water(p[2] == "true", &|x, y, z| {
                *grid.get(&(x, y, z)).unwrap_or(&AIR)
            });
            for &(q, b) in &writes {
                if wet_slab(b) && !wet_slab(grid[&q]) {
                    converted += 1;
                }
                grid.insert(q, b);
            }
        } else if p[0] == "A" {
            if p.len() != 677 {
                return Err("Bad source result".into());
            }
            let mut i = 1;
            for y in -2..=1 {
                for z in -6..=6 {
                    for x in -6..=6 {
                        let q = (x, y, z);
                        let e = decode(p[i].parse().map_err(|_| "Bad result cell")?)?;
                        let actual = grid[&q];
                        if actual != e {
                            mismatch += 1;
                            if mismatch <= 8 {
                                eprintln!(
                                    "slab tick case {cases} {q:?} actual={actual} source={e} center={} writes={writes:?}",
                                    before[&(0, 0, 0)]
                                );
                            }
                        }
                        changed += (before[&q] != e) as usize;
                        cells += 1;
                        i += 1;
                    }
                }
            }
            cases += 1;
        } else {
            return Err("Bad source row".into());
        }
    }
    if cases != 512 || mismatch != 0 {
        return Err(format!(
            "slab ticks={cases} cells={cells} changed={changed} mismatches={mismatch} wet_centers={wet_centers} converted={converted}"
        ));
    }
    Ok(format!(
        "source_slab_tick_cases={cases}\ncompared_cells={cells}\nsource_changed_cells={changed}\nwaterlogged_centers={wet_centers}\nsource_converted_slabs={converted}\nmismatches={mismatch}\n"
    ))
}
/// Original source LevelTicks comparison with actual native World including queue save/reopen.
pub fn verify_slab_scheduler(dir: &Path, out: &Path) -> Result<String> {
    use crate::world::*;
    let (
        mut snapshots,
        mut compared,
        mut state_mismatches,
        mut order_mismatches,
        mut queue_mismatches,
        mut resumes,
        mut events,
    ) = (0, 0, 0, 0, 0, 0, 0);
    for top in [false, true] {
        let text = std::fs::read_to_string(dir.join(format!("source-slab-scheduler-{top}.tsv")))
            .map_err(|e| e.to_string())?;
        let decode = |n: u8| match n {
            0 => Ok(AIR),
            1 => Ok(STONE),
            3..=18 => Ok(WATER_START + n as NativeId - 3),
            35 => Ok(SLAB_BOTTOM),
            36 => Ok(SLAB_WET_BOTTOM),
            37 => Ok(SLAB_TOP),
            38 => Ok(SLAB_WET_TOP),
            39 => Ok(SLAB_DOUBLE),
            _ => Err("Bad slab scheduler state".to_owned()),
        };
        let mut w = World::new_flat(
            2641,
            FlatSpec {
                min: -64,
                height: 384,
                layers: vec![AIR],
            },
        );
        let o = (15, 100, 8);
        let actor = w.spawn();
        let mut expected_events = Vec::new();
        let mut remove = false;
        for l in text.lines() {
            let p = l.split('\t').collect::<Vec<_>>();
            let n = |i: usize| p[i].parse::<i32>().map_err(|e| e.to_string());
            if p[0] == "E" {
                expected_events.push((n(2)? + o.0, n(3)? + o.1, n(4)? + o.2));
            } else if p[0] == "REMOVE" {
                remove = true;
            } else if p[0] == "T" {
                let t = n(1)?;
                if t == 0 {
                    let mut i = 3;
                    for y in -2..=1 {
                        for z in -5..=5 {
                            for x in -5..=5 {
                                let b = decode(n(i)? as u8)?;
                                if b != AIR {
                                    w.set((x + o.0, y + o.1, z + o.2), b);
                                }
                                i += 1;
                            }
                        }
                    }
                    w.stream(o.0 as f32, o.2 as f32, 1);
                    w.begin_water_clock();
                } else {
                    let actual = w.advance_water_tick();
                    events += actual.len();
                    if actual != expected_events {
                        order_mismatches += 1;
                        if order_mismatches <= 3 {
                            eprintln!(
                                "scheduler slab top={top} tick={t} actual={actual:?} source={expected_events:?}"
                            );
                        }
                    }
                    if remove {
                        w.set(o, if top { SLAB_TOP } else { SLAB_BOTTOM });
                        remove = false;
                    }
                    if t == 25 || t == 45 {
                        let path = out.join(format!("slab-{top}-resume-{t}.xyo"));
                        w.save(&path, &actor).map_err(|e| e.to_string())?;
                        let (mut r, _) = World::restore(&path).map_err(|e| e.to_string())?;
                        if w.water_queue.pending != r.water_queue.pending
                            || w.water_tick != r.water_tick
                        {
                            return Err("slab scheduler queue restore mismatch".into());
                        }
                        r.stream(o.0 as f32, o.2 as f32, 1);
                        w = r;
                        resumes += 1;
                    }
                }
                expected_events.clear();
                if w.pending_water_ticks() != n(2)? as usize {
                    queue_mismatches += 1;
                    if queue_mismatches <= 3 {
                        eprintln!(
                            "slab top={top} tick={t} queue {} source {}",
                            w.pending_water_ticks(),
                            n(2)?
                        );
                    }
                }
                let mut i = 3;
                for y in -2..=1 {
                    for z in -5..=5 {
                        for x in -5..=5 {
                            let a = w.get(x + o.0, y + o.1, z + o.2);
                            let e = decode(n(i)? as u8)?;
                            if a != e {
                                state_mismatches += 1;
                                if state_mismatches <= 6 {
                                    eprintln!(
                                        "slab top={top} tick={t} {x},{y},{z} actual {a} expected {e}"
                                    );
                                }
                            }
                            i += 1;
                            compared += 1;
                        }
                    }
                }
                snapshots += 1;
            } else {
                return Err("Bad slab scheduler row".into());
            }
        }
        if w.water_deferred != 0 {
            return Err("slab scheduler deferred unexpectedly".into());
        }
    }
    if (
        snapshots,
        state_mismatches,
        order_mismatches,
        queue_mismatches,
        resumes,
    ) != (162, 0, 0, 0, 4)
    {
        return Err(format!(
            "slab scheduler snapshots={snapshots} cells={compared} state={state_mismatches} order={order_mismatches} queue={queue_mismatches} restores={resumes}"
        ));
    }
    Ok(format!(
        "world_snapshots={snapshots}\nworld_compared_cells={compared}\nworld_state_mismatches={state_mismatches}\nworld_event_order_mismatches={order_mismatches}\nworld_queue_mismatches={queue_mismatches}\nworld_events={events}\nworld_save_reopens={resumes}\n"
    ))
}
/// Source-style water scheduled tick queue for active loaded chunks. Normal-priority events
/// use trigger time and insertion order, deduplicate per position, drain due entries before invoking them.
#[derive(Debug)]
pub(crate) struct WaterQueue {
    pub(crate) pending: std::collections::BTreeMap<(u64,u64), (i32,i32,i32)>,
    pub(crate) positions: std::collections::BTreeSet<(i32,i32,i32)>,
    pub(crate) sequence:u64,
    by_pos:std::collections::BTreeMap<(i32,i32,i32),(u64,u64)>,
    pub(crate) revision:u64,
}
impl WaterQueue {
    fn next_revision()->u64 { static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1); NEXT.fetch_add(1,std::sync::atomic::Ordering::Relaxed) }
    pub(crate) fn new()->Self {Self{pending:Default::default(),positions:Default::default(),sequence:0,by_pos:Default::default(),revision:Self::next_revision()}}
    pub(crate) fn schedule(&mut self,p:(i32,i32,i32),time:u64){if self.positions.insert(p){let key=(time,self.sequence);self.pending.insert(key,p);self.by_pos.insert(p,key);self.sequence+=1;self.revision=Self::next_revision();}}
    pub(crate) fn pending_key(&self,p:(i32,i32,i32))->Option<(u64,u64)>{self.by_pos.get(&p).copied()}
    // Source packed relative delay is restored at actual chunk reentry. Preserve the compatibility local identity, only change due.
    pub(crate) fn retime_pos(&mut self,p:(i32,i32,i32),due:u64)->bool{let Some(old)=self.by_pos.get(&p).copied()else{return false};if old.0==due{return true}assert_eq!(self.pending.remove(&old),Some(p));let key=(due,old.1);assert!(self.pending.insert(key,p).is_none());self.by_pos.insert(p,key);self.revision=Self::next_revision();true}
    pub(crate) fn remove_pos(&mut self,p:(i32,i32,i32))->Option<(u64,u64)>{let key=self.by_pos.remove(&p)?;assert_eq!(self.pending.remove(&key),Some(p));assert!(self.positions.remove(&p));self.revision=Self::next_revision();Some(key)}
    pub(crate) fn drain_active(&mut self,time:u64,active:impl Fn((i32,i32,i32))->bool)->Vec<(i32,i32,i32)>{let positions=self.pending.range(..=(time,u64::MAX)).filter_map(|(_,p)|active(*p).then_some(*p)).collect::<Vec<_>>();for &p in &positions{self.remove_pos(p).unwrap();}positions}
    pub(crate) fn restore_event(&mut self,due:u64,order:u64,p:(i32,i32,i32))->bool{if order>=self.sequence||self.positions.contains(&p)||self.pending.keys().any(|&(_,o)|o==order){return false}self.positions.insert(p);self.pending.insert((due,order),p);self.by_pos.insert(p,(due,order));self.revision=Self::next_revision();true}
    fn drain(&mut self,time:u64)->Vec<(i32,i32,i32)>{self.drain_active(time,|_|true)}
}
fn scheduler_set(
    grid: &mut std::collections::BTreeMap<(i32, i32, i32), Cell>,
    queue: &mut WaterQueue,
    p: (i32, i32, i32),
    cell: Cell,
    now: u64,
    kind: FluidKind,
    delay: u64,
) {
    let old = *grid.get(&p).unwrap_or(&Cell::Solid);
    if old == cell {
        return;
    }
    grid.insert(p, cell);
    if cell.kind() == Some(kind) {
        queue.schedule(p, now + delay);
    }
    for d in [
        (-1, 0, 0),
        (1, 0, 0),
        (0, -1, 0),
        (0, 1, 0),
        (0, 0, -1),
        (0, 0, 1),
    ] {
        let q = (p.0 + d.0, p.1 + d.1, p.2 + d.2);
        if grid.get(&q).and_then(|c| c.kind()) == Some(kind) {
            queue.schedule(q, now + delay);
        }
    }
}
pub fn verify_scheduler(path: &Path) -> Result<String> {
    Ok(scheduler_replay(path)?.0)
}
pub fn scheduler_replay(
    path: &Path,
) -> Result<(
    String,
    Vec<(u64, std::collections::BTreeMap<(i32, i32, i32), Cell>)>,
)> {
    scheduler_replay_kind(path, FluidKind::Water, false)
}
pub fn scheduler_replay_kind(
    path: &Path,
    kind: FluidKind,
    fast: bool,
) -> Result<(
    String,
    Vec<(u64, std::collections::BTreeMap<(i32, i32, i32), Cell>)>,
)> {
    let (delay, drop) = delay_and_drop(kind, fast);
    let delay = delay as u64;
    let slope = if kind == FluidKind::Lava && !fast {
        2
    } else {
        4
    };
    let convert = kind == FluidKind::Water;
    let end = delay * 16;
    let remove = delay * 8;
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut grid = std::collections::BTreeMap::new();
    let mut snapshots = Vec::new();
    let mut queue = WaterQueue::new();
    let mut actual_events = Vec::new();
    let mut source_events = Vec::<(i32, i32, i32)>::new();
    let mut previous = 0;
    let (mut rows, mut cells, mut diff, mut queue_diff, mut order_diff, mut event_count) =
        (0, 0, 0, 0, 0, 0);
    for l in content.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<i32>().map_err(|e| e.to_string());
        match p[0] {
            "E" => source_events.push((n(2)?, n(3)?, n(4)?)),
            "REMOVE" => {}
            "T" => {
                let now = n(1)? as u64;
                if p.len() != 487 {
                    return Err("Invalid scheduler snapshot".into());
                }
                if now == 0 {
                    let mut i = 3;
                    for y in -2..=1 {
                        for z in -5..=5 {
                            for x in -5..=5 {
                                grid.insert((x, y, z), oracle_cell(n(i)? as u8)?);
                                i += 1;
                            }
                        }
                    }
                    queue.schedule((0, 0, 0), delay);
                } else {
                    if now != previous + 1 {
                        return Err("Missing scheduler tick".into());
                    }
                    actual_events = queue.drain(now);
                    for &(x, y, z) in &actual_events {
                        let get = |dx, dy, dz| {
                            *grid.get(&(x + dx, y + dy, z + dz)).unwrap_or(&Cell::Solid)
                        };
                        if get(0, 0, 0).kind() != Some(kind) {
                            continue;
                        }
                        let writes = tick_pure(kind, convert, drop, slope, &get);
                        for ((dx, dy, dz), c) in writes {
                            let q = (x + dx, y + dy, z + dz);
                            let old = *grid.get(&q).unwrap_or(&Cell::Solid);
                            scheduler_set(&mut grid, &mut queue, q, c, now, kind, delay);
                            if (dx, dy, dz) == (0, 0, 0)
                                && old.kind() == c.kind()
                                && c.kind() == Some(kind)
                            {
                                queue.schedule(q, now + delay);
                            }
                        }
                    }
                    if now == remove {
                        scheduler_set(
                            &mut grid,
                            &mut queue,
                            (0, 0, 0),
                            Cell::Air,
                            now,
                            kind,
                            delay,
                        );
                    }
                }
                if actual_events != source_events {
                    order_diff += 1;
                    if order_diff <= 4 {
                        eprintln!(
                            "scheduler order tick {now} native={actual_events:?} source={source_events:?}"
                        );
                    }
                }
                event_count += source_events.len();
                source_events.clear();
                actual_events.clear();
                if queue.pending.len() != n(2)? as usize {
                    queue_diff += 1;
                    if queue_diff <= 4 {
                        eprintln!(
                            "scheduler pending tick {now} native={} source={}",
                            queue.pending.len(),
                            n(2)?
                        );
                    }
                }
                let mut i = 3;
                for y in -2..=1 {
                    for z in -5..=5 {
                        for x in -5..=5 {
                            let e = oracle_cell(n(i)? as u8)?;
                            let actual = grid.get(&(x, y, z)).copied().unwrap_or(Cell::Solid);
                            if actual != e {
                                diff += 1;
                                if diff <= 5 {
                                    eprintln!(
                                        "scheduler state tick {now} {x} {y} {z}: {actual:?} != {e:?}"
                                    );
                                }
                            }
                            i += 1;
                            cells += 1;
                        }
                    }
                }
                if [0, delay * 4, remove, delay * 13, end].contains(&now) {
                    snapshots.push((now, grid.clone()));
                }
                rows += 1;
                previous = now;
            }
            _ => return Err("Unexpected scheduler oracle row".into()),
        }
    }
    if rows != (end + 1) as usize || diff != 0 || queue_diff != 0 || order_diff != 0 {
        return Err(format!(
            "scheduler snapshots={rows} state_mismatch={diff} queue_mismatch={queue_diff} event_order_mismatch={order_diff}"
        ));
    }
    Ok((
        format!(
            "fluid_ticks={end}\nsnapshots={rows}\ncompared_cells={cells}\nsource_events={event_count}\nstate_mismatches={diff}\nqueue_mismatches={queue_diff}\norder_mismatches={order_diff}\nsource_removed_at={remove}\n"
        ),
        snapshots,
    ))
}
/// Exercise the real native World, including active chunk storage and actual save/restore of the queue mid-run.
pub fn verify_lava_scheduler(dir: &Path) -> Result<String> {
    let (a, _) = scheduler_replay_kind(
        &dir.join("source-overworld-lava.tsv"),
        FluidKind::Lava,
        false,
    )?;
    let (b, _) = scheduler_replay_kind(&dir.join("source-nether-lava.tsv"), FluidKind::Lava, true)?;
    Ok(format!("overworld:\n{a}nether:\n{b}"))
}
pub fn verify_world_scheduler(
    path: &Path,
    dir: &Path,
) -> Result<(
    String,
    Vec<(u64, crate::world::World, crate::world::Player)>,
)> {
    verify_world_scheduler_kind(path, dir, FluidKind::Water, false)
}
pub fn verify_world_scheduler_kind(
    path: &Path,
    dir: &Path,
    kind: FluidKind,
    fast: bool,
) -> Result<(
    String,
    Vec<(u64, crate::world::World, crate::world::Player)>,
)> {
    use crate::world::*;
    let (delay, _) = delay_and_drop(kind, fast);
    let delay = delay as u64;
    let end = delay * 16;
    let remove = delay * 8;
    let name = if kind == FluidKind::Water {
        "water"
    } else if fast {
        "nether-lava"
    } else {
        "overworld-lava"
    };
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut world = World::new_flat(
        2641,
        FlatSpec {
            min: -64,
            height: 384,
            layers: vec![AIR],
        },
    );
    world.fast_lava = fast;
    let origin = (15, 4, 8);
    let camera = Player {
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
        x: 15.,
        y: 10.,
        z: 18.,
        yaw: 0.,
        pitch: -31.,
        vy: 0.,
        grounded: false,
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
    let mut snapshots = Vec::new();
    let mut source_events = Vec::new();
    let (mut rows, mut total, mut errors, mut queue_errors, mut order_errors, mut resumes) =
        (0, 0, 0, 0, 0, 0);
    for l in content.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<i32>().map_err(|e| e.to_string());
        match p[0] {
            "E" => source_events.push((n(2)? + origin.0, n(3)? + origin.1, n(4)? + origin.2)),
            "REMOVE" => {}
            "T" => {
                let tick = n(1)? as u64;
                if tick == 0 {
                    let mut i = 3;
                    for y in -2..=1 {
                        for z in -5..=5 {
                            for x in -5..=5 {
                                let id = match oracle_cell(n(i)? as u8)? {
                                    Cell::Air => AIR,
                                    Cell::Solid => STONE,
                                    Cell::Fluid(k, l) => fluid_id(k, l),
                                    _ => return Err("Unexpected initial source state".into()),
                                };
                                if id != AIR {
                                    world
                                        .edits
                                        .insert((x + origin.0, y + origin.1, z + origin.2), id);
                                }
                                i += 1;
                            }
                        }
                    }
                    world.stream(origin.0 as f32, origin.2 as f32, 1);
                    world.begin_water_clock();
                } else {
                    let events = world.advance_water_tick();
                    if events != source_events {
                        order_errors += 1;
                        if order_errors <= 3 {
                            eprintln!(
                                "world scheduler order tick {tick}: {events:?} source={source_events:?}"
                            );
                        }
                    }
                    if tick == remove {
                        world.set(origin, AIR);
                    }
                    if tick == delay * 5 || tick == delay * 9 {
                        let save = dir.join(format!("native-{name}-resume-{tick}.xyo"));
                        world.save(&save, &camera).map_err(|e| e.to_string())?;
                        let (mut restored, _) = World::restore(&save).map_err(|e| e.to_string())?;
                        if restored.water_tick != world.water_tick
                            || restored.water_queue.pending != world.water_queue.pending
                            || restored.water_queue.sequence != world.water_queue.sequence
                            || restored.lava_queue.pending != world.lava_queue.pending
                            || restored.lava_queue.sequence != world.lava_queue.sequence
                            || restored.fast_lava != world.fast_lava
                        {
                            return Err("Native water queue restore mismatch".into());
                        }
                        restored.stream(origin.0 as f32, origin.2 as f32, 1);
                        world = restored;
                        resumes += 1;
                    }
                }
                source_events.clear();
                if world.pending_water_ticks() != n(2)? as usize {
                    queue_errors += 1;
                    if queue_errors <= 3 {
                        eprintln!(
                            "world scheduler queue tick {tick} {} != {}",
                            world.pending_water_ticks(),
                            n(2)?
                        );
                    }
                }
                let mut i = 3;
                for y in -2..=1 {
                    for z in -5..=5 {
                        for x in -5..=5 {
                            let e = match oracle_cell(n(i)? as u8)? {
                                Cell::Air => AIR,
                                Cell::Solid => STONE,
                                Cell::Fluid(k, l) => fluid_id(k, l),
                                _ => return Err("Unexpected source block".into()),
                            };
                            let actual = world.get(x + origin.0, y + origin.1, z + origin.2);
                            if actual != e {
                                errors += 1;
                                if errors <= 3 {
                                    eprintln!(
                                        "world scheduler state tick {tick} {x} {y} {z} {actual} != {e}"
                                    );
                                }
                            }
                            total += 1;
                            i += 1;
                        }
                    }
                }
                if [0, delay * 4, remove, delay * 13, end].contains(&tick) {
                    let save = dir.join(format!("native-{name}-actual-{tick}.xyo"));
                    world.save(&save, &camera).map_err(|e| e.to_string())?;
                    let (snapshot, camera) = World::restore(&save).map_err(|e| e.to_string())?;
                    snapshots.push((tick, snapshot, camera));
                }
                rows += 1;
            }
            _ => return Err("Invalid world scheduler row".into()),
        }
    }
    if rows != (end + 1) as usize
        || resumes != 2
        || errors != 0
        || order_errors != 0
        || queue_errors != 0
        || world.water_deferred != 0
    {
        return Err(format!(
            "World scheduler rows={rows} resumes={resumes} state_errors={errors} order_errors={order_errors} queue_errors={queue_errors} deferred={}",
            world.water_deferred
        ));
    }
    Ok((
        format!(
            "world_scheduler_snapshots={rows}\nworld_cells={total}\nsource_state_mismatches={errors}\nsource_event_order_mismatches={order_errors}\nsource_queue_mismatches={queue_errors}\nqueue_save_reopens={resumes}\nunsupported_deferred={}\n",
            world.water_deferred
        ),
        snapshots,
    ))
}
pub fn verify_events(path: &Path) -> Result<String> {
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut rows, mut errors, mut changed_cells, mut written_cells, mut changed_cases) =
        (0, 0, 0, 0, 0);
    let mut grid = [Cell::Air; 507];
    let mut kind = FluidKind::Water;
    let (mut convert, mut drop, mut slope) = (false, 1, 4);
    for l in content.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        if p[0] == "C" && p.len() == 512 {
            kind = if p[1] == "3" {
                FluidKind::Water
            } else {
                FluidKind::Lava
            };
            convert = p[2] == "true";
            drop = p[3].parse::<u8>().map_err(|e| e.to_string())?;
            slope = p[4].parse::<u8>().map_err(|e| e.to_string())?;
            for i in 0..507 {
                grid[i] = oracle_cell(p[i + 5].parse::<u8>().map_err(|e| e.to_string())?)?;
            }
        } else if p[0] == "A" && p.len() == 508 {
            let index = |x: i32, y: i32, z: i32| ((y + 1) * 169 + (z + 6) * 13 + x + 6) as usize;
            let get = |x: i32, y: i32, z: i32| {
                if x.abs() > 6 || z.abs() > 6 || y.abs() > 1 {
                    Cell::Solid
                } else {
                    grid[index(x, y, z)]
                }
            };
            let writes = tick_pure(kind, convert, drop, slope, &get);
            let mut after = grid;
            written_cells += writes.len();
            for ((x, y, z), c) in writes {
                after[index(x, y, z)] = c;
            }
            let mut changed = false;
            for i in 0..507 {
                let e = oracle_cell(p[i + 1].parse::<u8>().map_err(|e| e.to_string())?)?;
                changed_cells += (grid[i] != e) as usize;
                changed |= grid[i] != e;
                if after[i] != e {
                    errors += 1;
                    if errors <= 5 {
                        eprintln!("tick event case {rows} index {i}: {:?} != {e:?}", after[i]);
                    }
                }
            }
            changed_cases += changed as usize;
            rows += 1;
        } else {
            return Err("Invalid event oracle".into());
        }
    }
    if rows != 512 || errors != 0 {
        return Err(format!("fluid event rows={rows} mismatches={errors}"));
    }
    Ok(format!(
        "single_tick_server_cases={rows}\ncompared_cells={}\nchanged_cases={changed_cases}\nsource_changed_cells={changed_cells}\nnative_writes={written_cells}\nmismatches={errors}\nfluid_tick_scheduler=false\n",
        rows * 507
    ))
}
pub fn verify_slope(path: &Path) -> Result<String> {
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut rows = 0;
    let mut errors = 0;
    let mut choices = 0;
    let mut cases_with_holes = 0;
    let mut grid = [Cell::Air; 507];
    let mut kind = FluidKind::Water;
    let (mut convert, mut drop, mut slope) = (false, 1, 4);
    for l in content.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        if p[0] == "C" && p.len() == 512 {
            kind = if p[1] == "3" {
                FluidKind::Water
            } else {
                FluidKind::Lava
            };
            convert = p[2] == "true";
            drop = p[3].parse::<u8>().map_err(|e| e.to_string())?;
            slope = p[4].parse::<u8>().map_err(|e| e.to_string())?;
            let (_, d) = delay_and_drop(kind, rows >= 256);
            let expected_slope = if kind == FluidKind::Lava && rows < 256 {
                2
            } else {
                4
            };
            if drop != d || slope != expected_slope {
                return Err("Source slope radius mismatch".into());
            }
            for i in 0..507 {
                grid[i] = oracle_cell(p[i + 5].parse::<u8>().map_err(|e| e.to_string())?)?;
            }
            cases_with_holes += grid[..169].iter().any(|c| *c == Cell::Air) as usize;
        } else if p[0] == "S" && p.len() == 5 {
            let get = |x: i32, y: i32, z: i32| -> Cell {
                if x.abs() > 6 || z.abs() > 6 || y.abs() > 1 {
                    return Cell::Solid;
                }
                grid[((y + 1) * 169 + (z + 6) * 13 + x + 6) as usize]
            };
            let got = spread_sides(kind, convert, drop, slope, &get);
            for i in 0..4 {
                let code = p[i + 1].parse::<i16>().map_err(|e| e.to_string())?;
                let e = if code < 0 {
                    None
                } else {
                    Some(oracle_cell(code as u8)?)
                };
                choices += e.is_some() as usize;
                if got[i] != e {
                    errors += 1;
                    if errors <= 5 {
                        eprintln!("spread case {rows} side {i}: {:?} != {e:?}", got[i]);
                    }
                }
            }
            rows += 1;
        } else {
            return Err("Invalid source slope oracle".into());
        }
    }
    if rows != 512 || errors != 0 {
        return Err(format!("Slope oracle rows={rows} mismatches={errors}"));
    }
    Ok(format!(
        "server_cases={rows}\nside_decisions={}\nselected_directions={choices}\nterrain_hole_cases={cases_with_holes}\nmismatches={errors}\nfluid_tick_scheduler=false\n",
        rows * 4
    ))
}
pub fn verify_new_liquid(path: &Path) -> Result<String> {
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut rows, mut mismatch, mut seam, mut converted, mut falling, mut empty, mut flowing) =
        (0, 0, 0, 0, 0, 0, 0);
    for l in content.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        if p.len() != 13 {
            return Err("Invalid new-liquid row".into());
        }
        let num = |i: usize| p[i].parse::<u8>().map_err(|e| e.to_string());
        let kind = if p[0] == "0" {
            FluidKind::Water
        } else {
            FluidKind::Lava
        };
        let (delay, drop) = delay_and_drop(kind, rows >= 2048);
        if delay != num(3)? || drop != num(2)? {
            return Err(format!("Source dimension delay mismatch {l}"));
        }
        let mut cells = [Cell::Air; 7];
        for i in 0..7 {
            cells[i] = oracle_cell(num(i + 5)?)?;
        }
        let actual = new_liquid(kind, p[1] == "true", drop, cells);
        let expected = oracle_cell(num(12)?)?;
        if actual != expected {
            mismatch += 1;
            if mismatch <= 5 {
                eprintln!("new liquid mismatch {l}: {actual:?} != {expected:?}");
            }
        }
        seam += (num(4)? == 1) as usize;
        match actual {
            Cell::Air => empty += 1,
            Cell::Fluid(_, 0) => converted += 1,
            Cell::Fluid(_, 8..=15) => falling += 1,
            Cell::Fluid(..) => flowing += 1,
            _ => unreachable!(),
        };
        rows += 1;
    }
    if rows != 4096 || seam != 2048 || mismatch != 0 {
        return Err(format!(
            "Source getNewLiquid rows={rows} seam={seam} mismatch={mismatch}"
        ));
    }
    Ok(format!(
        "server_source_rows={rows}\ncross_chunk_seam_cases={seam}\nmismatches={mismatch}\nconverted_source={converted}\nfalling={falling}\nempty={empty}\nflowing={flowing}\nwater_delay=5\noverworld_lava_delay=30\nfast_lava_delay=10\nfluid_tick_scheduler=false\n"
    ))
}
/// Source LiquidBlock reaction checks neighbours in exactly UP, NORTH, SOUTH, WEST, EAST order.
/// A water neighbour produces obsidian at source level or cobblestone otherwise, unless an earlier blue-ice/soul-soil test wins.
pub fn contact_reaction(lava: NativeId, adj: [NativeId; 6]) -> Option<NativeId> {
    use crate::world::*;
    let Some((FluidKind::Lava, l)) = fluid_state(lava) else {
        return None;
    };
    for &b in &adj[..5] {
        if contained_fluid(b).is_some_and(|(k, _)| k == FluidKind::Water) {
            return Some(if l == 0 { 49 } else { 25 });
        }
        if adj[5] == SOUL_SOIL && b == BLUE_ICE {
            return Some(BASALT);
        }
    }
    None
}
fn reaction_native(c: u8) -> Result<NativeId> {
    use crate::world::*;
    Ok(match c {
        0 => AIR,
        1 | 2 => STONE,
        3..=18 => fluid_id(FluidKind::Water, c - 3),
        19..=34 => fluid_id(FluidKind::Lava, c - 19),
        35 => SOUL_SOIL,
        36 => BLUE_ICE,
        37 => 49,
        38 => 25,
        39 => BASALT,
        _ => return Err("Invalid reaction fixture".into()),
    })
}
pub fn bucket_pickup(block: NativeId) -> Option<NativeId> {
    use crate::world::*;
    if block == POWDER_SNOW {
        return Some(POWDER_SNOW_BUCKET);
    }
    match contained_fluid(block) {
        Some((FluidKind::Water, 0)) => Some(WATER_BUCKET),
        Some((FluidKind::Lava, 0)) => Some(LAVA_BUCKET),
        _ => None,
    }
}
pub fn bucket_empty(item: NativeId, block: NativeId, water_evaporates: bool) -> Option<NativeId> {
    use crate::world::*;
    if let Some(wet)=crate::wet_fence_stairs::with_water(block,!water_evaporates||crate::wet_fence_stairs::is_wet(block)){return (item==WATER_BUCKET).then_some(wet)}
    if crate::dripleaf_runtime::is(block){if item!=WATER_BUCKET{return None}return crate::dripleaf_runtime::with_water(block,!water_evaporates||crate::dripleaf_runtime::wet(block))}
    if crate::hanging_roots::is_root(block){if item!=WATER_BUCKET{return None}return Some(if water_evaporates{block}else{crate::hanging_roots::WET})}
    if crate::oak_leaves::is_leaf(block){if item!=WATER_BUCKET{return None}return Some(if water_evaporates{block}else{crate::oak_leaves::with_water(block,true).unwrap()})}if crate::pointed::profile(block).is_some(){if item!=WATER_BUCKET{return None}return Some(if water_evaporates{block}else{crate::pointed::place_water(block,true).unwrap_or(block)})}
    if crate::lichen::is_lichen(block){if item!=WATER_BUCKET{return None}return Some(if water_evaporates{block}else{crate::lichen_interactions::place_water(block,true).unwrap_or(block)})}
    if slab_shape(block) != 0 {
        if item != WATER_BUCKET {
            return None;
        }
        return Some(if water_evaporates {
            block
        } else if dry_slab(block) == SLAB_BOTTOM {
            SLAB_WET_BOTTOM
        } else {
            SLAB_WET_TOP
        });
    }
    if block != AIR && fluid_state(block).is_none() && !plant(block) {
        return None;
    }
    match item {
        WATER_BUCKET => Some(if water_evaporates {
            block
        } else {
            fluid_id(FluidKind::Water, 0)
        }),
        LAVA_BUCKET => Some(fluid_id(FluidKind::Lava, 0)),
        POWDER_SNOW_BUCKET => Some(POWDER_SNOW),
        _ => None,
    }
}
pub fn verify_bucket(path: &Path) -> Result<String> {
    use crate::world::*;
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut picks, mut empties, mut errors, mut deferred) = (0, 0, 0, 0);
    for l in content.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let num = |i: usize| p[i].parse::<u8>().map_err(|e| e.to_string());
        let decode = |n| {
            if n == 35 {
                Ok(SHORT_GRASS)
            } else {
                reaction_native(n)
            }
        };
        let code = num(2)?;
        if code >= 36 {
            deferred += 1;
            continue;
        }
        let b = decode(code)?;
        if p[0] == "P" {
            let actual = bucket_pickup(b);
            let result = match actual {
                Some(WATER_BUCKET) => "minecraft:water_bucket",
                Some(LAVA_BUCKET) => "minecraft:lava_bucket",
                _ => "empty",
            };
            errors += (result != p[3] || if actual.is_some() { AIR } else { b } != decode(num(4)?)?)
                as usize;
            picks += 1;
        } else if p[0] == "E" {
            let item = if p[3] == "minecraft:water_bucket" {
                WATER_BUCKET
            } else {
                LAVA_BUCKET
            };
            let result = bucket_empty(item, b, p[1] == "nether");
            errors += (result.is_some() != (p[4] == "true")
                || result.unwrap_or(b) != decode(num(5)?)?) as usize;
            empties += 1;
        } else {
            return Err("Unexpected bucket source row".into());
        }
    }
    if picks != 64 || empties != 144 || errors != 0 || deferred != 8 {
        return Err(format!(
            "Bucket pickup={picks} empty={empties} errors={errors} deferred={deferred}"
        ));
    }
    Ok(format!(
        "source_pickup_cases={picks}\nsource_empty_cases={empties}\nmismatches={errors}\nwaterlogged_cases_deferred={deferred}\n"
    ))
}
pub fn verify_slab_bucket(path: &Path) -> Result<String> {
    use crate::world::*;
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let decode = |n: u8| match n {
        36 => Ok(SLAB_TOP),
        37 => Ok(SLAB_WET_TOP),
        38 => Ok(SLAB_BOTTOM),
        39 => Ok(SLAB_WET_BOTTOM),
        40 => Ok(SLAB_DOUBLE),
        _ => Err("Invalid slab fixture code".to_owned()),
    };
    let (mut picks, mut empty, mut invalid, mut mismatch) = (0, 0, 0, 0);
    for l in text.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let n = |i: usize| p[i].parse::<u8>().map_err(|e| e.to_string());
        let code = n(2)?;
        if code == 41 {
            invalid += 1;
            continue;
        }
        let b = decode(code)?;
        if p[0] == "P" {
            let result = bucket_pickup(b);
            let actual = if result == Some(WATER_BUCKET) {
                "minecraft:water_bucket"
            } else {
                "empty"
            };
            mismatch += (actual != p[3]
                || if result.is_some() { dry_slab(b) } else { b } != decode(n(4)?)?)
                as usize;
            picks += 1;
        } else if p[0] == "E" {
            let item = if p[3] == "minecraft:water_bucket" {
                WATER_BUCKET
            } else {
                LAVA_BUCKET
            };
            let actual = bucket_empty(item, b, p[1] == "nether");
            mismatch += (actual.is_some() != (p[4] == "true")
                || actual.unwrap_or(b) != decode(n(5)?)?) as usize;
            empty += 1;
        } else {
            return Err("Invalid fixture".into());
        }
    }
    if (picks, empty, invalid, mismatch) != (10, 20, 6, 0) {
        return Err(format!(
            "Slab bucket mismatch {picks} {empty} {invalid} {mismatch}"
        ));
    }
    Ok(format!(
        "source_slab_pickup_cases={picks}\nsource_slab_empty_cases={empty}\ninvalid_double_waterlogged_excluded={invalid}\nmismatches={mismatch}\n"
    ))
}
pub fn verify_reaction(path: &Path) -> Result<String> {
    use crate::world::*;
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut cases, mut down, mut mismatch, mut obsidian, mut cobble, mut basalt, mut unchanged) =
        (0, 0, 0, 0, 0, 0, 0);
    for l in content.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let num = |i: usize| p[i].parse::<u8>().map_err(|e| e.to_string());
        if p[0] == "R" && p.len() == 10 {
            let lava = reaction_native(num(1)?)?;
            let mut adj = [AIR; 6];
            for i in 0..6 {
                adj[i] = reaction_native(num(i + 2)?)?;
            }
            let r = contact_reaction(lava, adj);
            let e = reaction_native(num(8)?)?;
            let actual = r.unwrap_or(lava);
            mismatch += (actual != e || r.is_none() != (p[9] == "true")) as usize;
            match r {
                Some(49) => obsidian += 1,
                Some(25) => cobble += 1,
                Some(BASALT) => basalt += 1,
                None => unchanged += 1,
                _ => return Err("Unexpected reaction result".into()),
            };
            cases += 1;
        } else if p[0] == "D" && p.len() == 4 {
            let (target, incoming) = (reaction_native(num(1)?)?, reaction_native(num(2)?)?);
            let actual = if fluid_state(target).is_some_and(|(k, _)| k == FluidKind::Water)
                && fluid_state(incoming).is_some_and(|(k, _)| k == FluidKind::Lava)
            {
                STONE
            } else {
                target
            };
            mismatch += (actual != reaction_native(num(3)?)?) as usize;
            down += 1;
        } else {
            return Err("Invalid reaction oracle row".into());
        }
    }
    if cases != 2048 || down != 256 || mismatch != 0 {
        return Err(format!(
            "Reaction cases={cases} downward={down} mismatch={mismatch}"
        ));
    }
    Ok(format!(
        "contact_cases={cases}\ndownward_cases={down}\nobsidian={obsidian}\ncobblestone={cobble}\nbasalt={basalt}\nunchanged={unchanged}\nmismatches={mismatch}\n"
    ))
}
pub fn verify_spread(path: &Path) -> Result<String> {
    let contents = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut walls, mut replaces, mut errors) = (0, 0, 0);
    let mask = |i: u8| -> u8 {
        match i {
            0 | 3..=34 => 0,
            1 | 2 | 37 => 255,
            35 => 15,
            36 => 240,
            38..=77 => {
                let n = (i - 38) as usize;
                crate::world::stair_mask(n % 4, n / 4 % 2 == 1, n / 8)
            }
            _ => unreachable!(),
        }
    };
    for l in contents.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        let num = |i: usize| p[i].parse::<u8>().map_err(|e| e.to_string());
        let direction = |v: &str| -> Result<(usize, bool)> {
            match v {
                "WEST" => Ok((0, false)),
                "EAST" => Ok((0, true)),
                "DOWN" => Ok((1, false)),
                "UP" => Ok((1, true)),
                "NORTH" => Ok((2, false)),
                "SOUTH" => Ok((2, true)),
                _ => Err("Invalid source direction".into()),
            }
        };
        let (got, expected) = if p[0] == "W" && p.len() == 5 {
            let (a, b) = (num(1)?, num(2)?);
            let (axis, positive) = direction(p[3])?;
            walls += 1;
            (pass_wall(mask(a), mask(b), axis, positive), p[4] == "true")
        } else if p[0] == "R" && p.len() == 6 {
            replaces += 1;
            (
                can_replace_fluid(
                    oracle_cell(num(1)?)?,
                    oracle_cell(num(2)?)?,
                    oracle_cell(num(3)?)?,
                    p[4] == "DOWN",
                ),
                p[5] == "true",
            )
        } else {
            return Err("Invalid fluid spread oracle".into());
        };
        if got != expected {
            errors += 1;
            if errors <= 5 {
                eprintln!("fluid spread mismatch {l}: {got}");
            }
        }
    }
    if walls != 36504 || replaces != 18432 || errors != 0 {
        return Err(format!(
            "Fluid spread walls={walls} replacement={replaces} mismatch={errors}"
        ));
    }
    Ok(format!(
        "wall_pairs={walls}\nreplacement_queries={replaces}\nmismatches={errors}\nfluid_tick_scheduler=false\n"
    ))
}
pub fn verify_quads(path: &Path) -> Result<String> {
    let contents = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let (mut cases, mut rows, mut mismatches, mut vertices) = (0, 0, 0, 0);
    let mut faces = Vec::new();
    let mut cursor = 0;
    let mut max_error = 0f32;
    let mut uv_components = 0;
    let mut uv_mismatch = 0;
    let mut overlay_faces = 0;
    let mut flow = [0.; 3];
    let mut flow_rows = 0;
    let mut flow_mis = 0;
    let mut top_uv_components = 0;
    let mut top_uv_mis = 0;
    let mut flowing_tops = 0;
    let mut has_slabs = false;
    for l in contents.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        if p[0] == "C" {
            if cursor != faces.len() {
                return Err(format!(
                    "Quad count mismatch case {}: {cursor} vs {}",
                    cases - 1,
                    faces.len()
                ));
            }
            if p.len() != 29 {
                return Err("Bad case".into());
            }
            let mut cells = [Cell::Air; 27];
            let mut shapes = [0; 27];
            for i in 0..27 {
                let code = p[i + 2].parse::<u8>().map_err(|e| e.to_string())?;
                if (35..=38).contains(&code) {
                    has_slabs = true;
                    shapes[i] = if code < 37 { 1 } else { 2 };
                    cells[i] = if code % 2 == 0 {
                        Cell::Fluid(FluidKind::Water, 0)
                    } else {
                        Cell::Solid
                    };
                } else {
                    cells[i] = oracle_cell(code)?;
                }
            }
            faces = surface_faces_shaped(cells, shapes);
            flow = flow_vector_shaped(cells, shapes);
            cursor = 0;
            cases += 1;
        } else if p[0] == "F" {
            if p.len() != 4 {
                return Err("Bad source flow row".into());
            }
            for k in 0..3 {
                let e = u64::from_str_radix(p[k + 1], 16).map_err(|e| e.to_string())?;
                if flow[k].to_bits() != e {
                    flow_mis += 1;
                    if flow_mis <= 4 {
                        eprintln!(
                            "flow case {} component {} {:?} != {:?}",
                            cases - 1,
                            k,
                            flow[k],
                            f64::from_bits(e)
                        );
                    }
                }
            }
            flow_rows += 1;
        } else if p[0] == "Q" {
            let f = faces.get(cursor).ok_or_else(|| {
                format!("Unexpected source quad case {} index {cursor}", cases - 1)
            })?;
            if p.len() != 25 || f.normal != p[1] || f.shade.to_string() != p[3] {
                return Err(format!(
                    "Quad direction/shade mismatch case {} index {cursor}: {} {} vs {} {}",
                    cases - 1,
                    f.normal,
                    f.shade,
                    p[1],
                    p[3]
                ));
            }
            for v in 0..4 {
                for a in 0..3 {
                    let e = f32::from_bits(
                        u32::from_str_radix(p[5 + v * 5 + a], 16).map_err(|e| e.to_string())?,
                    );
                    let value = f.vertices[v][a];
                    if e.to_bits() != value.to_bits() {
                        mismatches += 1;
                        max_error = max_error.max((e - value).abs());
                        if mismatches <= 3 {
                            eprintln!(
                                "case {} quad {} vertex {} axis {} {} != {}",
                                cases - 1,
                                cursor,
                                v,
                                a,
                                value,
                                e
                            );
                        }
                    }
                    vertices += 1;
                }
            }
            if p[2] != "-1" || p[4] != "15728880" {
                return Err("Unexpected fixture tint/light".into());
            }
            if f.shade != 255 {
                let mut uv = [[0.; 2]; 4];
                if f.shade == 128 {
                    uv = [[0., 0.], [0.125, 0.], [0.125, 0.25], [0., 0.25]];
                } else {
                    let (u0, du, dv) = if f.overlay {
                        overlay_faces += 1;
                        (0.75, 0.125, 0.25)
                    } else {
                        (0.25, 0.25, 0.5)
                    };
                    for v in 0..4 {
                        let k = if f.reversed { [0, 3, 2, 1][v] } else { v };
                        uv[v] = [
                            u0 + du * if k == 1 || k == 2 { 0.5 } else { 0. },
                            dv * if k < 2 {
                                (1. - f.vertices[v][1]) * 0.5
                            } else {
                                0.5
                            },
                        ];
                    }
                }
                for v in 0..4 {
                    for a in 0..2 {
                        let e =
                            u32::from_str_radix(p[8 + v * 5 + a], 16).map_err(|e| e.to_string())?;
                        uv_components += 1;
                        uv_mismatch += (uv[v][a].to_bits() != e) as usize;
                    }
                }
            }
            if f.shade == 255 && flow_rows > 0 {
                let (uv, flowing) = top_uv(flow);
                flowing_tops += flowing as usize;
                let (u0, du, dv) = if flowing {
                    (0.25, 0.25, 0.5)
                } else {
                    (0., 0.125, 0.25)
                };
                for v in 0..4 {
                    let k = if f.reversed { [0, 3, 2, 1][v] } else { v };
                    for (a, value) in [u0 + du * uv[k][0], dv * uv[k][1]].into_iter().enumerate() {
                        let e =
                            u32::from_str_radix(p[8 + v * 5 + a], 16).map_err(|e| e.to_string())?;
                        top_uv_components += 1;
                        if value.to_bits() != e {
                            top_uv_mis += 1;
                            if top_uv_mis <= 4 {
                                eprintln!(
                                    "top uv case {} vertex {} axis {} {} != {}",
                                    cases - 1,
                                    v,
                                    a,
                                    value,
                                    f32::from_bits(e)
                                );
                            }
                        }
                    }
                }
            }
            cursor += 1;
            rows += 1;
        } else {
            return Err("Bad quad row".into());
        }
    }
    if cursor != faces.len()
        || cases != 512
        || rows != if has_slabs { 2855 } else { 2977 }
        || mismatches != 0
        || uv_mismatch != 0
        || flow_mis != 0
        || top_uv_mis != 0
        || (flow_rows != 0 && flow_rows != 512)
    {
        return Err(format!(
            "Quad proof cases={cases} quads={rows} coords={vertices} mismatches={mismatches} max_error={max_error} uv_mismatches={uv_mismatch} flow_mismatches={flow_mis} top_uv_mismatches={top_uv_mis}"
        ));
    }
    Ok(format!(
        "cases={cases}\nquads={rows}\ncoordinates={vertices}\ncoordinate_mismatches={mismatches}\nmax_error={max_error}\nside_bottom_uv_components={uv_components}\nside_bottom_uv_mismatches={uv_mismatch}\noverlay_faces={overlay_faces}\nflow_rows={flow_rows}\nflow_mismatches={flow_mis}\ntop_uv_components={top_uv_components}\ntop_uv_mismatches={top_uv_mis}\nflowing_top_faces={flowing_tops}\nlive_renderer=false\n"
    ))
}
#[derive(Debug)]
pub struct Animation {
    pub width: u32,
    pub height: u32,
    pub columns:u32,
    pub rows:u32,
    pub sequence: Vec<(usize, u32)>,
    pub interpolate: bool,
    pub pixels: Vec<Vec<u8>>,
}
impl Animation {
    pub fn load(r: &mut crate::assets::Reference, name: &str, animated: bool) -> Result<Self> {
        let path = format!("assets/minecraft/textures/block/{name}.png");
        Self::load_path(r, &path, animated)
    }
    pub fn load_path(r: &mut crate::assets::Reference, path: &str, animated: bool) -> Result<Self> {
        let data = r.read(path)?;
        let meta:serde_json::Value=if animated{serde_json::from_slice(&r.read(&format!("{path}.mcmeta"))?).map_err(|e|e.to_string())?}else{serde_json::json!({})};
        Self::decode(data,meta,animated)
    }
    pub fn decode(data:Vec<u8>,meta:serde_json::Value,animated:bool)->Result<Self>{
        let mut decoder = png::Decoder::new(std::io::Cursor::new(data));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
        let mut buffer = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buffer).map_err(|e| e.to_string())?;
        let (sw, sh) = (info.width, info.height);
        if sw == 0 || sh == 0 || sw > 4096 || sh > 16384 {
            return Err("Unsupported source fluid atlas dimensions".into());
        }
        let a = &meta["animation"];
        let dim = |k: &str| a[k].as_u64().map(|v| v as u32);
        let (width, height) = if animated {
            match (dim("width"), dim("height")) {
                (Some(w), Some(h)) => (w, h),
                (Some(w), None) => (w, sh),
                (None, Some(h)) => (sw, h),
                (None, None) => (sw.min(sh), sw.min(sh)),
            }
        } else {
            (sw, sh)
        };
        if width == 0 || height == 0 || sw % width != 0 || sh % height != 0 {
            return Err("Invalid animation frame dimensions".into());
        }
        let columns = sw / width;
        let rows = sh / height;
        let frames = (columns * rows) as usize;
        let default_time = a["frametime"].as_u64().unwrap_or(1) as u32;
        if default_time == 0 {
            return Err("Invalid animation frame duration".into());
        }
        let sequence = if let Some(v) = a["frames"].as_array() {
            let mut seq = Vec::new();
            for f in v {
                let i = f
                    .as_u64()
                    .or_else(|| f["index"].as_u64())
                    .ok_or("Invalid animation frame")? as usize;
                let t = f["time"].as_u64().unwrap_or(default_time as u64) as u32;
                if i >= frames || t == 0 {
                    return Err("Source animation frame out of range".into());
                }
                seq.push((i, t));
            }
            seq
        } else {
            (0..frames).map(|i| (i, default_time)).collect()
        };
        if sequence.is_empty() {
            return Err("Empty animation frame sequence".into());
        }
        let samples = info.color_type.samples();
        let mut pixels = Vec::with_capacity(frames);
        for i in 0..frames {
            let x0 = i as u32 % columns * width;
            let y0 = i as u32 / columns * height;
            let mut rgba = Vec::with_capacity(width as usize * height as usize * 4);
            for y in y0..y0 + height {
                for x in x0..x0 + width {
                    let j = (y * sw + x) as usize * samples;
                    match info.color_type {
                        png::ColorType::Rgba => rgba.extend_from_slice(&buffer[j..j + 4]),
                        png::ColorType::Rgb => {
                            rgba.extend_from_slice(&buffer[j..j + 3]);
                            rgba.push(255);
                        }
                        png::ColorType::Grayscale => {
                            rgba.extend([buffer[j], buffer[j], buffer[j], 255])
                        }
                        png::ColorType::GrayscaleAlpha => {
                            rgba.extend([buffer[j], buffer[j], buffer[j], buffer[j + 1]])
                        }
                        _ => return Err("Unsupported decoded fluid texture".into()),
                    }
                }
            }
            pixels.push(rgba);
        }
        Ok(Self {
            width,
            height,
            columns,
            rows,
            sequence,
            interpolate: a["interpolate"].as_bool().unwrap_or(false),
            pixels,
        })
    }
    // Original SpriteContents animation state chooses a frame at each 20 Hz
    // texture tick; original interpolation uses source subframe/time fraction,
    // quantized to thousandths. CPU upload preserves the exact base-level pixels.
    pub fn interpolated_rgba(&self, tick: u64) -> Vec<u8> {
        let mut t = tick % self.cycle();
        for (i, &(frame, duration)) in self.sequence.iter().enumerate() {
            if t < duration as u64 {
                if !self.interpolate || t == 0 {
                    return self.pixels[frame].clone();
                }
                let next = self.sequence[(i + 1) % self.sequence.len()].0;
                let mix = ((t as f32 / duration as f32) * 1000.) as i32 as f32 / 1000.;
                return self.pixels[frame]
                    .iter()
                    .zip(&self.pixels[next])
                    .map(|(&a, &b)| ((a as f32 * (1. - mix) + b as f32 * mix).round()) as u8)
                    .collect();
            }
            t -= duration as u64;
        }
        unreachable!()
    }
    pub fn cycle(&self) -> u64 {
        self.sequence.iter().map(|(_, t)| *t as u64).sum()
    }
    pub fn frame(&self, tick: u64) -> usize {
        let mut t = tick % self.cycle();
        for (i, n) in &self.sequence {
            if t < *n as u64 {
                return *i;
            }
            t -= *n as u64;
        }
        unreachable!()
    }
}
pub fn verify(r: &mut crate::assets::Reference, path: &Path) -> Result<String> {
    let states =
        std::fs::read_to_string(path.join("source-fluid-states.tsv")).map_err(|e| e.to_string())?;
    let (mut rows, mut errors) = (0, 0);
    for l in states.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        if p.len() != 4 {
            return Err("Invalid fluid state row".into());
        }
        let Cell::Fluid(_, level) = oracle_cell(p[0].parse::<u8>().map_err(|e| e.to_string())?)?
        else {
            return Err("Expected fluid state".into());
        };
        errors += (amount(level) != p[1].parse::<u8>().map_err(|e| e.to_string())?
            || source(level) != (p[2] == "true")
            || own_height(level).to_bits()
                != u32::from_str_radix(p[3], 16).map_err(|e| e.to_string())?)
            as usize;
        rows += 1;
    }
    let table =
        std::fs::read_to_string(path.join("source-corners.tsv")).map_err(|e| e.to_string())?;
    let (mut samples, mut corners_errors, mut max_error) = (0, 0, 0f32);
    for l in table.lines() {
        let p = l.trim_end_matches('\t').split('\t').collect::<Vec<_>>();
        if p.len() != 22 {
            return Err("Invalid source corner row".into());
        }
        let mut cells = [Cell::Air; 18];
        for k in 0..18 {
            cells[k] = oracle_cell(p[k].parse::<u8>().map_err(|e| e.to_string())?)?;
        }
        let actual = corners(cells, cells[4].kind().ok_or("Missing central fluid")?);
        for k in 0..4 {
            let e = f32::from_bits(u32::from_str_radix(p[18 + k], 16).map_err(|e| e.to_string())?);
            corners_errors += (e.to_bits() != actual[k].to_bits()) as usize;
            max_error = max_error.max((e - actual[k]).abs());
            samples += 1;
        }
    }
    if rows != 32 || errors != 0 || samples != 16384 || corners_errors != 0 {
        return Err(format!(
            "Source fluid state rows={rows}, errors={errors}, corner samples={samples}, errors={corners_errors}, max_error={max_error}"
        ));
    }
    let mut report = format!(
        "fluid_state_rows={rows}\nstate_mismatches={errors}\ncorner_samples={samples}\ncorner_mismatches={corners_errors}\nmax_error={max_error}\n"
    );
    for (n, animated, size, count, cycle) in [
        ("water_still", true, 16, 32, 64),
        ("water_flow", true, 32, 32, 32),
        ("water_overlay", false, 16, 1, 1),
        ("lava_still", true, 16, 20, 76),
        ("lava_flow", true, 32, 16, 48),
    ] {
        let a = Animation::load(r, n, animated)?;
        if a.width != size
            || a.height != size
            || a.pixels.len() != count
            || a.cycle() != cycle
            || a.pixels
                .iter()
                .any(|b| b.len() != size as usize * size as usize * 4)
        {
            return Err(format!("Unexpected reference fluid sprite {n}"));
        }
        if a.frame(0) != 0 || a.frame(cycle) != 0 {
            return Err("Fluid animation cycle mismatch".into());
        }
        report.push_str(&format!(
            "{n}: frame={}x{}, unique={}, timeline={}, cycle_ticks={}, interpolate={}\n",
            a.width,
            a.height,
            a.pixels.len(),
            a.sequence.len(),
            a.cycle(),
            a.interpolate
        ));
    }
    Ok(report + "live_fluid_rendering=false\nfluid_simulation=false\n")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn water_queue_retains_inactive_due_and_rejects_duplicate() {
        let mut q = WaterQueue::new();
        q.schedule((15, 4, 8), 5);
        q.schedule((16, 4, 8), 5);
        q.schedule((16, 4, 8), 6);
        assert_eq!(q.drain_active(5, |p| p.0 < 16), vec![(15, 4, 8)]);
        assert_eq!(q.pending.len(), 1);
        assert_eq!(q.drain_active(9, |_| true), vec![(16, 4, 8)]);
        assert!(q.restore_event(12, 0, (1, 1, 1)));
        assert!(!q.restore_event(13, 0, (2, 1, 1)));
    }
    #[test]
    fn pure_tick_source_enum_order() {
        let get = |x, y, z| {
            if y < 0 {
                Cell::Solid
            } else if (x, y, z) == (0, 0, 0) {
                Cell::Fluid(FluidKind::Water, 0)
            } else {
                Cell::Air
            }
        };
        let writes = tick_pure(FluidKind::Water, true, 1, 4, &get);
        let f = Cell::Fluid(FluidKind::Water, 1);
        assert_eq!(
            writes,
            vec![
                ((0, 0, -1), f),
                ((0, 0, 1), f),
                ((-1, 0, 0), f),
                ((1, 0, 0), f)
            ]
        );
    }
    #[test]
    fn source_height_and_corners() {
        assert_eq!(own_height(0), 8. / 9.);
        assert_eq!(own_height(7), 1. / 9.);
        assert_eq!(own_height(15), 8. / 9.);
        let mut cells = [Cell::Air; 18];
        cells[4] = Cell::Fluid(FluidKind::Water, 0);
        let c = corners(cells, FluidKind::Water);
        assert!(c.iter().all(|h| *h == c[0] && *h > 0. && *h < 8. / 9.));
        cells[13] = Cell::Fluid(FluidKind::Water, 0);
        assert_eq!(corners(cells, FluidKind::Water), [1.; 4]);
    }
}

use crate::world::NativeId;




#[test]fn source_leaf_water_tick_when_supplied(){let Ok(d)=std::env::var("XYO_OAK_TREE_REFERENCE")else{return};use crate::world::*;use crate::oak_leaves as leaf;let code=|c:i32|->NativeId{match c{0=>AIR,1|2=>STONE,3..=18=>WATER_START+(c-3)as NativeId,19..=34=>LAVA_START+(c-19)as NativeId,35..=40=>leaf::id(leaf::Leaf{distance:if c<37||c>=39{7}else{1},persistent:c<37,wet:c%2==0}),_=>panic!("Source leaf fixture code {c}")}};let text=std::fs::read_to_string(std::path::Path::new(&d).join("source-leaf-water-tick.tsv")).unwrap();let(mut cases,mut cells,mut changed,mut mismatch)=(0,0,0,0);let mut before=std::collections::BTreeMap::new();let mut actual=std::collections::BTreeMap::new();let coords=(-2..=1).flat_map(|y|(-6..=6).flat_map(move|z|(-6..=6).map(move|x|(x,y,z)))).collect::<Vec<_>>();for l in text.lines(){let v=l.split('\t').collect::<Vec<_>>();match v[0]{"C"=>{before.clear();assert_eq!(v.len(),5+coords.len());for(&p,c)in coords.iter().zip(&v[5..]){before.insert(p,code(c.parse().unwrap()));}actual=before.clone();for(p,b)in tick_slab_water(v[2].parse().unwrap(),&|x,y,z|before.get(&(x,y,z)).copied().unwrap_or(STONE)){actual.insert(p,b);}},"A"=>{assert_eq!(v.len(),1+coords.len());for(&p,c)in coords.iter().zip(&v[1..]){let expected=code(c.parse().unwrap());cells+=1;if expected!=before[&p]{changed+=1;}if actual[&p]!=expected{if mismatch<8{eprintln!("leaf fluid source case {cases} {p:?} before={} actual={} expected={}",before[&p],actual[&p],expected);}mismatch+=1;}}cases+=1;},_=>panic!("{l}")}}assert_eq!(cases,256);assert_eq!(cells,173056);assert_eq!(mismatch,0);println!("source_leaf_water_cases={cases} source_cells={cells} changed={changed} exact_source=true");}
