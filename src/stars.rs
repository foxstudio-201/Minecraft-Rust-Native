use std::path::Path;
type Result<T> = std::result::Result<T, String>;
struct SourceRng(u64);
impl SourceRng {
    fn new(seed: u64) -> Self {
        Self((seed ^ 0x5deece66d) & ((1u64 << 48) - 1))
    }
    fn next(&mut self, n: u32) -> u32 {
        self.0 = (self.0.wrapping_mul(0x5deece66d).wrapping_add(11)) & ((1u64 << 48) - 1);
        (self.0 >> (48 - n)) as u32
    }
    fn float(&mut self) -> f32 {
        self.next(24) as f32 / (1u32 << 24) as f32
    }
    fn double(&mut self) -> f64 {
        (((self.next(26) as u64) << 27) | self.next(27) as u64) as f64 / (1u64 << 53) as f64
    }
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normalized(v: [f32; 3]) -> [f32; 3] {
    let m = 1. / dot(v, v).sqrt();
    v.map(|x| x * m)
}
pub fn geometry() -> Vec<[f32; 3]> {
    let mut random = SourceRng::new(10842);
    let mut out = Vec::with_capacity(6000);
    for _ in 0..1500 {
        let v = [
            random.float() * 2. - 1.,
            random.float() * 2. - 1.,
            random.float() * 2. - 1.,
        ];
        let size = 0.15 + random.float() * 0.1;
        let len = dot(v, v);
        if len <= 0.010000001 || len >= 1. {
            continue;
        }
        let factor = 100. / len.sqrt();
        let center = v.map(|v| v * factor);
        let rad = -(random.double() * 3.1415927410125732 * 2.) as f32;
        let z = normalized(center.map(|x| -x));
        let x = normalized(cross([0., 1., 0.], z));
        let y = cross(z, x);
        let (sin, cos) = rad.sin_cos();
        for (u, v) in [(size, -size), (size, size), (-size, size), (-size, -size)] {
            let a = u * cos - v * sin;
            let b = u * sin + v * cos;
            out.push(std::array::from_fn(|i| center[i] + x[i] * a + y[i] * b));
        }
    }
    out
}
pub fn verify(dir: &Path) -> Result<String> {
    let bytes = std::fs::read(dir.join("star-vertices.bin")).map_err(|e| e.to_string())?;
    let got = geometry();
    if bytes.len() != got.len() * 12 {
        return Err(format!(
            "Star vertex count mismatch {} {}",
            bytes.len() / 12,
            got.len()
        ));
    }
    let mut err = 0f32;
    for (n, (row, actual)) in bytes.chunks_exact(12).zip(got.iter()).enumerate() {
        for i in 0..3 {
            let expected = f32::from_be_bytes(row[i * 4..i * 4 + 4].try_into().unwrap());
            let diff = (expected - actual[i]).abs();
            err = err.max(diff);
            if diff > 0.00005 {
                return Err(format!(
                    "Star geometry mismatch vertex={n} axis={i} expected={expected} got={}",
                    actual[i]
                ));
            }
        }
    }
    Ok(format!(
        "source_random=SingleThreadedRandomSource seed=10842\nsource_candidate_count=1500\nsource_star_quads={}\ncompared_vertices={}\nmax_coordinate_error={err:.8}\n",
        got.len() / 4,
        got.len()
    ))
}

const MOONS: [&str; 8] = [
    "full_moon",
    "waning_gibbous",
    "third_quarter",
    "waning_crescent",
    "new_moon",
    "waxing_crescent",
    "first_quarter",
    "waxing_gibbous",
];
pub struct MoonTimeline {
    period: i64,
    keys: Vec<(i64, usize)>,
}
impl MoonTimeline {
    pub fn from_reference(r: &mut crate::assets::Reference) -> Result<Self> {
        let v = r.base_json("data/minecraft/timeline/moon.json")?;
        let period = v["period_ticks"]
            .as_i64()
            .ok_or("Moon timeline period missing")?;
        let mut keys = Vec::new();
        for k in v["tracks"]["minecraft:visual/moon_phase"]["keyframes"]
            .as_array()
            .ok_or("Moon keyframes missing")?
        {
            let tick = k["ticks"].as_i64().ok_or("Moon keyframe tick missing")?;
            let name = k["value"].as_str().ok_or("Moon phase name missing")?;
            let idx = MOONS
                .iter()
                .position(|&v| v == name)
                .ok_or("Unknown source moon phase")?;
            keys.push((tick, idx));
        }
        if keys.len() != 8
            || period <= 0
            || keys[0].0 != 0
            || keys.windows(2).any(|w| w[0].0 >= w[1].0)
        {
            return Err("Invalid original moon keyframes".into());
        }
        Ok(Self { period, keys })
    }
    pub fn phase(&self, tick: i64) -> usize {
        let tick = tick.rem_euclid(self.period);
        let n = self.keys.partition_point(|k| k.0 <= tick);
        self.keys[n - 1].1
    }
    pub fn verify(&self, dir: &Path) -> Result<String> {
        let data = std::fs::read(dir.join("moon-phases.bin")).map_err(|e| e.to_string())?;
        if data.len() != self.period as usize + 4
            || u32::from_be_bytes(data[..4].try_into().unwrap()) as i64 != self.period
        {
            return Err("Moon oracle period mismatch".into());
        }
        for (tick, &p) in data[4..].iter().enumerate() {
            let got = self.phase(tick as i64);
            if got != p as usize {
                return Err(format!(
                    "Moon source mismatch tick={tick} expected={p} got={got}"
                ));
            }
        }
        Ok(format!(
            "source_moon_period={}\ncompared_ticks={}\nall_8_phases=PASS\n",
            self.period, self.period
        ))
    }
}
pub fn sunrise_fan() -> Vec<[f32; 3]> {
    let mut v = vec![[0., 100., 0.]];
    for i in 0..=16 {
        let angle = i as f32 * 6.2831855 / 16.;
        let s = (angle as f64).sin() as f32;
        let c = (angle as f64).cos() as f32;
        v.push([s * 120., c * 120., -c * 40.]);
    }
    v
}
