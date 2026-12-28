//! Source-audited 26.4.1 XoroshiroRandomSource and scalar float PerlinNoise.
//! This is a worldgen primitive, not the complete default terrain generator.
use std::path::Path;
type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Copy)]
pub struct Xoroshiro {
    lo: u64,
    hi: u64,
}
impl Xoroshiro {
    pub fn new(seed: u64) -> Self {
        fn mix(mut a: u64) -> u64 {
            a = (a ^ (a >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            a = (a ^ (a >> 27)).wrapping_mul(0x94d049bb133111eb);
            a ^ (a >> 31)
        }
        let lo = seed ^ 7640891576956012809u64;
        let hi = lo.wrapping_add(0x9e3779b97f4a7c15);
        Self {
            lo: mix(lo),
            hi: mix(hi),
        }
    }
    pub fn keyed_sequence(seed: u64, name: &str) -> Self {
        use md5::{Digest, Md5};
        fn mix(mut a: u64) -> u64 {
            a = (a ^ (a >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            a = (a ^ (a >> 27)).wrapping_mul(0x94d049bb133111eb);
            a ^ (a >> 31)
        }
        let d = Md5::digest(name.as_bytes());
        let lo = seed ^ 7640891576956012809u64;
        let hi = lo.wrapping_add(0x9e3779b97f4a7c15);
        Self::from_words(
            mix(lo ^ u64::from_be_bytes(d[0..8].try_into().unwrap())),
            mix(hi ^ u64::from_be_bytes(d[8..16].try_into().unwrap())),
        )
        .unwrap_or(Self {
            lo: 0x9e3779b97f4a7c15,
            hi: 7640891576956012809,
        })
    }
    pub fn words(&self) -> [u64; 2] {
        [self.lo, self.hi]
    }
    pub fn from_words(lo: u64, hi: u64) -> Option<Self> {
        (lo != 0 || hi != 0).then_some(Self { lo, hi })
    }
    pub fn fork_positional(&mut self) -> Self {
        Self {
            lo: self.next_long(),
            hi: self.next_long(),
        }
    }
    pub fn named(&self, name: &str) -> Self {
        use md5::{Digest, Md5};
        let d = Md5::digest(name.as_bytes());
        let lo = u64::from_be_bytes(d[0..8].try_into().unwrap()) ^ self.lo;
        let hi = u64::from_be_bytes(d[8..16].try_into().unwrap()) ^ self.hi;
        if lo == 0 && hi == 0 {
            Self {
                lo: 0x9e3779b97f4a7c15,
                hi: 7640891576956012809,
            }
        } else {
            Self { lo, hi }
        }
    }
    pub fn next_long(&mut self) -> u64 {
        let l = self.lo;
        let h = self.hi;
        let result = l.wrapping_add(h).rotate_left(17).wrapping_add(l);
        let x = h ^ l;
        self.lo = l.rotate_left(49) ^ x ^ (x << 21);
        self.hi = x.rotate_left(28);
        result
    }
    pub fn next_int(&mut self, bound: u32) -> u32 {
        assert!(bound > 0 && bound <= i32::MAX as u32);
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let n = (self.next_long() as u32) as u64 * bound as u64;
            if n as u32 >= threshold {
                return (n >> 32) as u32;
            }
        }
    }
    pub fn next_float(&mut self) -> f32 {
        (self.next_long() >> 40) as f32 / 16777216.
    }
    pub fn next_double(&mut self) -> f64 {
        (self.next_long() >> 11) as f64 * 1.1102230246251565e-16
    }
}
#[derive(Clone)]
pub struct Perlin {
    offset: [f64; 3],
    perm: [u8; 256],
}
impl Perlin {
    pub fn new(rng: &mut Xoroshiro) -> Self {
        let offset = std::array::from_fn(|_| rng.next_double() * 256.);
        let mut perm = std::array::from_fn(|i| i as u8);
        for i in 0..256 {
            let j = i + rng.next_int((256 - i) as u32) as usize;
            perm.swap(i, j);
        }
        Self { offset, perm }
    }
    fn p(&self, i: i32) -> i32 {
        self.perm[(i & 255) as usize] as i32
    }
    fn wrap(x: f64) -> f64 {
        let half = f64::from_bits(16777216f64.to_bits() - 1);
        if x >= -half && x < half {
            x
        } else {
            x - (x / 33554432. + 0.5).floor() * 33554432.
        }
    }
    fn dot(grad: i32, x: f32, y: f32, z: f32) -> f32 {
        const G: [[i32; 3]; 16] = [
            [1, 1, 0],
            [-1, 1, 0],
            [1, -1, 0],
            [-1, -1, 0],
            [1, 0, 1],
            [-1, 0, 1],
            [1, 0, -1],
            [-1, 0, -1],
            [0, 1, 1],
            [0, -1, 1],
            [0, 1, -1],
            [0, -1, -1],
            [1, 1, 0],
            [0, -1, 1],
            [-1, 1, 0],
            [0, -1, -1],
        ];
        let [a, b, c] = G[(grad & 15) as usize];
        a as f32 * x + b as f32 * y + c as f32 * z
    }
    pub fn get(&self, x: f64, y: f64, z: f64) -> f32 {
        self.sample(x, y, z, None)
    }
    fn sample(&self, x: f64, y: f64, z: f64, smear: Option<f64>) -> f32 {
        let original_y = y;
        let p = [x, y, z].map(Self::wrap);
        let s = std::array::from_fn::<_, 3, _>(|i| p[i] + self.offset[i]);
        let [ix, iy, iz] = s.map(|v| v.floor() as i32);
        let [x, y, z] = [
            (s[0] - ix as f64) as f32,
            (s[1] - iy as f64) as f32,
            (s[2] - iz as f64) as f32,
        ];
        let gy = if let Some(scale) = smear {
            let d = s[1] - iy as f64;
            let limit = if original_y >= 0. && original_y < d {
                original_y
            } else {
                d
            };
            let offset = (limit / scale + 1.0000000116860974e-7).floor() * scale;
            (d - offset) as f32
        } else {
            y
        };
        let mut g = [0f32; 8];
        for dz in 0..2 {
            for dy in 0..2 {
                for dx in 0..2 {
                    let a = self.p(self.p(self.p(ix + dx) + iy + dy) + iz + dz);
                    g[(dz * 4 + dy * 2 + dx) as usize] =
                        Self::dot(a, x - dx as f32, gy - dy as f32, z - dz as f32);
                }
            }
        }
        fn smooth(t: f32) -> f32 {
            t * t * t * (t * (t * 6. - 15.) + 10.)
        }
        fn lerp(t: f32, a: f32, b: f32) -> f32 {
            a + t * (b - a)
        }
        let (u, v, w) = (smooth(x), smooth(y), smooth(z));
        lerp(
            w,
            lerp(v, lerp(u, g[0], g[1]), lerp(u, g[2], g[3])),
            lerp(v, lerp(u, g[4], g[5]), lerp(u, g[6], g[7])),
        )
    }
}
pub struct Normal {
    layers: Vec<(Perlin, f64, f32)>,
}
impl Normal {
    pub fn source(r: &mut crate::assets::Reference, name: &str, seed: u64) -> Result<Self> {
        if !name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '/')
        {
            return Err("Invalid noise registry name".into());
        }
        let p: serde_json::Value =
            serde_json::from_slice(&r.read(&format!("data/minecraft/worldgen/noise/{name}.json"))?)
                .map_err(|e| e.to_string())?;
        if p.get("normalize")
            .and_then(|x| x.as_str())
            .unwrap_or("enabled")
            != "enabled"
        {
            return Err("Non-default noise normalization unsupported".into());
        }
        let octave = p["base_octave"].as_i64().ok_or("Missing octave")? as i32;
        let count = p["octave_count"].as_u64().unwrap_or(1) as usize;
        let base = p["base_amplitude"]
            .as_f64()
            .ok_or("Missing base amplitude")?;
        if count == 0 || count > 32 || !base.is_finite() {
            return Err("Invalid source noise".into());
        }
        let modifiers = p["amplitude_modifiers"].as_array();
        let mut freq = 2f64.powi(octave);
        let mut amplitude =
            base * (0.5f64.powi(-((count as i32) - 1)) / (0.5f64.powi(-(count as i32)) - 1.));
        let mut octaves = Vec::new();
        for i in 0..count {
            let m = match modifiers {
                None => 1.,
                Some(v) if v.is_empty() => 1.,
                Some(v) => v
                    .get(i)
                    .and_then(|x| x.as_f64())
                    .ok_or("Invalid amplitude modifier")?,
            };
            if m != 0. {
                octaves.push((octave + i as i32, freq, amplitude * m));
            }
            freq *= 2.;
            amplitude *= 0.5;
        }
        // Java DoubleStream.sum uses compensated summation of abs amplitudes.
        let (mut sum, mut compensation, mut squares) = (0., 0., 0.);
        for &(_, _, amp) in &octaves {
            let value = amp.abs() - compensation;
            let next = sum + value;
            compensation = (next - sum) - value;
            sum = next;
            let d = 0.2702247831245211 * amp.abs();
            squares += d * d;
        }
        sum -= compensation;
        let sd = squares.sqrt();
        let norm = if sd == 0. {
            0.
        } else {
            sum * 0.3333333333333333 / (sd * 2f64.sqrt())
        };
        let mut root = Xoroshiro::new(seed)
            .fork_positional()
            .named(&format!("minecraft:{name}"));
        let a = root.fork_positional();
        let b = root.fork_positional();
        let mut layers = Vec::new();
        for (o, f, amp) in octaves {
            let n = format!("octave_{o}");
            let v = (norm * amp) as f32;
            layers.push((Perlin::new(&mut a.named(&n)), f, v));
            layers.push((Perlin::new(&mut b.named(&n)), f * 1.0181268882175227, v));
        }
        Ok(Self { layers })
    }
    pub fn get(&self, x: f64, y: f64, z: f64) -> f32 {
        let mut out = 0f32;
        for (n, f, a) in &self.layers {
            out += a * n.get(x * f, y * f, z * f);
        }
        out
    }
}
#[derive(Clone)]
struct Fbm(Vec<(Perlin, f64, f32, f64)>);
impl Fbm {
    fn new(r: &mut Xoroshiro, octaves: usize, smear: f64, norm: f64) -> Self {
        let mut layers = Vec::new();
        let mut f = 1.;
        let mut a = norm / (2f64.powi(octaves as i32) - 1.);
        for _ in 0..octaves {
            layers.push((Perlin::new(r), f, a as f32, smear * f));
            f /= 2.;
            a *= 2.;
        }
        Self(layers)
    }
    fn get(&self, x: f64, y: f64, z: f64) -> f32 {
        let mut out = 0.;
        for (n, f, a, smear) in &self.0 {
            out += a * n.sample(x * f, y * f, z * f, Some(*smear));
        }
        out
    }
}
#[derive(Clone)]
struct Blended {
    min: Fbm,
    max: Fbm,
    main: Fbm,
    xz: f64,
    y: f64,
    xzf: f64,
    yf: f64,
}
impl Blended {
    fn new(v: &serde_json::Value, seed: u64) -> Result<Self> {
        let num = |k: &str| v[k].as_f64().ok_or(format!("Missing blended noise {k}"));
        let (xz, y, xzf, yf, smear) = (
            684.412 * num("xz_scale")?,
            684.412 * num("y_scale")?,
            num("xz_factor")?,
            num("y_factor")?,
            num("smear_scale_multiplier")?,
        );
        let mut r = Xoroshiro::new(seed)
            .fork_positional()
            .named("minecraft:terrain");
        let s = y * smear;
        Ok(Self {
            min: Fbm::new(&mut r, 16, s, 0.9999847412109375),
            max: Fbm::new(&mut r, 16, s, 0.9999847412109375),
            main: Fbm::new(&mut r, 8, s / yf, 12.75),
            xz,
            y,
            xzf,
            yf,
        })
    }
    fn sample(&self, x: i32, y: i32, z: i32) -> f32 {
        let (x, y, z) = (x as f64, y as f64, z as f64);
        let alpha = (self.main.get(
            x * (self.xz / self.xzf),
            y * (self.y / self.yf),
            z * (self.xz / self.xzf),
        ) + 0.5)
            .clamp(0., 1.);
        if alpha == 0. {
            return self.min.get(x * self.xz, y * self.y, z * self.xz);
        }
        if alpha == 1. {
            return self.max.get(x * self.xz, y * self.y, z * self.xz);
        }
        let a = self.min.get(x * self.xz, y * self.y, z * self.xz);
        let b = self.max.get(x * self.xz, y * self.y, z * self.xz);
        a + alpha * (b - a)
    }
}
#[derive(Clone)]
enum Density {
    Constant(f32),
    FindTopSurface {
        density: Box<Density>,
        upper: Box<Density>,
        lower: i32,
        cell: i32,
    },
    Blended(Box<Blended>),
    Upscale {
        input: Box<Density>,
        cell: [i32; 3],
        corners: std::cell::RefCell<std::collections::HashMap<(i32, i32, i32), f32>>,
    },
    Binary {
        kind: u8,
        left: Box<Density>,
        right: Box<Density>,
    },
    Abs(Box<Density>),
    Unary {
        kind: u8,
        input: Box<Density>,
    },
    Clamp {
        input: Box<Density>,
        min: f32,
        max: f32,
    },
    Range {
        input: Box<Density>,
        min: f32,
        max: f32,
        inside: Box<Density>,
        outside: Box<Density>,
    },
    Interval {
        input: Box<Density>,
        thresholds: Vec<f32>,
        functions: Vec<Density>,
    },
    Gradient {
        axis: usize,
        from: i32,
        to: i32,
        first: f32,
        factor: f32,
    },
    Lerp {
        alpha: Box<Density>,
        first: Box<Density>,
        second: Box<Density>,
    },
    Spline {
        coordinate: Box<Density>,
        points: Vec<(f32, f32, Density)>,
    },
    Shift {
        noise: String,
        variant: u8,
    },
    Noise {
        noise: String,
        xz: f64,
        y: f64,
        shift: Box<[Density; 3]>,
    },
}
impl Density {
    fn sample(
        &self,
        n: &std::collections::BTreeMap<String, Normal>,
        x: i32,
        y: i32,
        z: i32,
    ) -> f32 {
        match self {
            Self::Constant(v) => *v,
            Self::FindTopSurface {
                density,
                upper,
                lower,
                cell,
            } => {
                let mut h = (upper.sample(n, x, y, z) / *cell as f32).floor() as i32 * *cell;
                while h > *lower {
                    if density.sample(n, x, h, z) > 0. {
                        return h as f32;
                    }
                    h -= *cell;
                }
                *lower as f32
            }
            Self::Blended(v) => v.sample(x, y, z),
            Self::Upscale {
                input,
                cell,
                corners,
            } => {
                let corner = |x, y, z| {
                    let key = (x, y, z);
                    let hit = { corners.borrow().get(&key).copied() };
                    if let Some(v) = hit {
                        return v;
                    }
                    let v = input.sample(n, x, y, z);
                    corners.borrow_mut().insert(key, v);
                    v
                };
                let p = [x, y, z];
                let rem = std::array::from_fn::<_, 3, _>(|i| p[i].rem_euclid(cell[i]));
                if rem == [0, 0, 0] {
                    return corner(x, y, z);
                }
                let a = std::array::from_fn::<_, 3, _>(|i| p[i] - rem[i]);
                let t = std::array::from_fn::<_, 3, _>(|i| rem[i] as f32 / cell[i] as f32);
                let w = |k: usize, a: f32, b: f32| (1. - t[k]) * a + t[k] * b;
                let mut zy = [[0f32; 2]; 2];
                for j in 0..2 {
                    for k in 0..2 {
                        let (yy, zz) = (a[1] + j as i32 * cell[1], a[2] + k as i32 * cell[2]);
                        zy[j][k] = w(0, corner(a[0], yy, zz), corner(a[0] + cell[0], yy, zz));
                    }
                }
                w(1, w(2, zy[0][0], zy[0][1]), w(2, zy[1][0], zy[1][1]))
            }

            Self::Binary { kind, left, right } => {
                let a = left.sample(n, x, y, z);
                let b = right.sample(n, x, y, z);
                match *kind {
                    0 => a + b,
                    1 => a * b,
                    2 => a.min(b),
                    3 => a.max(b),
                    4 => a - b,
                    _ => a / b,
                }
            }
            Self::Abs(v) => v.sample(n, x, y, z).abs(),
            Self::Unary { kind, input } => {
                let a = input.sample(n, x, y, z);
                match *kind {
                    0 => a * a,
                    1 => a * a * a,
                    2 => {
                        if a < 0. {
                            a * 0.5
                        } else {
                            a
                        }
                    }
                    3 => {
                        if a < 0. {
                            a * 0.25
                        } else {
                            a
                        }
                    }
                    4 => -a,
                    _ => {
                        let v = a.clamp(-1., 1.);
                        v * 0.5 - v * v * v / 24.
                    }
                }
            }
            Self::Clamp { input, min, max } => input.sample(n, x, y, z).clamp(*min, *max),
            Self::Range {
                input,
                min,
                max,
                inside,
                outside,
            } => {
                let a = input.sample(n, x, y, z);
                if a >= *min && a < *max {
                    inside.sample(n, x, y, z)
                } else {
                    outside.sample(n, x, y, z)
                }
            }
            Self::Interval {
                input,
                thresholds,
                functions,
            } => {
                let a = input.sample(n, x, y, z);
                let i = thresholds.partition_point(|t| *t <= a);
                functions[i].sample(n, x, y, z)
            }

            Self::Gradient {
                axis,
                from,
                to,
                first,
                factor,
            } => {
                *first
                    + ([x, y, z][*axis].clamp((*from).min(*to), (*from).max(*to)) - *from) as f32
                        * factor
            }
            Self::Lerp {
                alpha,
                first,
                second,
            } => {
                let a = alpha.sample(n, x, y, z);
                if a == 0. {
                    return first.sample(n, x, y, z);
                }
                if a == 1. {
                    return second.sample(n, x, y, z);
                }
                let b = first.sample(n, x, y, z);
                let c = second.sample(n, x, y, z);
                b + a * (c - b)
            }
            Self::Spline { coordinate, points } => {
                let v = coordinate.sample(n, x, y, z);
                if v.is_nan() {
                    return f32::NAN;
                }
                let last = points.len() - 1;
                let ext = |p: &(f32, f32, Density)| {
                    let val = p.2.sample(n, x, y, z);
                    if p.1 == 0. {
                        val
                    } else {
                        val + p.1 * (v - p.0)
                    }
                };
                if v <= points[0].0 {
                    return ext(&points[0]);
                }
                if v >= points[last].0 {
                    return ext(&points[last]);
                }
                let j = points.partition_point(|p| p.0 <= v);
                let l = &points[j - 1];
                let r = &points[j];
                let a = l.2.sample(n, x, y, z);
                let b = r.2.sample(n, x, y, z);
                let width = r.0 - l.0;
                let diff = b - a;
                let t = (v - l.0) / width;
                let q = l.1 * width - diff;
                let q2 = -r.1 * width + diff;
                (a + t * (b - a)) + t * (1. - t) * (q + t * (q2 - q))
            }

            Self::Shift { noise, variant } => {
                let (x, y, z) = (x as f64 * 0.25, y as f64 * 0.25, z as f64 * 0.25);
                let p = match variant {
                    0 => (x, 0., z),
                    1 => (z, x, 0.),
                    _ => (x, y, z),
                };
                n[noise].get(p.0, p.1, p.2) * 4.
            }
            Self::Noise {
                noise,
                xz,
                y: ys,
                shift,
            } => n[noise].get(
                x as f64 * xz + shift[0].sample(n, x, y, z) as f64,
                y as f64 * ys + shift[1].sample(n, x, y, z) as f64,
                z as f64 * xz + shift[2].sample(n, x, y, z) as f64,
            ),
        }
    }
}
struct DensityCompiler<'a> {
    reference: &'a mut crate::assets::Reference,
    seed: u64,
    n: std::collections::BTreeMap<String, Normal>,
    active: std::collections::BTreeSet<String>,
}
impl DensityCompiler<'_> {
    // Keep the heavyweight original noise constructor out of recursive density frames.
    #[inline(never)]
    fn noise(&mut self, v: &serde_json::Value) -> Result<String> {
        let name = v
            .as_str()
            .and_then(|s| s.strip_prefix("minecraft:"))
            .ok_or("Unsupported density noise name")?
            .to_owned();
        if !self.n.contains_key(&name) {
            self.n.insert(
                name.clone(),
                Normal::source(self.reference, &name, self.seed)?,
            );
        }
        Ok(name)
    }
    fn spline(&mut self, v: &serde_json::Value) -> Result<Density> {
        if let Some(n) = v.as_f64() {
            return Ok(Density::Constant(n as f32));
        }
        let coordinate = Box::new(self.compile(&v["coordinate"])?);
        let mut points = Vec::new();
        for p in v["points"].as_array().ok_or("Missing spline points")? {
            let l = p["location"].as_f64().ok_or("Missing spline location")? as f32;
            let d = p["derivative"]
                .as_f64()
                .ok_or("Missing spline derivative")? as f32;
            if points
                .last()
                .is_some_and(|p: &(f32, f32, Density)| p.0 >= l)
            {
                return Err("Unordered spline points".into());
            }
            points.push((l, d, self.spline(&p["value"])?));
        }
        if points.is_empty() {
            return Err("Empty spline".into());
        }
        Ok(Density::Spline { coordinate, points })
    }
    // Keep original RNG/constructor unchanged, but its large temporaries off every recursive frame.
    #[inline(never)]
    fn boxed_blended(v: &serde_json::Value, seed: u64) -> Result<Density> {
        Ok(Density::Blended(Box::new(Blended::new(v, seed)?)))
    }
    #[inline(never)]
    fn compile_named(&mut self,name: &str) -> Result<Density> {
            let name = name
                .strip_prefix("minecraft:")
                .ok_or("Unsupported density namespace")?
                .to_owned();
            if !name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '/')
                || !self.active.insert(name.clone())
            {
                return Err("Invalid/cyclic density reference".into());
            }
            let v: serde_json::Value = serde_json::from_slice(&self.reference.read(&format!(
                "data/minecraft/worldgen/density_function/{name}.json"
            ))?)
            .map_err(|e| e.to_string())?;
            let r = self.compile(&v);
            self.active.remove(&name);
            r
            }
    #[inline(never)]
    fn compile_upscale(&mut self, v: &serde_json::Value) -> Result<Density> {
                let mut cell = [0; 3];
                for (i, k) in ["x", "y", "z"].iter().enumerate() {
                    let axis = &v[k];
                    if axis["mode"] != "interpolate_linear" {
                        return Err("Unsupported upscale mode".into());
                    }
                    cell[i] = axis["cell_size"]
                        .as_i64()
                        .filter(|v| *v > 0 && *v <= 64)
                        .ok_or("Invalid upscale cell size")? as i32;
                }
                Ok(Density::Upscale {
                    cell,
                    corners: Default::default(),
                    input: Box::new(self.compile(&v["input"])?),
                })
            }
    #[inline(never)]
    fn compile_top(&mut self, v: &serde_json::Value) -> Result<Density> {
        Ok(Density::FindTopSurface {
                density: Box::new(self.compile(&v["density"])?),
                upper: Box::new(self.compile(&v["upper_bound"])?),
                lower: v["lower_bound"]
                    .as_i64()
                    .ok_or("Missing lower surface bound")? as i32,
                cell: v["cell_height"]
                    .as_i64()
                    .filter(|x| *x > 0 && *x < 1024)
                    .ok_or("Invalid surface cell height")? as i32,
            })
    }
    #[inline(never)]
    fn compile_binary(&mut self, v: &serde_json::Value, kind: &str) -> Result<Density> {
        Ok(Density::Binary {
                kind: match kind {
                    "minecraft:add" => 0,
                    "minecraft:mul" => 1,
                    "minecraft:min" => 2,
                    "minecraft:max" => 3,
                    "minecraft:sub" => 4,
                    _ => 5,
                },
                left: Box::new(self.compile(&v["left"])?),
                right: Box::new(self.compile(&v["right"])?),
            })
    }
    #[inline(never)]
    fn compile_abs(&mut self, v: &serde_json::Value) -> Result<Density> {
        Ok(Density::Abs(Box::new(self.compile(&v["input"])?)))
    }
    #[inline(never)]
    fn compile_unary(&mut self, v: &serde_json::Value, kind: &str) -> Result<Density> {
        Ok(Density::Unary {
                kind: match kind {
                    "minecraft:square" => 0,
                    "minecraft:cube" => 1,
                    "minecraft:half_negative" => 2,
                    "minecraft:quarter_negative" => 3,
                    "minecraft:negate" => 4,
                    _ => 5,
                },
                input: Box::new(self.compile(&v["input"])?),
            })
    }
    #[inline(never)]
    fn compile_clamp(&mut self, v: &serde_json::Value) -> Result<Density> {
        Ok(Density::Clamp {
                input: Box::new(self.compile(&v["input"])?),
                min: v["min"].as_f64().ok_or("Missing clamp min")? as f32,
                max: v["max"].as_f64().ok_or("Missing clamp max")? as f32,
            })
    }
    #[inline(never)]
    fn compile_range(&mut self, v: &serde_json::Value) -> Result<Density> {
        Ok(Density::Range {
                input: Box::new(self.compile(&v["input"])?),
                min: v["min_inclusive"].as_f64().ok_or("Missing range min")? as f32,
                max: v["max_exclusive"].as_f64().ok_or("Missing range max")? as f32,
                inside: Box::new(self.compile(&v["when_in_range"])?),
                outside: Box::new(self.compile(&v["when_out_of_range"])?),
            })
    }
    #[inline(never)]
    fn compile_interval(&mut self, v: &serde_json::Value) -> Result<Density> {
                let thresholds = v["thresholds"]
                    .as_array()
                    .ok_or("Missing thresholds")?
                    .iter()
                    .map(|x| {
                        x.as_f64()
                            .map(|x| x as f32)
                            .ok_or("Invalid threshold".to_owned())
                    })
                    .collect::<Result<Vec<_>>>()?;
                let functions = v["functions"]
                    .as_array()
                    .ok_or("Missing interval functions")?
                    .iter()
                    .map(|x| self.compile(x))
                    .collect::<Result<Vec<_>>>()?;
                if functions.len() != thresholds.len() + 1
                    || thresholds.windows(2).any(|w| w[0] >= w[1])
                {
                    return Err("Invalid interval definition".into());
                }
                Ok(Density::Interval {
                    input: Box::new(self.compile(&v["input"])?),
                    thresholds,
                    functions,
                })
            }
    #[inline(never)]
    fn compile_gradient(&mut self, v: &serde_json::Value) -> Result<Density> {
                let axis = match v["axis"].as_str() {
                    Some("x") => 0,
                    Some("y") => 1,
                    Some("z") => 2,
                    _ => return Err("Invalid gradient axis".into()),
                };
                let from = v["from_coordinate"]
                    .as_i64()
                    .ok_or("Missing gradient coordinate")? as i32;
                let to = v["to_coordinate"]
                    .as_i64()
                    .ok_or("Missing gradient coordinate")? as i32;
                let first = v["from_value"].as_f64().ok_or("Missing gradient value")? as f32;
                let last = v["to_value"].as_f64().ok_or("Missing gradient value")? as f32;
                if to == from {
                    return Err("Invalid gradient span".into());
                }
                Ok(Density::Gradient {
                    axis,
                    from,
                    to,
                    first,
                    factor: (last - first) / (to - from) as f32,
                })
            }
    #[inline(never)]
    fn compile_lerp(&mut self, v: &serde_json::Value) -> Result<Density> {
        Ok(Density::Lerp {
                alpha: Box::new(self.compile(&v["alpha"])?),
                first: Box::new(self.compile(&v["first"])?),
                second: Box::new(self.compile(&v["second"])?),
            })
    }
    #[inline(never)]
    fn compile_shift(&mut self, v: &serde_json::Value, kind: &str) -> Result<Density> {
        Ok(Density::Shift {
                noise: self.noise(&v["noise"])?,
                variant: if kind == "minecraft:shift_a" {
                    0
                } else if kind == "minecraft:shift_b" {
                    1
                } else {
                    2
                },
            })
    }
    #[inline(never)]
    fn compile_noise_node(&mut self, v: &serde_json::Value) -> Result<Density> {
                let noise = self.noise(&v["noise"])?;
                let xz = v["xz_scale"].as_f64().ok_or("Missing xz scale")?;
                let y = v["y_scale"].as_f64().ok_or("Missing y scale")?;
                let vals = ["shift_x", "shift_y", "shift_z"]
                    .map(|k| v.get(k).cloned().unwrap_or(serde_json::json!(0)));
                let shift = Box::new([
                    self.compile(&vals[0])?,
                    self.compile(&vals[1])?,
                    self.compile(&vals[2])?,
                ]);
                Ok(Density::Noise {
                    noise,
                    xz,
                    y,
                    shift,
                })
            }
    // The actual source graph is deep. Keep each recursive constructor in a small independent stack frame; source order and RNG are unchanged.
    #[inline(never)]
    fn compile(&mut self, v: &serde_json::Value) -> Result<Density> {
        if let Some(n) = v.as_f64() {
            return Ok(Density::Constant(n as f32));
        }
        if let Some(name) = v.as_str() { return self.compile_named(name); }
        let kind = v["type"].as_str().ok_or("Missing density node type")?;
        match kind {
            "minecraft:cache" => self.compile(&v["input"]),
            "minecraft:blend_density" => self.compile(&v["input"]),
            "minecraft:beardifier" => Ok(Density::Constant(0.)),
            "minecraft:upscale" => self.compile_upscale(v),
            "minecraft:find_top_surface" => self.compile_top(v),
            "minecraft:old_blended_noise" => Self::boxed_blended(v, self.seed),
            "minecraft:add" | "minecraft:mul" | "minecraft:min" | "minecraft:max"
            | "minecraft:sub" | "minecraft:div" => self.compile_binary(v, kind),
            "minecraft:abs" => self.compile_abs(v),
            "minecraft:square"
            | "minecraft:cube"
            | "minecraft:half_negative"
            | "minecraft:quarter_negative"
            | "minecraft:negate"
            | "minecraft:squeeze" => self.compile_unary(v, kind),
            "minecraft:clamp" => self.compile_clamp(v),
            "minecraft:range_choice" => self.compile_range(v),
            "minecraft:interval_select" => self.compile_interval(v),
            "minecraft:gradient" => self.compile_gradient(v),
            // Fresh, non-upgraded world only; old chunk blending is a distinct implementation.
            "minecraft:blend_alpha" => Ok(Density::Constant(1.)),
            "minecraft:blend_offset" => Ok(Density::Constant(0.)),
            "minecraft:lerp" => self.compile_lerp(v),
            "minecraft:spline" => self.spline(&v["spline"]),

            "minecraft:shift_a" | "minecraft:shift_b" | "minecraft:shift" => self.compile_shift(v, kind),
            "minecraft:noise" => self.compile_noise_node(v),
            _ => Err(format!("Unsupported density graph node {kind}")),
        }
    }
}
struct ClimateRouter {
    fields: Vec<Density>,
    noise: std::collections::BTreeMap<String, Normal>,
}
impl ClimateRouter {
    fn load(r: &mut crate::assets::Reference, seed: u64) -> Result<Self> {
        let settings: serde_json::Value = serde_json::from_slice(
            &r.read("data/minecraft/worldgen/noise_settings/overworld.json")?,
        )
        .map_err(|e| e.to_string())?;
        let router = &settings["noise_router"];
        let mut c = DensityCompiler {
            reference: r,
            seed,
            n: Default::default(),
            active: Default::default(),
        };
        let mut fields = Vec::new();
        for name in [
            "temperature",
            "vegetation",
            "continents",
            "erosion",
            "ridges",
        ] {
            fields.push(c.compile(&router[name])?);
        }
        Ok(Self { fields, noise: c.n })
    }
    fn biome(r: &mut crate::assets::Reference, seed: u64) -> Result<Self> {
        let settings: serde_json::Value = serde_json::from_slice(
            &r.read("data/minecraft/worldgen/noise_settings/overworld.json")?,
        )
        .map_err(|e| e.to_string())?;
        let mut c = DensityCompiler {
            reference: r,
            seed,
            n: Default::default(),
            active: Default::default(),
        };
        let fields = [
            "temperature",
            "vegetation",
            "continents",
            "erosion",
            "depth",
            "ridges",
        ]
        .iter()
        .map(|n| c.compile(&settings["noise_router"][*n]))
        .collect::<Result<Vec<_>>>()?;
        Ok(Self { fields, noise: c.n })
    }
    fn quart_climate(&self, x: i32, y: i32, z: i32) -> [i64; 6] {
        std::array::from_fn(|k| {
            (self.sample(k, x.wrapping_mul(4), y.wrapping_mul(4), z.wrapping_mul(4)) * 10000.)
                as i64
        })
    }
    fn depth(r: &mut crate::assets::Reference, seed: u64) -> Result<Self> {
        let mut c = DensityCompiler {
            reference: r,
            seed,
            n: Default::default(),
            active: Default::default(),
        };
        let mut fields = Vec::new();
        for name in [
            "overworld/depth",
            "overworld/offset",
            "overworld/factor",
            "overworld/jaggedness",
            "overworld/ridges_folded",
        ] {
            fields.push(c.compile(&serde_json::json!(format!("minecraft:{name}")))?);
        }
        Ok(Self { fields, noise: c.n })
    }
    fn caves(r: &mut crate::assets::Reference, seed: u64) -> Result<Self> {
        let mut c = DensityCompiler {
            reference: r,
            seed,
            n: Default::default(),
            active: Default::default(),
        };
        let mut fields = Vec::new();
        for name in [
            "entrances",
            "pillars",
            "spaghetti_2d",
            "spaghetti_roughness_function",
            "spaghetti_2d_thickness_modulator",
        ] {
            fields.push(c.compile(&serde_json::json!(format!(
                "minecraft:overworld/caves/{name}"
            )))?);
        }
        Ok(Self { fields, noise: c.n })
    }
    fn blended(r: &mut crate::assets::Reference, seed: u64) -> Result<Self> {
        let mut c = DensityCompiler {
            reference: r,
            seed,
            n: Default::default(),
            active: Default::default(),
        };
        let fields = ["overworld/base_3d_noise", "overworld/sloped_cheese"]
            .iter()
            .map(|name| c.compile(&serde_json::json!(format!("minecraft:{name}"))))
            .collect::<Result<Vec<_>>>()?;
        Ok(Self { fields, noise: c.n })
    }
    fn final_density(r: &mut crate::assets::Reference, seed: u64) -> Result<Self> {
        let mut c = DensityCompiler {
            reference: r,
            seed,
            n: Default::default(),
            active: Default::default(),
        };
        let fields = ["overworld/caves/noodle", "overworld/final_density"]
            .iter()
            .map(|name| c.compile(&serde_json::json!(format!("minecraft:{name}"))))
            .collect::<Result<Vec<_>>>()?;
        Ok(Self { fields, noise: c.n })
    }
    fn sample(&self, field: usize, x: i32, y: i32, z: i32) -> f32 {
        self.fields[field].sample(&self.noise, x, y, z)
    }
}
pub fn verify_climate(r: &mut crate::assets::Reference, path: &Path, mode: u8) -> Result<String> {
    let data = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut seed = None;
    let mut router = None;
    let (mut count, mut mismatches, mut max_error) = (0, 0, 0f32);
    let mut per_field = [0usize; 5];
    for line in data.trim_start_matches('\u{feff}').lines() {
        let p = line.split('\t').collect::<Vec<_>>();
        if p.len() != 6 {
            return Err("Invalid climate oracle".into());
        }
        let s = p[0].parse::<i64>().map_err(|e| e.to_string())? as u64;
        if seed != Some(s) {
            router = Some(match mode {
                1 => ClimateRouter::depth(r, s)?,
                2 => ClimateRouter::caves(r, s)?,
                3 => ClimateRouter::blended(r, s)?,
                4 => ClimateRouter::final_density(r, s)?,
                _ => ClimateRouter::load(r, s)?,
            });
            seed = Some(s);
        }
        let x = p[1].parse::<i32>().map_err(|e| e.to_string())?;
        let y = p[2].parse::<i32>().map_err(|e| e.to_string())?;
        let z = p[3].parse::<i32>().map_err(|e| e.to_string())?;
        let field = p[4].parse::<usize>().map_err(|e| e.to_string())?;
        if field >= 5 {
            return Err("Invalid climate field".into());
        }
        let expected = f32::from_bits(u32::from_str_radix(p[5], 16).map_err(|e| e.to_string())?);
        let v = router.as_ref().unwrap().sample(field, x, y, z);
        if expected.to_bits() != v.to_bits() {
            mismatches += 1;
            per_field[field] += 1;
        }
        max_error = max_error.max((v - expected).abs());
        count += 1;
    }
    if count != (if mode >= 3 { 1536 } else { 3840 }) || mismatches != 0 {
        return Err(format!(
            "Climate router oracle samples={count} mismatch={mismatches} maximum={max_error} fields={per_field:?}"
        ));
    }
    Ok(format!(
        "original_climate_fields=5\nsource_router_graph_loaded=true\nsamples={count}\nbit_mismatches={mismatches}\nmax_error={max_error}\nno_default_worldgen_integration=true\n"
    ))
}
/// A fresh unblended source final-density volume, not material or aquifer generation.
pub fn verify_volume(
    r: &mut crate::assets::Reference,
    path: &Path,
    seed: u64,
) -> Result<(Vec<[i32; 3]>, String)> {
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    if data.len() != 24 + 32 * 384 * 32 * 4 {
        return Err("Invalid density volume length".into());
    }
    let word = |i: usize| u32::from_be_bytes(data[4 * i..4 * i + 4].try_into().unwrap());
    let header = std::array::from_fn::<i32, 6, _>(|i| word(i) as i32);
    if header != [-16, -64, -16, 32, 384, 32] {
        return Err(format!("Unexpected source density volume {header:?}"));
    }
    let router = ClimateRouter::final_density(r, seed)?;
    let (mut bits, mut signs, mut maxerr, mut index) = (0usize, 0usize, 0f32, 6usize);
    let mut solid = Vec::new();
    for x in -16..16 {
        for z in -16..16 {
            for y in -64..320 {
                let expected = f32::from_bits(word(index));
                index += 1;
                let actual = router.sample(1, x, y, z);
                if expected.to_bits() != actual.to_bits() {
                    bits += 1;
                }
                if (expected > 0.) != (actual > 0.) {
                    signs += 1;
                }
                maxerr = maxerr.max((actual - expected).abs());
                if actual > 0. {
                    solid.push([x, y, z]);
                }
            }
        }
    }
    let report = format!(
        "seed={seed}\nsource_volume=[-16,-64,-16,32,384,32]\nsamples=393216\nbit_mismatches={bits}\nsign_mismatches={signs}\nmax_error={maxerr}\npositive_cells={}\nmaterial_generation=false\n",
        solid.len()
    );
    if signs != 0 {
        return Err(report);
    }
    Ok((solid, report))
}
#[derive(Debug)]
struct BiomeClimateEntry {
    ranges: [[i64; 2]; 6],
    offset: i64,
    name: String,
}
impl BiomeClimateEntry {
    fn fitness(&self, p: [i64; 6]) -> i64 {
        self.offset
            .wrapping_mul(self.offset)
            .wrapping_add(
                self.ranges
                    .iter()
                    .zip(p)
                    .fold(0i64, |sum, ([min, max], v)| {
                        // Source 26.4.1 Parameter.distance treats max as exclusive.
                        let upper = v.wrapping_sub(*max).wrapping_add(1);
                        let d = if upper > 0 {
                            upper
                        } else {
                            min.wrapping_sub(v).max(0)
                        };
                        sum.wrapping_add(d.wrapping_mul(d))
                    }),
            )
    }
}
/// Verify against the actual local client's generated preset. The private oracle table is
/// deliberately not bundled: built-in preset generation and R-tree tie semantics pending.
pub fn verify_biomes(r: &mut crate::assets::Reference, dir: &Path) -> Result<String> {
    let table = std::fs::read_to_string(dir.join("source-biome-parameters.tsv"))
        .map_err(|e| e.to_string())?;
    let parse = |s: &str| s.parse::<i64>().map_err(|e| e.to_string());
    let mut entries = Vec::new();
    let mut names = std::collections::BTreeSet::new();
    for line in table.lines() {
        let p = line.split('\t').collect::<Vec<_>>();
        if p.len() != 14 {
            return Err("Invalid private biome interval oracle".into());
        }
        let mut ranges = [[0; 2]; 6];
        for k in 0..6 {
            ranges[k] = [parse(p[2 * k])?, parse(p[2 * k + 1])?];
            if ranges[k][0] > ranges[k][1] {
                return Err("Invalid biome interval".into());
            }
        }
        let name = p[13].to_string();
        names.insert(name.clone());
        entries.push(BiomeClimateEntry {
            ranges,
            offset: parse(p[12])?,
            name,
        });
    }
    if entries.len() != 7595 || names.len() != 57 {
        return Err(format!(
            "Unexpected source biome preset: entries={} names={}",
            entries.len(),
            names.len()
        ));
    }
    for name in &names {
        let id = name
            .strip_prefix("minecraft:")
            .ok_or("Unexpected biome namespace")?;
        let _: serde_json::Value =
            serde_json::from_slice(&r.read(&format!("data/minecraft/worldgen/biome/{id}.json"))?)
                .map_err(|e| e.to_string())?;
    }
    let table =
        std::fs::read_to_string(dir.join("source-biome-targets.tsv")).map_err(|e| e.to_string())?;
    let (mut seed, mut router) = (None, None);
    let (mut count, mut axis_errors, mut index_errors, mut brute_errors, mut max_delta) =
        (0, 0, 0, 0, 0i64);
    let mut sampled = std::collections::BTreeSet::new();
    for line in table.lines() {
        let p = line.split('\t').collect::<Vec<_>>();
        if p.len() != 12 {
            return Err("Invalid private biome targets oracle".into());
        }
        let s = parse(p[0])? as u64;
        if seed != Some(s) {
            router = Some(ClimateRouter::biome(r, s)?);
            seed = Some(s);
        }
        let xyz = p[1..4]
            .iter()
            .map(|v| v.parse::<i32>().map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>>>()?;
        let target = router
            .as_ref()
            .unwrap()
            .quart_climate(xyz[0], xyz[1], xyz[2]);
        for k in 0..6 {
            let expected = parse(p[k + 4])?;
            if target[k] != expected {
                axis_errors += 1;
            }
            max_delta = max_delta.max((target[k] - expected).abs());
        }
        // Stable first-minimum exactly matches Java findValueBruteForce.
        let entry = entries.iter().min_by_key(|e| e.fitness(target)).unwrap();
        if entry.name != p[10] {
            index_errors += 1;
        }
        if entry.name != p[11] {
            brute_errors += 1;
        }
        sampled.insert(entry.name.clone());
        count += 1;
    }
    let report = format!(
        "source_preset_entries={}\nsource_biome_definitions={}\nquart_samples={count}\nquantized_axis_samples={}\naxis_mismatches={axis_errors}\nmax_axis_delta={max_delta}\nsource_index_mismatches={index_errors}\nsource_brute_mismatches={brute_errors}\nsampled_biome_names={}\nprivate_source_table_only=true\nworld_biomes_integrated=false\n",
        entries.len(),
        names.len(),
        count * 6,
        sampled.len()
    );
    if count != 3072 || axis_errors != 0 || index_errors != 0 || brute_errors != 0 {
        return Err(report);
    }
    Ok(report)
}
// Aquifer status is separate from material rules and later fluid simulation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct FluidStatus {
    level: i32,
    kind: u8,
}
impl FluidStatus {
    fn at(self, y: i32) -> u8 {
        if y < self.level { self.kind } else { 0 }
    }
}
struct AquiferNative {
    router: ClimateRouter,
    random: Xoroshiro,
    surface: std::collections::HashMap<(i32, i32), i32>,
    centers: std::collections::HashMap<[i32; 3], ([i32; 3], FluidStatus)>,
    sea: i32,
    skip: i32,
}
impl AquiferNative {
    fn new(r: &mut crate::assets::Reference, seed: u64, x: i32, z: i32) -> Result<Self> {
        let v: serde_json::Value = serde_json::from_slice(
            &r.read("data/minecraft/worldgen/noise_settings/overworld.json")?,
        )
        .map_err(|e| e.to_string())?;
        let mut c = DensityCompiler {
            reference: r,
            seed,
            n: Default::default(),
            active: Default::default(),
        };
        let fields = [
            "barrier",
            "fluid_level_floodedness",
            "fluid_level_spread",
            "lava",
            "exclusion",
            "surface_level",
        ]
        .iter()
        .map(|key| c.compile(&v["aquifers"][*key]))
        .collect::<Result<Vec<_>>>()?;
        let mut a = Self {
            router: ClimateRouter { fields, noise: c.n },
            random: Xoroshiro::new(seed)
                .fork_positional()
                .named("minecraft:aquifer")
                .fork_positional(),
            surface: Default::default(),
            centers: Default::default(),
            sea: v["sea_level"].as_i64().ok_or("Source sea level")? as i32,
            skip: 0,
        };
        let minx = (x - 5).div_euclid(16) * 16;
        let minz = (z - 5).div_euclid(16) * 16;
        let maxx = ((x + 15 - 5).div_euclid(16) + 1) * 16 + 9;
        let maxz = ((z + 15 - 5).div_euclid(16) + 1) * 16 + 9;
        let mut maxh = i32::MIN;
        for xx in (minx.div_euclid(4) * 4..=maxx.div_euclid(4) * 4).step_by(4) {
            for zz in (minz.div_euclid(4) * 4..=maxz.div_euclid(4) * 4).step_by(4) {
                maxh = maxh.max(a.surface_at(xx, zz));
            }
        }
        a.skip = ((maxh + 8 + 12).div_euclid(12) - 1) * 12 + 11 - 1;
        Ok(a)
    }
    fn global(&self, y: i32) -> FluidStatus {
        if y < self.sea.min(-54) {
            FluidStatus {
                level: -54,
                kind: 3,
            }
        } else {
            FluidStatus {
                level: self.sea,
                kind: 2,
            }
        }
    }
    fn surface_at(&mut self, x: i32, z: i32) -> i32 {
        let k = (x.div_euclid(4) * 4, z.div_euclid(4) * 4);
        if let Some(v) = self.surface.get(&k) {
            return *v;
        }
        let h = self.router.sample(5, k.0, 0, k.1).floor() as i32;
        self.surface.insert(k, h);
        h
    }
    fn compute_fluid(&mut self, p: [i32; 3]) -> FluidStatus {
        let [x, y, z] = p;
        let global = self.global(y);
        let mut min = i32::MAX;
        let mut near_global = false;
        for [dx, dz] in [
            [0, 0],
            [-2, -1],
            [-1, -1],
            [0, -1],
            [1, -1],
            [-3, 0],
            [-2, 0],
            [-1, 0],
            [1, 0],
            [-2, 1],
            [-1, 1],
            [0, 1],
            [1, 1],
        ] {
            let surf = self.surface_at(x + dx * 16, z + dz * 16);
            let adj = surf + 8;
            let own = dx == 0 && dz == 0;
            if own && y - 12 > adj {
                return global;
            }
            let above = y + 12 > adj;
            if above || own {
                let other = self.global(adj);
                if other.at(adj) != 0 {
                    if own {
                        near_global = true;
                    }
                    if above {
                        return other;
                    }
                }
            }
            min = min.min(surf);
        }
        const DRY: i32 = -32512;
        let level = if self.router.sample(4, x, y, z) > 0. {
            DRY
        } else {
            let proximity = if near_global {
                1. - (((min + 8 - y) as f64) / 64.).clamp(0., 1.)
            } else {
                0.
            };
            let flood = (self.router.sample(1, x, y, z) as f64).clamp(-1., 1.);
            let high = -0.3 + (1. - proximity) * (0.8 + 0.3);
            let low = -0.8 + (1. - proximity) * (0.4 + 0.8);
            if flood - high > 0. {
                global.level
            } else if flood - low > 0. {
                let gy = y.div_euclid(40);
                let spread = (self
                    .router
                    .sample(2, x.div_euclid(16), gy, z.div_euclid(16))
                    * 10.) as f64;
                min.min(gy * 40 + 20 + (spread / 3.).floor() as i32 * 3)
            } else {
                DRY
            }
        };
        let kind = if level <= -10
            && level != DRY
            && global.kind != 3
            && (self
                .router
                .sample(3, x.div_euclid(64), y.div_euclid(40), z.div_euclid(64))
                as f64)
                .abs()
                > 0.3
        {
            3
        } else {
            global.kind
        };
        FluidStatus { level, kind }
    }
    fn center(&mut self, g: [i32; 3]) -> ([i32; 3], FluidStatus) {
        if let Some(c) = self.centers.get(&g) {
            return *c;
        }
        let [x, y, z] = g;
        let mut h =
            (x.wrapping_mul(3129871) as i64) ^ (z as i64).wrapping_mul(116129781) ^ y as i64;
        h = h
            .wrapping_mul(h)
            .wrapping_mul(42317861)
            .wrapping_add(h.wrapping_mul(11))
            >> 16;
        let mut rng = Xoroshiro {
            lo: self.random.lo ^ (h as u64),
            hi: self.random.hi,
        };
        if rng.lo == 0 && rng.hi == 0 {
            rng.lo = 0x9e3779b97f4a7c15;
            rng.hi = 7640891576956012809;
        }
        let p = [
            x * 16 + rng.next_int(10) as i32,
            y * 12 + rng.next_int(9) as i32,
            z * 16 + rng.next_int(10) as i32,
        ];
        let status = self.compute_fluid(p);
        let c = (p, status);
        self.centers.insert(g, c);
        c
    }
    fn pressure(&self, p: [i32; 3], a: FluidStatus, b: FluidStatus) -> f64 {
        let [x, y, z] = p;
        let av = a.at(y);
        let bv = b.at(y);
        if (av == 2 && bv == 3) || (av == 3 && bv == 2) {
            return 2.;
        }
        let diff = (a.level - b.level).abs();
        if diff == 0 {
            return 0.;
        }
        let v = y as f64 + 0.5 - 0.5 * (a.level + b.level) as f64;
        let gap = diff as f64 / 2. - v.abs();
        let shape = if v > 0. {
            if gap > 0. { gap / 1.5 } else { gap / 2.5 }
        } else {
            let q = 3. + gap;
            if q > 0. { q / 3. } else { q / 10. }
        };
        let noise = if (-2. ..=2.).contains(&shape) {
            self.router.sample(0, x, y, z) as f64
        } else {
            0.
        };
        2. * (noise + shape)
    }
    fn sample(&mut self, p: [i32; 3], density: f32) -> (u8, bool) {
        let [x, y, z] = p;
        let density = density as f64;
        if density > 0. {
            return (1, false);
        }
        let global = self.global(y).at(y);
        if y > self.skip || global == 3 {
            return (global, false);
        }
        let g = [
            (x - 5).div_euclid(16),
            (y + 1).div_euclid(12),
            (z - 5).div_euclid(16),
        ];
        let mut nearest = [(i32::MAX, FluidStatus { level: 0, kind: 0 }); 4];
        for dx in 0..=1 {
            for dy in -1..=1 {
                for dz in 0..=1 {
                    let (center, status) = self.center([g[0] + dx, g[1] + dy, g[2] + dz]);
                    let d = center
                        .iter()
                        .zip(p)
                        .map(|(a, b)| (a - b) * (a - b))
                        .sum::<i32>();
                    if let Some(i) = nearest.iter().position(|v| d <= v.0) {
                        for j in (i + 1..4).rev() {
                            nearest[j] = nearest[j - 1];
                        }
                        nearest[i] = (d, status);
                    }
                }
            }
        }
        let [(d0, a), (d1, b), (d2, c), (d3, d)] = nearest;
        let similarity = |a: i32, b: i32| 1. - (b - a) as f64 / 25.;
        let sab = similarity(d0, d1);
        let threshold = similarity(100, 144);
        let typ = a.at(y);
        if sab <= 0. {
            return (typ, sab >= threshold && a != b);
        }
        if typ == 2 && self.global(y - 1).at(y - 1) == 3 {
            return (typ, true);
        }
        if density + sab * self.pressure(p, a, b) > 0. {
            return (1, false);
        }
        let sac = similarity(d0, d2);
        if sac > 0. && density + sab * sac * self.pressure(p, a, c) > 0. {
            return (1, false);
        }
        let sbc = similarity(d1, d2);
        if sbc > 0. && density + sab * sbc * self.pressure(p, b, c) > 0. {
            return (1, false);
        }
        (
            typ,
            a != b
                || (sbc >= threshold && b != c)
                || (sac >= threshold && a != c)
                || (sac >= threshold && similarity(d0, d3) >= threshold && a != d),
        )
    }
}
pub fn verify_aquifer(
    r: &mut crate::assets::Reference,
    path: &Path,
    seed: u64,
    out: &Path,
) -> Result<String> {
    let router = ClimateRouter::final_density(r, seed)?;
    let (
        mut mismatches,
        mut update_mismatches,
        mut densities,
        mut mask_mismatches,
        mut count,
        mut order_mismatches,
    ) = (0, 0, 0, 0, 0, 0);
    let mut types = [0usize; 4];
    let mut first = std::collections::BTreeMap::new();
    let mut examples = Vec::new();
    for reverse in [false, true] {
        for [cx, cz] in if reverse {
            [[0, 1], [0, 0], [-1, 0]]
        } else {
            [[-1, 0], [0, 0], [0, 1]]
        } {
            let data = std::fs::read(path.join(format!("chunk_{cx}_{cz}.bin")))
                .map_err(|e| e.to_string())?;
            let source_reversed =
                std::fs::read(path.join("reverse").join(format!("chunk_{cx}_{cz}.bin")))
                    .map_err(|e| e.to_string())?;
            if source_reversed != data {
                return Err("Source reverse chunk generation differs".into());
            }
            if data.len() != 8 + 16 * 384 * 16 * 6 {
                return Err("Invalid aquifer source chunk oracle".into());
            }
            let x0 = i32::from_be_bytes(data[0..4].try_into().unwrap());
            let z0 = i32::from_be_bytes(data[4..8].try_into().unwrap());
            if x0 != cx * 16 || z0 != cz * 16 {
                return Err("Invalid aquifer chunk location".into());
            }
            let mut a = AquiferNative::new(r, seed, x0, z0)?;
            let mut index = 8;
            for x in x0..x0 + 16 {
                for z in z0..z0 + 16 {
                    for y in -64..320 {
                        let expected_density =
                            f32::from_be_bytes(data[index..index + 4].try_into().unwrap());
                        let expected = data[index + 4];
                        let expected_update = data[index + 5] != 0;
                        index += 6;
                        let density = router.sample(1, x, y, z);
                        let actual = a.sample([x, y, z], density);
                        if !reverse {
                            count += 1;
                            types[actual.0 as usize] += 1;
                            densities += (density.to_bits() != expected_density.to_bits()) as usize;
                            mask_mismatches += ((density > 0.) != (expected_density > 0.)) as usize;
                            mismatches += (actual.0 != expected) as usize;
                            update_mismatches += (actual.1 != expected_update) as usize;
                            if (actual.0 != expected || actual.1 != expected_update)
                                && examples.len() < 5
                            {
                                examples.push(format!("{x},{y},{z}: got {actual:?}, source {expected},{expected_update}"));
                            }
                            first.insert((x, y, z), actual);
                        } else {
                            order_mismatches += (first.get(&(x, y, z)) != Some(&actual)) as usize;
                        }
                    }
                }
            }
        }
    }
    let report = format!(
        "cells={count}\nair_solid_water_lava={types:?}\nclass_mismatches={mismatches}\nfluid_update_mismatches={update_mismatches}\ndensity_bit_mismatches={densities}\ndensity_sign_mismatches={mask_mismatches}\nreverse_chunk_order_mismatches={order_mismatches}\nexamples={examples:?}\nmaterial_surface_carver_features=false\n"
    );
    if mismatches != 0 || update_mismatches != 0 || order_mismatches != 0 || mask_mismatches != 0 {
        return Err(report);
    }
    let mut local_tops = 0;
    let mut levels = std::collections::BTreeSet::new();
    for [cx, cz] in [[-1, 0], [0, 0], [0, 1]] {
        let mut volume = Vec::with_capacity(16 * 384 * 16 * 2);
        for x in cx * 16..cx * 16 + 16 {
            for z in cz * 16..cz * 16 + 16 {
                for y in -64..320 {
                    let (kind, update) = first[&(x, y, z)];
                    volume.extend([kind, update as u8]);
                    if (-53..62).contains(&y) && kind == 2 && first[&(x, y + 1, z)].0 == 0 {
                        local_tops += 1;
                        levels.insert(y);
                    }
                }
            }
        }
        std::fs::write(out.join(format!("native-aquifer-{cx}-{cz}.bin")), volume)
            .map_err(|e| e.to_string())?;
    }
    if local_tops == 0 {
        return Err("No distinct local aquifer water level exercised".into());
    }
    Ok(report
        + &format!(
            "source_reverse_bytes_identical=true\nseam_cells_compared=24576\nlocal_water_air_tops={local_tops}\nlocal_water_top_y={levels:?}\n"
        ))
}
// Source-rule evaluator for bedrock/deepslate and copper/iron large veins.
fn material_rng(seed: u64, name: &str) -> Xoroshiro {
    Xoroshiro::new(seed)
        .fork_positional()
        .named(name)
        .fork_positional()
}
fn rng_at(factory: Xoroshiro, p: [i32; 3]) -> Xoroshiro {
    let [x, y, z] = p;
    let mut h = (x.wrapping_mul(3129871) as i64) ^ (z as i64).wrapping_mul(116129781) ^ y as i64;
    h = h
        .wrapping_mul(h)
        .wrapping_mul(42317861)
        .wrapping_add(h.wrapping_mul(11))
        >> 16;
    let mut r = Xoroshiro {
        lo: factory.lo ^ (h as u64),
        hi: factory.hi,
    };
    if r.lo == 0 && r.hi == 0 {
        r.lo = 0x9e3779b97f4a7c15;
        r.hi = 7640891576956012809;
    }
    r
}
fn next_float(rng: &mut Xoroshiro) -> f32 {
    (rng.next_long() >> 40) as f32 * (1. / 16777216.)
}
struct VerticalMaterial {
    lower: i32,
    upper: i32,
    random: Xoroshiro,
    name: String,
}
impl VerticalMaterial {
    fn load(v: &serde_json::Value, seed: u64, min: i32, height: i32) -> Result<Self> {
        let c = &v["if_true"];
        if c["type"] != "minecraft:vertical_gradient" || v["then_run"]["type"] != "minecraft:block"
        {
            return Err("Unsupported gradient material rule".into());
        }
        let anchor = |x: &serde_json::Value| -> Result<i32> {
            if let Some(n) = x["absolute"].as_i64() {
                Ok(n as i32)
            } else if let Some(n) = x["above_bottom"].as_i64() {
                Ok(min + n as i32)
            } else if let Some(n) = x["below_top"].as_i64() {
                Ok(min + height - 1 - n as i32)
            } else {
                Err("Invalid vertical material anchor".into())
            }
        };
        Ok(Self {
            lower: anchor(&c["true_at_and_below"])?,
            upper: anchor(&c["false_at_and_above"])?,
            random: material_rng(
                seed,
                c["random_name"]
                    .as_str()
                    .ok_or("Missing gradient random name")?,
            ),
            name: v["then_run"]["result_state"]
                .as_str()
                .ok_or("Missing gradient block")?
                .to_string(),
        })
    }
    fn sample(&self, p: [i32; 3]) -> &str {
        let y = p[1];
        if y <= self.lower {
            return &self.name;
        }
        if y >= self.upper {
            return "-";
        }
        let t = (y - self.lower) as f64 / (self.upper - self.lower) as f64;
        if (next_float(&mut rng_at(self.random, p)) as f64) < 1. - t {
            &self.name
        } else {
            "-"
        }
    }
}
struct OreMaterial {
    density: Density,
    richness: Density,
    gap: Density,
    ore: String,
    raw: String,
    filler: String,
    chance: f32,
}
impl OreMaterial {
    fn load(c: &mut DensityCompiler, v: &serde_json::Value) -> Result<Self> {
        if v["type"] != "minecraft:ore_vein" {
            return Err("Invalid ore material rule".into());
        }
        let name = |s: &str| {
            v[s].as_str()
                .map(str::to_string)
                .ok_or_else(|| format!("Missing ore {s}"))
        };
        Ok(Self {
            density: c.compile(&v["density"])?,
            richness: c.compile(&v["richness"])?,
            gap: c.compile(&v["filler_gap"])?,
            ore: name("ore_block")?,
            raw: name("raw_ore_block")?,
            filler: name("filler_block")?,
            chance: v["raw_ore_chance"]
                .as_f64()
                .ok_or("Missing raw ore chance")? as f32,
        })
    }
    fn sample(
        &self,
        n: &std::collections::BTreeMap<String, Normal>,
        f: Xoroshiro,
        p: [i32; 3],
    ) -> &str {
        let [x, y, z] = p;
        let d = self.density.sample(n, x, y, z);
        if d <= 0. {
            return "-";
        }
        let mut r = rng_at(f, p);
        if next_float(&mut r) > d {
            return "-";
        }
        let richness = self.richness.sample(n, x, y, z);
        if next_float(&mut r) < richness && self.gap.sample(n, x, y, z) < 0. {
            if next_float(&mut r) < self.chance {
                &self.raw
            } else {
                &self.ore
            }
        } else {
            &self.filler
        }
    }
}
struct InitialMaterials {
    bedrock: VerticalMaterial,
    deepslate: VerticalMaterial,
    copper: OreMaterial,
    iron: OreMaterial,
    noise: std::collections::BTreeMap<String, Normal>,
    ore_random: Xoroshiro,
}
impl InitialMaterials {
    fn load(r: &mut crate::assets::Reference, seed: u64) -> Result<Self> {
        let read = |r: &mut crate::assets::Reference, n: &str| -> Result<serde_json::Value> {
            serde_json::from_slice(
                &r.read(&format!("data/minecraft/worldgen/material_rule/{n}.json"))?,
            )
            .map_err(|e| e.to_string())
        };
        let bedrock = read(r, "bedrock_floor")?;
        let underground = read(r, "overworld/underground")?;
        let copper = read(r, "overworld/copper_ore_vein")?;
        let iron = read(r, "overworld/iron_ore_vein")?;
        let grad = underground["sequence"]
            .as_array()
            .ok_or("Missing underground rules")?
            .iter()
            .find(|v| v["if_true"]["type"] == "minecraft:vertical_gradient")
            .ok_or("Missing deepslate gradient")?;
        let settings: serde_json::Value = serde_json::from_slice(
            &r.read("data/minecraft/worldgen/noise_settings/overworld.json")?,
        )
        .map_err(|e| e.to_string())?;
        let min = settings["noise"]["min_y"]
            .as_i64()
            .ok_or("Missing source min_y")? as i32;
        let height = settings["noise"]["height"]
            .as_i64()
            .ok_or("Missing source height")? as i32;
        let mut c = DensityCompiler {
            reference: r,
            seed,
            n: Default::default(),
            active: Default::default(),
        };
        let copper = OreMaterial::load(&mut c, &copper)?;
        let iron = OreMaterial::load(&mut c, &iron)?;
        Ok(Self {
            bedrock: VerticalMaterial::load(&bedrock, seed, min, height)?,
            deepslate: VerticalMaterial::load(grad, seed, min, height)?,
            copper,
            iron,
            noise: c.n,
            ore_random: material_rng(seed, "minecraft:ore"),
        })
    }
    fn sample(&self, p: [i32; 3]) -> [&str; 4] {
        [
            self.bedrock.sample(p),
            self.copper.sample(&self.noise, self.ore_random, p),
            self.iron.sample(&self.noise, self.ore_random, p),
            self.deepslate.sample(p),
        ]
    }
}
pub fn verify_initial_materials(r: &mut crate::assets::Reference, path: &Path) -> Result<String> {
    let table =
        std::fs::read_to_string(path.join("source-rules.tsv")).map_err(|e| e.to_string())?;
    let (mut seed, mut material) = (None, None);
    let (mut rows, mut mismatches) = (0, 0);
    let mut counts = std::collections::BTreeMap::new();
    let mut examples = Vec::new();
    for line in table.lines() {
        let p = line.split('\t').collect::<Vec<_>>();
        if p.len() != 8 {
            return Err("Invalid source material rule row".into());
        }
        let s = p[0].parse::<i64>().map_err(|e| e.to_string())? as u64;
        if seed != Some(s) {
            seed = Some(s);
            material = Some(InitialMaterials::load(r, s)?);
        }
        let xyz = p[1..4]
            .iter()
            .map(|s| s.parse::<i32>().map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>>>()?;
        let result = material.as_ref().unwrap().sample([xyz[0], xyz[1], xyz[2]]);
        for k in 0..4 {
            if result[k] != p[k + 4] {
                mismatches += 1;
                if examples.len() < 5 {
                    examples.push(format!("{line}: rule {k} got {}", result[k]));
                }
            }
            if result[k] != "-" {
                *counts.entry(result[k].to_string()).or_insert(0usize) += 1;
            }
        }
        rows += 1;
    }
    let report = format!(
        "source_context_rows={rows}\nrule_decisions={}\nmismatches={mismatches}\nsource_rule_outputs={counts:?}\nexamples={examples:?}\nsource_scope=bedrock,copper_vein,iron_vein,deepslate_in_plains\nfull_chunk_materials_integrated=false\n",
        rows * 4
    );
    if rows != 178176 || mismatches != 0 {
        return Err(report);
    }
    Ok(report)
}
// Data-driven Overworld material rules. Context and evaluation remain separate from the
// eventual playable column driver and surface extensions, so incomplete worldgen is not enabled.
struct SurfaceInput<'a> {
    p: [i32; 3],
    biome: &'a str,
    above: i32,
    below: i32,
    water: i32,
    gx: i32,
    gz: i32,
    depth: i32,
    min_surface: i32,
    secondary: f64,
}
enum MaterialCondition {
    Biome(Vec<String>),
    AboveSurface,
    Hole,
    Steep,
    Not(Box<MaterialCondition>),
    Noise {
        key: String,
        is3d: bool,
        min: f64,
        max: f64,
    },
    Stone {
        ceiling: bool,
        add: bool,
        offset: i32,
        secondary: i32,
    },
    Water {
        add: bool,
        offset: i32,
        mult: i32,
    },
    Y {
        add: bool,
        anchor: i32,
        mult: i32,
    },
    Gradient(VerticalMaterial),
}
enum SurfaceRule {
    Block(String),
    Seq(Vec<SurfaceRule>),
    If(MaterialCondition, Box<SurfaceRule>),
    Ore(OreMaterial),
    Bands,
}
struct SurfaceCompiler<'a> {
    density: DensityCompiler<'a>,
    seed: u64,
    min: i32,
    height: i32,
    active: std::collections::BTreeSet<String>,
    resolved: std::collections::BTreeSet<String>,
}
fn state_anchor(v: &serde_json::Value, min: i32, height: i32) -> Result<i32> {
    if let Some(x) = v["absolute"].as_i64() {
        Ok(x as i32)
    } else if let Some(x) = v["above_bottom"].as_i64() {
        Ok(min + x as i32)
    } else if let Some(x) = v["below_top"].as_i64() {
        Ok(min + height - 1 - x as i32)
    } else {
        Err("Invalid source material anchor".into())
    }
}
impl<'a> SurfaceCompiler<'a> {
    fn read_ref(&mut self, key: &str, category: &str) -> Result<serde_json::Value> {
        let id = key
            .strip_prefix("minecraft:")
            .ok_or("Unsupported material namespace")?;
        let path = format!("data/minecraft/worldgen/{category}/{id}.json");
        self.resolved.insert(path.clone());
        serde_json::from_slice(&self.density.reference.read(&path)?).map_err(|e| e.to_string())
    }
    fn noise(&mut self, key: &str) -> Result<String> {
        let id = key
            .strip_prefix("minecraft:")
            .ok_or("Unsupported material noise namespace")?;
        if !self.density.n.contains_key(id) {
            self.density.n.insert(
                id.to_string(),
                Normal::source(self.density.reference, id, self.seed)?,
            );
        }
        Ok(id.to_string())
    }
    fn cond(&mut self, v: &serde_json::Value) -> Result<MaterialCondition> {
        if let Some(key) = v.as_str() {
            let d = self.read_ref(key, "material_condition")?;
            let tag = format!("condition:{key}");
            if !self.active.insert(tag.clone()) {
                return Err("Material condition cycle".into());
            }
            let result = self.cond(&d);
            self.active.remove(&tag);
            return result;
        }
        let n = |s: &str| {
            v[s].as_i64()
                .map(|x| x as i32)
                .ok_or_else(|| format!("Missing material condition {s}"))
        };
        let flag = |s: &str| v[s].as_bool().unwrap_or(false);
        Ok(
            match v["type"]
                .as_str()
                .ok_or("Missing material condition type")?
            {
                "minecraft:biome" => {
                    let mut names = Vec::new();
                    if let Some(s) = v["biome_is"].as_str() {
                        names.push(s.to_string())
                    } else {
                        for b in v["biome_is"]
                            .as_array()
                            .ok_or("Invalid material biome selector")?
                        {
                            names.push(b.as_str().ok_or("Invalid biome name")?.to_string());
                        }
                    }
                    MaterialCondition::Biome(names)
                }
                "minecraft:above_preliminary_surface" => MaterialCondition::AboveSurface,
                "minecraft:hole" => MaterialCondition::Hole,
                "minecraft:steep" => MaterialCondition::Steep,
                "minecraft:not" => MaterialCondition::Not(Box::new(self.cond(&v["invert"])?)),
                "minecraft:noise_threshold" => MaterialCondition::Noise {
                    key: self.noise(v["noise"].as_str().ok_or("Missing material noise")?)?,
                    is3d: flag("is_3d"),
                    min: v["min_threshold"].as_f64().ok_or("Missing min threshold")?,
                    max: v["max_threshold"].as_f64().ok_or("Missing max threshold")?,
                },
                "minecraft:stone_depth" => MaterialCondition::Stone {
                    ceiling: match v["surface_type"].as_str() {
                        Some("ceiling") => true,
                        Some("floor") => false,
                        _ => return Err("Invalid stone depth surface type".into()),
                    },
                    add: flag("add_surface_depth"),
                    offset: n("offset")?,
                    secondary: n("secondary_depth_range")?,
                },
                "minecraft:water" => MaterialCondition::Water {
                    add: flag("add_stone_depth"),
                    offset: n("offset")?,
                    mult: n("surface_depth_multiplier")?,
                },
                "minecraft:y_above" => MaterialCondition::Y {
                    add: flag("add_stone_depth"),
                    anchor: state_anchor(&v["anchor"], self.min, self.height)?,
                    mult: n("surface_depth_multiplier")?,
                },
                "minecraft:vertical_gradient" => MaterialCondition::Gradient(VerticalMaterial {
                    lower: state_anchor(&v["true_at_and_below"], self.min, self.height)?,
                    upper: state_anchor(&v["false_at_and_above"], self.min, self.height)?,
                    random: material_rng(
                        self.seed,
                        v["random_name"].as_str().ok_or("Missing gradient random")?,
                    ),
                    name: "true".into(),
                }),
                other => return Err(format!("Unsupported source material condition {other}")),
            },
        )
    }
    fn rule(&mut self, v: &serde_json::Value) -> Result<SurfaceRule> {
        if let Some(k) = v.as_str() {
            let d = self.read_ref(k, "material_rule")?;
            let tag = format!("rule:{k}");
            if !self.active.insert(tag.clone()) {
                return Err("Material rule cycle".into());
            }
            let result = self.rule(&d);
            self.active.remove(&tag);
            return result;
        }
        Ok(
            match v["type"].as_str().ok_or("Missing material rule type")? {
                "minecraft:block" => SurfaceRule::Block(
                    v["result_state"]
                        .as_str()
                        .ok_or("Unsupported source result state")?
                        .to_string(),
                ),
                "minecraft:sequence" => SurfaceRule::Seq(
                    v["sequence"]
                        .as_array()
                        .ok_or("Missing material sequence")?
                        .iter()
                        .map(|r| self.rule(r))
                        .collect::<Result<_>>()?,
                ),
                "minecraft:condition" => SurfaceRule::If(
                    self.cond(&v["if_true"])?,
                    Box::new(self.rule(&v["then_run"])?),
                ),
                "minecraft:ore_vein" => SurfaceRule::Ore(OreMaterial::load(&mut self.density, v)?),
                "minecraft:bandlands" => SurfaceRule::Bands,
                other => return Err(format!("Unsupported source material rule {other}")),
            },
        )
    }
}
struct SurfaceSystem {
    rule: SurfaceRule,
    noise: std::collections::BTreeMap<String, Normal>,
    prelim: Density,
    root_random: Xoroshiro,
    ore_random: Xoroshiro,
    bands: Vec<&'static str>,
    refs: usize,
}
impl SurfaceSystem {
    fn load(r: &mut crate::assets::Reference, seed: u64) -> Result<Self> {
        let settings: serde_json::Value = serde_json::from_slice(
            &r.read("data/minecraft/worldgen/noise_settings/overworld.json")?,
        )
        .map_err(|e| e.to_string())?;
        let min = settings["noise"]["min_y"]
            .as_i64()
            .ok_or("Missing source min")? as i32;
        let height = settings["noise"]["height"]
            .as_i64()
            .ok_or("Missing height")? as i32;
        let mut c = SurfaceCompiler {
            density: DensityCompiler {
                reference: r,
                seed,
                n: Default::default(),
                active: Default::default(),
            },
            seed,
            min,
            height,
            active: Default::default(),
            resolved: Default::default(),
        };
        let rule = c.rule(&settings["material_rule"])?;
        let prelim = c
            .density
            .compile(&settings["noise_router"]["chunk_surface_level"])?;
        for k in [
            "minecraft:surface",
            "minecraft:surface_secondary",
            "minecraft:clay_bands_offset",
        ] {
            c.noise(k)?;
        }
        let root = Xoroshiro::new(seed).fork_positional();
        let mut rng = root.named("minecraft:clay_bands");
        let mut bands = vec!["minecraft:terracotta"; 192];
        let mut i = 0;
        while i < 192 {
            i += rng.next_int(5) as usize + 1;
            if i < 192 {
                bands[i] = "minecraft:orange_terracotta";
            }
            i += 1;
        }
        for (min_len, color) in [
            (1, "minecraft:yellow_terracotta"),
            (2, "minecraft:brown_terracotta"),
            (1, "minecraft:red_terracotta"),
        ] {
            for _ in 0..(6 + rng.next_int(10)) {
                let len = min_len + rng.next_int(3) as usize;
                let start = rng.next_int(192) as usize;
                for j in start..(start + len).min(192) {
                    bands[j] = color;
                }
            }
        }
        let white = 9 + rng.next_int(7);
        let mut i = 0;
        for _ in 0..white {
            if i >= 192 {
                break;
            }
            bands[i] = "minecraft:white_terracotta";
            if i > 1 && rng.next_long() & 1 != 0 {
                bands[i - 1] = "minecraft:light_gray_terracotta";
            }
            if i + 1 < 192 && rng.next_long() & 1 != 0 {
                bands[i + 1] = "minecraft:light_gray_terracotta";
            }
            i += 4 + rng.next_int(16) as usize;
        }
        Ok(Self {
            rule,
            noise: c.density.n,
            prelim,
            root_random: root,
            ore_random: material_rng(seed, "minecraft:ore"),
            bands,
            refs: c.resolved.len(),
        })
    }
    fn noise_at(&self, k: &str, p: [i32; 3]) -> f32 {
        let [x, y, z] = p;
        self.noise[k].get(x as f64, y as f64, z as f64)
    }
    fn context(&self, x: i32, z: i32) -> (i32, i32, f64) {
        let depth = (self.noise_at("surface", [x, 0, z]) as f64 * 2.75
            + 3.
            + rng_at(self.root_random, [x, 0, z]).next_double() * 0.25) as i32;
        let min = self.prelim.sample(&self.noise, x, 0, z).floor() as i32 + depth - 8;
        let secondary = self.noise_at("surface_secondary", [x, 0, z]) as f64;
        (depth, min, secondary)
    }
    fn band(&self, p: [i32; 3]) -> &str {
        let [x, y, z] = p;
        let offset = (self.noise_at("clay_bands_offset", [x, 0, z]) * 4. + 0.5).floor() as i32;
        self.bands[(y + offset).rem_euclid(192) as usize]
    }
    fn cond(&self, v: &MaterialCondition, c: &SurfaceInput) -> bool {
        match v {
            MaterialCondition::Biome(b) => b.iter().any(|b| b == c.biome),
            MaterialCondition::AboveSurface => c.p[1] >= c.min_surface,
            MaterialCondition::Hole => c.depth <= 0,
            MaterialCondition::Steep => c.gx <= -4 || c.gz >= 4,
            MaterialCondition::Not(v) => !self.cond(v, c),
            MaterialCondition::Noise {
                key,
                is3d,
                min,
                max,
            } => {
                let mut p = c.p;
                if !is3d {
                    p[1] = 0;
                }
                let v = self.noise_at(key, p) as f64;
                v >= *min && v <= *max
            }
            MaterialCondition::Stone {
                ceiling,
                add,
                offset,
                secondary,
            } => {
                let d = if *ceiling { c.below } else { c.above };
                let q = if *add { c.depth } else { 0 };
                let r = if *secondary == 0 {
                    0
                } else {
                    ((c.secondary + 1.) / 2. * *secondary as f64) as i32
                };
                d <= 1 + offset + q + r
            }
            MaterialCondition::Water { add, offset, mult } => {
                c.water == i32::MIN
                    || c.p[1] + if *add { c.above } else { 0 } >= c.water + offset + c.depth * mult
            }
            MaterialCondition::Y { add, anchor, mult } => {
                c.p[1] + if *add { c.above } else { 0 } >= anchor + c.depth * mult
            }
            MaterialCondition::Gradient(g) => g.sample(c.p) != "-",
        }
    }
    fn apply<'a>(&'a self, rule: &'a SurfaceRule, c: &SurfaceInput) -> Option<&'a str> {
        match rule {
            SurfaceRule::Block(b) => Some(b),
            SurfaceRule::Seq(r) => r.iter().find_map(|r| self.apply(r, c)),
            SurfaceRule::If(cond, r) => {
                if self.cond(cond, c) {
                    self.apply(r, c)
                } else {
                    None
                }
            }
            SurfaceRule::Ore(r) => {
                let v = r.sample(&self.noise, self.ore_random, c.p);
                if v == "-" { None } else { Some(v) }
            }
            SurfaceRule::Bands => Some(self.band(c.p)),
        }
    }
}
pub fn verify_surface_materials(r: &mut crate::assets::Reference, path: &Path) -> Result<String> {
    let s = std::fs::read_to_string(path.join("source-surface-rules.tsv"))
        .map_err(|e| e.to_string())?;
    let (mut seed, mut sys) = (None, None);
    let (
        mut rows,
        mut depth_errors,
        mut min_errors,
        mut secondary_errors,
        mut material_errors,
        mut refs,
    ) = (0, 0, 0, 0, 0, 0);
    let mut names = std::collections::BTreeSet::new();
    let mut biomes = std::collections::BTreeSet::new();
    let mut examples = Vec::new();
    for l in s.lines() {
        let p = l.split('\t').collect::<Vec<_>>();
        if p.len() != 14 {
            return Err("Invalid surface oracle row".into());
        }
        let v = p[0].parse::<i64>().map_err(|e| e.to_string())? as u64;
        if seed != Some(v) {
            let a = SurfaceSystem::load(r, v)?;
            refs = a.refs;
            sys = Some(a);
            seed = Some(v);
        }
        let sys = sys.as_ref().unwrap();
        let n = |i: usize| p[i].parse::<i32>().map_err(|e| e.to_string());
        let xyz = [n(1)?, n(2)?, n(3)?];
        let (depth, min_surface, secondary) = sys.context(xyz[0], xyz[2]);
        depth_errors += (depth != n(10)?) as usize;
        min_errors += (min_surface != n(11)?) as usize;
        secondary_errors += (secondary.to_bits()
            != u64::from_str_radix(p[12], 16).map_err(|e| e.to_string())?)
            as usize;
        let ctx = SurfaceInput {
            p: xyz,
            biome: p[4],
            above: n(5)?,
            below: n(6)?,
            water: n(7)?,
            gx: n(8)?,
            gz: n(9)?,
            depth,
            min_surface,
            secondary,
        };
        let a = sys.apply(&sys.rule, &ctx).unwrap_or("-");
        if a != p[13] {
            material_errors += 1;
            if examples.len() < 5 {
                examples.push(format!(
                    "{l}: actual {a}, ctx {depth}/{min_surface}/{secondary}"
                ));
            }
        }
        rows += 1;
        names.insert(a.to_string());
        biomes.insert(p[4]);
    }
    let report = format!(
        "source_rows={rows}\nsource_referenced_rules_and_conditions={refs}\nbiomes={}\noutput_names={}\nsurface_depth_mismatches={depth_errors}\nmin_surface_mismatches={min_errors}\nsecondary_noise_mismatches={secondary_errors}\nmaterial_mismatches={material_errors}\nexamples={examples:?}\nworld_column_driver_integrated=false\n",
        biomes.len(),
        names.len()
    );
    if rows != 87552
        || depth_errors != 0
        || min_errors != 0
        || secondary_errors != 0
        || material_errors != 0
    {
        return Err(report);
    }
    Ok(report)
}
// Original biome zoom is distinct from the quart climate lookup.
// Source RTree search visits child nodes in fixed order, prunes only when
// the bounding distance cannot improve the best, and retains a previous
// source leaf on ties. Depth-first leaf order has the same first-minimum
// result as the full tree, while retaining the source previous-leaf rule.
struct SourceBiomeIndex {
    order: Vec<usize>,
    last: Option<usize>,
    cache: std::collections::HashMap<[i32; 3], ([i64; 6], usize, i64)>,
}
impl SourceBiomeIndex {
    fn load() -> Result<Self> {
        #[cfg(test)]
        let source = std::env::var("XYO_FERN_GENERATION_REFERENCE")
            .ok()
            .map(std::path::PathBuf::from);
        #[cfg(not(test))]
        let source: Option<std::path::PathBuf> = None;
        let p = match source {
            Some(d) => d.join("source-biome-rtree-order.tsv"),
            None => std::env::current_exe()
                .map_err(|e| e.to_string())?
                .parent()
                .ok_or("Native source data directory")?
                .join("source-data/source-biome-rtree-order.tsv"),
        };
        use sha2::{Digest, Sha256};
        let b = std::fs::read(p).map_err(|e| e.to_string())?;
        if format!("{:x}", Sha256::digest(&b))
            != "04438f1fcb2131f5797bca51f12ebdb2d9c5bd5ac2b5d1b0cab83b496e2082ab"
        {
            return Err("Source biome traversal order hash mismatch".into());
        }
        let order = std::str::from_utf8(&b)
            .map_err(|e| e.to_string())?
            .lines()
            .map(|l| l.parse::<usize>().map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>>>()?;
        let unique = order
            .iter()
            .copied()
            .collect::<std::collections::BTreeSet<_>>();
        if order.len() != 7595 || unique.len() != 7595 || !unique.iter().copied().eq(0..7595) {
            return Err("Source biome traversal order not a permutation".into());
        }
        Ok(Self {
            order,
            last: None,
            cache: Default::default(),
        })
    }
    fn nearest(&self, target: [i64; 6], entries: &[BiomeClimateEntry]) -> (usize, i64) {
        let idx = *self
            .order
            .iter()
            .min_by_key(|&&i| entries[i].fitness(target))
            .unwrap();
        (idx, entries[idx].fitness(target))
    }
    fn choose(
        &mut self,
        target: [i64; 6],
        first: usize,
        dist: i64,
        entries: &[BiomeClimateEntry],
    ) -> usize {
        let idx = self
            .last
            .filter(|&i| entries[i].fitness(target) == dist)
            .unwrap_or(first);
        self.last = Some(idx);
        idx
    }
    fn choose_cached(
        &mut self,
        p: [i32; 3],
        target: [i64; 6],
        entries: &[BiomeClimateEntry],
    ) -> usize {
        let (first, dist) = if let Some((_, i, d)) = self.cache.get(&p) {
            (*i, *d)
        } else {
            let (i, d) = self.nearest(target, entries);
            self.cache.insert(p, (target, i, d));
            (i, d)
        };
        self.choose(target, first, dist, entries)
    }
}
#[test]
fn source_biome_rtree_ties_when_supplied() {
    let Ok(d) = std::env::var("XYO_FERN_GENERATION_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(d);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let mut b = NativeBiomeResolver::new(
        &mut r,
        2641,
        &dir.with_file_name("milestone-39dev-biome-reference"),
    )
    .unwrap();
    let target = [-1804, 2999, 1256, 1688, 5999, 7659];
    assert_eq!(b.zoom_quart([9136, -4, -1294]), [2284, -1, -323]);
    assert_eq!(b.router.quart_climate(2284, -1, -323), target);
    b.enable_source_index().unwrap();
    assert_eq!(b.get([9136, -4, -1294]), "minecraft:lush_caves");
    let mut idx = SourceBiomeIndex::load().unwrap();
    let mut n = 0;
    for l in std::fs::read_to_string(dir.join("source-biome-rtree-choices.tsv"))
        .unwrap()
        .lines()
    {
        let v = l.split('\t').collect::<Vec<_>>();
        let target = std::array::from_fn(|i| v[i].parse::<i64>().unwrap());
        let (first, dist) = idx.nearest(target, &b.entries);
        let chosen = idx.choose(target, first, dist, &b.entries);
        assert_eq!(chosen, v[6].parse::<usize>().unwrap(), "{l}");
        assert_eq!(b.entries[chosen].name, v[7], "{l}");
        n += 1;
    }
    assert_eq!(n, 4096);
    let history = std::fs::read_to_string(dir.join("source-biome-history-choices.tsv")).unwrap();
    let mut mode = None;
    let mut h = SourceBiomeIndex::load().unwrap();
    let mut rows = 0;
    for l in history.lines() {
        let v = l.split('\t').collect::<Vec<_>>();
        let m = v[0].parse::<u8>().unwrap();
        if mode != Some(m) {
            h.last = None;
            mode = Some(m)
        }
        let t = std::array::from_fn(|i| v[i + 2].parse::<i64>().unwrap());
        let (first, dist) = h.nearest(t, &b.entries);
        if v[1] == "prime" {
            assert_eq!(
                b.entries.iter().filter(|e| e.fitness(t) == dist).count(),
                1,
                "Source history prime must be unique"
            );
        }
        let chosen = h.choose(t, first, dist, &b.entries);
        assert_eq!(chosen, v[8].parse::<usize>().unwrap(), "{l}");
        assert_eq!(b.entries[chosen].name, v[9], "{l}");
        rows += 1;
    }
    assert_eq!(rows, 5);
    println!(
        "source_rtree_tie_sequence={n} exact_source_leaf_order=7595 exact_climate_target=true prior_leaf_retained=true known_tie_history_rows={rows} cold=7591 prime_taiga=5915 prime_lush=7591"
    );
}
struct NativeBiomeResolver {
    router: ClimateRouter,
    entries: Vec<BiomeClimateEntry>,
    cache: std::collections::HashMap<[i32; 3], usize>,
    zoom: i64,
    source_index: Option<SourceBiomeIndex>,
}
impl NativeBiomeResolver {
    fn new(r: &mut crate::assets::Reference, seed: u64, table: &Path) -> Result<Self> {
        let v = std::fs::read_to_string(table.join("source-biome-parameters.tsv"))
            .map_err(|e| e.to_string())?;
        let mut entries = Vec::new();
        for line in v.lines() {
            let p = line.split('\t').collect::<Vec<_>>();
            if p.len() != 14 {
                return Err("Invalid biome source table".into());
            }
            let n = |i: usize| p[i].parse::<i64>().map_err(|e| e.to_string());
            let mut ranges = [[0; 2]; 6];
            for k in 0..6 {
                ranges[k] = [n(2 * k)?, n(2 * k + 1)?];
            }
            entries.push(BiomeClimateEntry {
                ranges,
                offset: n(12)?,
                name: p[13].to_string(),
            });
        }
        if entries.len() != 7595 {
            return Err("Incomplete private source biome table".into());
        }
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(seed.to_le_bytes());
        let zoom = i64::from_le_bytes(digest[..8].try_into().unwrap());
        Ok(Self {
            router: ClimateRouter::biome(r, seed)?,
            entries,
            cache: Default::default(),
            zoom,
            source_index: None,
        })
    }
    fn enable_source_index(&mut self) -> Result<()> {
        if !self.cache.is_empty() {
            return Err("Source biome index must initialize before terrain".into());
        }
        self.source_index = Some(SourceBiomeIndex::load()?);
        Ok(())
    }
    fn quart(&mut self, p: [i32; 3]) -> usize {
        if let Some(index) = self.source_index.as_mut() {
            let target = index
                .cache
                .get(&p)
                .map(|c| c.0)
                .unwrap_or_else(|| self.router.quart_climate(p[0], p[1], p[2]));
            return index.choose_cached(p, target, &self.entries);
        }
        if let Some(i) = self.cache.get(&p) {
            return *i;
        }
        let target = self.router.quart_climate(p[0], p[1], p[2]);
        let idx = self
            .entries
            .iter()
            .enumerate()
            .min_by_key(|(_, e)| e.fitness(target))
            .unwrap()
            .0;
        self.cache.insert(p, idx);
        idx
    }
    fn zoom_quart(&self, p: [i32; 3]) -> [i32; 3] {
        let p = p.map(|n| n.wrapping_sub(2));
        let base = p.map(|n| n >> 2);
        let frac = p.map(|n| (n & 3) as f64 / 4.);
        let mut best = f64::INFINITY;
        let mut selected = base;
        let step = |s: i64, v: i64| {
            s.wrapping_mul(
                s.wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407),
            )
            .wrapping_add(v)
        };
        let fiddle = |s: i64| (((s >> 24).rem_euclid(1024) as f64) / 1024. - 0.5) * 0.9;
        for i in 0..8 {
            let bit = [(i >> 2) & 1, (i >> 1) & 1, i & 1];
            let q = std::array::from_fn(|k| base[k] + bit[k]);
            let mut s = self.zoom;
            for _ in 0..2 {
                for v in q {
                    s = step(s, v as i64);
                }
            }
            let dx = frac[0] - bit[0] as f64 + fiddle(s);
            s = step(s, self.zoom);
            let dy = frac[1] - bit[1] as f64 + fiddle(s);
            s = step(s, self.zoom);
            let dz = frac[2] - bit[2] as f64 + fiddle(s);
            let dist = dz * dz + dy * dy + dx * dx;
            if dist < best {
                best = dist;
                selected = q;
            }
        }
        selected
    }
    fn get(&mut self, p: [i32; 3]) -> &str {
        let q = self.zoom_quart(p);
        let idx = self.quart(q);
        &self.entries[idx].name
    }
}
pub fn verify_source_columns(
    r: &mut crate::assets::Reference,
    path: &Path,
    biome_path: &Path,
    out: &Path,
    seed: u64,
) -> Result<String> {
    let router = ClimateRouter::final_density(r, seed)?;
    let sm = SurfaceSystem::load(r, seed)?;
    let mut biomes = NativeBiomeResolver::new(r, seed, biome_path)?;
    let mut results = std::collections::BTreeMap::new();
    let (mut count, mut material_mismatch, mut biome_mismatch, mut order_mismatch) = (0, 0, 0, 0);
    let mut examples = Vec::new();
    let mut counts = std::collections::BTreeMap::new();
    for reverse in [false, true] {
        for [cx, cz] in if reverse {
            [[0, 1], [0, 0], [-1, 0]]
        } else {
            [[-1, 0], [0, 0], [0, 1]]
        } {
            let x0 = cx * 16;
            let z0 = cz * 16;
            let source = std::fs::read_to_string(path.join(format!("materials_{cx}_{cz}.tsv")))
                .map_err(|e| e.to_string())?;
            let expected = source
                .lines()
                .map(|l| {
                    l.split_once('\t')
                        .ok_or("Invalid source column row".to_string())
                })
                .collect::<Result<Vec<_>>>()?;
            if expected.len() != 16 * 16 * 384 {
                return Err("Incomplete material source chunk column".into());
            }
            let mut aq = AquiferNative::new(r, seed, x0, z0)?;
            let mut raw = vec![0u8; 16 * 16 * 384];
            let mut tops = [-1i32; 256];
            let at = |x: usize, z: usize, y: usize| (x * 16 + z) * 384 + y;
            for x in 0..16 {
                for z in 0..16 {
                    for y in 0..384 {
                        let p = [x0 + x as i32, y as i32 - 64, z0 + z as i32];
                        let density = router.sample(1, p[0], p[1], p[2]);
                        let (kind, _) = aq.sample(p, density);
                        raw[at(x, z, y)] = kind;
                        if kind != 0 {
                            tops[x * 16 + z] = y as i32;
                        }
                    }
                }
            }
            for x in 0..16usize {
                for z in 0..16usize {
                    let gx = tops[(x + 1).min(15) * 16 + z] - tops[x.saturating_sub(1) * 16 + z];
                    let gz = tops[x * 16 + (z + 1).min(15)] - tops[x * 16 + z.saturating_sub(1)];
                    let (depth, min_surface, secondary) = sm.context(x0 + x as i32, z0 + z as i32);
                    let (mut above, mut water, mut ceiling) = (0, i32::MIN, i32::MAX);
                    for iy in (0..384).rev() {
                        let y = iy as i32 - 64;
                        let p = [x0 + x as i32, y, z0 + z as i32];
                        let idx = at(x, z, iy);
                        let kind = raw[idx];
                        let biome = biomes.get(p);
                        let result = match kind {
                            0 => {
                                above = 0;
                                water = i32::MIN;
                                "minecraft:air"
                            }
                            2 | 3 => {
                                if water == i32::MIN {
                                    water = y + 1;
                                }
                                if kind == 2 {
                                    "minecraft:water"
                                } else {
                                    "minecraft:lava"
                                }
                            }
                            _ => {
                                if iy as i32 <= ceiling {
                                    ceiling = -32512;
                                    for k in (0..iy).rev() {
                                        if raw[at(x, z, k)] != 1 {
                                            ceiling = k as i32 + 1;
                                            break;
                                        }
                                    }
                                }
                                above += 1;
                                let below = iy as i32 - ceiling + 1;
                                let ctx = SurfaceInput {
                                    p,
                                    biome,
                                    above,
                                    below,
                                    water,
                                    gx,
                                    gz,
                                    depth,
                                    min_surface,
                                    secondary,
                                };
                                sm.apply(&sm.rule, &ctx).unwrap_or("minecraft:stone")
                            }
                        };
                        if !reverse {
                            count += 1;
                            let (b, bm) = expected[idx];
                            if b != result {
                                material_mismatch += 1;
                            }
                            if bm != biome {
                                biome_mismatch += 1;
                            }
                            if (b != result || bm != biome) && examples.len() < 8 {
                                examples.push(format!(
                                    "{p:?}: native {result}/{biome}, source {b}/{bm}"
                                ));
                            }
                            *counts.entry(result.to_string()).or_insert(0usize) += 1;
                            results.insert(p, (result.to_string(), biome.to_string()));
                        } else {
                            order_mismatch +=
                                (results.get(&p).map(|(a, b)| (a.as_str(), b.as_str()))
                                    != Some((result, biome)))
                                    as usize;
                        }
                    }
                }
            }
        }
    }
    let report = format!(
        "source_columns=768\nsource_cells={count}\nmaterial_name_mismatches={material_mismatch}\nblock_biome_mismatches={biome_mismatch}\nreverse_order_mismatches={order_mismatch}\nmaterial_counts={counts:?}\nexamples={examples:?}\npre_surface_extensions_only=true\nblock_state_properties_not_yet_compared=true\nprivate_source_biome_intervals_only=true\nplayable_world_integrated=false\n"
    );
    if count != 294912 || material_mismatch != 0 || biome_mismatch != 0 || order_mismatch != 0 {
        return Err(report);
    }
    for [cx, cz] in [[-1, 0], [0, 0], [0, 1]] {
        let mut lines = String::new();
        for x in cx * 16..cx * 16 + 16 {
            for z in cz * 16..cz * 16 + 16 {
                for y in -64..320 {
                    let (b, m) = &results[&[x, y, z]];
                    lines.push_str(b);
                    lines.push('\t');
                    lines.push_str(m);
                    lines.push('\n');
                }
            }
        }
        std::fs::write(out.join(format!("native-materials_{cx}_{cz}.tsv")), lines)
            .map_err(|e| e.to_string())?;
    }
    Ok(report)
}
pub fn verify_normal(r: &mut crate::assets::Reference, path: &Path) -> Result<String> {
    let data = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut key = None;
    let mut normal: Option<Normal> = None;
    let mut profiles = std::collections::BTreeSet::new();
    let (mut samples, mut mismatches, mut max_error) = (0, 0, 0f32);
    for line in data.trim_start_matches('\u{feff}').lines() {
        let p = line.split('\t').collect::<Vec<_>>();
        if p.len() != 6 {
            return Err("Invalid normal noise oracle".into());
        }
        let seed = p[1].parse::<i64>().map_err(|e| e.to_string())? as u64;
        if key != Some((p[0], seed)) {
            key = Some((p[0], seed));
            normal = Some(Normal::source(r, p[0], seed)?);
            profiles.insert(p[0]);
        }
        let x = p[2].parse::<f64>().map_err(|e| e.to_string())?;
        let y = p[3].parse::<f64>().map_err(|e| e.to_string())?;
        let z = p[4].parse::<f64>().map_err(|e| e.to_string())?;
        let expected = f32::from_bits(u32::from_str_radix(p[5], 16).map_err(|e| e.to_string())?);
        let v = normal.as_ref().unwrap().get(x, y, z);
        if expected.to_bits() != v.to_bits() {
            mismatches += 1;
            if mismatches <= 3 {
                eprintln!(
                    "normal sample mismatch {} actual {} expected {}",
                    line, v, expected
                );
            }
        }
        max_error = max_error.max((v - expected).abs());
        samples += 1;
    }
    if samples != 24960 || profiles.len() != 65 || mismatches != 0 {
        return Err(format!(
            "NormalNoise oracle: profiles={}, samples={samples}, bit mismatches={mismatches}, max_error={max_error}",
            profiles.len()
        ));
    }
    Ok(format!(
        "source_profiles={}\nsamples={samples}\nbit_mismatches={mismatches}\nmax_error={max_error}\nactual_original_codec_and_named_seed=true\n",
        profiles.len()
    ))
}
pub fn verify(path: &Path) -> Result<String> {
    let data = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut seed = None;
    let mut rng = Xoroshiro::new(0);
    let mut n = Perlin::new(&mut Xoroshiro::new(0));
    let (mut random, mut samples, mut mismatch, mut max_error) = (0, 0, 0, 0f32);
    for line in data.trim_start_matches('\u{feff}').lines() {
        let p = line.split('\t').collect::<Vec<_>>();
        if p.len() != 6 {
            return Err("Invalid worldgen oracle".into());
        }
        let s = p[1].parse::<i64>().map_err(|e| e.to_string())? as u64;
        if seed != Some(s) {
            seed = Some(s);
            rng = Xoroshiro::new(s);
            n = Perlin::new(&mut Xoroshiro::new(s));
        }
        if p[0] == "rng" {
            let a = p[3].parse::<i64>().map_err(|e| e.to_string())? as u64;
            let b = p[4].parse::<u32>().map_err(|e| e.to_string())?;
            let bound = p[2].parse::<u32>().map_err(|e| e.to_string())?;
            let d = u64::from_str_radix(p[5], 16).map_err(|e| e.to_string())?;
            if rng.next_long() != a || rng.next_int(bound) != b || rng.next_double().to_bits() != d
            {
                return Err(format!("RNG oracle mismatch {line}"));
            }
            random += 1;
        } else if p[0] == "noise" {
            let x = p[2].parse::<f64>().map_err(|e| e.to_string())?;
            let y = p[3].parse::<f64>().map_err(|e| e.to_string())?;
            let z = p[4].parse::<f64>().map_err(|e| e.to_string())?;
            let expected =
                f32::from_bits(u32::from_str_radix(p[5], 16).map_err(|e| e.to_string())?);
            let v = n.get(x, y, z);
            max_error = max_error.max((v - expected).abs());
            if v.to_bits() != expected.to_bits() {
                mismatch += 1;
            }
            samples += 1;
        } else {
            return Err("Unexpected worldgen oracle kind".into());
        }
    }
    if random != 4096 || samples != 8192 || mismatch != 0 {
        return Err(format!(
            "Worldgen primitive mismatch: rng rows={random}, Perlin={samples}, bit mismatches={mismatch}, maximum error={max_error}"
        ));
    }
    Ok(format!(
        "rng_rows={random}\nrng_components={}\nperlin_float_samples={samples}\nbit_mismatches={mismatch}\nmax_error={max_error}\nsource_primitive_only=true\n",
        random * 3
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn biome_exclusive_upper_endpoint() {
        let e = BiomeClimateEntry {
            ranges: [[0, 10]; 6],
            offset: 0,
            name: "test".into(),
        };
        assert_eq!(e.fitness([9; 6]), 0);
        assert_eq!(e.fitness([10; 6]), 6);
        assert_eq!(e.fitness([-1; 6]), 6);
        assert_eq!(e.fitness([11; 6]), 24);
    }
    #[test]
    fn deterministic_primitive() {
        let mut a = Xoroshiro::new(2641);
        let mut b = Xoroshiro::new(2641);
        for _ in 0..100 {
            assert_eq!(a.next_long(), b.next_long());
        }
        let n = Perlin::new(&mut Xoroshiro::new(0));
        assert_eq!(n.get(1., 2., 3.), n.get(33554433., 2., 3.));
    }
}

/// Source pre-surface-extension terrain. Runtime reads the licensed reference JAR and
/// a local verified registry interval cache; neither the JAR nor that cache is shipped in public source.
// Original 26.4.1 fixed-seed 2D simplex for the frozen biome temperature
// modifier: LegacyRandomSource 3456 (three layers), 2345 (one layer).
struct LegacyBiomeRandom(u64);
impl LegacyBiomeRandom {
    fn new(seed: u64) -> Self {
        Self((seed ^ 0x5deece66d) & ((1 << 48) - 1))
    }
    fn bits(&mut self, n: u32) -> u32 {
        self.0 = (self.0.wrapping_mul(0x5deece66d).wrapping_add(11)) & ((1 << 48) - 1);
        (self.0 >> (48 - n)) as u32
    }
    fn int(&mut self, b: u32) -> u32 {
        if b.is_power_of_two() {
            return ((b as u64 * self.bits(31) as u64) >> 31) as u32;
        }
        loop {
            let i = self.bits(31);
            let n = i % b;
            if (i.wrapping_sub(n).wrapping_add(b - 1) as i32) >= 0 {
                return n;
            }
        }
    }
}
struct LegacySimplex([u8; 256]);
impl LegacySimplex {
    fn new(r: &mut LegacyBiomeRandom) -> Self {
        // GradientNoise consumes 3 doubles even when legacy offset scale is zero.
        for _ in 0..3 {
            r.bits(26);
            r.bits(27);
        }
        let mut p = std::array::from_fn(|i| i as u8);
        for i in 0..256 {
            let j = i + r.int((256 - i) as u32) as usize;
            p.swap(i, j);
        }
        Self(p)
    }
    fn get(&self, x: f64, z: f64) -> f32 {
        let f = (3f64.sqrt() - 1.) * 0.5;
        let g = (3. - 3f64.sqrt()) / 6.;
        let skew = (x + z) * f;
        let i = (x + skew).floor() as i32;
        let j = (z + skew).floor() as i32;
        let off = (i + j) as f64 * g;
        let x0 = x - (i as f64 - off);
        let z0 = z - (j as f64 - off);
        let (i1, j1) = if x0 > z0 { (1, 0) } else { (0, 1) };
        let p = |v: i32| self.0[(v & 255) as usize] as i32;
        let c = |i: i32, j: i32, x: f64, z: f64| -> f64 {
            const G: [[f64; 2]; 12] = [
                [1., 1.],
                [-1., 1.],
                [1., -1.],
                [-1., -1.],
                [1., 0.],
                [-1., 0.],
                [1., 0.],
                [-1., 0.],
                [0., 1.],
                [0., -1.],
                [0., 1.],
                [0., -1.],
            ];
            let t = 0.5 - x * x - z * z;
            if t < 0. {
                return 0.;
            }
            let t = t * t;
            let grad = G[(p(i + p(j)) % 12) as usize];
            t * t * (grad[0] * x + grad[1] * z)
        };
        (70. * (c(i, j, x0, z0)
            + c(i + i1, j + j1, x0 - i1 as f64 + g, z0 - j1 as f64 + g)
            + c(i + 1, j + 1, x0 - 1. + 2. * g, z0 - 1. + 2. * g))) as f32
    }
}
pub struct SourceBiomeInfoNoise(LegacySimplex);
impl SourceBiomeInfoNoise {
    pub fn new() -> Self {
        Self(LegacySimplex::new(&mut LegacyBiomeRandom::new(2345)))
    }
    pub fn get(&self, x: f64, z: f64) -> f32 {
        self.0.get(x, z)
    }
}
struct IcebergTemperature {
    layers: [LegacySimplex; 3],
    info: LegacySimplex,
}
impl IcebergTemperature {
    fn new() -> Self {
        let mut r = LegacyBiomeRandom::new(3456);
        Self {
            layers: std::array::from_fn(|_| LegacySimplex::new(&mut r)),
            info: LegacySimplex::new(&mut LegacyBiomeRandom::new(2345)),
        }
    }
    fn values(&self, x: i32, z: i32) -> [f32; 3] {
        let (x, z) = (x as f64, z as f64);
        let mut f = 0f32;
        for (i, (freq, amp)) in [(1., 0.14285715f32), (0.5, 0.2857143), (0.25, 0.5714286)]
            .into_iter()
            .enumerate()
        {
            f += amp * self.layers[i].get(x * 0.05 * freq, z * 0.05 * freq);
        }
        [
            f,
            self.info.get(x * 0.2, z * 0.2),
            self.info.get(x * 0.09, z * 0.09),
        ]
    }
    fn melt(&self, x: i32, z: i32, deep: bool) -> bool {
        if deep {
            return true;
        }
        let [a, b, c] = self.values(x, z);
        ((a * 7.) as f64 + b as f64) < 0.3 && (c as f64) < 0.8
    }
    fn verify(&self, path: &Path) -> Result<String> {
        let (mut rows, mut melts) = (0, 0);
        for line in std::fs::read_to_string(path)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let v = line.split_whitespace().collect::<Vec<_>>();
            let (x, z) = (
                v[0].parse::<i32>().map_err(|e| e.to_string())?,
                v[1].parse::<i32>().map_err(|e| e.to_string())?,
            );
            for (i, a) in self.values(x, z).iter().enumerate() {
                let b = v[i + 2].parse::<f32>().map_err(|e| e.to_string())?;
                if (a - b).abs() > 0.0000001 {
                    return Err(format!(
                        "Iceberg temperature source mismatch {line} {i}: {a}/{b}"
                    ));
                }
            }
            if self.melt(x, z, false) != (v[5] == "true")
                || self.melt(x, z, true) != (v[6] == "true")
            {
                return Err(format!("Iceberg temperature decision {line}"));
            }
            rows += 1;
            melts += usize::from(self.melt(x, z, false));
        }
        if (rows, melts) != (81, 43) {
            return Err("Iceberg temperature fixture count".into());
        }
        Ok(format!(
            "source_iceberg_temperature_points={rows}\nsource_iceberg_temperature_mismatches=0\n"
        ))
    }
}
pub struct SourceTerrain {
    seed: u64,
    reference: crate::assets::Reference,
    router: ClimateRouter,
    surface: SurfaceSystem,
    biomes: NativeBiomeResolver,
    chunks: std::collections::HashMap<(i32, i32), std::sync::Arc<Vec<NativeId>>>,
    blobs: Option<crate::ore_feature::BlobSet>,
    deep_ores: Option<crate::ore_feature::DeepSet>,
    ice_ores: Option<crate::ore_feature::IceSet>,
    remaining: Option<crate::underground::RemainingSet>,
    springs: Option<crate::springs::Springs>,
    ice_decor: Option<crate::ice_decor::IceDecor>,
    lichen_gen: Option<crate::lichen_gen::LichenGen>,
    lichen_trace: std::collections::BTreeMap<(i32, i32), (bool, u64)>,
    large_gen: Option<crate::large_dripstone::LargeGen>,
    large_trace: std::collections::BTreeMap<(i32, i32), (bool, u64)>,
    cluster_gen: Option<crate::dripstone_cluster::ClusterGen>,
    cluster_trace: std::collections::BTreeMap<(i32, i32), (bool, u64)>,
    pointed_gen: Option<crate::pointed_gen::PointedGen>,
    pointed_trace: std::collections::BTreeMap<(i32, i32), (bool, u64)>,
    freeze_gen: Option<std::sync::Arc<crate::freeze_gen::FreezeGen>>,
    freeze_trace: std::collections::BTreeMap<(i32, i32), (bool, u64)>,
    source_freeze_chunks: std::collections::HashMap<(i32, i32), bool>,
    plains_tree: Option<std::sync::Arc<crate::oak_tree::OakSpec>>,
    birch_tree: Option<std::sync::Arc<crate::birch_tree::BirchSpec>>,
    spruce_tree: Option<std::sync::Arc<crate::spruce_tree::SprucePlacedSpec>>,
    windswept_trees: bool,
    flower_forest_trees: bool,
    forest_flowers: bool,
    noise_flowers: Option<std::sync::Arc<SourceFlowerNoise>>,
    moss_gen: Option<std::sync::Arc<crate::moss_feature::MossGen>>,
    sugar_cane_gen:Option<std::sync::Arc<crate::sugar_cane::Spec>>,
    cactus_gen:bool,dry_vegetation_gen:bool,savanna_tree:Option<std::sync::Arc<crate::savanna_tree::SavannaSpec>>,
    moss_region_trace: std::collections::BTreeMap<(i32, i32), u64>,
    spruce_tree_trace: std::collections::BTreeMap<(i32, i32, usize), (bool, u64)>,
    birch_tree_trace: std::collections::BTreeMap<(i32, i32, usize), (bool, u64)>,
    plain_leaf_species: Vec<NativeId>,
    plain_tree_trace: std::collections::BTreeMap<(i32, i32), (bool, u64)>,
    plain_hives: std::collections::BTreeMap<crate::ore_feature::Pos, crate::oak_tree::HivePlan>,
    plain_leaf_requests: Vec<((i32, i32), crate::ore_feature::Pos)>,
    plain_leaf_states: std::collections::BTreeMap<crate::ore_feature::Pos, NativeId>,
    fern_gen_enabled: bool,
    tall_grass_enabled: bool,
    grass_gen: Option<std::sync::Arc<crate::grass_gen::GrassGen>>,
    grass_trace: std::collections::BTreeMap<(i32, i32, usize), (bool, u64)>,
    source_grass_chunks: std::collections::HashMap<(i32, i32), u64>,
    ice_decor_trace: std::collections::BTreeMap<(i32, i32, usize), (bool, u64)>,
    spring_ticks: Vec<(crate::ore_feature::Pos, NativeId, u32)>,
    spring_trace: std::collections::BTreeMap<(i32, i32, usize), (bool, u64)>,
    decoration_post: Vec<crate::ore_feature::Pos>,
    source_biome_masks: std::collections::HashMap<(i32, i32), u16>,
    source_full_feature_masks: std::collections::HashMap<(i32, i32), u64>,
    source_post: std::collections::HashMap<(i32, i32), Vec<[i32; 3]>>,
    order: std::collections::VecDeque<(i32, i32)>,
    pub error: Option<String>,
    iron_enabled: bool,
    copper_enabled: bool,
    ordered_enabled: bool,
    badlands_noise: Option<[Normal; 3]>,
    iceberg: Option<([Normal; 3], IcebergTemperature)>,
    caves: Option<crate::carver::CaveCarvers>,
    canyon_enabled: bool,
    post_enabled: bool,
    processed_post: std::collections::BTreeSet<(i32, i32)>,
    decorated_origins: std::collections::BTreeSet<(i32, i32)>,
    decoration_cells: std::collections::BTreeMap<
        (i32, i32),
        std::collections::BTreeMap<crate::ore_feature::Pos, NativeId>,
    >,
    iron_origins: std::collections::HashMap<
        (i32, i32),
        std::sync::Arc<Vec<(crate::ore_feature::Pos, NativeId)>>,
    >,
    iron_order: std::collections::VecDeque<(i32, i32)>,
    iron_chunks: std::collections::HashMap<(i32, i32), std::sync::Arc<Vec<NativeId>>>,
    iron_chunk_order: std::collections::VecDeque<(i32, i32)>,
    iron_trace: std::collections::BTreeMap<(i32, i32, usize), u64>,
}
impl SourceTerrain {
    pub fn open(jar: &Path, assets: Option<&Path>, table: &Path, seed: u64) -> Result<Self> {
        use sha2::{Digest, Sha256};
        let path = table.join("source-biome-parameters.tsv");
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("Missing local 26.4.1 biome cache {}: {e}", path.display()))?;
        if format!("{:x}", Sha256::digest(&bytes))
            != "7045378afdbc2858d76be2f9d2b1a0e5c543113c474079b5521aecd9a9c09eb2"
        {
            return Err("Local 26.4.1 biome cache failed SHA256 verification".into());
        }
        let mut reference = crate::assets::Reference::open(jar, assets, &[])?;
        let router = ClimateRouter::final_density(&mut reference, seed)?;
        let surface = SurfaceSystem::load(&mut reference, seed)?;
        let biomes = NativeBiomeResolver::new(&mut reference, seed, table)?;
        Ok(Self {
            seed,
            reference,
            router,
            surface,
            biomes,
            chunks: Default::default(),
            blobs: None,
            deep_ores: None,
            ice_ores: None,
            remaining: None,
            springs: None,
            ice_decor: None,
            lichen_gen: None,
            lichen_trace: Default::default(),
            large_gen: None,
            large_trace: Default::default(),
            cluster_gen: None,
            cluster_trace: Default::default(),
            pointed_gen: None,
            pointed_trace: Default::default(),
            ice_decor_trace: Default::default(),
            spring_ticks: Default::default(),
            spring_trace: Default::default(),
            decoration_post: Default::default(),
            source_biome_masks: Default::default(),
            source_full_feature_masks: Default::default(),
            freeze_gen: None,
            freeze_trace: Default::default(),
            source_freeze_chunks: Default::default(),
            plains_tree: None,
            birch_tree: None,
            spruce_tree: None,
            windswept_trees: false,
            flower_forest_trees: false,
            forest_flowers: false,
            noise_flowers: None,
            moss_gen: None,
            sugar_cane_gen:None,
            cactus_gen:false,dry_vegetation_gen:false,savanna_tree:None,
            moss_region_trace: Default::default(),
            spruce_tree_trace: Default::default(),
            birch_tree_trace: Default::default(),
            plain_leaf_species: Default::default(),
            plain_tree_trace: Default::default(),
            plain_hives: Default::default(),
            plain_leaf_requests: Default::default(),
            plain_leaf_states: Default::default(),
            fern_gen_enabled: false,
            tall_grass_enabled: false,
            grass_gen: None,
            grass_trace: Default::default(),
            source_grass_chunks: Default::default(),
            source_post: Default::default(),
            order: Default::default(),
            error: None,
            iron_enabled: false,
            copper_enabled: false,
            ordered_enabled: false,
            badlands_noise: None,
            iceberg: None,
            caves: None,
            canyon_enabled: false,
            post_enabled: false,
            processed_post: Default::default(),
            decorated_origins: Default::default(),
            decoration_cells: Default::default(),
            iron_origins: Default::default(),
            iron_order: Default::default(),
            iron_chunks: Default::default(),
            iron_chunk_order: Default::default(),
            iron_trace: Default::default(),
        })
    }
    pub fn enable_iron(mut self, enabled: bool) -> Result<Self> {
        if enabled {
            for (tag, expected) in [
                (
                    "stone_ore_replaceables",
                    vec![
                        "minecraft:stone",
                        "minecraft:granite",
                        "minecraft:diorite",
                        "minecraft:andesite",
                    ],
                ),
                ("deepslate_ore_replaceables", vec!["minecraft:deepslate"]),
            ] {
                let bytes = self
                    .reference
                    .read(&format!("data/minecraft/tags/block/{tag}.json"))?;
                let v: serde_json::Value =
                    serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
                let got = v["values"]
                    .as_array()
                    .ok_or("ore host tag missing")?
                    .iter()
                    .map(|v| v.as_str().unwrap_or(""))
                    .collect::<Vec<_>>();
                if got != expected {
                    return Err(format!("Unsupported 26.4.1 ore host tag {tag}"));
                }
            }
        }
        self.iron_enabled = enabled;
        Ok(self)
    }
    pub fn enable_copper(mut self, enabled: bool) -> Result<Self> {
        if enabled && !self.iron_enabled {
            return Err("Copper stage requires iron host validation".into());
        }
        self.copper_enabled = enabled;
        Ok(self)
    }
    pub fn enable_ordered(mut self, enabled: bool) -> Result<Self> {
        if enabled && !self.copper_enabled {
            return Err("Ordered coal stage requires the source ore profiles".into());
        }
        self.ordered_enabled = enabled;
        Ok(self)
    }
    pub fn enable_badlands(mut self, enabled: bool) -> Result<Self> {
        self.badlands_noise = if enabled {
            Some([
                Normal::source(&mut self.reference, "badlands_surface", self.seed)?,
                Normal::source(&mut self.reference, "badlands_pillar", self.seed)?,
                Normal::source(&mut self.reference, "badlands_pillar_roof", self.seed)?,
            ])
        } else {
            None
        };
        Ok(self)
    }
    pub fn enable_iceberg(mut self, enabled: bool) -> Result<Self> {
        self.iceberg = if enabled {
            Some((
                [
                    Normal::source(&mut self.reference, "iceberg_surface", self.seed)?,
                    Normal::source(&mut self.reference, "iceberg_pillar", self.seed)?,
                    Normal::source(&mut self.reference, "iceberg_pillar_roof", self.seed)?,
                ],
                IcebergTemperature::new(),
            ))
        } else {
            None
        };
        Ok(self)
    }
    pub fn enable_caves(mut self, enabled: bool) -> Result<Self> {
        if enabled {
            let names = self
                .biomes
                .entries
                .iter()
                .map(|e| e.name.strip_prefix("minecraft:").unwrap_or(&e.name))
                .collect::<std::collections::BTreeSet<_>>();
            for name in names {
                let source: serde_json::Value = serde_json::from_slice(
                    &self
                        .reference
                        .read(&format!("data/minecraft/worldgen/biome/{name}.json"))?,
                )
                .map_err(|e| e.to_string())?;
                if source["carvers"]
                    != serde_json::json!([
                        "minecraft:cave",
                        "minecraft:cave_extra_underground",
                        "minecraft:canyon"
                    ])
                {
                    return Err(format!("Unsupported Overworld carver list at {name}"));
                }
            }
            let source: serde_json::Value = serde_json::from_slice(
                &self
                    .reference
                    .read("data/minecraft/tags/block/uncarvable.json")?,
            )
            .map_err(|e| e.to_string())?;
            if source["values"] != serde_json::json!(["minecraft:bedrock"]) {
                return Err("Unsupported source uncarvable tag".into());
            }
            self.caves = Some(crate::carver::CaveCarvers::load(&mut self.reference)?);
        } else {
            self.caves = None
        }
        Ok(self)
    }
    pub fn enable_canyon(mut self, enabled: bool) -> Result<Self> {
        if enabled {
            let caves = self
                .caves
                .take()
                .ok_or("Canyon requires prior source cave profiles")?;
            self.caves = Some(caves.enable_canyon(&mut self.reference)?);
            self.canyon_enabled = true;
        }
        Ok(self)
    }
    pub fn enable_postprocessing(mut self, enabled: bool) -> Result<Self> {
        if enabled && !self.canyon_enabled {
            return Err("Source post-processing requires all source carvers".into());
        }
        self.post_enabled = enabled;
        Ok(self)
    }
    pub fn postprocessing_enabled(&self) -> bool {
        self.post_enabled
    }
    pub fn post_processed(&self, k: (i32, i32)) -> bool {
        self.processed_post.contains(&k)
    }
    pub fn mark_post_processed(&mut self, k: (i32, i32)) {
        self.processed_post.insert(k);
    }
    pub fn post_processed_count(&self) -> usize {
        self.processed_post.len()
    }
    pub fn enable_blobs(mut self, enabled: bool) -> Result<Self> {
        if enabled {
            if !self.post_enabled || !self.ordered_enabled {
                return Err("Source blobs require latest prior generator".into());
            }
            let names = self
                .biomes
                .entries
                .iter()
                .map(|b| b.name.clone())
                .collect::<std::collections::BTreeSet<_>>();
            self.blobs = Some(crate::ore_feature::BlobSet::load(
                &mut self.reference,
                names,
            )?);
        }
        Ok(self)
    }
    pub fn enable_deep_ores(mut self, enabled: bool) -> Result<Self> {
        if enabled {
            if self.blobs.is_none() {
                return Err("Deep ore requires source blob stage".into());
            }
            let names = self
                .biomes
                .entries
                .iter()
                .map(|b| b.name.clone())
                .collect::<std::collections::BTreeSet<_>>();
            self.deep_ores = Some(crate::ore_feature::DeepSet::load(
                &mut self.reference,
                names,
            )?);
        }
        Ok(self)
    }
    pub fn enable_lichen(mut self) -> Result<Self> {
        if self.ice_decor.is_none() {
            return Err("Lichen requires source v15".into());
        }
        let names = self
            .biomes
            .entries
            .iter()
            .map(|b| b.name.clone())
            .collect::<std::collections::BTreeSet<_>>();
        self.lichen_gen = Some(crate::lichen_gen::LichenGen::load(
            &mut self.reference,
            names,
        )?);
        Ok(self)
    }
    // Preserve the exact original feature activation order without nesting large by-value terrain frames.
    #[inline(never)]
    fn apply_source_version_stage(terrain:Box<Self>,stage:fn(Self)->Result<Self>)->Result<Box<Self>>{stage(*terrain).map(Box::new)}
    #[inline(never)]
    fn enable_through_version(self,version:usize)->Result<Self>{
        assert!((9..=41).contains(&version));
        let stages:[fn(Self)->Result<Self>;40]=[
            |t|t.enable_iron(true),|t|t.enable_copper(true),|t|t.enable_ordered(true),|t|t.enable_badlands(true),|t|t.enable_iceberg(true),|t|t.enable_caves(true),|t|t.enable_canyon(true),|t|t.enable_postprocessing(true),
            |t|t.enable_blobs(true),|t|t.enable_deep_ores(true),|t|t.enable_ice_ores(true),|t|t.enable_remaining(true),|t|t.enable_springs(true),|t|t.enable_ice_decor(true),
            Self::enable_lichen,Self::enable_large,Self::enable_cluster,Self::enable_pointed,Self::enable_freeze,Self::enable_grass,Self::enable_tall_grass,Self::enable_fern_gen,Self::enable_plains_trees,Self::enable_birch_trees,Self::enable_spruce_trees,Self::enable_windswept_trees,Self::enable_flower_forest_trees,Self::enable_forest_flowers,Self::enable_noise_flowers,Self::enable_moss,Self::enable_ceiling_moss,Self::enable_spore_blossom,Self::enable_standalone_vines,Self::enable_classic_vines,Self::enable_rooted_azalea,Self::enable_lush_clay,Self::enable_sugar_cane,Self::enable_cactus,Self::enable_dry_vegetation,Self::enable_savanna
        ];
        let mut terrain=Box::new(self);for stage in stages.into_iter().take(version-1){terrain=Self::apply_source_version_stage(terrain,stage)?;}Ok(*terrain)
    }
    pub fn enable_v16(self)->Result<Self>{self.enable_through_version(16)}
    pub fn enable_large(mut self) -> Result<Self> {
        if self.lichen_gen.is_none() {
            return Err("Large dripstone requires v16".into());
        }
        let names = self
            .biomes
            .entries
            .iter()
            .map(|b| b.name.clone())
            .collect::<std::collections::BTreeSet<_>>();
        self.large_gen = Some(crate::large_dripstone::LargeGen::load(
            &mut self.reference,
            names,
        )?);
        Ok(self)
    }
    pub fn enable_v17(self)->Result<Self>{self.enable_through_version(17)}
    pub fn enable_cluster(mut self) -> Result<Self> {
        if self.large_gen.is_none() {
            return Err("Cluster requires source v17".into());
        }
        let names = self
            .biomes
            .entries
            .iter()
            .map(|b| b.name.clone())
            .collect::<std::collections::BTreeSet<_>>();
        self.cluster_gen = Some(crate::dripstone_cluster::ClusterGen::load(
            &mut self.reference,
            names,
        )?);
        Ok(self)
    }
    pub fn enable_v18(self)->Result<Self>{self.enable_through_version(18)}
    pub fn enable_pointed(mut self) -> Result<Self> {
        if self.cluster_gen.is_none() {
            return Err("Pointed generation requires source v18".into());
        }
        let names = self
            .biomes
            .entries
            .iter()
            .map(|b| b.name.clone())
            .collect::<std::collections::BTreeSet<_>>();
        self.pointed_gen = Some(crate::pointed_gen::PointedGen::load(
            &mut self.reference,
            names,
        )?);
        Ok(self)
    }
    pub fn enable_v19(self)->Result<Self>{self.enable_through_version(19)}
    pub fn enable_freeze(mut self) -> Result<Self> {
        if self.pointed_gen.is_none() {
            return Err("Freeze requires source v19".into());
        }
        let names = self
            .biomes
            .entries
            .iter()
            .map(|b| b.name.clone())
            .collect::<std::collections::BTreeSet<_>>();
        self.freeze_gen = Some(std::sync::Arc::new(crate::freeze_gen::FreezeGen::load(
            &mut self.reference,
            names,
        )?));
        Ok(self)
    }
    pub fn enable_v20(self)->Result<Self>{self.enable_through_version(20)}
    pub fn enable_grass(mut self) -> Result<Self> {
        if self.freeze_gen.is_none() {
            return Err("Grass requires source v20".into());
        }
        self.grass_gen = Some(std::sync::Arc::new(crate::grass_gen::GrassGen::load(
            &mut self.reference,
        )?));
        Ok(self)
    }
    pub fn enable_v21(self)->Result<Self>{self.enable_through_version(21)}
    pub fn enable_tall_grass(mut self) -> Result<Self> {
        if self.grass_gen.is_none() {
            return Err("Tall grass requires v21".into());
        }
        self.tall_grass_enabled = true;
        Ok(self)
    }
    pub fn enable_v22(self)->Result<Self>{self.enable_through_version(22)}
    pub fn enable_fern_gen(mut self) -> Result<Self> {
        if !self.tall_grass_enabled {
            return Err("Fern generation requires v22".into());
        }
        self.biomes.enable_source_index()?;
        self.fern_gen_enabled = true;
        Ok(self)
    }
    pub fn enable_v23(self)->Result<Self>{self.enable_through_version(23)}
    pub fn enable_v15(self)->Result<Self>{self.enable_through_version(15)}
    pub fn enable_v14(self)->Result<Self>{self.enable_through_version(14)}
    pub fn enable_ice_decor(mut self, enabled: bool) -> Result<Self> {
        if enabled {
            if self.springs.is_none() {
                return Err("Ice decor requires v14".into());
            }
            let names = self
                .biomes
                .entries
                .iter()
                .map(|b| b.name.clone())
                .collect::<std::collections::BTreeSet<_>>();
            self.ice_decor = Some(crate::ice_decor::IceDecor::load(
                &mut self.reference,
                names,
            )?);
        }
        Ok(self)
    }
    pub fn enable_v13(self)->Result<Self>{self.enable_through_version(13)}
    pub fn enable_springs(mut self, enabled: bool) -> Result<Self> {
        if enabled {
            if self.remaining.is_none() {
                return Err("Springs require stage6 v13".into());
            }
            let names = self
                .biomes
                .entries
                .iter()
                .map(|b| b.name.clone())
                .collect::<std::collections::BTreeSet<_>>();
            self.springs = Some(crate::springs::Springs::load(&mut self.reference, names)?);
        }
        Ok(self)
    }
    pub fn enable_v12(self)->Result<Self>{self.enable_through_version(12)}
    pub fn enable_remaining(mut self, enabled: bool) -> Result<Self> {
        if enabled {
            if self.ice_ores.is_none() {
                return Err("All underground requires existing v12".into());
            }
            let names = self
                .biomes
                .entries
                .iter()
                .map(|b| b.name.clone())
                .collect::<std::collections::BTreeSet<_>>();
            self.remaining = Some(crate::underground::RemainingSet::load(
                &mut self.reference,
                names,
            )?);
        }
        Ok(self)
    }
    pub fn enable_v11(self)->Result<Self>{self.enable_through_version(11)}
    pub fn enable_ice_ores(mut self, enabled: bool) -> Result<Self> {
        if enabled {
            if self.deep_ores.is_none() {
                return Err("Ice cave stage requires complete ordinary ore stage".into());
            }
            let names = self
                .biomes
                .entries
                .iter()
                .map(|b| b.name.clone())
                .collect::<std::collections::BTreeSet<_>>();
            self.ice_ores = Some(crate::ore_feature::IceSet::load(
                &mut self.reference,
                names,
            )?);
        }
        Ok(self)
    }
    pub fn enable_v10(self)->Result<Self>{self.enable_through_version(10)}
    pub fn enable_v9(self)->Result<Self>{self.enable_through_version(9)}
    pub fn enable_plains_trees(mut self) -> Result<Self> {
        if !self.fern_gen_enabled {
            return Err("Plains trees require v23".into());
        }
        crate::oak_tree::OakSpec::verify_fancy(&mut self.reference)?;
        crate::oak_tree::OakSpec::verify_fallen(&mut self.reference)?;
        crate::oak_tree::OakSpec::verify_beehive(&mut self.reference)?;
        crate::oak_tree::OakSpec::verify_plains(&mut self.reference)?;
        crate::oak_tree::OakSpec::verify_plains_placed(&mut self.reference)?;
        self.plains_tree = Some(std::sync::Arc::new(crate::oak_tree::OakSpec::load(
            &mut self.reference,
        )?));
        Ok(self)
    }
    pub fn enable_v24(self)->Result<Self>{self.enable_through_version(24)}
    pub fn enable_birch_trees(mut self) -> Result<Self> {
        if self.plains_tree.is_none() {
            return Err("Birch trees require v24".into());
        }
        crate::birch_tree::BirchSpec::verify_fallen(&mut self.reference)?;
        crate::birch_tree::BirchSpec::verify_birch_selectors(&mut self.reference)?;
        crate::birch_tree::BirchSpec::verify_birch_placed(&mut self.reference)?;
        self.birch_tree = Some(std::sync::Arc::new(crate::birch_tree::BirchSpec::load(
            &mut self.reference,
        )?));
        Ok(self)
    }
    pub fn enable_v25(self)->Result<Self>{self.enable_through_version(25)}
    pub fn enable_spruce_trees(mut self) -> Result<Self> {
        if self.birch_tree.is_none() {
            return Err("Spruce trees require v25".into());
        }
        crate::spruce_tree::SprucePlacedSpec::verify_placed(&mut self.reference)?;
        self.spruce_tree = Some(std::sync::Arc::new(
            crate::spruce_tree::SprucePlacedSpec::load(&mut self.reference)?,
        ));
        Ok(self)
    }
    pub fn enable_v26(self)->Result<Self>{self.enable_through_version(26)}
    pub fn enable_windswept_trees(mut self) -> Result<Self> {
        if self.spruce_tree.is_none() {
            return Err("Windswept trees require v26".into());
        }
        crate::spruce_tree::SprucePlacedSpec::verify_windswept_placed(&mut self.reference)?;
        self.windswept_trees = true;
        Ok(self)
    }
    pub fn enable_v27(self)->Result<Self>{self.enable_through_version(27)}
    pub fn enable_flower_forest_trees(mut self) -> Result<Self> {
        if !self.windswept_trees {
            return Err("Flower forest trees require v27".into());
        }
        crate::birch_tree::BirchSpec::verify_flower_forest_placed(&mut self.reference)?;
        self.flower_forest_trees = true;
        Ok(self)
    }
    pub fn enable_v28(self)->Result<Self>{self.enable_through_version(28)}
    pub fn enable_forest_flowers(mut self) -> Result<Self> {
        if !self.flower_forest_trees {
            return Err("Forest flowers require v28".into());
        }
        crate::flower_gen::verify(&mut self.reference)?;
        self.forest_flowers = true;
        Ok(self)
    }
    pub fn enable_v29(self)->Result<Self>{self.enable_through_version(29)}
    pub fn enable_noise_flowers(mut self) -> Result<Self> {
        if !self.forest_flowers {
            return Err("Noise flowers require v29".into());
        }
        self.noise_flowers = Some(std::sync::Arc::new(crate::flower_gen::verify_noise_placed(
            &mut self.reference,
        )?));
        Ok(self)
    }
    pub fn enable_v30(self)->Result<Self>{self.enable_through_version(30)}
    pub fn enable_moss(mut self) -> Result<Self> {
        if self.noise_flowers.is_none() {
            return Err("Moss requires v30".into());
        }
        self.moss_gen = Some(std::sync::Arc::new(crate::moss_feature::MossGen::load(
            &mut self.reference,
        )?));
        Ok(self)
    }
    pub fn enable_v31(self)->Result<Self>{self.enable_through_version(31)}
    pub fn enable_ceiling_moss(mut self) -> Result<Self> {
        if self.moss_gen.is_none() {
            return Err("Ceiling moss requires v31".into());
        }
        self.moss_gen = Some(std::sync::Arc::new(
            crate::moss_feature::MossGen::load(&mut self.reference)?
                .enable_ceiling(&mut self.reference)?,
        ));
        Ok(self)
    }
    pub fn enable_v32(self)->Result<Self>{self.enable_through_version(32)}
pub fn enable_spore_blossom(mut self)->Result<Self>{if !self.moss_gen.as_ref().is_some_and(|g|g.ceiling_enabled()){return Err("Spore requires v32".into())}self.moss_gen=Some(std::sync::Arc::new(crate::moss_feature::MossGen::load(&mut self.reference)?.enable_ceiling(&mut self.reference)?.enable_spore(&mut self.reference)?));Ok(self)} pub fn enable_v33(self)->Result<Self>{self.enable_through_version(33)} pub fn enable_standalone_vines(mut self)->Result<Self>{if !self.moss_gen.as_ref().is_some_and(|g|g.spore_enabled()){return Err("Standalone vines require v33".into())}self.moss_gen=Some(std::sync::Arc::new(crate::moss_feature::MossGen::load(&mut self.reference)?.enable_ceiling(&mut self.reference)?.enable_spore(&mut self.reference)?.enable_standalone(&mut self.reference)?));Ok(self)} pub fn enable_v34(self)->Result<Self>{self.enable_through_version(34)} pub fn enable_classic_vines(mut self)->Result<Self>{if !self.moss_gen.as_ref().is_some_and(|g|g.standalone_enabled()){return Err("Classic vines require v34".into())}self.moss_gen=Some(std::sync::Arc::new(crate::moss_feature::MossGen::load(&mut self.reference)?.enable_ceiling(&mut self.reference)?.enable_spore(&mut self.reference)?.enable_standalone(&mut self.reference)?.enable_classic(&mut self.reference)?));Ok(self)} pub fn enable_v35(self)->Result<Self>{self.enable_through_version(35)} pub fn enable_rooted_azalea(mut self)->Result<Self>{if !self.moss_gen.as_ref().is_some_and(|g|g.classic_enabled()){return Err("Rooted azalea requires v35".into())}self.moss_gen=Some(std::sync::Arc::new(crate::moss_feature::MossGen::load(&mut self.reference)?.enable_ceiling(&mut self.reference)?.enable_spore(&mut self.reference)?.enable_standalone(&mut self.reference)?.enable_classic(&mut self.reference)?.enable_rooted(&mut self.reference)?));Ok(self)} pub fn enable_v36(self)->Result<Self>{self.enable_through_version(36)} pub fn enable_lush_clay(mut self)->Result<Self>{if !self.moss_gen.as_ref().is_some_and(|g|g.rooted_enabled()){return Err("Lush clay requires v36".into())}self.moss_gen=Some(std::sync::Arc::new(crate::moss_feature::MossGen::load(&mut self.reference)?.enable_ceiling(&mut self.reference)?.enable_spore(&mut self.reference)?.enable_standalone(&mut self.reference)?.enable_classic(&mut self.reference)?.enable_rooted(&mut self.reference)?.enable_clay(&mut self.reference)?));Ok(self)} pub fn enable_v37(self)->Result<Self>{self.enable_through_version(37)} pub fn enable_sugar_cane(mut self)->Result<Self>{if !self.moss_gen.as_ref().is_some_and(|m|m.clay_enabled()){return Err("Sugar cane requires v37".into())}crate::sugar_cane_feature::verify_placed(&mut self.reference)?;self.sugar_cane_gen=Some(std::sync::Arc::new(crate::sugar_cane::Spec::load(&mut self.reference)?));Ok(self)} pub fn enable_v38(self)->Result<Self>{self.enable_through_version(38)} pub fn enable_cactus(mut self)->Result<Self>{if self.sugar_cane_gen.is_none(){return Err("Cactus requires v38".into())}crate::cactus_feature::verify(&mut self.reference)?;crate::cactus::installed()?;self.cactus_gen=true;Ok(self)} pub fn enable_v39(self)->Result<Self>{self.enable_through_version(39)} pub fn enable_dry_vegetation(mut self)->Result<Self>{if !self.cactus_gen{return Err("Dry vegetation requires v39".into())}crate::dry_vegetation_feature::verify(&mut self.reference)?;crate::dry_vegetation::installed()?;self.dry_vegetation_gen=true;Ok(self)} pub fn enable_v40(self)->Result<Self>{self.enable_through_version(40)} pub fn enable_savanna(mut self)->Result<Self>{if !self.dry_vegetation_gen{return Err("Savanna source requires v40".into())}self.savanna_tree=Some(std::sync::Arc::new(crate::savanna_tree::SavannaSpec::load(&mut self.reference)?));Ok(self)} pub fn enable_v41(self)->Result<Self>{self.enable_through_version(41)} pub fn enable_latest(self)->Result<Self>{self.enable_v41()} pub const LATEST_GENERATOR: &'static str = "overworld_source_savanna_trees_v41";

    pub fn generator_marker(&self) -> &'static str {
        if self.savanna_tree.is_some(){Self::LATEST_GENERATOR}else if self.dry_vegetation_gen{"overworld_source_dry_vegetation_v40"}else if self.cactus_gen{"overworld_source_cactus_v39"}else if self.sugar_cane_gen.is_some(){"overworld_source_sugar_cane_v38"}else if self.moss_gen.as_ref().is_some_and(|g|g.clay_enabled()){"overworld_source_lush_clay_v37"}else if self.moss_gen.as_ref().is_some_and(|g|g.rooted_enabled()){"overworld_source_rooted_azalea_v36"}else if self.moss_gen.as_ref().is_some_and(|g|g.classic_enabled()){"overworld_source_classic_vines_v35"}else if self.moss_gen.as_ref().is_some_and(|g|g.standalone_enabled()){"overworld_source_standalone_vines_v34"}else if self.moss_gen.as_ref().is_some_and(|g|g.spore_enabled()){"overworld_source_spore_blossom_v33"}else if self.moss_gen.as_ref().is_some_and(|g|g.ceiling_enabled()){
            "overworld_source_ceiling_moss_v32"
        } else if self.moss_gen.is_some() {
            "overworld_source_moss_v31"
        } else if self.noise_flowers.is_some() {
            "overworld_source_noise_flowers_v30"
        } else if self.forest_flowers {
            "overworld_source_forest_flowers_v29"
        } else if self.flower_forest_trees {
            "overworld_source_flower_forest_trees_v28"
        } else if self.windswept_trees {
            "overworld_source_windswept_trees_v27"
        } else if self.spruce_tree.is_some() {
            "overworld_source_spruce_trees_v26"
        } else if self.birch_tree.is_some() {
            "overworld_source_birch_trees_v25"
        } else if self.plains_tree.is_some() {
            "overworld_source_plains_trees_v24"
        } else if self.fern_gen_enabled {
            "overworld_source_fern_v23"
        } else if self.tall_grass_enabled {
            "overworld_source_tall_grass_v22"
        } else if self.grass_gen.is_some() {
            "overworld_source_grass_v21"
        } else if self.freeze_gen.is_some() {
            "overworld_source_freeze_v20"
        } else if self.pointed_gen.is_some() {
            "overworld_source_pointed_dripstone_v19"
        } else if self.cluster_gen.is_some() {
            "overworld_source_dripstone_cluster_v18"
        } else if self.large_gen.is_some() {
            "overworld_source_large_dripstone_v17"
        } else if self.lichen_gen.is_some() {
            "overworld_source_lichen_v16"
        } else if self.ice_decor.is_some() {
            "overworld_source_ice_decor_v15"
        } else if self.springs.is_some() {
            "overworld_source_springs_v14"
        } else if self.remaining.is_some() {
            "overworld_source_all_underground_v13"
        } else if self.ice_ores.is_some() {
            "overworld_source_ice_ores_post_v12"
        } else if self.deep_ores.is_some() {
            "overworld_source_deep_ores_post_v11"
        } else if self.blobs.is_some() {
            "overworld_source_blobs_ore_post_v10"
        } else if self.post_enabled && self.ordered_enabled {
            "overworld_source_all_carvers_ore_post_v9"
        } else if self.canyon_enabled && self.ordered_enabled {
            "overworld_source_all_carvers_ore_v8"
        } else if self.caves.is_some() && self.ordered_enabled {
            "overworld_source_cave_ore_v7"
        } else if self.iceberg.is_some() && self.ordered_enabled {
            "overworld_source_surface_extensions_ore_v6"
        } else if self.badlands_noise.is_some() && self.ordered_enabled {
            "overworld_source_badlands_ore_v5"
        } else if self.ordered_enabled {
            "overworld_source_pre_extensions_ore_v4"
        } else if self.copper_enabled {
            "overworld_source_pre_extensions_ore_v3"
        } else if self.iron_enabled {
            "overworld_source_pre_extensions_iron_v2"
        } else {
            "overworld_source_pre_extensions_v1"
        }
    }
    pub fn seed(&self) -> u64 {
        self.seed
    }
    pub fn biome(&mut self, x: i32, y: i32, z: i32) -> String {
        self.biomes.get([x, y, z]).to_owned()
    }
    pub fn visual_biome(&mut self, x: i32, y: i32, z: i32) -> String {
        let last = self.biomes.source_index.as_ref().and_then(|i| i.last);
        let name = self.biomes.get([x, y, z]).to_owned();
        if let Some(index) = self.biomes.source_index.as_mut() {
            index.last = last;
        }
        name
    }
    fn generate(&mut self, cx: i32, cz: i32) -> Result<Vec<NativeId>> {
        let x0 = cx * 16;
        let z0 = cz * 16;
        let mut aq = AquiferNative::new(&mut self.reference, self.seed, x0, z0)?;
        let mut raw = vec![0u8; 16 * 16 * 384];
        let mut out: Vec<NativeId> = raw.iter().copied().map(NativeId::from).collect();
        let mut schedule = vec![false; raw.len()];
        let mut post: [Vec<[i32; 3]>; 24] = std::array::from_fn(|_| Vec::new());
        let mut tops = [-1i32; 256];
        let at = |x: usize, z: usize, y: usize| (x * 16 + z) * 384 + y;
        for x in 0..16 {
            for z in 0..16 {
                for y in 0..384 {
                    let p = [x0 + x as i32, y as i32 - 64, z0 + z as i32];
                    let density = self.router.sample(1, p[0], p[1], p[2]);
                    let (kind, mark) = aq.sample(p, density);
                    raw[at(x, z, y)] = kind;
                    schedule[at(x, z, y)] = mark;
                    if kind != 0 {
                        tops[x * 16 + z] = y as i32;
                    }
                }
            }
        }
        // ChunkTerrainBuilder.fillChunk applies eroded badlands to NoiseColumn
        // before material filling. Preserve original surface-gradient samples.
        if let Some(n) = self.badlands_noise.as_ref() {
            for x in 0..16usize {
                for z in 0..16usize {
                    let bx = x0 + x as i32;
                    let bz = z0 + z as i32;
                    let top = tops[x * 16 + z] - 64;
                    if !matches!(
                        self.biomes.get([bx, (top + 1).clamp(-64, 319), bz]),
                        "minecraft:eroded_badlands" | "eroded_badlands"
                    ) {
                        continue;
                    }
                    let (xf, zf) = (bx as f64, bz as f64);
                    let surface = (n[0].get(xf, 0., zf) as f64 * 8.25).abs();
                    let pillar = (n[1].get(xf * 0.2, 0., zf * 0.2) * 15.) as f64;
                    let v = surface.min(pillar);
                    if v <= 0. {
                        continue;
                    }
                    let roof = (n[2].get(xf * 0.75, 0., zf * 0.75) as f64 * 1.5).abs();
                    let end = ((64. + (v * v * 2.5).min((roof * 50.).ceil() + 24.)).floor() as i32)
                        .min(319);
                    if top + 1 > end {
                        continue;
                    }
                    let mut water = false;
                    for y in (-64..=end).rev() {
                        match raw[at(x, z, (y + 64) as usize)] {
                            1 => break,
                            2 => {
                                water = true;
                                break;
                            }
                            _ => {}
                        }
                    }
                    if water {
                        continue;
                    }
                    for y in (-64..=end).rev() {
                        let cell = &mut raw[at(x, z, (y + 64) as usize)];
                        if *cell != 0 {
                            break;
                        }
                        *cell = 1;
                    }
                }
            }
        }
        let mask = self
            .caves
            .as_ref()
            .map(|c| c.generate(self.seed, (cx, cz)).0);
        let mut projected = std::collections::HashMap::<String, NativeId>::new();
        let mut source_mask = 0u16;
        let mut full_feature_mask = 0u64;
        let mut freeze_in_palette = false;
        let mut grass_in_palette = 0u64;
        let mut full_feature_biomes = std::collections::HashSet::<String>::new();
        for x in 0..16usize {
            for z in 0..16usize {
                let gx = tops[(x + 1).min(15) * 16 + z] - tops[x.saturating_sub(1) * 16 + z];
                let gz = tops[x * 16 + (z + 1).min(15)] - tops[x * 16 + z.saturating_sub(1)];
                let (depth, min_surface, secondary) =
                    self.surface.context(x0 + x as i32, z0 + z as i32);
                let (mut above, mut water, mut ceiling) = (0, i32::MIN, i32::MAX);
                let mut surface_carved = false;
                for iy in (0..384).rev() {
                    let y = iy as i32 - 64;
                    let p = [x0 + x as i32, y, z0 + z as i32];
                    let idx = at(x, z, iy);
                    let kind = raw[idx];
                    let carved = mask.as_ref().is_some_and(|m| m.get(x, z, y));
                    let biome = self.biomes.get(p);
                    if let (Some(r), Some(i)) = (&self.remaining, &self.ice_ores) {
                        if !full_feature_biomes.contains(biome) {
                            full_feature_mask |=
                                r.mask(biome).ok_or("Source full-block remaining biome")?
                                    | i.mask(biome).ok_or("Source full-block ice biome")?;
                            if let Some(s) = &self.springs {
                                full_feature_mask |= s.mask(biome).ok_or("Source spring biome")?;
                            }
                            if let Some(s) = &self.ice_decor {
                                full_feature_mask |=
                                    s.mask(biome).ok_or("Source ice decor biome")?;
                            }
                            if self.lichen_gen.as_ref().is_some_and(|g| g.biome(biome)) {
                                full_feature_mask |= 1u64 << 60
                            }
                            if self.large_gen.as_ref().is_some_and(|g| g.biome(biome)) {
                                full_feature_mask |= 1u64 << 61
                            }
                            if self.cluster_gen.as_ref().is_some_and(|g| g.biome(biome)) {
                                full_feature_mask |= 1u64 << 62
                            }
                            if self.pointed_gen.as_ref().is_some_and(|g| g.biome(biome)) {
                                full_feature_mask |= 1u64 << 63
                            }
                            if let Some(g) = &self.grass_gen {
                                grass_in_palette |= g.mask(biome)
                                    & if self.savanna_tree.is_some(){(1u64<<45)-1}else if self.dry_vegetation_gen{(1u64<<43)-1}else if self.cactus_gen{(1u64<<38)-1}else if self.sugar_cane_gen.is_some(){(1u64<<36)-1}else if self.moss_gen.as_ref().is_some_and(|m|m.clay_enabled()){u32::MAX as u64}else if self.moss_gen.as_ref().is_some_and(|m|m.rooted_enabled()){2147483647}else if self.moss_gen.as_ref().is_some_and(|m|m.classic_enabled()){1073741823}else if self.moss_gen.as_ref().is_some_and(|m|m.standalone_enabled()){536870911}else if self.moss_gen.as_ref().is_some_and(|m|m.spore_enabled()){268435455}else if self.moss_gen.as_ref().is_some_and(|m| m.ceiling_enabled())
                                    {
                                        134217727
                                    } else if self.moss_gen.is_some() {
                                        67108863
                                    } else if self.noise_flowers.is_some() {
                                        16777215
                                    } else if self.forest_flowers {
                                        8388607
                                    } else if self.flower_forest_trees {
                                        4194303
                                    } else if self.windswept_trees {
                                        2097151
                                    } else if self.spruce_tree.is_some() {
                                        1048575
                                    } else if self.birch_tree.is_some() {
                                        32767
                                    } else if self.plains_tree.is_some() {
                                        8191
                                    } else if self.fern_gen_enabled {
                                        4095
                                    } else if self.tall_grass_enabled {
                                        255
                                    } else {
                                        63
                                    };
                            }
                            if self.freeze_gen.as_ref().is_some_and(|g| g.biome(biome)) {
                                freeze_in_palette = true
                            }
                            full_feature_biomes.insert(biome.to_owned());
                        }
                    }
                    if self.ordered_enabled {
                        source_mask |= crate::ore_feature::biome_ore_mask(biome)
                            .ok_or("Unknown source full-block biome feature mask")?;
                    }
                    let name = match kind {
                        0 => {
                            above = 0;
                            water = i32::MIN;
                            surface_carved &= carved;
                            "minecraft:air"
                        }
                        2 | 3 => {
                            if schedule[idx] {
                                post[iy / 16].push(p);
                            }
                            surface_carved &= carved;
                            if water == i32::MIN {
                                water = y + 1;
                            }
                            if kind == 2 {
                                "minecraft:water"
                            } else {
                                "minecraft:lava"
                            }
                        }
                        _ => {
                            if iy as i32 <= ceiling {
                                ceiling = -32512;
                                for k in (0..iy).rev() {
                                    if raw[at(x, z, k)] != 1 {
                                        ceiling = k as i32 + 1;
                                        break;
                                    }
                                }
                            }
                            above += 1;
                            let below = iy as i32 - ceiling + 1;
                            let mut ctx = SurfaceInput {
                                p,
                                biome,
                                above,
                                below,
                                water,
                                gx,
                                gz,
                                depth,
                                min_surface,
                                secondary,
                            };
                            let material = self
                                .surface
                                .apply(&self.surface.rule, &ctx)
                                .unwrap_or("minecraft:stone");
                            let (carve_kind, mark) = if carved && material != "minecraft:bedrock" {
                                aq.sample(p, 0.)
                            } else {
                                (1, false)
                            };
                            if (carve_kind == 2 || carve_kind == 3) && mark {
                                post[iy / 16].push(p);
                            }

                            if carve_kind != 1 {
                                surface_carved |= above == 1;
                                match carve_kind {
                                    0 => "minecraft:air",
                                    2 => "minecraft:water",
                                    3 => "minecraft:lava",
                                    _ => unreachable!(),
                                }
                            } else {
                                let replace = surface_carved && material == "minecraft:dirt";
                                surface_carved = false;
                                if replace {
                                    ctx.above = 1;
                                    self.surface
                                        .apply(&self.surface.rule, &ctx)
                                        .unwrap_or("minecraft:dirt")
                                } else {
                                    material
                                }
                            }
                        }
                    };
                    let id = if let Some(b) = projected.get(name) {
                        *b
                    } else {
                        let b = match name {
                            "minecraft:air" => Some(crate::world::AIR),
                            "minecraft:water" => Some(crate::world::WATER_START),
                            "minecraft:lava" => Some(crate::world::LAVA_START),
                            "minecraft:ice" => Some(crate::ice_block::BLOCK),
                            _ => crate::craft::item_id(name),
                        };
                        let b=b.filter(|&b|crate::world::block_valid(b)).ok_or_else(||format!("Source terrain material not registered: {name} at {p:?}; stopped without substituting a block"))?;
                        projected.insert(name.into(), b);
                        b
                    };
                    out[idx] = id;
                }
            }
        }
        // Original fillChunk extends frozen ocean after material-rule filling.
        if let Some((n, temp)) = self.iceberg.as_ref() {
            use crate::world::*;
            const SEA: i32 = 63;
            for x in 0..16usize {
                for z in 0..16usize {
                    let (bx, bz) = (x0 + x as i32, z0 + z as i32);
                    let ystart = tops[x * 16 + z] - 63;
                    let biome = self.biomes.get([bx, ystart.clamp(-64, 319), bz]);
                    let deep = matches!(biome, "minecraft:deep_frozen_ocean" | "deep_frozen_ocean");
                    if !deep && !matches!(biome, "minecraft:frozen_ocean" | "frozen_ocean") {
                        continue;
                    }
                    let (xf, zf) = (bx as f64, bz as f64);
                    let v = (n[0].get(xf, 0., zf) as f64 * 8.25)
                        .abs()
                        .min((n[1].get(xf * 1.28, 0., zf * 1.28) * 15.) as f64);
                    if v <= 1.8 {
                        continue;
                    }
                    let roof = (n[2].get(xf * 1.17, 0., zf * 1.17) as f64 * 1.5).abs();
                    let mut height = (v * v * 1.2).min((roof * 40.).ceil() + 14.);
                    if temp.melt(bx, bz, deep) {
                        height -= 2.;
                    }
                    if height <= 2. {
                        continue;
                    }
                    let floor = (SEA as f64 - height - 7.) as i32;
                    let top = (height + SEA as f64) as i32;
                    let mut r = rng_at(self.surface.root_random, [bx, 0, bz]);
                    let snowmax = 2 + r.next_int(4);
                    let snowline = SEA + 18 + r.next_int(10) as i32;
                    let mut snow = 0;
                    let (_, min_surface, _) = self.surface.context(bx, bz);
                    for y in (min_surface.max(-64)..=ystart.max(top + 1).min(319)).rev() {
                        let cell = &mut out[at(x, z, (y + 64) as usize)];
                        let fill = (*cell == AIR && y < top && r.next_double() > 0.01)
                            || (*cell == WATER_START
                                && y > floor
                                && y < SEA
                                && r.next_double() > 0.15);
                        if fill {
                            // Source BlockColumn.setBlock ignores carved cells but the
                            // extension still consumes its RNG and increments snow count.
                            let blocked = mask.as_ref().is_some_and(|m| m.get(x, z, y));
                            if snow <= snowmax && y > snowline {
                                if !blocked {
                                    *cell = 136;
                                }
                                snow += 1;
                            } else if !blocked {
                                *cell = PACKED_ICE;
                            }
                        }
                    }
                }
            }
        }
        if self.ordered_enabled {
            self.source_biome_masks.insert((cx, cz), source_mask);
            if self.remaining.is_some() {
                self.source_full_feature_masks
                    .insert((cx, cz), full_feature_mask);
                if self.freeze_gen.is_some() {
                    self.source_freeze_chunks
                        .insert((cx, cz), freeze_in_palette);
                }
                if self.grass_gen.is_some() {
                    self.source_grass_chunks.insert((cx, cz), grass_in_palette);
                }
            }
        }
        self.source_post
            .insert((cx, cz), post.into_iter().flatten().collect());
        Ok(out)
    }
    fn raw_chunk(&mut self, k: (i32, i32)) -> Result<std::sync::Arc<Vec<NativeId>>> {
        if let Some(c) = self.chunks.get(&k) {
            return Ok(c.clone());
        }
        if let Some(e) = &self.error {
            return Err(e.clone());
        }
        let v = match self.generate(k.0, k.1) {
            Ok(v) => std::sync::Arc::new(v),
            Err(e) => {
                self.error = Some(e.clone());
                return Err(e);
            }
        };
        self.chunks.insert(k, v.clone());
        self.order.push_back(k);
        while self.order.len() > if self.iron_enabled { 256 } else { 96 } {
            if let Some(c) = self.order.pop_front() {
                self.chunks.remove(&c);
                self.source_biome_masks.remove(&c);
                self.source_full_feature_masks.remove(&c);
                self.source_freeze_chunks.remove(&c);
                self.source_grass_chunks.remove(&c);
                self.source_post.remove(&c);
            }
        }
        Ok(v)
    }
    pub fn source_postprocessing(&mut self, k: (i32, i32)) -> Result<Vec<[i32; 3]>> {
        self.raw_chunk(k)?;
        let mut result = self
            .source_post
            .get(&k)
            .cloned()
            .ok_or("Missing source post-processing record".to_string())?;
        if self.remaining.is_some() {
            for &(x, y, z) in &self.decoration_post {
                if (x.div_euclid(16), z.div_euclid(16)) == k {
                    result.push([x, y, z]);
                }
            }
            // Original ProtoChunk stores marks per section, including duplicates;
            // original LevelChunk processes sections in ascending Y, insertion order within section.
            result.sort_by_key(|p| p[1].div_euclid(16));
        }
        Ok(result)
    }
    pub fn verify_source_post(&mut self, dir: &Path) -> Result<String> {
        let mut count = 0;
        let chunks = if dir.file_name().and_then(|n| n.to_str()) == Some("extra-post") {
            &[
                (-1, 0),
                (-12, -15),
                (-13, -15),
                (-29, 27),
                (-30, 27),
                (0, 1),
                (20, -34),
                (21, -34),
                (6, 7),
                (7, 7),
            ][..]
        } else {
            &[
                (0, 0),
                (1, 0),
                (64, 176),
                (88, 144),
                (-184, 432),
                (-5, 4),
                (7, -11),
                (-24, -17),
                (-24, -10),
                (-23, -10),
            ][..]
        };
        for &(cx, cz) in chunks {
            let state = self.raw_chunk((cx, cz))?;
            let positions = self.source_postprocessing((cx, cz))?;
            let expected = std::fs::read_to_string(dir.join(format!("post_{cx}_{cz}.tsv")))
                .map_err(|e| e.to_string())?;
            if expected.lines().count() != positions.len() {
                return Err(format!(
                    "Source post-processing length {cx},{cz}: {}/{}",
                    positions.len(),
                    expected.lines().count()
                ));
            }
            for (i, (expected, p)) in expected.lines().zip(positions).enumerate() {
                let v = expected.split_whitespace().collect::<Vec<_>>();
                let ep = [
                    v[0].parse::<i32>().unwrap(),
                    v[1].parse::<i32>().unwrap(),
                    v[2].parse::<i32>().unwrap(),
                ];
                if p != ep {
                    return Err(format!(
                        "Source post-processing order {cx},{cz} {i}: {p:?}/{ep:?}"
                    ));
                }
                let id = state[((p[0] - cx * 16) * 16 + (p[2] - cz * 16)) as usize * 384
                    + (p[1] + 64) as usize];
                let gs = crate::palette::game_state(id);
                if gs.name.strip_prefix("minecraft:").unwrap_or(&gs.name) != v[3] {
                    return Err(format!(
                        "Source post-processing material {expected} {}",
                        gs.name
                    ));
                }
                count += 1;
            }
        }
        Ok(format!(
            "source_generation_postprocessing_rows={count}\nsource_generation_postprocessing_mismatches=0\n"
        ))
    }
    // The three vanilla ordinary iron features have discard-on-air=0. They do not
    // consume random draws when a previous iron feature has already replaced a host.
    // Thus the union of independently evaluated origins is order-invariant; we do not
    // extend this rule to coal_buried or other features requiring ordered mutable hosts.
    fn iron_origin(
        &mut self,
        k: (i32, i32),
    ) -> Result<std::sync::Arc<Vec<(crate::ore_feature::Pos, NativeId)>>> {
        use crate::ore_feature::*;
        use crate::world::*;
        if self.ordered_enabled && self.decorated_origins.contains(&k) {
            return Ok(std::sync::Arc::new(Vec::new()));
        }
        if let Some(v) = self.iron_origins.get(&k) {
            return Ok(v.clone());
        }
        let blobs = self.blobs.clone();
        let deep = self.deep_ores.clone();
        let ice = self.ice_ores.clone();
        let remaining = self.remaining.clone();
        let springs = self.springs.clone();
        let ice_decor = self.ice_decor.clone();
        let lichen_gen = self.lichen_gen.clone();
        let large_gen = self.large_gen.clone();
        let cluster_gen = self.cluster_gen.clone();
        let pointed_gen = self.pointed_gen.clone();
        let freeze_gen = self.freeze_gen.clone();
        let mut freeze_mask = false;
        let grass_gen = self.grass_gen.clone();
        let plains_tree = self.plains_tree.clone();
        let birch_tree = self.birch_tree.clone();
        let spruce_tree = self.spruce_tree.clone();
        let mut grass_mask = 0u64;
        let mut mask = 0u64;
        if !self.ordered_enabled {
            for x in (k.0 - 1) * 4..(k.0 + 2) * 4 {
                for z in (k.1 - 1) * 4..(k.1 + 2) * 4 {
                    for y in -16..80 {
                        let q = self.biomes.quart([x, y, z]);
                        mask |= biome_ore_mask(&self.biomes.entries[q].name)
                            .ok_or("Unknown biome ore profile")?
                            as u64;
                    }
                }
            }
        }
        let mut raw = std::collections::HashMap::new();
        let mut heights = std::collections::HashMap::new();
        for cx in k.0 - 1..=k.0 + 1 {
            for cz in k.1 - 1..=k.1 + 1 {
                let c = self.raw_chunk((cx, cz))?;
                if remaining.is_some() {
                    // In 26.4.1, CachedChunkBiomeResolver upscales to actual block
                    // biome palettes; raw quart-only selection misses border biomes.
                    if freeze_gen.is_some() {
                        freeze_mask |= *self
                            .source_freeze_chunks
                            .get(&(cx, cz))
                            .ok_or("Missing source freeze biome palette")?;
                    }
                    if grass_gen.is_some() {
                        grass_mask |= *self
                            .source_grass_chunks
                            .get(&(cx, cz))
                            .ok_or("Missing source grass biome palette")?;
                    }
                    mask |= *self
                        .source_full_feature_masks
                        .get(&(cx, cz))
                        .ok_or("Missing source full-block feature mask")?;
                } else if let Some(b) = &blobs {
                    // Older native generator versions keep their established raw quart selection.
                    for x in cx * 4..cx * 4 + 4 {
                        for z in cz * 4..cz * 4 + 4 {
                            for y in -16..80 {
                                let q = self.biomes.quart([x, y, z]);
                                let name = &self.biomes.entries[q].name;
                                if let Some(r) = &remaining {
                                    mask |= r.mask(name).ok_or("Unknown source remaining biome")?;
                                }
                                mask |= if let Some(i) = &ice {
                                    i.mask(name).ok_or("Unknown native ice ore biome")?
                                } else if let Some(d) = &deep {
                                    d.mask(name).ok_or("Unknown native deep ore biome")? as u64
                                } else {
                                    b.mask(name).ok_or("Unknown native blob biome")? as u64
                                };
                            }
                        }
                    }
                } else if self.ordered_enabled {
                    mask |= *self
                        .source_biome_masks
                        .get(&(cx, cz))
                        .ok_or("Missing source full-block biome mask")?
                        as u64;
                }
                for x in 0..16usize {
                    for z in 0..16usize {
                        let begin = (x * 16 + z) * 384;
                        let h = c[begin..begin + 384]
                            .iter()
                            .rposition(|&b| {
                                springs.as_ref().map_or_else(
                                    || b != AIR && fluid_state(b).is_none(),
                                    |s| s.ocean_floor(b),
                                )
                            })
                            .map(|i| i as i32 - 63)
                            .unwrap_or(-64);
                        heights.insert((cx * 16 + x as i32, cz * 16 + z as i32), h);
                    }
                }
                raw.insert((cx, cz), c);
            }
        }
        let base_cell = |p: crate::ore_feature::Pos| -> NativeId {
            if !(-64..320).contains(&p.1) {
                return 0;
            }
            let Some(c) = raw.get(&(p.0.div_euclid(16), p.2.div_euclid(16))) else {
                return 255;
            };
            c[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384 + p.1 + 64) as usize]
        };
        let host = |p| match base_cell(p) {
            AIR => 0,
            STONE | 27 | 29 | 31 => 1,
            DEEPSLATE => 2,
            _ => 3,
        };
        let mut result = std::collections::BTreeMap::new();
        let mut r = DecorationRandom::new(0);
        let d = r.decoration_seed(self.seed, k.0 * 16, k.1 * 16);
        let order: &[usize] = if self.ordered_enabled {
            &[0, 1, 2, 3, 4, 6, 5]
        } else if self.copper_enabled {
            &[0, 2, 3, 4, 6, 5]
        } else {
            &[2, 3, 4]
        };
        if let Some(blobs) = &blobs {
            let mut writes = std::collections::BTreeMap::<crate::ore_feature::Pos, NativeId>::new();
            if let Some(g) = &large_gen {
                if mask & (1u64 << 61) != 0 {
                    r.feature_seed(d, 4, 2);
                    let base = |p: crate::ore_feature::Pos| {
                        self.decoration_cells
                            .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                            .and_then(|c| c.get(&p))
                            .copied()
                            .unwrap_or_else(|| base_cell(p))
                    };
                    let biome =
                        |p: crate::ore_feature::Pos| g.biome(self.biomes.get([p.0, p.1, p.2]));
                    let surface = |x: i32,
                                   z: i32,
                                   w: &std::collections::BTreeMap<
                        crate::ore_feature::Pos,
                        NativeId,
                    >| {
                        (-64..320)
                            .rev()
                            .find(|&y| {
                                w.get(&(x, y, z))
                                    .copied()
                                    .unwrap_or_else(|| base((x, y, z)))
                                    != AIR
                            })
                            .map_or(-64, |y| y + 1)
                    };
                    let placed = g.place(k, &mut r, base, biome, surface, &mut writes);
                    self.large_trace.insert(k, (placed, r.next_long()));
                }
            }
            let count = if remaining.is_some() {
                55
            } else if ice.is_some() {
                47
            } else if deep.is_some() {
                DEEP_FULL_INDICES.len()
            } else {
                FULL_ORE_INDICES.len()
            };
            for i in 0..count {
                if mask & (1u64 << i) == 0 {
                    continue;
                }
                let index = if ice.is_some() {
                    i as i32
                } else if deep.is_some() {
                    DEEP_FULL_INDICES[i]
                } else {
                    FULL_ORE_INDICES[i]
                };
                r.feature_seed(d, index, 6);
                if i >= 47 {
                    let set = remaining.as_ref().expect("Remaining feature index");
                    let base = |p: crate::ore_feature::Pos| {
                        self.decoration_cells
                            .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                            .and_then(|c| c.get(&p))
                            .copied()
                            .unwrap_or_else(|| base_cell(p))
                    };
                    let biome = |p: crate::ore_feature::Pos| {
                        set.mask(self.biomes.get([p.0, p.1, p.2]))
                            .is_some_and(|m| m & (1u64 << i) != 0)
                    };
                    set.place(
                        i,
                        k,
                        &mut r,
                        &heights,
                        base,
                        biome,
                        &mut writes,
                        &mut self.decoration_post,
                    );
                    self.iron_trace.insert((k.0, k.1, i), r.next_long());
                    continue;
                }
                let IceSpec {
                    ore,
                    normalizer,
                    mut placement,
                    chance,
                    range,
                } = if let Some(ice) = &ice {
                    ice.spec(blobs, deep.as_ref().expect("ice requires deep"), i)
                } else {
                    let (o, p, c, range) = if let Some(deep) = &deep {
                        deep.spec(blobs, i)
                    } else {
                        let (o, p, c) = blobs.spec(i);
                        (o, p, c, None)
                    };
                    IceSpec {
                        ore: o,
                        normalizer: None,
                        placement: p,
                        chance: c,
                        range,
                    }
                };
                if let Some((lo, hi)) = range {
                    placement.count = lo + r.next_int(hi - lo + 1);
                }
                if chance == 1 || r.next_float() < 1. / chance as f32 {
                    placed_ore_attempts(placement, k.0 * 16, k.1 * 16, -64, 384, &mut r, |p, r| {
                        let biome = self.biomes.get([p.0, p.1, p.2]);
                        let mask = if let Some(ice) = &ice {
                            ice.mask(biome)
                        } else if let Some(d) = &deep {
                            d.mask(biome).map(u64::from)
                        } else {
                            blobs.mask(biome).map(u64::from)
                        };
                        if mask.is_none_or(|m| m & (1u64 << i) == 0) {
                            return;
                        }
                        let stages = [normalizer, Some(ore)];
                        for (j, kind) in stages.into_iter().enumerate() {
                            let Some(kind) = kind else { continue };
                            let normalize = j == 0;
                            let ice_blob = ice.is_some() && (25..30).contains(&i);
                            let result = ore_spans(
                                kind,
                                p,
                                r,
                                (-64, 319),
                                |a, b, c, d, y| {
                                    (a..=c).any(|x| {
                                        (b..=d)
                                            .any(|z| heights.get(&(x, z)).is_some_and(|&h| h >= y))
                                    })
                                },
                                |p| {
                                    let b = writes
                                        .get(&p)
                                        .copied()
                                        .or_else(|| {
                                            self.decoration_cells
                                                .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                                                .and_then(|c| c.get(&p))
                                                .copied()
                                        })
                                        .unwrap_or_else(|| base_cell(p));
                                    match b {
                                        AIR => 0,
                                        STONE | 27 | 29 | 31 => 1,
                                        DEEPSLATE => 2,
                                        127 if i < 9 || p.1 >= 4 || ice_blob => 1,
                                        127 => 2,
                                        128 | PACKED_ICE if normalize => {
                                            if p.1 >= 4 {
                                                1
                                            } else {
                                                2
                                            }
                                        }
                                        128 | PACKED_ICE if ice_blob => 1,
                                        _ => 3,
                                    }
                                },
                                |p| {
                                    (p.0.div_euclid(16) - k.0).abs() <= 1
                                        && (p.2.div_euclid(16) - k.1).abs() <= 1
                                },
                            );
                            // Source SequenceFeature short-circuits if its first PlacedFeature failed.
                            // Preserve v12-v14 saves; correct this behavior for generator v15.
                            if normalize && result.is_empty() && ice_decor.is_some() {
                                break;
                            }
                            for (pos, name) in result {
                                let id = blob_output(name).expect("Validated source ore output");
                                writes.insert(pos, id);
                            }
                        }
                    });
                }
                self.iron_trace.insert((k.0, k.1, i), r.next_long());
            }
            if let Some(s) = &ice_decor {
                for i in 0..2 {
                    if mask & (1u64 << (58 + i)) == 0 {
                        continue;
                    }
                    r.feature_seed(d, i as i32, 7);
                    let base = |p: crate::ore_feature::Pos| {
                        self.decoration_cells
                            .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                            .and_then(|c| c.get(&p))
                            .copied()
                            .unwrap_or_else(|| base_cell(p))
                    };
                    let biome = |p: crate::ore_feature::Pos| {
                        s.mask(self.biomes.get([p.0, p.1, p.2]))
                            .is_some_and(|m| m & (1u64 << (58 + i)) != 0)
                    };
                    let placed = s.place(i, k, &mut r, base, biome, &mut writes);
                    self.ice_decor_trace
                        .insert((k.0, k.1, i), (placed, r.next_long()));
                }
            }
            let mut shared_gaussian = crate::dripstone_cluster::Normal { cached: None };
            if let Some(g) = &cluster_gen {
                if mask & (1u64 << 62) != 0 {
                    r.feature_seed(d, 8, 7);
                    let base = |p: crate::ore_feature::Pos| {
                        self.decoration_cells
                            .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                            .and_then(|c| c.get(&p))
                            .copied()
                            .unwrap_or_else(|| base_cell(p))
                    };
                    let biome =
                        |p: crate::ore_feature::Pos| g.biome(self.biomes.get([p.0, p.1, p.2]));
                    let placed =
                        g.place_shared(k, &mut r, &mut shared_gaussian, base, biome, &mut writes);
                    self.cluster_trace.insert(k, (placed, r.next_long()));
                }
            }
            if let Some(g) = &pointed_gen {
                if mask & (1u64 << 63) != 0 {
                    r.feature_seed(d, 9, 7);
                    let base = |p: crate::ore_feature::Pos| {
                        self.decoration_cells
                            .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                            .and_then(|c| c.get(&p))
                            .copied()
                            .unwrap_or_else(|| base_cell(p))
                    };
                    let biome =
                        |p: crate::ore_feature::Pos| g.biome(self.biomes.get([p.0, p.1, p.2]));
                    let placed = g.place(k, &mut r, &mut shared_gaussian, base, biome, &mut writes);
                    self.pointed_trace.insert(k, (placed, r.next_long()));
                }
            }
            if let Some(s) = &springs {
                for i in 0..3 {
                    if mask & (1u64 << (55 + i)) == 0 {
                        continue;
                    }
                    r.feature_seed(d, i as i32, 8);
                    let base = |p: crate::ore_feature::Pos| {
                        self.decoration_cells
                            .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                            .and_then(|c| c.get(&p))
                            .copied()
                            .unwrap_or_else(|| base_cell(p))
                    };
                    let biome = |p: crate::ore_feature::Pos| {
                        s.mask(self.biomes.get([p.0, p.1, p.2]))
                            .is_some_and(|m| m & (1u64 << (55 + i)) != 0)
                    };
                    let placed = s.place(
                        i,
                        k,
                        &mut r,
                        base,
                        biome,
                        &mut writes,
                        &mut self.spring_ticks,
                    );
                    self.spring_trace
                        .insert((k.0, k.1, i), (placed, r.next_long()));
                }
            }
            if let Some(g) = &lichen_gen {
                if mask & (1u64 << 60) != 0 {
                    r.feature_seed(
                        d,
                        if grass_gen.is_some() {
                            crate::grass_gen::LICHEN_INDEX
                        } else {
                            2
                        },
                        9,
                    );
                    let base = |p: crate::ore_feature::Pos| {
                        self.decoration_cells
                            .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                            .and_then(|c| c.get(&p))
                            .copied()
                            .unwrap_or_else(|| base_cell(p))
                    };
                    let biome =
                        |p: crate::ore_feature::Pos| g.biome(self.biomes.get([p.0, p.1, p.2]));
                    let ocean = |b| block_valid(b) && springs.as_ref().unwrap().ocean_floor(b);
                    let placed = g.place(
                        k,
                        &mut r,
                        base,
                        biome,
                        ocean,
                        &mut writes,
                        &mut self.decoration_post,
                    );
                    self.lichen_trace.insert(k, (placed, r.next_long()));
                }
            }
            let mut moss_region = region_random(self.seed, [k.0 * 16, 0, k.1 * 16]);
            if let Some(g) = &grass_gen {
                for &i in if self.fern_gen_enabled {
                    crate::grass_gen::FERN_ORDER.as_slice()
                } else if self.tall_grass_enabled {
                    crate::grass_gen::TALL_ORDER.as_slice()
                } else {
                    crate::grass_gen::ORDER.as_slice()
                } {
                    if let Some(savanna)=&self.savanna_tree{
                      let choose=if i==6{Some((44usize,1,true))}else if i==11{Some((43usize,12,false))}else{None};
                      if let Some((bit,index,wind))=choose{if grass_mask&(1u64<<bit)!=0{r.feature_seed(d,index,9);let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));let(placed,cells,requests)=savanna.place_source(wind,(k.0*16,k.1*16),&mut r,&base,&|b|crate::ice_placement::source_sturdy_face(b,4).expect("Original full UP tree support"),&|b|springs.as_ref().unwrap().ocean_floor(b),|p|g.biome(bit,self.biomes.get([p.0,p.1,p.2])),-64,320)?;self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));for(p,b)in requests{self.plain_leaf_requests.push((k,p));self.plain_leaf_species.push(b);}self.plain_leaf_states.extend(cells.iter().map(|(&p,&b)|(p,b)));writes.extend(cells);}}
                    }
                    if let Some(moss) = &self.moss_gen {
                        if i == 0 && moss.ceiling_enabled() && grass_mask & (1u64 << 26) != 0 {
                            let bit = 26usize;
                            r.feature_seed(d, 30, 9);
                            let base = |p: crate::ore_feature::Pos| {
                                writes
                                    .get(&p)
                                    .copied()
                                    .or_else(|| {
                                        self.decoration_cells
                                            .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                                            .and_then(|c| c.get(&p))
                                            .copied()
                                    })
                                    .unwrap_or_else(|| base_cell(p))
                            };
                            let (placed, cells) = moss.ceiling_placed(k, &mut r, &base, |p| {
                                g.biome(bit, self.biomes.get([p.0, p.1, p.2]))
                            })?;
                            self.spruce_tree_trace
                                .insert((k.0, k.1, bit), (placed, r.next_long()));
                            writes.extend(cells);
                        }
 if i==0&&moss.standalone_enabled()&&grass_mask&(1u64<<28)!=0{
 let bit=28usize;r.feature_seed(d,31,9);let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
 let(placed,cells)=crate::moss_feature::standalone_cave_vines_placed((k.0*16,k.1*16),&mut r,&base,&mut |p|g.biome(bit,self.biomes.get([p.0,p.1,p.2])))?;
 self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));writes.extend(cells);
 }
                         if i==0&&moss.clay_enabled()&&grass_mask&(1u64<<31)!=0{
 let bit=31usize;r.feature_seed(d,32,9);let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
 let(placed,cells)=moss.clay_placed(k,&mut r,&base,&mut |p|g.biome(bit,self.biomes.get([p.0,p.1,p.2])))?;
 self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));writes.extend(cells);
 }
let choice = if i == 7 {
                            Some((24usize, 17, true))
                        } else if i == 0 {
                            Some((25usize, 33, false))
                        } else {
                            None
                        };
                        if let Some((bit, index, pale)) = choice {
                            if grass_mask & (1u64 << bit) != 0 {
                                r.feature_seed(d, index, 9);
                                let base = |p: crate::ore_feature::Pos| {
                                    writes
                                        .get(&p)
                                        .copied()
                                        .or_else(|| {
                                            self.decoration_cells
                                                .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                                                .and_then(|c| c.get(&p))
                                                .copied()
                                        })
                                        .unwrap_or_else(|| base_cell(p))
                                };
                                let (placed, cells) =
                                    moss.placed(pale, k, &mut r, &mut moss_region, &base, |p| {
                                        g.biome(bit, self.biomes.get([p.0, p.1, p.2]))
                                    })?;
                                self.spruce_tree_trace
                                    .insert((k.0, k.1, bit), (placed, r.next_long()));
                                writes.extend(cells);
                            }
                        }
 if i==0&&moss.rooted_enabled()&&grass_mask&(1u64<<30)!=0{
 let bit=30usize;r.feature_seed(d,34,9);let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
 let(placed,cells,requests)=moss.rooted_placed(k,&mut r,&base,|p|g.biome(bit,self.biomes.get([p.0,p.1,p.2])))?;
 self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));for(p,b)in requests{self.plain_leaf_requests.push((k,p));self.plain_leaf_species.push(b);}self.plain_leaf_states.extend(cells.iter().map(|(&p,&b)|(p,b)));writes.extend(cells);
 }
 if i==0&&moss.spore_enabled()&&grass_mask&(1u64<<27)!=0{
 let bit=27usize;r.feature_seed(d,35,9);let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
 let(placed,cells)=moss.spore_placed(k,&mut r,&base,|p|g.biome(bit,self.biomes.get([p.0,p.1,p.2])))?;
 self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));writes.extend(cells);
 }
 if i==0&&moss.classic_enabled()&&grass_mask&(1u64<<29)!=0{
 let bit=29usize;r.feature_seed(d,36,9);let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
 let(placed,cells)=crate::moss_feature::classic_vines_placed((k.0*16,k.1*16),&mut r,&base,&mut |p|g.biome(bit,self.biomes.get([p.0,p.1,p.2])))?;
 self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));writes.extend(cells);
 }
                    }
                    if i == 7 {
                        if let Some(birch) = &birch_tree {
                            if self.forest_flowers && grass_mask & (1u64 << 22) != 0 {
                                r.feature_seed(d, 21, 9);
                                let base = |p: crate::ore_feature::Pos| {
                                    writes
                                        .get(&p)
                                        .copied()
                                        .or_else(|| {
                                            self.decoration_cells
                                                .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                                                .and_then(|c| c.get(&p))
                                                .copied()
                                        })
                                        .unwrap_or_else(|| base_cell(p))
                                };
                                let (placed, cells) = crate::flower_gen::place(
                                    (k.0 * 16, k.1 * 16),
                                    &mut r,
                                    &base,
                                    &|b| {
                                        freeze_gen
                                            .as_ref()
                                            .expect("Source motion table")
                                            .motion_blocking(b)
                                    },
                                    |p| g.biome(22, self.biomes.get([p.0, p.1, p.2])),
                                )?;
                                self.spruce_tree_trace
                                    .insert((k.0, k.1, 22), (placed, r.next_long()));
                                writes.extend(cells);
                            }
                            if self.flower_forest_trees && grass_mask & (1u64 << 21) != 0 {
                                r.feature_seed(d, 22, 9);
                                let base = |p: crate::ore_feature::Pos| {
                                    writes
                                        .get(&p)
                                        .copied()
                                        .or_else(|| {
                                            self.decoration_cells
                                                .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                                                .and_then(|c| c.get(&p))
                                                .copied()
                                        })
                                        .unwrap_or_else(|| base_cell(p))
                                };
                                let (placed, cells, hives, requests) = birch
                                    .place_flower_forest_source(
                                        plains_tree.as_ref().expect("Flower forest oak spec"),
                                        (k.0 * 16, k.1 * 16),
                                        &mut r,
                                        &base,
                                        &|b| {
                                            crate::ice_placement::source_sturdy_face(b, 4)
                                                .expect("Missing full UP flower forest support")
                                        },
                                        &|b| springs.as_ref().unwrap().ocean_floor(b),
                                        |p| g.biome(21, self.biomes.get([p.0, p.1, p.2])),
                                        -64,
                                        320,
                                    );
                                self.spruce_tree_trace
                                    .insert((k.0, k.1, 21), (placed, r.next_long()));
                                for (p, b) in requests {
                                    self.plain_leaf_requests.push((k, p));
                                    self.plain_leaf_species.push(b);
                                }
                                self.plain_leaf_states
                                    .extend(cells.iter().map(|(&p, &b)| (p, b)));
                                self.plain_hives.extend(hives);
                                writes.extend(cells);
                            }
                            if let Some(noise) = &self.noise_flowers {
                                if grass_mask & (1u64 << 23) != 0 {
                                    r.feature_seed(d, 23, 9);
                                    let base = |p: crate::ore_feature::Pos| {
                                        writes
                                            .get(&p)
                                            .copied()
                                            .or_else(|| {
                                                self.decoration_cells
                                                    .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                                                    .and_then(|c| c.get(&p))
                                                    .copied()
                                            })
                                            .unwrap_or_else(|| base_cell(p))
                                    };
                                    let (placed, cells) = crate::flower_gen::place_noise(
                                        noise,
                                        (k.0 * 16, k.1 * 16),
                                        &mut r,
                                        &base,
                                        &|b| {
                                            freeze_gen
                                                .as_ref()
                                                .expect("Source motion table")
                                                .motion_blocking(b)
                                        },
                                        |p| g.biome(23, self.biomes.get([p.0, p.1, p.2])),
                                    )?;
                                    self.spruce_tree_trace
                                        .insert((k.0, k.1, 23), (placed, r.next_long()));
                                    writes.extend(cells);
                                }
                            }
                            for (i, index, tall) in [(13usize, 26, true), (14usize, 27, false)] {
                                if grass_mask & (1u64 << i) == 0 {
                                    continue;
                                }
                                r.feature_seed(d, index, 9);
                                let base = |p: crate::ore_feature::Pos| {
                                    writes
                                        .get(&p)
                                        .copied()
                                        .or_else(|| {
                                            self.decoration_cells
                                                .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                                                .and_then(|c| c.get(&p))
                                                .copied()
                                        })
                                        .unwrap_or_else(|| base_cell(p))
                                };
                                let (placed, cells, hives, requests) = birch
                                    .place_birch_placed_trace(
                                        tall,
                                        (k.0 * 16, k.1 * 16),
                                        &mut r,
                                        &base,
                                        &|b| {
                                            crate::ice_placement::source_sturdy_face(b, 4)
                                                .expect("Missing full UP tree support")
                                        },
                                        &crate::grass_gen::supports_short_grass,
                                        &|b| springs.as_ref().unwrap().ocean_floor(b),
                                        |p| g.biome(i, self.biomes.get([p.0, p.1, p.2])),
                                        -64,
                                        320,
                                    );
                                self.birch_tree_trace
                                    .insert((k.0, k.1, i), (placed, r.next_long()));
                                for (p, b) in requests {
                                    self.plain_leaf_requests.push((k, p));
                                    self.plain_leaf_species.push(b);
                                }
                                self.plain_leaf_states.extend(
                                    cells
                                        .iter()
                                        .filter(|(_, b)| {
                                            self.birch_tree.is_some()
                                                || crate::oak_leaves::is_leaf(**b)
                                        })
                                        .map(|(&p, &b)| (p, b)),
                                );
                                self.plain_hives.extend(hives);
                                writes.extend(cells);
                            }
                        }
                    }
                    if i == 1 {
                        if let Some(spruce) = &spruce_tree {
                            for (i, index, name) in [
                                (15usize, 44, "trees_old_growth_pine_taiga"),
                                (16, 45, "trees_old_growth_spruce_taiga"),
                                (17, 46, "trees_taiga"),
                                (18, 47, "trees_grove"),
                                (20, 48, "trees_windswept_hills"),
                                (19, 49, "trees_snowy"),
                            ] {
                                if grass_mask & (1u64 << i) == 0 || i == 20 && !self.windswept_trees
                                {
                                    continue;
                                }
                                r.feature_seed(d, index, 9);
                                let base = |p: crate::ore_feature::Pos| {
                                    writes
                                        .get(&p)
                                        .copied()
                                        .or_else(|| {
                                            self.decoration_cells
                                                .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                                                .and_then(|c| c.get(&p))
                                                .copied()
                                        })
                                        .unwrap_or_else(|| base_cell(p))
                                };
                                let (placed, cells, requests) = if i == 20 {
                                    spruce.place_windswept_source(
                                        plains_tree.as_ref().expect("Windswept oak spec"),
                                        (k.0 * 16, k.1 * 16),
                                        &mut r,
                                        &base,
                                        &|b| {
                                            crate::ice_placement::source_sturdy_face(b, 4)
                                                .expect("Missing full UP source support")
                                        },
                                        &|b| springs.as_ref().unwrap().ocean_floor(b),
                                        |p| g.biome(i, self.biomes.get([p.0, p.1, p.2])),
                                        -64,
                                        320,
                                    )?
                                } else {
                                    spruce.place_source(
                                        name,
                                        (k.0 * 16, k.1 * 16),
                                        &mut r,
                                        &base,
                                        &|b| {
                                            crate::ice_placement::source_sturdy_face(b, 4)
                                                .expect("Missing full UP source spruce support")
                                        },
                                        &|b| springs.as_ref().unwrap().ocean_floor(b),
                                        |p| g.biome(i, self.biomes.get([p.0, p.1, p.2])),
                                        -64,
                                        320,
                                    )?
                                };
                                self.spruce_tree_trace
                                    .insert((k.0, k.1, i), (placed, r.next_long()));
                                for (p, b) in requests {
                                    self.plain_leaf_requests.push((k, p));
                                    self.plain_leaf_species.push(b);
                                }
                                self.plain_leaf_states
                                    .extend(cells.iter().map(|(&p, &b)| (p, b)));
                                writes.extend(cells);
                            }
                        }
                    }
                    if i == 1 && grass_mask & (1u64 << 12) != 0 {
                        if let Some(tree) = &plains_tree {
                            r.feature_seed(d, 55, 9);
                            let base = |p: crate::ore_feature::Pos| {
                                writes
                                    .get(&p)
                                    .copied()
                                    .or_else(|| {
                                        self.decoration_cells
                                            .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                                            .and_then(|c| c.get(&p))
                                            .copied()
                                    })
                                    .unwrap_or_else(|| base_cell(p))
                            };
                            let solid_top = |p| {
                                crate::decorators::source_sturdy_face(base(p), 1)
                                    .expect("Missing source tree support profile")
                            };
                            let survive = |p: crate::ore_feature::Pos| {
                                crate::grass_gen::supports_short_grass(base((p.0, p.1 - 1, p.2)))
                            };
                            let ocean = |x, z| {
                                (-64..320)
                                    .rev()
                                    .find(|&y| {
                                        springs.as_ref().unwrap().ocean_floor(base((x, y, z)))
                                    })
                                    .map_or(-64, |y| y + 1)
                            };
                            let surface = |x, z| {
                                (-64..320)
                                    .rev()
                                    .find(|&y| base((x, y, z)) != AIR)
                                    .map_or(-64, |y| y + 1)
                            };
                            let mut biome = |p: crate::ore_feature::Pos| {
                                g.biome(12, self.biomes.get([p.0, p.1, p.2]))
                            };
                            let placed = tree.place_plains_placed(
                                (k.0 * 16, k.1 * 16),
                                &mut r,
                                &base,
                                &solid_top,
                                &survive,
                                &ocean,
                                &surface,
                                &mut biome,
                                -64,
                                320,
                            );
                            self.plain_tree_trace
                                .insert(k, (placed.is_some(), r.next_long()));
                            if let Some((cells, hive)) = placed {
                                if self.birch_tree.is_some() {
                                    for (p, b) in crate::oak_tree::source_tree_edge_tick_requests(
                                        &cells, &base,
                                    ) {
                                        self.plain_leaf_requests.push((k, p));
                                        self.plain_leaf_species.push(b);
                                    }
                                } else {
                                    for p in
                                        crate::oak_tree::source_leaf_edge_requests(&cells, &base)
                                    {
                                        self.plain_leaf_requests.push((k, p));
                                        self.plain_leaf_species.push(crate::world::LEAVES);
                                    }
                                }
                                self.plain_leaf_states.extend(
                                    cells
                                        .iter()
                                        .filter(|(_, b)| {
                                            self.birch_tree.is_some()
                                                || crate::oak_leaves::is_leaf(**b)
                                        })
                                        .map(|(&p, &b)| (p, b)),
                                );
                                if let Some(h) = hive {
                                    self.plain_hives.insert(h.pos, h);
                                }
                                writes.extend(cells);
                            }
                        }
                    }
                    if i==5 && self.dry_vegetation_gen && grass_mask&(1u64<<38)!=0 {
                       let j=0usize;r.feature_seed(d,crate::dry_vegetation_feature::INDICES[j],9);
let base=|p:crate::ore_feature::Pos| writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
 let mut biome=|p:crate::ore_feature::Pos|g.biome(38+j,self.biomes.get([p.0,p.1,p.2]));
 let (placed,cells)=crate::dry_vegetation_feature::placed(j,k,&mut r,&base,&|b|freeze_gen.as_ref().unwrap().motion_blocking(b),&mut biome,crate::dry_vegetation::installed()?)?;
 self.spruce_tree_trace.insert((k.0,k.1,38+j),(placed,r.next_long()));writes.extend(cells);
                    }
                    if grass_mask & (1u64 << i) != 0 {
                        r.feature_seed(d, crate::grass_gen::INDICES[i], 9);
                        let base = |p: crate::ore_feature::Pos| {
                            self.decoration_cells
                                .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                                .and_then(|c| c.get(&p))
                                .copied()
                                .unwrap_or_else(|| base_cell(p))
                        };
                        let mut biome = |p: crate::ore_feature::Pos| {
                            g.biome(i, self.biomes.get([p.0, p.1, p.2]))
                        };
                        let placed = if matches!(i, 6 | 7 | 10) {
                            g.place_tall(
                                i,
                                k,
                                &mut r,
                                &base,
                                &mut biome,
                                &|b| freeze_gen.as_ref().unwrap().motion_blocking(b),
                                &mut writes,
                            )?
                        } else {
                            g.place(i, k, &mut r, &base, &mut biome, &mut writes)
                        };
                        self.grass_trace
                            .insert((k.0, k.1, i), (placed, r.next_long()));
                    }
                }
            }
            if self.dry_vegetation_gen {if let Some(g)=&grass_gen{
                for j in [4usize,1,3,2]{if grass_mask&(1u64<<(38+j))==0{continue}r.feature_seed(d,crate::dry_vegetation_feature::INDICES[j],9);
let base=|p:crate::ore_feature::Pos| writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
 let mut biome=|p:crate::ore_feature::Pos|g.biome(38+j,self.biomes.get([p.0,p.1,p.2]));
 let (placed,cells)=crate::dry_vegetation_feature::placed(j,k,&mut r,&base,&|b|freeze_gen.as_ref().unwrap().motion_blocking(b),&mut biome,crate::dry_vegetation::installed()?)?;
 self.spruce_tree_trace.insert((k.0,k.1,38+j),(placed,r.next_long()));writes.extend(cells);
                }
            }}
            if let (Some(spec),Some(g),Some(profile))=(&self.sugar_cane_gen,&grass_gen,&freeze_gen){
                for i in [2usize,1,3]{if grass_mask&(1u64<<(32+i))==0{continue}
                  r.feature_seed(d,crate::sugar_cane_feature::PLACED_INDEX[i],9);
                  let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
                  let mut biome=|p:crate::ore_feature::Pos|g.biome(32+i,self.biomes.get([p.0,p.1,p.2]));
                  let (placed,cells)=crate::sugar_cane_feature::placed(i,k,&mut r,&base,&|b|profile.motion_blocking(b),&mut biome,spec)?;
                  self.spruce_tree_trace.insert((k.0,k.1,32+i),(placed,r.next_long()));writes.extend(cells);
                }
            }
            // Original stage9 ordering: swamp/desert/badlands sugar indices78/79/81, cactus86/87, then ordinary sugar91.
            if self.cactus_gen {if let (Some(g),Some(profile))=(&grass_gen,&freeze_gen){
                for i in [2usize,1]{let bit=35+i;if grass_mask&(1u64<<bit)==0{continue}
                  r.feature_seed(d,crate::cactus_feature::STAGE9[i],9);
                  let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
                  let mut biome=|p:crate::ore_feature::Pos|g.biome(bit,self.biomes.get([p.0,p.1,p.2]));
                  let (placed,cells)=crate::cactus_feature::placed(i,k,&mut r,&base,&|v|profile.motion_blocking(v),&mut biome,crate::cactus::installed()?)?;
                  self.spruce_tree_trace.insert((k.0,k.1,bit),(placed,r.next_long()));writes.extend(cells);
                }
            }}
            if let (Some(spec),Some(g),Some(profile))=(&self.sugar_cane_gen,&grass_gen,&freeze_gen){
                for i in [0usize]{if grass_mask&(1u64<<(32+i))==0{continue}
                  r.feature_seed(d,crate::sugar_cane_feature::PLACED_INDEX[i],9);
                  let base=|p:crate::ore_feature::Pos|writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
                  let mut biome=|p:crate::ore_feature::Pos|g.biome(32+i,self.biomes.get([p.0,p.1,p.2]));
                  let (placed,cells)=crate::sugar_cane_feature::placed(i,k,&mut r,&base,&|b|profile.motion_blocking(b),&mut biome,spec)?;
                  self.spruce_tree_trace.insert((k.0,k.1,32+i),(placed,r.next_long()));writes.extend(cells);
                }
            }
            if self.moss_gen.is_some() {
                self.moss_region_trace.insert(k, moss_region.next_long());
            }
            if let Some(g) = &freeze_gen {
                if freeze_mask {
                    r.feature_seed(d, 0, 10);
                    let base = |p: crate::ore_feature::Pos| {
                        self.decoration_cells
                            .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                            .and_then(|c| c.get(&p))
                            .copied()
                            .unwrap_or_else(|| base_cell(p))
                    };
                    let biome =
                        |p: crate::ore_feature::Pos| self.biomes.get([p.0, p.1, p.2]).to_owned();
                    let placed = g.place(k, base, biome, &mut writes)?;
                    self.freeze_trace.insert(k, (placed, r.next_long()));
                }
            }
            let v = std::sync::Arc::new(writes.into_iter().collect::<Vec<_>>());
            for &(p, b) in v.iter() {
                let previous = self
                    .decoration_cells
                    .entry((p.0.div_euclid(16), p.2.div_euclid(16)))
                    .or_default()
                    .insert(p, b);
                if self.birch_tree.is_some()
                    && (self.plain_leaf_states.contains_key(&p)
                        || previous.is_some_and(crate::oak_leaves::is_leaf)
                        || crate::oak_leaves::is_leaf(b))
                {
                    self.plain_leaf_states.insert(p, b);
                }
            }
            self.decorated_origins.insert(k);
            return Ok(v);
        }
        for (trace, &i) in order.iter().enumerate() {
            if mask & (1 << i) == 0 {
                continue;
            }
            r.feature_seed(d, FEATURE_INDICES[i], 6);
            placed_ore_attempts(PLACED[i], k.0 * 16, k.1 * 16, -64, 384, &mut r, |p, r| {
                if biome_ore_mask(self.biomes.get([p.0, p.1, p.2]))
                    .is_none_or(|m| m & (1 << i) == 0)
                {
                    return;
                }
                for (pos, name) in ore_spans(
                    ORES[PLACED[i].feature],
                    p,
                    r,
                    (-64, 319),
                    |a, b, c, d, y| {
                        (a..=c)
                            .any(|x| (b..=d).any(|z| heights.get(&(x, z)).is_some_and(|&h| h >= y)))
                    },
                    |p| {
                        if self.ordered_enabled
                            && (result.contains_key(&p)
                                || self
                                    .decoration_cells
                                    .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                                    .is_some_and(|c| c.contains_key(&p)))
                        {
                            3
                        } else {
                            host(p)
                        }
                    },
                    |p| {
                        (p.0.div_euclid(16) - k.0).abs() <= 1
                            && (p.2.div_euclid(16) - k.1).abs() <= 1
                    },
                ) {
                    result.entry(pos).or_insert(name);
                }
            });
            self.iron_trace.insert((k.0, k.1, trace), r.next_long());
        }
        let v: std::sync::Arc<Vec<(crate::ore_feature::Pos, NativeId)>> = std::sync::Arc::new(
            result
                .into_iter()
                .map(|(p, n)| {
                    (
                        p,
                        match n {
                            "iron_ore" => IRON_ORE,
                            "deepslate_iron_ore" => DEEPSLATE_IRON_ORE,
                            "copper_ore" => COPPER_ORE,
                            "deepslate_copper_ore" => DEEPSLATE_COPPER_ORE,
                            "coal_ore" => COAL_ORE,
                            "deepslate_coal_ore" => DEEPSLATE_COAL_ORE,
                            _ => unreachable!(),
                        },
                    )
                })
                .collect(),
        );
        if self.ordered_enabled {
            for &(pos, b) in v.iter() {
                self.decoration_cells
                    .entry((pos.0.div_euclid(16), pos.2.div_euclid(16)))
                    .or_default()
                    .entry(pos)
                    .or_insert(b);
            }
            self.decorated_origins.insert(k);
        }
        self.iron_origins.insert(k, v.clone());
        self.iron_order.push_back(k);
        while self.iron_order.len() > 256 {
            if let Some(old) = self.iron_order.pop_front() {
                self.iron_origins.remove(&old);
                self.iron_trace.retain(|&(x, z, _), _| (x, z) != old);
            }
        }
        Ok(v)
    }
    pub fn chunk(&mut self, k: (i32, i32)) -> Result<std::sync::Arc<Vec<NativeId>>> {
        if let Some(e) = &self.error {
            return Err(e.clone());
        }
        self.chunk_inner(k).map_err(|e| {
            self.error = Some(e.clone());
            e
        })
    }
    fn chunk_inner(&mut self, k: (i32, i32)) -> Result<std::sync::Arc<Vec<NativeId>>> {
        use crate::world::*;
        if !self.iron_enabled {
            return self.raw_chunk(k);
        }
        if let Some(c) = self.iron_chunks.get(&k) {
            return Ok(c.clone());
        }
        let mut c = (*self.raw_chunk(k)?).clone();
        if self.ordered_enabled {
            for x in k.0 - 1..=k.0 + 1 {
                for z in k.1 - 1..=k.1 + 1 {
                    self.iron_origin((x, z))?;
                }
            }
            if let Some(writes) = self.decoration_cells.get(&k) {
                for (&p, &b) in writes {
                    c[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384 + p.1 + 64) as usize] =
                        b;
                }
            }
        } else {
            for x in k.0 - 1..=k.0 + 1 {
                for z in k.1 - 1..=k.1 + 1 {
                    for &(p, b) in self.iron_origin((x, z))?.iter() {
                        if (p.0.div_euclid(16), p.2.div_euclid(16)) == k {
                            let at = ((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                                + p.1
                                + 64) as usize;
                            // No discard-on-air in these profiles: earliest origin/feature owns
                            // a shared host. Later attempts consume the same RNG without replacing.
                            if matches!(c[at], STONE | DEEPSLATE | 27 | 29 | 31) {
                                c[at] = b;
                            }
                        }
                    }
                }
            }
        }
        let v = std::sync::Arc::new(c);
        self.iron_chunks.insert(k, v.clone());
        self.iron_chunk_order.push_back(k);
        while self.iron_chunk_order.len() > 96 {
            if let Some(old) = self.iron_chunk_order.pop_front() {
                self.iron_chunks.remove(&old);
            }
        }
        Ok(v)
    }
    pub fn source_spring_ticks(
        &self,
        k: (i32, i32),
    ) -> Vec<(crate::ore_feature::Pos, NativeId, u32)> {
        self.spring_ticks
            .iter()
            .copied()
            .filter(|(p, _, _)| (p.0.div_euclid(16), p.2.div_euclid(16)) == k)
            .collect()
    }
    pub fn recorded_decoration_cell(&self, p: crate::ore_feature::Pos) -> Option<NativeId> {
        self.decoration_cells
            .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
            .and_then(|c| c.get(&p))
            .copied()
    }
    pub fn drain_tree_runtime(
        &mut self,
    ) -> (
        Vec<(crate::ore_feature::Pos, NativeId)>,
        std::collections::BTreeMap<crate::ore_feature::Pos, NativeId>,
        std::collections::BTreeMap<crate::ore_feature::Pos, crate::oak_tree::HivePlan>,
    ) {
        (
            std::mem::take(&mut self.plain_leaf_requests)
                .into_iter()
                .zip(std::mem::take(&mut self.plain_leaf_species))
                .map(|((_, p), b)| (p, b))
                .collect(),
            std::mem::take(&mut self.plain_leaf_states),
            std::mem::take(&mut self.plain_hives),
        )
    }
    pub fn encode_decoration(&self) -> String {
        if !self.ordered_enabled {
            return String::new();
        }
        let mut s = format!("source_origins {}\n", self.decorated_origins.len());
        for &(x, z) in &self.decorated_origins {
            s += &format!("source_origin {x} {z}\n");
        }
        let n: usize = self.decoration_cells.values().map(|c| c.len()).sum();
        s += &format!("source_ores {n}\n");
        for c in self.decoration_cells.values() {
            for (&(x, y, z), &b) in c {
                s += &format!("source_ore {x} {y} {z} {b}\n");
            }
        }
        if self.remaining.is_some() {
            s += &format!("source_decoration_post {}\n", self.decoration_post.len());
            for &(x, y, z) in &self.decoration_post {
                s += &format!("source_disk_post {x} {y} {z}\n");
            }
        }
        if self.springs.is_some() {
            s += &format!("source_spring_ticks {}\n", self.spring_ticks.len());
            for &(p, b, d) in &self.spring_ticks {
                s += &format!("source_spring {} {} {} {} {}\n", p.0, p.1, p.2, b, d);
            }
        }
        if self.post_enabled {
            s += &format!("source_postprocessed {}\n", self.processed_post.len());
            for &(x, z) in &self.processed_post {
                s += &format!("source_postchunk {x} {z}\n");
            }
        }
        if self.plains_tree.is_some() {
            s += &format!(
                "source_tree_leaf_requests {}\n",
                self.plain_leaf_requests.len()
            );
            assert_eq!(
                self.plain_leaf_requests.len(),
                self.plain_leaf_species.len()
            );
            for (&((cx, cz), (x, y, z)), &b) in self
                .plain_leaf_requests
                .iter()
                .zip(&self.plain_leaf_species)
            {
                if b == crate::world::LEAVES {
                    s += &format!("source_tree_leaf_request {cx} {cz} {x} {y} {z}\n");
                } else {
                    s += &format!("source_tree_leaf_request {cx} {cz} {x} {y} {z} {b}\n");
                }
            }
            s += &format!("source_tree_leaf_states {}\n", self.plain_leaf_states.len());
            for (&(x, y, z), &b) in &self.plain_leaf_states {
                s += &format!("source_tree_leaf_state {x} {y} {z} {b}\n");
            }
            let mut store = crate::hive::Store::default();
            for plan in self.plain_hives.values() {
                assert!(store.insert(plan));
            }
            s += &store.encode();
        }
        s
    }
    pub fn decode_decoration(&mut self, it: &mut std::str::Lines<'_>) -> Result<()> {
        use crate::world::*;
        if !self.ordered_enabled {
            return Ok(());
        }
        let parse_count = |row: Option<&str>, prefix: &str, max: usize| -> Result<usize> {
            let n = row
                .and_then(|r| r.strip_prefix(prefix))
                .and_then(|n| n.parse::<usize>().ok())
                .filter(|&n| n <= max)
                .ok_or("Invalid source decoration count")?;
            Ok(n)
        };
        let n = parse_count(it.next(), "source_origins ", 1_000_000)?;
        let coord = |s: &str| {
            s.parse::<i32>()
                .ok()
                .filter(|n| n.unsigned_abs() <= 30_000_000)
        };
        for _ in 0..n {
            let v = it
                .next()
                .ok_or("Missing source origin")?
                .split_whitespace()
                .collect::<Vec<_>>();
            if v.len() != 3 || v[0] != "source_origin" {
                return Err("Invalid source origin".into());
            }
            let k = (
                coord(v[1]).ok_or("Source origin X")?,
                coord(v[2]).ok_or("Source origin Z")?,
            );
            if k.0.unsigned_abs() > 1_875_001
                || k.1.unsigned_abs() > 1_875_001
                || !self.decorated_origins.insert(k)
            {
                return Err("Invalid or duplicate source origin".into());
            }
        }
        let n = parse_count(it.next(), "source_ores ", 5_000_000)?;
        for _ in 0..n {
            let v = it
                .next()
                .ok_or("Missing source ore")?
                .split_whitespace()
                .collect::<Vec<_>>();
            if v.len() != 5 || v[0] != "source_ore" {
                return Err("Invalid source ore".into());
            }
            let pos = (
                coord(v[1]).ok_or("Source ore X")?,
                v[2].parse::<i32>()
                    .ok()
                    .filter(|y| (-64..320).contains(y))
                    .ok_or("Source ore Y")?,
                coord(v[3]).ok_or("Source ore Z")?,
            );
            let b = v[4]
                .parse::<NativeId>()
                .ok()
                .filter(|b| {
                    matches!(
                        *b,
                        IRON_ORE
                            | DEEPSLATE_IRON_ORE
                            | COPPER_ORE
                            | DEEPSLATE_COPPER_ORE
                            | COAL_ORE
                            | DEEPSLATE_COAL_ORE
                    ) || self.blobs.is_some() && matches!(*b, DIRT | GRAVEL | 27 | 29 | 31 | 127)
                        || self.deep_ores.is_some() && (GOLD_ORE..=DEEPSLATE_LAPIS_ORE).contains(b)
                        || self.ice_ores.is_some() && matches!(*b, STONE | DEEPSLATE)
                        || self.remaining.is_some()
                            && matches!(
                                *b,
                                CLAY | MAGMA_BLOCK
                                    | EMERALD_ORE
                                    | DEEPSLATE_EMERALD_ORE
                                    | GRASS
                                    | SAND
                                    | 33
                            )
                        || self.springs.is_some() && matches!(*b, WATER_START | LAVA_START)
                        || self.ice_decor.is_some() && ice_decor_state(*b)
                        || self.lichen_gen.is_some() && crate::lichen::is_lichen(*b)
                        || self.large_gen.is_some() && *b == crate::dripstone::BLOCK
                        || self.cluster_gen.is_some() && crate::pointed::profile(*b).is_some()
                        || self.freeze_gen.is_some()
                            && (*b == crate::ice_block::BLOCK || crate::snowy::STATES.contains(b))
                        || self.grass_gen.is_some() && *b == SHORT_GRASS
                        || self.tall_grass_enabled && crate::tall_grass::is_tall(*b)
                        || self.fern_gen_enabled && crate::fern::is_fern(*b)
                        || self.plains_tree.is_some()
                            && (matches!(*b, LOG | LOG_X | LOG_Z)
                                || crate::oak_leaves::species(*b) == Some(LEAVES)
                                || crate::decorators::is_decorator(*b)
                                || crate::hive::profile(*b).is_some())
                        || self.birch_tree.is_some()
                            && (crate::birch_tree::log(*b)
                                || crate::birch_tree::leaf_profile(*b).is_some())
                        || self.spruce_tree.is_some()
                            && (*b == AIR
                                || crate::spruce_tree::log(*b)
                                || crate::spruce_tree::leaf_profile(*b).is_some()
                                || Some(*b) == terrain_id("podzol"))
                        || self.forest_flowers
                            && matches!(
                                *b,
                                crate::forest_flower::LILAC_UP
                                    | crate::forest_flower::LILAC_LOW
                                    | crate::forest_flower::ROSE_UP
                                    | crate::forest_flower::ROSE_LOW
                                    | crate::forest_flower::PEONY_UP
                                    | crate::forest_flower::PEONY_LOW
                                    | crate::forest_flower::LILY
                            )
                        || self.noise_flowers.is_some()
                            && (matches!(*b, crate::world::DANDELION | crate::oak_sapling::POPPY)
                                || crate::forest_flower::is_flower(*b)
                                    && !crate::forest_flower::is_tall(*b))
                        || self.moss_gen.is_some()
                            && (crate::moss::is_moss(*b)
                                || crate::moss_veg::is_vegetation(*b)
                                || crate::pale_carpet::decode(*b).is_some())
                        || self.moss_gen.as_ref().is_some_and(|m| m.ceiling_enabled())
                            && crate::cave_vines::decode(*b).is_some()
                        ||self.moss_gen.as_ref().is_some_and(|m|m.spore_enabled())&&*b==crate::spore_blossom::BLOCK||self.moss_gen.as_ref().is_some_and(|m|m.rooted_enabled())&&(matches!(*b,crate::hanging_roots::DIRT|crate::hanging_roots::WET|crate::hanging_roots::DRY)||crate::azalea_leaf::species(*b).is_some())||self.moss_gen.as_ref().is_some_and(|m|m.clay_enabled())&&crate::dripleaf_runtime::is(*b)||self.sugar_cane_gen.is_some()&&crate::sugar_cane::is(*b)||self.cactus_gen&&crate::cactus::is(*b)||self.dry_vegetation_gen&&crate::dry_vegetation::is(*b)||self.savanna_tree.is_some()&&crate::acacia_tree::is_playable(*b)
                })
                .ok_or_else(|| {
                    format!(
                        "Source generated state {} at {pos:?} is not valid for {}",
                        v[4],
                        self.generator_marker()
                    )
                })?;
            let k = (pos.0.div_euclid(16), pos.2.div_euclid(16));
            if !(k.0 - 1..=k.0 + 1)
                .any(|x| (k.1 - 1..=k.1 + 1).any(|z| self.decorated_origins.contains(&(x, z))))
                || self
                    .decoration_cells
                    .entry(k)
                    .or_default()
                    .insert(pos, b)
                    .is_some()
            {
                return Err("Unowned or duplicate generated ore".into());
            }
        }
        if self.remaining.is_some() {
            let n = parse_count(it.next(), "source_decoration_post ", 5_000_000)?;
            for _ in 0..n {
                let v = it
                    .next()
                    .ok_or("Missing disk post")?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if v.len() != 4 || v[0] != "source_disk_post" {
                    return Err("Invalid disk post".into());
                }
                let p = (
                    coord(v[1]).ok_or("disk post x")?,
                    v[2].parse::<i32>()
                        .ok()
                        .filter(|y| (-64..320).contains(y))
                        .ok_or("disk post y")?,
                    coord(v[3]).ok_or("disk post z")?,
                );
                self.decoration_post.push(p);
            }
        }
        if self.springs.is_some() {
            let n = parse_count(it.next(), "source_spring_ticks ", 5_000_000)?;
            for _ in 0..n {
                let v = it
                    .next()
                    .ok_or("Missing spring tick")?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if v.len() != 6 || v[0] != "source_spring" {
                    return Err("Invalid spring tick".into());
                }
                let p = (
                    coord(v[1]).ok_or("Spring x")?,
                    v[2].parse::<i32>()
                        .ok()
                        .filter(|y| (-64..320).contains(y))
                        .ok_or("Spring y")?,
                    coord(v[3]).ok_or("Spring z")?,
                );
                let b = v[4]
                    .parse::<NativeId>()
                    .ok()
                    .filter(|b| matches!(*b, WATER_START | LAVA_START))
                    .ok_or("Spring fluid")?;
                let d = v[5]
                    .parse::<u32>()
                    .ok()
                    .filter(|d| *d == 0)
                    .ok_or("Spring delay")?;
                if !self
                    .decorated_origins
                    .contains(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                {
                    return Err("Unowned spring tick".into());
                }
                // A later decoration can replace a block; retain its original schedule call.
                self.spring_ticks.push((p, b, d));
            }
        }
        if self.post_enabled {
            let n = parse_count(it.next(), "source_postprocessed ", 1_000_000)?;
            for _ in 0..n {
                let v = it
                    .next()
                    .ok_or("Missing source processed chunk")?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if v.len() != 3 || v[0] != "source_postchunk" {
                    return Err("Invalid source post-processed chunk".into());
                }
                let k = (
                    coord(v[1]).ok_or("Source post x")?,
                    coord(v[2]).ok_or("Source post z")?,
                );
                if k.0.unsigned_abs() > 1_875_001
                    || k.1.unsigned_abs() > 1_875_001
                    || !self.processed_post.insert(k)
                {
                    return Err("Invalid source post chunk coordinate or duplicate".into());
                }
            }
        }
        if self.plains_tree.is_some() {
            for _ in 0..parse_count(it.next(), "source_tree_leaf_requests ", 5_000_000)? {
                let v = it
                    .next()
                    .ok_or("Missing leaf request")?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if !(v.len() == 6 || self.birch_tree.is_some() && v.len() == 7)
                    || v[0] != "source_tree_leaf_request"
                {
                    return Err("Invalid source tree leaf request".into());
                }
                let k = (
                    coord(v[1]).ok_or("Leaf origin x")?,
                    coord(v[2]).ok_or("Leaf origin z")?,
                );
                let p = (
                    coord(v[3]).ok_or("Leaf request x")?,
                    v[4].parse::<i32>()
                        .ok()
                        .filter(|y| (-64..320).contains(y))
                        .ok_or("Leaf request y")?,
                    coord(v[5]).ok_or("Leaf request z")?,
                );
                if !self.decorated_origins.contains(&k)
                    || (p.0.div_euclid(16) - k.0).abs() > 1
                    || (p.2.div_euclid(16) - k.1).abs() > 1
                {
                    return Err("Unowned leaf request".into());
                }
                self.plain_leaf_requests.push((k, p));
                let b = if v.len() == 7 {
                    v[6].parse::<NativeId>()
                        .ok()
                        .filter(|b| {
                            *b == crate::birch_tree::LEAF_END
                                || self.spruce_tree.is_some()
                                    && matches!(
                                        *b,
                                        crate::spruce_tree::LEAF_END
                                            | crate::farmland_neighbor::KIND
                                    )
                                || self.moss_gen.as_ref().is_some_and(|g|g.rooted_enabled())&&matches!(*b,crate::azalea_leaf::END|crate::azalea_leaf::FLOWER_END)
                                || crate::falling::gravity_block(*b)
                        })
                        .ok_or("Invalid source tree block tick type")?
                } else {
                    crate::world::LEAVES
                };
                self.plain_leaf_species.push(b);
            }
            for _ in 0..parse_count(it.next(), "source_tree_leaf_states ", 5_000_000)? {
                let v = it
                    .next()
                    .ok_or("Missing leaf state")?
                    .split_whitespace()
                    .collect::<Vec<_>>();
                if v.len() != 5 || v[0] != "source_tree_leaf_state" {
                    return Err("Invalid source tree leaf state".into());
                }
                let p = (
                    coord(v[1]).ok_or("Leaf state x")?,
                    v[2].parse::<i32>()
                        .ok()
                        .filter(|y| (-64..320).contains(y))
                        .ok_or("Leaf state y")?,
                    coord(v[3]).ok_or("Leaf state z")?,
                );
                let b = v[4]
                    .parse::<NativeId>()
                    .ok()
                    .filter(|b| {
                        (self.savanna_tree.is_some()||!crate::acacia_tree::is_playable(*b)) && (crate::oak_leaves::is_leaf(*b)
                            || self.birch_tree.is_some() && crate::world::block_valid(*b))
                    })
                    .ok_or("Invalid generated tree state ID")?;
                if self
                    .decoration_cells
                    .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                    .and_then(|c| c.get(&p))
                    != Some(&b)
                    || self.plain_leaf_states.insert(p, b).is_some()
                {
                    return Err("Unowned/duplicate leaf state".into());
                }
            }
            let mut store = crate::hive::Store::default();
            for _ in 0..parse_count(it.next(), "generated_hives ", 100000)? {
                store
                    .parse_row(it.next().ok_or("Missing pending source hive")?, -64, 320)
                    .ok_or("Invalid pending hive")?;
            }
            for (p, h) in store.nests {
                if self
                    .decoration_cells
                    .get(&(p.0.div_euclid(16), p.2.div_euclid(16)))
                    .and_then(|c| c.get(&p))
                    != Some(&crate::hive::NEST_SOUTH_EMPTY)
                {
                    return Err("Unowned pending hive".into());
                }
                self.plain_hives.insert(
                    p,
                    crate::oak_tree::HivePlan {
                        pos: p,
                        occupied_ticks: h
                            .occupants
                            .into_iter()
                            .map(|o| (o.ticks_in_hive, o.min_ticks_in_hive))
                            .collect(),
                    },
                );
            }
        }
        Ok(())
    }
    pub fn verify_iron(&mut self, path: &Path) -> Result<String> {
        self.verify_ore_area(path, (0, 0), true)
    }
    pub fn verify_ore_area(
        &mut self,
        path: &Path,
        origin: (i32, i32),
        reverse: bool,
    ) -> Result<String> {
        use crate::world::*;
        let mut expected = std::collections::BTreeMap::new();
        let mut traces = std::collections::BTreeMap::new();
        for l in std::fs::read_to_string(path)
            .map_err(|e| e.to_string())?
            .lines()
        {
            let v = l.split_whitespace().collect::<Vec<_>>();
            if v[0] == "B" {
                expected.insert(
                    (
                        v[1].parse::<i32>().unwrap(),
                        v[2].parse::<i32>().unwrap(),
                        v[3].parse::<i32>().unwrap(),
                    ),
                    match v[4] {
                        "iron_ore" => IRON_ORE,
                        "deepslate_iron_ore" => DEEPSLATE_IRON_ORE,
                        "copper_ore" => COPPER_ORE,
                        "deepslate_copper_ore" => DEEPSLATE_COPPER_ORE,
                        "coal_ore" => COAL_ORE,
                        "deepslate_coal_ore" => DEEPSLATE_COAL_ORE,
                        _ => return Err("Unexpected source ore".into()),
                    },
                );
            } else if v[0] == "F" {
                traces.insert(
                    (
                        v[1].parse::<i32>().unwrap(),
                        v[2].parse::<i32>().unwrap(),
                        v[3].parse::<usize>().unwrap(),
                    ),
                    v[5].parse::<i64>().unwrap() as u64,
                );
            }
        }
        let mut actual = std::collections::BTreeMap::new();
        for cx in if reverse {
            [origin.0 + 1, origin.0]
        } else {
            [origin.0, origin.0 + 1]
        } {
            let c = self.chunk((cx, origin.1))?;
            for x in 0..16 {
                for z in 0..16 {
                    for y in -64..320 {
                        let b = c[((x * 16 + z) * 384 + y + 64) as usize];
                        if matches!(b, IRON_ORE | DEEPSLATE_IRON_ORE)
                            || self.copper_enabled
                                && matches!(
                                    b,
                                    COPPER_ORE
                                        | DEEPSLATE_COPPER_ORE
                                        | COAL_ORE
                                        | DEEPSLATE_COAL_ORE
                                )
                        {
                            actual.insert((cx * 16 + x, y, origin.1 * 16 + z), b);
                        }
                    }
                }
            }
        }
        if actual != expected {
            let a = actual
                .iter()
                .filter(|(p, b)| expected.get(p) != Some(b))
                .take(5)
                .collect::<Vec<_>>();
            let e = expected
                .iter()
                .filter(|(p, b)| actual.get(p) != Some(b))
                .take(5)
                .collect::<Vec<_>>();
            return Err(format!(
                "Live iron cells expected {} actual {} extra {a:?} missing {e:?}",
                expected.len(),
                actual.len()
            ));
        }
        for (k, v) in &traces {
            if self.iron_trace.get(k) != Some(v) {
                return Err(format!(
                    "Iron source RNG mismatch {k:?}: expected {v}, actual {:?}",
                    self.iron_trace.get(k)
                ));
            }
        }
        if expected.is_empty()
            || (!self.ordered_enabled && traces.len() != if self.copper_enabled { 60 } else { 36 })
            || (self.ordered_enabled && traces.len() < 36)
        {
            return Err("Incomplete source live iron fixture".into());
        }
        Ok(format!(
            "source_live_{}_cells={}\nsource_live_{}_rng_traces={}\nsource_live_{}_mismatches=0\n",
            if self.copper_enabled { "ore" } else { "iron" },
            actual.len(),
            if self.copper_enabled { "ore" } else { "iron" },
            traces.len(),
            if self.copper_enabled { "ore" } else { "iron" }
        ))
    }
    pub fn verify_badlands(pre: &mut Self, post: &mut Self, dir: &Path) -> Result<String> {
        let (mut cells, mut changed, mut tops, mut lifted, mut max_lift) =
            (0usize, 0usize, 0usize, 0usize, 0i32);
        for (cx, cz) in [(88, 144), (89, 144), (88, 145)] {
            let a = pre.raw_chunk((cx, cz))?;
            let b = post.raw_chunk((cx, cz))?;
            let ap = std::fs::read_to_string(dir.join(format!("pre_{cx}_{cz}.tsv")))
                .map_err(|e| e.to_string())?;
            let bp = std::fs::read_to_string(dir.join(format!("full_{cx}_{cz}.tsv")))
                .map_err(|e| e.to_string())?;
            let ar = ap.lines().collect::<Vec<_>>();
            let br = bp.lines().collect::<Vec<_>>();
            if ar.len() != a.len() || br.len() != b.len() {
                return Err("Badlands source volume size".into());
            }
            for i in 0..a.len() {
                let av = crate::palette::game_state(a[i]);
                let bv = crate::palette::game_state(b[i]);
                let an = av.name.strip_prefix("minecraft:").unwrap_or(&av.name);
                let bn = bv.name.strip_prefix("minecraft:").unwrap_or(&bv.name);
                if an != ar[i] || bn != br[i] {
                    return Err(format!(
                        "Badlands source cell mismatch ({cx},{cz}) x{} y{} z{}: pre {an}/{} full {bn}/{}",
                        i / 6144,
                        i % 384 as usize,
                        (i / 384) % 16,
                        ar[i],
                        br[i]
                    ));
                }
                cells += 2;
                changed += usize::from(an != bn);
            }
            let tr = std::fs::read_to_string(dir.join(format!("top_{cx}_{cz}.tsv")))
                .map_err(|e| e.to_string())?;
            for (i, row) in tr.lines().enumerate() {
                let r = row.split_whitespace().collect::<Vec<_>>();
                let start = i * 384;
                let top = |c: &Vec<NativeId>| {
                    c[start..start + 384]
                        .iter()
                        .rposition(|&b| b != crate::world::AIR)
                        .map(|i| i as i32 - 64)
                        .unwrap_or(-65)
                };
                let (a, b) = (top(&a), top(&b));
                if r[2].parse::<i32>().ok() != Some(a) || r[3].parse::<i32>().ok() != Some(b) {
                    return Err(format!("Badlands column {row}: {a}/{b}"));
                }
                tops += 1;
                lifted += usize::from(b > a);
                max_lift = max_lift.max(b - a);
            }
        }
        if (cells, changed, tops, lifted, max_lift) != (589824, 2723, 768, 137, 27) {
            return Err(format!(
                "Badlands source fixture counts {cells}/{changed}/{tops}/{lifted}/{max_lift}"
            ));
        }
        Ok(format!(
            "source_badlands_pre_post_cells={cells}\nsource_badlands_changed_cells={changed}\nsource_badlands_columns={tops}\nsource_badlands_lifted_columns={lifted}\nsource_badlands_max_lift={max_lift}\nsource_badlands_mismatches=0\n"
        ))
    }
    // Select a real, unchanged standing cell with a newly opened passage in view.
    // No blocks are placed or removed by this QA camera selection.
    pub fn cave_showcase(
        pre: &mut Self,
        post: &mut Self,
    ) -> Result<([i32; 3], f32, [i32; 3], usize)> {
        use crate::world::AIR;
        let mut best = None;
        let mut changed = 0;
        let chunks = if post.canyon_enabled {
            &[(-24, -17), (-24, -10), (-23, -10)][..]
        } else {
            &[
                (0, 0),
                (1, 0),
                (64, 176),
                (88, 144),
                (-184, 432),
                (-5, 4),
                (7, -11),
            ][..]
        };
        for &(cx, cz) in chunks {
            let a = pre.raw_chunk((cx, cz))?;
            let b = post.raw_chunk((cx, cz))?;
            changed += a.iter().zip(b.iter()).filter(|(a, b)| a != b).count();
            let at = |x: i32, z: i32, y: i32| ((x * 16 + z) * 384 + y + 64) as usize;
            for x in 1..15 {
                for z in 1..15 {
                    for y in -60..300 {
                        if (!post.canyon_enabled
                            && (a[at(x, z, y)] != AIR || a[at(x, z, y + 1)] != AIR))
                            || b[at(x, z, y)] != AIR
                            || b[at(x, z, y + 1)] != AIR
                            || a[at(x, z, y - 1)] == AIR
                            || b[at(x, z, y - 1)] == AIR
                        {
                            continue;
                        }
                        for (dx, dz, yaw) in [(0, -1, 0.), (1, 0, 90.), (0, 1, 180.), (-1, 0, -90.)]
                        {
                            let mut target = None;
                            let mut score = 0;
                            for d in 1..=8 {
                                let (nx, nz) = (x + dx * d, z + dz * d);
                                if !(1..15).contains(&nx) || !(1..15).contains(&nz) {
                                    break;
                                }
                                if b[at(nx, nz, y + 1)] != AIR {
                                    break;
                                }
                                if a[at(nx, nz, y + 1)] != AIR && target.is_none() {
                                    target = Some([cx * 16 + nx, y + 1, cz * 16 + nz]);
                                }
                                for yy in y - 1..=y + 2 {
                                    for w in -1..=1 {
                                        let (px, pz) = (nx + dz * w, nz - dx * w);
                                        if a[at(px, pz, yy)] != AIR && b[at(px, pz, yy)] == AIR {
                                            score += 1
                                        }
                                    }
                                }
                            }
                            if let Some(target) = target {
                                let key = (score, y);
                                if best.as_ref().is_none_or(|(k, _, _, _)| key > *k) {
                                    best = Some((key, [cx * 16 + x, y, cz * 16 + z], yaw, target));
                                }
                            }
                        }
                    }
                }
            }
        }
        let (_, camera, yaw, target) = best.ok_or("No source cave passage viewpoint")?;
        Ok((camera, yaw, target, changed))
    }
    pub fn verify_cave_materials(&mut self, dir: &Path) -> Result<String> {
        let report = self
            .caves
            .as_ref()
            .ok_or("Missing source caves")?
            .verify(dir)?;
        let mut n = 0;
        let chunks = if self.canyon_enabled {
            &[
                (-24, -17),
                (-24, -10),
                (-23, -10),
                (-24, 8),
                (-24, 10),
                (-24, 11),
                (-24, 12),
                (-23, 7),
                (-23, 10),
                (-23, 16),
            ][..]
        } else {
            &[
                (0, 0),
                (1, 0),
                (64, 176),
                (88, 144),
                (-184, 432),
                (-5, 4),
                (7, -11),
            ][..]
        };
        for &(cx, cz) in chunks {
            let raw = self.raw_chunk((cx, cz))?;
            let expected = std::fs::read_to_string(dir.join(format!("carved_{cx}_{cz}.tsv")))
                .map_err(|e| e.to_string())?;
            if expected.lines().count() != raw.len() {
                return Err("Cave material fixture count".into());
            }
            for (i, (expected, id)) in expected.lines().zip(raw.iter()).enumerate() {
                let state = crate::palette::game_state(*id);
                let name = state.name.strip_prefix("minecraft:").unwrap_or(&state.name);
                if expected != name {
                    return Err(format!(
                        "Cave source material ({cx},{cz}) x{} y{} z{}: {name}/{expected}",
                        i / 6144,
                        (i % 384) as i32 - 64,
                        (i / 384) % 16
                    ));
                }
                n += 1;
            }
        }
        let powder_cells = if self.canyon_enabled {
            let chunk = self.raw_chunk((-24, 12))?;
            let count = chunk
                .iter()
                .filter(|&&b| b == crate::world::POWDER_SNOW)
                .count();
            if count != 31 {
                return Err(format!("Powder snow source material count {count}"));
            }
            count
        } else {
            0
        };
        Ok(format!(
            "{report}source_cave_material_cells={n}\nsource_cave_material_mismatches=0\nsource_cave_powder_snow_cells={powder_cells}\n"
        ))
    }
    pub fn verify_iceberg(pre: &mut Self, post: &mut Self, dir: &Path) -> Result<String> {
        let temp = &post
            .iceberg
            .as_ref()
            .ok_or("Missing iceberg source stage")?
            .1;
        let report = temp.verify(&dir.join("source-iceberg-temp.tsv"))?;
        let (mut cells, mut changed, mut ice, mut snow, mut melts, mut tops) =
            (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
        for (cx, cz) in [(-184, 432), (-183, 432), (-184, 433)] {
            let a = pre.raw_chunk((cx, cz))?;
            let b = post.raw_chunk((cx, cz))?;
            let ap = std::fs::read_to_string(dir.join(format!("pre_{cx}_{cz}.tsv")))
                .map_err(|e| e.to_string())?;
            let bp = std::fs::read_to_string(dir.join(format!("full_{cx}_{cz}.tsv")))
                .map_err(|e| e.to_string())?;
            let ar = ap.lines().collect::<Vec<_>>();
            let br = bp.lines().collect::<Vec<_>>();
            if ar.len() != a.len() || br.len() != b.len() {
                return Err("Iceberg source volume size".into());
            }
            for i in 0..a.len() {
                let av = crate::palette::game_state(a[i]);
                let bv = crate::palette::game_state(b[i]);
                let an = av.name.strip_prefix("minecraft:").unwrap_or(&av.name);
                let bn = bv.name.strip_prefix("minecraft:").unwrap_or(&bv.name);
                if an != ar[i] || bn != br[i] {
                    return Err(format!(
                        "Iceberg source cell mismatch ({cx},{cz}) x{} y{} z{}: pre {an}/{} full {bn}/{}",
                        i / 6144,
                        (i % 384) as i32 - 64,
                        (i / 384) % 16,
                        ar[i],
                        br[i]
                    ));
                }
                cells += 2;
                if an != bn {
                    changed += 1;
                    if bn == "packed_ice" {
                        ice += 1;
                    } else if bn == "snow_block" {
                        snow += 1;
                    }
                }
            }
            let tr = std::fs::read_to_string(dir.join(format!("top_{cx}_{cz}.tsv")))
                .map_err(|e| e.to_string())?;
            for (i, row) in tr.lines().enumerate() {
                let r = row.split_whitespace().collect::<Vec<_>>();
                let start = i * 384;
                let top = a[start..start + 384]
                    .iter()
                    .rposition(|&b| b != crate::world::AIR)
                    .map(|i| i as i32 - 64)
                    .unwrap_or(-65);
                if r[2].parse::<i32>().ok() != Some(top) {
                    return Err(format!("Iceberg source top {row} {top}"));
                }
                let (x, z) = (r[0].parse::<i32>().unwrap(), r[1].parse::<i32>().unwrap());
                let biome = post.biomes.get([x, top + 1, z]);
                let deep = matches!(biome, "minecraft:deep_frozen_ocean" | "deep_frozen_ocean");
                let frozen = deep || matches!(biome, "minecraft:frozen_ocean" | "frozen_ocean");
                let melt = post.iceberg.as_ref().unwrap().1.melt(x, z, deep);
                if frozen != (r[3] == "true") || melt != (r[4] == "true") {
                    return Err(format!("Iceberg source biome/melt {row} {frozen}/{melt}"));
                }
                tops += 1;
                melts += usize::from(melt);
            }
        }
        if (cells, changed, ice, snow, tops, melts) != (589824, 12381, 12101, 280, 768, 737) {
            return Err(format!(
                "Iceberg source counts {cells}/{changed}/{ice}/{snow}/{tops}/{melts}"
            ));
        }
        Ok(report
            + &format!(
                "source_iceberg_pre_post_cells={cells}\nsource_iceberg_changed_cells={changed}\nsource_iceberg_packed_ice={ice}\nsource_iceberg_snow={snow}\nsource_iceberg_columns={tops}\nsource_iceberg_mismatches=0\n"
            ))
    }
    pub fn block(&mut self, x: i32, y: i32, z: i32) -> Result<NativeId> {
        if !(-64..320).contains(&y) {
            return Ok(crate::world::AIR);
        }
        let c = self.chunk((x.div_euclid(16), z.div_euclid(16)))?;
        Ok(c[((x.rem_euclid(16) * 16 + z.rem_euclid(16)) * 384 + y + 64) as usize])
    }
}

pub fn verify_terrain_materials(path: &Path) -> Result<String> {
    verify_material_profiles(path, 18)
}
pub fn verify_material_profiles(path: &Path, count: usize) -> Result<String> {
    use crate::world::*;
    let mut world = World::new(2641);
    let (mut profiles, mut outlines, mut collision) = (0, 0, 0);
    for line in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let v = line.split_whitespace().collect::<Vec<_>>();
        let id = v[1].parse::<NativeId>().map_err(|e| e.to_string())?;
        match v[0] {
            "H" => {
                let state = crate::palette::game_state(id);
                let n = |i: usize| v[i].parse::<f32>().unwrap();
                let correct = v[4] == "false";
                if state.name != format!("minecraft:{}", v[2])
                    || crate::mining::hardness(&state.name) != Some((n(3), correct))
                    || crate::tool::profile_for(WOODEN_PICKAXE, &state.name)
                        != Some((n(5), correct || v[6] == "true"))
                    || crate::tool::profile_for(STONE_PICKAXE, &state.name)
                        != Some((n(7), correct || v[8] == "true"))
                    || crate::tool::profile_for(IRON_PICKAXE, &state.name)
                        != Some((n(9), correct || v[10] == "true"))
                    || crate::drops::cluster_seed_for_check(id)
                        != Some(v[11].parse::<u64>().unwrap())
                    || block_friction(id) != n(12)
                {
                    return Err(format!("terrain profile {line}"));
                }
                let props = v[13..]
                    .iter()
                    .map(|p| {
                        let (a, b) = p.split_once('=').unwrap();
                        (a.to_string(), b.to_string())
                    })
                    .collect::<std::collections::BTreeMap<_, _>>();
                if props != state.properties {
                    return Err(format!("terrain properties {line}"));
                }
                profiles += 1;
            }
            "C" | "O" => {
                let p = (0, 50, 0);
                world.set(p, id);
                let shape = world.boxes(p)[0].ok_or("missing terrain shape")?;
                let mut hi = shape.1;
                if v[0] == "C" && id == MUD {
                    hi[1] = 0.875;
                }
                let expect = v[3]
                    .split(',')
                    .map(|n| n.parse::<f32>().unwrap())
                    .collect::<Vec<_>>();
                if v[2] != "1" || shape.0.into_iter().chain(hi).collect::<Vec<_>>() != expect {
                    return Err(format!("terrain shape {line}"));
                }
                if v[0] == "C" {
                    collision += 1;
                } else {
                    outlines += 1;
                }
            }
            _ => return Err("Unknown terrain source row".into()),
        }
    }
    if (profiles, outlines, collision) != (count, count, count) {
        return Err("terrain source count".into());
    }
    Ok(format!(
        "source_terrain_material_profiles={profiles}\nsource_terrain_outline_shapes={outlines}\nsource_terrain_collision_shapes={collision}\nsource_terrain_material_mismatches=0\n"
    ))
}
#[test]
fn source_terrain_materials_if_supplied() {
    if let Ok(p) = std::env::var("XYO_TERRAIN_MATERIALS_REFERENCE") {
        println!("{}", verify_terrain_materials(Path::new(&p)).unwrap());
    }
}

#[test]
fn source_live_iron_if_supplied() {
    let Ok(path) = std::env::var("XYO_LIVE_IRON_REFERENCE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = path
        .parent()
        .unwrap()
        .with_file_name("milestone-39dev-biome-reference");
    let mut terrain = SourceTerrain::open(&jar, None, &table, 2641)
        .unwrap()
        .enable_iron(true)
        .unwrap();
    println!("{}", terrain.verify_iron(&path).unwrap());
}

#[test]
fn source_live_copper_if_supplied() {
    let Ok(path) = std::env::var("XYO_LIVE_COPPER_REFERENCE") else {
        return;
    };
    let path = std::path::PathBuf::from(path);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = path
        .parent()
        .unwrap()
        .with_file_name("milestone-39dev-biome-reference");
    let mut refs = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let loot = crate::mining::Loot::load(&mut refs);
    println!(
        "{}",
        loot.verify_deep_copper(&path.with_file_name("source-deep-copper.tsv"))
            .unwrap()
    );
    let mut terrain = SourceTerrain::open(&jar, None, &table, 2641)
        .unwrap()
        .enable_iron(true)
        .unwrap()
        .enable_copper(true)
        .unwrap();
    println!("{}", terrain.verify_iron(&path).unwrap());
}

#[test]
fn source_ordered_ore_if_supplied() {
    let Ok(dir) = std::env::var("XYO_ORDERED_ORE_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    for (name, origin) in [("ordered", (0, 0)), ("warm", (64, 176))] {
        for (ord, reverse) in [("forward", false), ("reverse", true)] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_iron(true)
                .unwrap()
                .enable_copper(true)
                .unwrap()
                .enable_ordered(true)
                .unwrap();
            println!(
                "{name} {ord}: {}",
                t.verify_ore_area(
                    &dir.join(format!("source-full-{name}-{ord}.tsv")),
                    origin,
                    reverse
                )
                .unwrap()
            );
            let saved = t.encode_decoration();
            let mut restored = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_iron(true)
                .unwrap()
                .enable_copper(true)
                .unwrap()
                .enable_ordered(true)
                .unwrap();
            restored.decode_decoration(&mut saved.lines()).unwrap();
            assert_eq!(restored.encode_decoration(), saved);
            assert_eq!(t.chunk(origin).unwrap(), restored.chunk(origin).unwrap());
        }
    }
}

#[test]
fn source_badlands_extension_if_supplied() {
    let Ok(dir) = std::env::var("XYO_BADLANDS_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    let mut pre = SourceTerrain::open(&jar, None, &table, 2641).unwrap();
    let mut full = SourceTerrain::open(&jar, None, &table, 2641)
        .unwrap()
        .enable_badlands(true)
        .unwrap();
    println!(
        "{}",
        SourceTerrain::verify_badlands(&mut pre, &mut full, &dir).unwrap()
    );
}

#[test]
fn source_iceberg_extension_if_supplied() {
    let Ok(dir) = std::env::var("XYO_ICEBERG_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    let mut pre = SourceTerrain::open(&jar, None, &table, 2641).unwrap();
    let mut post = SourceTerrain::open(&jar, None, &table, 2641)
        .unwrap()
        .enable_iceberg(true)
        .unwrap();
    println!(
        "{}",
        SourceTerrain::verify_iceberg(&mut pre, &mut post, &dir).unwrap()
    );
}

#[test]
fn source_cave_materials_if_supplied() {
    let Ok(dir) = std::env::var("XYO_CAVE_CARVER_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir
        .parent()
        .unwrap()
        .with_file_name("milestone-39dev-biome-reference");
    let mut full = SourceTerrain::open(&jar, None, &table, 2641)
        .unwrap()
        .enable_badlands(true)
        .unwrap()
        .enable_iceberg(true)
        .unwrap()
        .enable_caves(true)
        .unwrap();
    println!("{}", full.verify_cave_materials(&dir).unwrap());
}

#[test]
fn source_canyon_materials_if_supplied() {
    let Ok(dir) = std::env::var("XYO_CANYON_CARVER_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir
        .parent()
        .unwrap()
        .with_file_name("milestone-39dev-biome-reference");
    let mut full = SourceTerrain::open(&jar, None, &table, 2641)
        .unwrap()
        .enable_badlands(true)
        .unwrap()
        .enable_iceberg(true)
        .unwrap()
        .enable_caves(true)
        .unwrap()
        .enable_canyon(true)
        .unwrap();
    println!("{}", full.verify_cave_materials(&dir).unwrap());
}

#[test]
fn source_generation_post_if_supplied() {
    let Ok(dir) = std::env::var("XYO_SOURCE_GENERATION_POST") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir
        .parent()
        .unwrap()
        .with_file_name("milestone-39dev-biome-reference");
    let mut full = SourceTerrain::open(&jar, None, &table, 2641)
        .unwrap()
        .enable_badlands(true)
        .unwrap()
        .enable_iceberg(true)
        .unwrap()
        .enable_caves(true)
        .unwrap()
        .enable_canyon(true)
        .unwrap();
    println!("{}", full.verify_source_post(&dir).unwrap());
    println!(
        "{}",
        full.verify_source_post(&dir.with_file_name("extra-post"))
            .unwrap()
    );
}

#[test]
fn actual_source_generation_post_live_if_supplied() {
    use crate::world::*;
    let Ok(dir) = std::env::var("XYO_SOURCE_GENERATION_POST") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir
        .parent()
        .unwrap()
        .with_file_name("milestone-39dev-biome-reference");
    let mut w = World::new_source(
        SourceTerrain::open(&jar, None, &table, 2641)
            .unwrap()
            .enable_v9()
            .unwrap(),
    );
    assert_eq!(w.get(-74, 32, 70), WATER_START);
    assert_eq!(w.source_post_processed_count(), 0);
    w.stream(-72., 72., 1);
    assert!(w.source_error().is_none(), "{:?}", w.source_error());
    assert_eq!(w.source_post_processed_count(), 1);
    assert_eq!(w.get(-74, 32, 70), WATER_START);
    assert_eq!(w.water_deferred, 0);
    let initial = w.pending_water_ticks();
    let edits = w.edits.clone();
    let mut p = w.spawn();
    p.x = -72.5;
    p.y = 29.;
    p.z = 70.5;
    p.motion_position = None;
    let file = std::env::temp_dir().join(format!(
        "xyocraft-postprocessing-{}.xyo",
        std::process::id()
    ));
    w.save(&file, &p).unwrap();
    let (mut restored, _) =
        World::restore_with_source(&file, |seed| SourceTerrain::open(&jar, None, &table, seed))
            .unwrap();
    assert_eq!(restored.source_post_processed_count(), 1);
    restored.stream(-72., 72., 1);
    assert_eq!(restored.source_post_processed_count(), 1);
    assert_eq!(restored.pending_water_ticks(), initial);
    assert_eq!(restored.edits, edits);
    assert_eq!(restored.water_deferred, 0);
    std::fs::remove_file(file).unwrap();
    println!(
        "source_postprocessing_live_chunks=1\nsource_postprocessing_live_save_reopen=true\nsource_postprocessing_no_duplicate=true\n"
    );
}

#[test]
fn source_blobs_ore_if_supplied() {
    let Ok(dir) = std::env::var("XYO_BLOB_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    for (label, order) in [("forward", [-1, 0, 1, 2]), ("reverse", [0, 1, 2, -1])] {
        let mut t = SourceTerrain::open(&jar, None, &table, 2641)
            .unwrap()
            .enable_v10()
            .unwrap();
        let path = dir.join(format!("source-blob-ore-{label}.tsv"));
        let src = std::fs::read_to_string(path).unwrap();
        let mut traces = BTreeMap::new();
        let mut expected = BTreeMap::new();
        for line in src.lines() {
            let v = line.split_whitespace().collect::<Vec<_>>();
            if v[0] == "F" {
                traces.insert(
                    (
                        v[1].parse::<i32>().unwrap(),
                        v[2].parse::<i32>().unwrap(),
                        v[3].parse::<usize>().unwrap(),
                    ),
                    v[5].parse::<i64>().unwrap() as u64,
                );
            } else if v[0] == "B" {
                expected.insert(
                    (
                        v[1].parse::<i32>().unwrap(),
                        v[2].parse::<i32>().unwrap(),
                        v[3].parse::<i32>().unwrap(),
                    ),
                    (v[4].to_owned(), v[5].to_owned()),
                );
            }
        }
        for cx in order {
            for cz in -1..=1 {
                t.iron_origin((cx, cz)).unwrap();
            }
        }
        assert_eq!(traces.len(), 180);
        assert_eq!(
            t.iron_trace.len(),
            traces.len(),
            "Source selected feature count, actual extras {:?}, expected extras {:?}",
            t.iron_trace
                .keys()
                .filter(|k| !traces.contains_key(*k))
                .take(10)
                .collect::<Vec<_>>(),
            traces
                .keys()
                .filter(|k| !t.iron_trace.contains_key(*k))
                .take(10)
                .collect::<Vec<_>>()
        );
        for (k, v) in &traces {
            assert_eq!(t.iron_trace.get(k), Some(v), "RNG at {k:?}")
        }
        let mut actual = BTreeMap::new();
        for cx in 0..=1 {
            let raw = t.raw_chunk((cx, 0)).unwrap();
            let name = |b| {
                crate::palette::game_state(b)
                    .name
                    .strip_prefix("minecraft:")
                    .unwrap_or(&crate::palette::game_state(b).name)
                    .to_owned()
            };
            if let Some(ch) = t.decoration_cells.get(&(cx, 0)) {
                for (&p, &b) in ch {
                    let old = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384 + p.1 + 64)
                        as usize];
                    let (a, b) = (name(old), name(b));
                    if a != b {
                        actual.insert(p, (a, b));
                    }
                }
            }
        }
        assert_eq!(expected.len(), 9763);
        if actual != expected {
            panic!(
                "Source blob {label}: actual {} expected {}; extra {:?}; missing {:?}",
                actual.len(),
                expected.len(),
                actual
                    .iter()
                    .filter(|(p, v)| expected.get(*p) != Some(*v))
                    .take(15)
                    .collect::<Vec<_>>(),
                expected
                    .iter()
                    .filter(|(p, v)| actual.get(*p) != Some(*v))
                    .take(15)
                    .collect::<Vec<_>>()
            )
        }
        let saved = t.encode_decoration();
        let mut r = SourceTerrain::open(&jar, None, &table, 2641)
            .unwrap()
            .enable_v10()
            .unwrap();
        r.decode_decoration(&mut saved.lines()).unwrap();
        assert_eq!(saved, r.encode_decoration());
        assert_eq!(t.chunk((0, 0)).unwrap(), r.chunk((0, 0)).unwrap());
        println!(
            "Source blob {label}: {} cells, {} RNG traces, zero mismatches; reopened",
            actual.len(),
            traces.len()
        );
    }
}

#[test]
fn source_deep_ore_if_supplied() {
    let Ok(dir) = std::env::var("XYO_DEEP_ORE_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    for (label, order) in [("forward", [-1, 0, 1, 2]), ("reverse", [0, 1, 2, -1])] {
        let mut t = SourceTerrain::open(&jar, None, &table, 2641)
            .unwrap()
            .enable_v11()
            .unwrap();
        let path = dir.join(format!("source-deep-ore-{label}.tsv"));
        let src = std::fs::read_to_string(path).unwrap();
        let mut traces = BTreeMap::new();
        let mut expected = BTreeMap::new();
        for line in src.lines() {
            let v = line.split_whitespace().collect::<Vec<_>>();
            if v[0] == "F" {
                traces.insert(
                    (
                        v[1].parse::<i32>().unwrap(),
                        v[2].parse::<i32>().unwrap(),
                        v[3].parse::<usize>().unwrap(),
                    ),
                    v[5].parse::<i64>().unwrap() as u64,
                );
            } else if v[0] == "B" {
                expected.insert(
                    (
                        v[1].parse::<i32>().unwrap(),
                        v[2].parse::<i32>().unwrap(),
                        v[3].parse::<i32>().unwrap(),
                    ),
                    (v[4].to_owned(), v[5].to_owned()),
                );
            }
        }
        for cx in order {
            for cz in -1..=1 {
                t.iron_origin((cx, cz)).unwrap();
            }
        }
        assert_eq!(traces.len(), 300);
        assert_eq!(
            t.iron_trace.len(),
            traces.len(),
            "Source selected feature count, actual extras {:?}, expected extras {:?}",
            t.iron_trace
                .keys()
                .filter(|k| !traces.contains_key(*k))
                .take(10)
                .collect::<Vec<_>>(),
            traces
                .keys()
                .filter(|k| !t.iron_trace.contains_key(*k))
                .take(10)
                .collect::<Vec<_>>()
        );
        for (k, v) in &traces {
            assert_eq!(t.iron_trace.get(k), Some(v), "RNG at {k:?}")
        }
        let mut actual = BTreeMap::new();
        for cx in 0..=1 {
            let raw = t.raw_chunk((cx, 0)).unwrap();
            let name = |b| {
                crate::palette::game_state(b)
                    .name
                    .strip_prefix("minecraft:")
                    .unwrap_or(&crate::palette::game_state(b).name)
                    .to_owned()
            };
            if let Some(ch) = t.decoration_cells.get(&(cx, 0)) {
                for (&p, &b) in ch {
                    let old = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384 + p.1 + 64)
                        as usize];
                    let (a, b) = (name(old), name(b));
                    if a != b {
                        actual.insert(p, (a, b));
                    }
                }
            }
        }
        assert_eq!(expected.len(), 9982);
        if actual != expected {
            panic!(
                "Source deep ore {label}: actual {} expected {}; extra {:?}; missing {:?}",
                actual.len(),
                expected.len(),
                actual
                    .iter()
                    .filter(|(p, v)| expected.get(*p) != Some(*v))
                    .take(15)
                    .collect::<Vec<_>>(),
                expected
                    .iter()
                    .filter(|(p, v)| actual.get(*p) != Some(*v))
                    .take(15)
                    .collect::<Vec<_>>()
            )
        }
        let saved = t.encode_decoration();
        let mut r = SourceTerrain::open(&jar, None, &table, 2641)
            .unwrap()
            .enable_v11()
            .unwrap();
        r.decode_decoration(&mut saved.lines()).unwrap();
        assert_eq!(saved, r.encode_decoration());
        assert_eq!(t.chunk((0, 0)).unwrap(), r.chunk((0, 0)).unwrap());
        println!(
            "Source deep ore {label}: {} cells, {} RNG traces, zero mismatches; reopened",
            actual.len(),
            traces.len()
        );
    }
}

#[derive(Clone, Copy)]
pub struct BiomeWeather {
    pub temperature: f32,
    pub has_precipitation: bool,
    pub frozen: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Precipitation {
    None,
    Rain,
    Snow,
}
pub struct PrecipitationSampler {
    temperature: LegacySimplex,
    frozen: IcebergTemperature,
}
impl PrecipitationSampler {
    pub fn new() -> Self {
        Self {
            temperature: LegacySimplex::new(&mut LegacyBiomeRandom::new(1234)),
            frozen: IcebergTemperature::new(),
        }
    }
    pub fn sample(&self, b: BiomeWeather, p: [i32; 3], sea: i32) -> (f32, Precipitation) {
        let [x, y, z] = p;
        let mut t = b.temperature;
        if b.frozen && self.frozen.melt(x, z, false) {
            t = 0.2
        }
        let h = sea + 17;
        if y > h {
            let n = self
                .temperature
                .get((x as f32 / 8.) as f64, (z as f32 / 8.) as f64)
                * 8.;
            t -= ((n + y as f32) - h as f32) * 0.05 / 40.;
        }
        (
            t,
            if !b.has_precipitation {
                Precipitation::None
            } else if t >= 0.15 {
                Precipitation::Rain
            } else {
                Precipitation::Snow
            },
        )
    }
}
pub struct PrecipitationProfiles {
    profiles: std::collections::BTreeMap<String, BiomeWeather>,
    sampler: PrecipitationSampler,
    sea: i32,
}
impl PrecipitationProfiles {
    pub fn load(r: &mut crate::assets::Reference) -> Result<Self> {
        let mut profiles = std::collections::BTreeMap::new();
        for path in r.base_biome_paths() {
            let name = path
                .trim_start_matches("data/minecraft/worldgen/biome/")
                .trim_end_matches(".json");
            let v = r.base_json(&path)?;
            let temp = v["temperature"]
                .as_f64()
                .ok_or("Source biome temperature")? as f32;
            let precip = v["has_precipitation"]
                .as_bool()
                .ok_or("Source biome precipitation")?;
            let frozen = match v
                .get("temperature_modifier")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("none")
            {
                "none" => false,
                "frozen" => true,
                _ => return Err("Unknown original biome temperature modifier".into()),
            };
            profiles.insert(
                name.to_owned(),
                BiomeWeather {
                    temperature: temp,
                    has_precipitation: precip,
                    frozen,
                },
            );
        }
        let sea = r.base_json("data/minecraft/worldgen/noise_settings/overworld.json")?["sea_level"]
            .as_i64()
            .ok_or("Original overworld sea level")? as i32;
        if profiles.len() != 68 || sea != 63 {
            return Err(format!(
                "Unexpected original climate profiles/sea level: {}/{}",
                profiles.len(),
                sea
            ));
        }
        Ok(Self {
            profiles,
            sampler: PrecipitationSampler::new(),
            sea,
        })
    }
    pub fn sample(&self, name: &str, p: [i32; 3]) -> Result<(f32, Precipitation)> {
        let b = *self
            .profiles
            .get(name.trim_start_matches("minecraft:"))
            .ok_or_else(|| format!("Unknown precip biome {name}"))?;
        Ok(self.sampler.sample(b, p, self.sea))
    }
}
#[test]
fn original_biome_precipitation_when_supplied() {
    let Ok(q) = std::env::var("XYO_WEATHER_REFERENCE") else {
        return;
    };
    let q = std::path::PathBuf::from(q);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut reference = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let sampler = PrecipitationProfiles::load(&mut reference).unwrap();
    let mut max = 0f32;
    let mut rows = 0;
    let mut names = std::collections::BTreeSet::new();
    let mut types = [0; 3];
    for l in std::fs::read_to_string(q.join("source-precipitation.tsv"))
        .unwrap()
        .lines()
    {
        let p = l.split_whitespace().collect::<Vec<_>>();
        let (t, c) = sampler
            .sample(
                p[0],
                [
                    p[1].parse().unwrap(),
                    p[2].parse().unwrap(),
                    p[3].parse().unwrap(),
                ],
            )
            .unwrap();
        let want = match p[5] {
            "RAIN" => Precipitation::Rain,
            "SNOW" => Precipitation::Snow,
            "NONE" => Precipitation::None,
            _ => panic!(),
        };
        assert_eq!(c, want, "{l} actual {t}");
        let err = (t - p[4].parse::<f32>().unwrap()).abs();
        assert!(err <= 0.0000002, "{l} actual {t} error {err}");
        max = max.max(err);
        rows += 1;
        names.insert(p[0].to_owned());
        types[c as usize] += 1;
    }
    assert_eq!((rows, names.len()), (6528, 68));
    println!(
        "source_precipitation_rows={rows}\nsource_precipitation_biomes={}\nsource_precipitation_type_mismatches=0\nmax_temperature_abs_error={max}\nnone_rain_snow={types:?}",
        names.len()
    );
}

#[test]
fn source_ice_cave_ore_when_supplied() {
    let Ok(dir) = std::env::var("XYO_ICE_ORE_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let (ox, oz) = (-512, -88);
    let mut diffs = Vec::new();
    for (label, order, expected_count) in [
        ("forward", [-1, 0, 1, 2], 11544),
        ("reverse", [0, 1, 2, -1], 11542),
    ] {
        let mut t = SourceTerrain::open(&jar, None, &table, 2641)
            .unwrap()
            .enable_v12()
            .unwrap();
        let source =
            std::fs::read_to_string(dir.join(format!("source-ice-cave-{label}.tsv"))).unwrap();
        let mut traces = BTreeMap::new();
        let mut expected = BTreeMap::new();
        for line in source.lines() {
            let p = line.split_whitespace().collect::<Vec<_>>();
            let key = (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap());
            if p[0] == "F" {
                assert!(
                    traces
                        .insert(
                            (key.0, key.1, p[3].parse::<usize>().unwrap()),
                            p[5].parse::<i64>().unwrap() as u64
                        )
                        .is_none()
                );
            } else if p[0] == "B" {
                assert!(
                    expected
                        .insert(
                            (key.0, key.1, p[3].parse::<i32>().unwrap()),
                            (p[4].to_owned(), p[5].to_owned())
                        )
                        .is_none()
                );
            } else {
                panic!("Unknown ice ore row")
            }
        }
        assert_eq!(traces.len(), 552);
        assert_eq!(expected.len(), expected_count);
        for dx in order {
            for dz in -1..=1 {
                t.iron_origin((ox + dx, oz + dz)).unwrap();
            }
        }
        assert_eq!(
            t.iron_trace.len(),
            traces.len(),
            "Ice cave biome feature selection"
        );
        for (k, v) in &traces {
            assert_eq!(t.iron_trace.get(k), Some(v), "Ice stage RNG {label} {k:?}");
        }
        let mut actual = BTreeMap::new();
        let name = |b| {
            crate::palette::game_state(b)
                .name
                .trim_start_matches("minecraft:")
                .to_owned()
        };
        for cx in ox..=ox + 1 {
            let raw = t.raw_chunk((cx, oz)).unwrap();
            if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                for (&p, &b) in ch {
                    let old = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384 + p.1 + 64)
                        as usize];
                    let a = name(old);
                    let b = name(b);
                    if a != b {
                        actual.insert(p, (a, b));
                    }
                }
            }
        }
        if actual != expected {
            panic!(
                "Source ice {label} actual {} expected {}, extras {:?}, missing {:?}",
                actual.len(),
                expected.len(),
                actual
                    .iter()
                    .filter(|(p, v)| expected.get(*p) != Some(*v))
                    .take(20)
                    .collect::<Vec<_>>(),
                expected
                    .iter()
                    .filter(|(p, v)| actual.get(*p) != Some(*v))
                    .take(20)
                    .collect::<Vec<_>>()
            );
        }
        let saved = t.encode_decoration();
        let mut restored = SourceTerrain::open(&jar, None, &table, 2641)
            .unwrap()
            .enable_v12()
            .unwrap();
        restored.decode_decoration(&mut saved.lines()).unwrap();
        assert_eq!(restored.encode_decoration(), saved);
        assert_eq!(
            t.chunk((ox, oz)).unwrap(),
            restored.chunk((ox, oz)).unwrap()
        );
        println!(
            "Ice cave ore {label}: {} source changes, {} RNG, exact; reopened",
            actual.len(),
            traces.len()
        );
        diffs.push(actual);
    }
    let a = &diffs[0];
    let b = &diffs[1];
    let keys = a
        .keys()
        .chain(b.keys())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(keys.iter().filter(|k| a.get(**k) != b.get(**k)).count(), 50);
}
#[test]
fn source_remaining_underground_when_supplied() {
    let Ok(dir) = std::env::var("XYO_REMAINING_UNDERGROUND_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    let only = std::env::var("XYO_UNDERGROUND_REGION").ok();
    use std::collections::BTreeMap;
    for (region, ox, oz) in [
        ("ocean", 0, 0),
        ("ocean-disk", 2, -1),
        ("badlands", 88, 146),
        ("mountain", 64, 176),
        ("mangrove", 508, 463),
        ("lush", 444, 212),
        ("mangrove-disk", 507, 462),
    ] {
        if only.as_deref().is_some_and(|v| v != region) {
            continue;
        }
        for (label, order) in [("forward", [-1, 0, 1, 2]), ("reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v13()
                .unwrap();
            let path = dir.join(format!("source-underground-{region}-{label}-post.tsv"));
            let source = std::fs::read_to_string(&path).unwrap();
            let mut traces = BTreeMap::new();
            let mut expected = BTreeMap::new();
            let mut expected_post = Vec::new();
            for l in source.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                if p[0] == "F" {
                    traces.insert(
                        (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<usize>().unwrap(),
                        ),
                        p[5].parse::<i64>().unwrap() as u64,
                    );
                } else if p[0] == "B" {
                    expected.insert(
                        (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        ),
                        (p[4].to_owned(), p[5].to_owned()),
                    );
                } else if p[0] == "P" {
                    expected_post.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    ));
                } else {
                    panic!("Unknown source row {l}")
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            let mismatch = traces
                .iter()
                .filter(|(k, v)| t.iron_trace.get(k) != Some(v))
                .map(|(k, v)| (k, v, t.iron_trace.get(k)))
                .take(20)
                .collect::<Vec<_>>();
            if t.iron_trace.len() != traces.len() || !mismatch.is_empty() {
                panic!(
                    "Feature RNG/selection {region} {label}: actual {} expected {} mismatch {mismatch:?}",
                    t.iron_trace.len(),
                    traces.len()
                )
            }
            let name = |b| {
                crate::palette::game_state(b)
                    .name
                    .trim_start_matches("minecraft:")
                    .to_owned()
            };
            let mut actual = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let old = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let a = name(old);
                        let b = name(b);
                        if a != b {
                            actual.insert(p, (a, b));
                        }
                    }
                }
            }
            if actual != expected {
                panic!(
                    "Source blocks {region} {label}, actual {}, expected {}, extras {:?}, missing {:?}",
                    actual.len(),
                    expected.len(),
                    actual
                        .iter()
                        .filter(|(p, v)| expected.get(p) != Some(v))
                        .take(20)
                        .collect::<Vec<_>>(),
                    expected
                        .iter()
                        .filter(|(p, v)| actual.get(p) != Some(v))
                        .take(20)
                        .collect::<Vec<_>>()
                )
            }
            let mut actual_post = t
                .decoration_post
                .iter()
                .copied()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .collect::<Vec<_>>();
            actual_post.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            assert_eq!(
                actual_post, expected_post,
                "Source post marks including duplicates/order {region} {label}"
            );
            let saved = t.encode_decoration();
            let mut restored = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v13()
                .unwrap();
            restored.decode_decoration(&mut saved.lines()).unwrap();
            assert_eq!(saved, restored.encode_decoration());
            println!(
                "source_remaining_{region}_{label}_rng={} changed_cells={} disk_post={} save_reopen=true",
                traces.len(),
                expected.len(),
                t.decoration_post.len()
            );
        }
    }
}

#[test]
fn source_springs_when_supplied() {
    let Ok(dir) = std::env::var("XYO_SPRINGS_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    let only = std::env::var("XYO_SPRINGS_REGION").ok();
    use std::collections::BTreeMap;
    for (region, ox, oz) in [
        ("ocean", 0, 0),
        ("mountain", 64, 176),
        ("lush", 444, 212),
        ("ice", -512, -88),
        ("grove-east", 825, -411),
        ("grove-center", 0, -411),
    ] {
        if only.as_deref().is_some_and(|v| v != region) {
            continue;
        }
        for (label, order) in [("forward", [-1, 0, 1, 2]), ("reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v14()
                .unwrap();
            let path = dir.join(format!("source-springs-{region}-{label}.tsv"));
            let source = std::fs::read_to_string(&path).unwrap();
            let mut traces = BTreeMap::new();
            let mut expected = BTreeMap::new();
            let mut expected_post = Vec::new();
            let mut source_spring_rng = BTreeMap::new();
            let mut source_ticks = Vec::new();
            for l in source.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                if p[0] == "F" {
                    traces.insert(
                        (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<usize>().unwrap(),
                        ),
                        p[5].parse::<i64>().unwrap() as u64,
                    );
                } else if p[0] == "R" {
                    source_spring_rng.insert(
                        (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<usize>().unwrap(),
                        ),
                        (
                            p[4].parse::<bool>().unwrap(),
                            p[5].parse::<i64>().unwrap() as u64,
                        ),
                    );
                } else if p[0] == "S" {
                    source_ticks.push((
                        (
                            p[3].parse::<i32>().unwrap(),
                            p[4].parse::<i32>().unwrap(),
                            p[5].parse::<i32>().unwrap(),
                        ),
                        match p[6] {
                            "water" => crate::world::WATER_START,
                            "lava" => crate::world::LAVA_START,
                            _ => panic!("Unexpected source fluid"),
                        },
                        p[7].parse::<u32>().unwrap(),
                    ));
                } else if p[0] == "B" {
                    expected.insert(
                        (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        ),
                        (p[4].to_owned(), p[5].to_owned()),
                    );
                } else if p[0] == "P" {
                    expected_post.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    ));
                } else {
                    panic!("Unknown source row {l}")
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            let spring_mismatch = source_spring_rng
                .iter()
                .filter(|(k, v)| t.spring_trace.get(k) != Some(v))
                .map(|(k, v)| (k, v, t.spring_trace.get(k)))
                .take(20)
                .collect::<Vec<_>>();
            assert!(
                spring_mismatch.is_empty() && source_spring_rng.len() == t.spring_trace.len(),
                "Spring RNG {region} {label}: expected {} actual {} mismatch {spring_mismatch:?}",
                source_spring_rng.len(),
                t.spring_trace.len()
            );
            assert_eq!(
                t.spring_ticks, source_ticks,
                "Exact source schedule calls {region} {label}"
            );
            let mismatch = traces
                .iter()
                .filter(|(k, v)| t.iron_trace.get(k) != Some(v))
                .map(|(k, v)| (k, v, t.iron_trace.get(k)))
                .take(20)
                .collect::<Vec<_>>();
            if t.iron_trace.len() != traces.len() || !mismatch.is_empty() {
                panic!(
                    "Feature RNG/selection {region} {label}: actual {} expected {} mismatch {mismatch:?}",
                    t.iron_trace.len(),
                    traces.len()
                )
            }
            let name = |b| {
                crate::palette::game_state(b)
                    .name
                    .trim_start_matches("minecraft:")
                    .to_owned()
            };
            let mut actual = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let old = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let a = name(old);
                        let b = name(b);
                        if a != b {
                            actual.insert(p, (a, b));
                        }
                    }
                }
            }
            if actual != expected {
                panic!(
                    "Source blocks {region} {label}, actual {}, expected {}, extras {:?}, missing {:?}",
                    actual.len(),
                    expected.len(),
                    actual
                        .iter()
                        .filter(|(p, v)| expected.get(p) != Some(v))
                        .take(20)
                        .collect::<Vec<_>>(),
                    expected
                        .iter()
                        .filter(|(p, v)| actual.get(p) != Some(v))
                        .take(20)
                        .collect::<Vec<_>>()
                )
            }
            let mut actual_post = t
                .decoration_post
                .iter()
                .copied()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .collect::<Vec<_>>();
            actual_post.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            assert_eq!(
                actual_post, expected_post,
                "Source post marks including duplicates/order {region} {label}"
            );
            let saved = t.encode_decoration();
            let mut restored = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v14()
                .unwrap();
            restored.decode_decoration(&mut saved.lines()).unwrap();
            assert_eq!(saved, restored.encode_decoration());
            println!(
                "source_springs_{region}_{label}_stage6_rng={} changed_cells={} disk_post={} save_reopen=true",
                traces.len(),
                expected.len(),
                t.decoration_post.len()
            );
            println!(
                "source_springs_rng={} exact_ticks={} save_reopen=true",
                source_spring_rng.len(),
                source_ticks.len()
            );
        }
    }
}

#[test]
fn source_ice_decor_when_supplied() {
    let Ok(dir) = std::env::var("XYO_ICE_DECOR_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    let only = std::env::var("XYO_ICE_DECOR_REGION").ok();
    use std::collections::BTreeMap;
    for (region, ox, oz) in [
        ("ice-east", 317, -345),
        ("ice-west", -32, -120),
        ("ice-mid", -159, -27),
    ] {
        if only.as_deref().is_some_and(|v| v != region) {
            continue;
        }
        for (label, order) in [("forward", [-1, 0, 1, 2]), ("reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v15()
                .unwrap();
            let path = dir.join(format!("source-ice-decor-{region}-{label}.tsv"));
            let source = std::fs::read_to_string(&path).unwrap();
            let mut traces = BTreeMap::new();
            let mut expected = BTreeMap::new();
            let mut expected_post = Vec::new();
            let mut source_spring_rng = BTreeMap::new();
            let mut source_ice_rng = BTreeMap::new();
            let mut source_ticks = Vec::new();
            for l in source.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                if p[0] == "F" {
                    traces.insert(
                        (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<usize>().unwrap(),
                        ),
                        p[5].parse::<i64>().unwrap() as u64,
                    );
                } else if p[0] == "I" {
                    let index = p[3].parse::<usize>().unwrap();
                    assert_eq!(index, p[4].parse::<usize>().unwrap());
                    source_ice_rng.insert(
                        (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            index,
                        ),
                        (
                            p[5].parse::<bool>().unwrap(),
                            p[6].parse::<i64>().unwrap() as u64,
                        ),
                    );
                } else if p[0] == "R" {
                    source_spring_rng.insert(
                        (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<usize>().unwrap(),
                        ),
                        (
                            p[4].parse::<bool>().unwrap(),
                            p[5].parse::<i64>().unwrap() as u64,
                        ),
                    );
                } else if p[0] == "S" {
                    source_ticks.push((
                        (
                            p[3].parse::<i32>().unwrap(),
                            p[4].parse::<i32>().unwrap(),
                            p[5].parse::<i32>().unwrap(),
                        ),
                        match p[6] {
                            "water" => crate::world::WATER_START,
                            "lava" => crate::world::LAVA_START,
                            _ => panic!("Unexpected source fluid"),
                        },
                        p[7].parse::<u32>().unwrap(),
                    ));
                } else if p[0] == "B" {
                    expected.insert(
                        (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        ),
                        (p[4].to_owned(), p[5].to_owned()),
                    );
                } else if p[0] == "P" {
                    expected_post.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    ));
                } else {
                    panic!("Unknown source row {l}")
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            let ice_mismatch = source_ice_rng
                .iter()
                .filter(|(k, v)| t.ice_decor_trace.get(k) != Some(v))
                .map(|(k, v)| (k, v, t.ice_decor_trace.get(k)))
                .take(20)
                .collect::<Vec<_>>();
            assert!(
                ice_mismatch.is_empty() && source_ice_rng.len() == t.ice_decor_trace.len(),
                "Source ice decoration RNG {region} {label} mismatch={ice_mismatch:?}"
            );
            let spring_mismatch = source_spring_rng
                .iter()
                .filter(|(k, v)| t.spring_trace.get(k) != Some(v))
                .map(|(k, v)| (k, v, t.spring_trace.get(k)))
                .take(20)
                .collect::<Vec<_>>();
            assert!(
                spring_mismatch.is_empty() && source_spring_rng.len() == t.spring_trace.len(),
                "Spring RNG {region} {label}: expected {} actual {} mismatch {spring_mismatch:?}",
                source_spring_rng.len(),
                t.spring_trace.len()
            );
            assert_eq!(
                t.spring_ticks, source_ticks,
                "Exact source schedule calls {region} {label}"
            );
            let mismatch = traces
                .iter()
                .filter(|(k, v)| t.iron_trace.get(k) != Some(v))
                .map(|(k, v)| (k, v, t.iron_trace.get(k)))
                .take(20)
                .collect::<Vec<_>>();
            if t.iron_trace.len() != traces.len() || !mismatch.is_empty() {
                panic!(
                    "Feature RNG/selection {region} {label}: actual {} expected {} mismatch {mismatch:?}",
                    t.iron_trace.len(),
                    traces.len()
                )
            }
            let name = |b: NativeId| {
                let state = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b) {
                    format!(
                        "Block{{{}}}[{}]",
                        state.name,
                        state
                            .properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    state.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut actual = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let old = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let a = name(old);
                        let b = name(b);
                        if a != b {
                            actual.insert(p, (a, b));
                        }
                    }
                }
            }
            if actual != expected {
                panic!(
                    "Source blocks {region} {label}, actual {}, expected {}, extras {:?}, missing {:?}",
                    actual.len(),
                    expected.len(),
                    actual
                        .iter()
                        .filter(|(p, v)| expected.get(p) != Some(v))
                        .take(20)
                        .collect::<Vec<_>>(),
                    expected
                        .iter()
                        .filter(|(p, v)| actual.get(p) != Some(v))
                        .take(20)
                        .collect::<Vec<_>>()
                )
            }
            let mut actual_post = t
                .decoration_post
                .iter()
                .copied()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .collect::<Vec<_>>();
            actual_post.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            assert_eq!(
                actual_post, expected_post,
                "Source post marks including duplicates/order {region} {label}"
            );
            println!(
                "source_ice_stage7_rng={} positive={}",
                source_ice_rng.len(),
                source_ice_rng.values().filter(|(b, _)| *b).count()
            );
            let saved = t.encode_decoration();
            let mut restored = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v15()
                .unwrap();
            restored.decode_decoration(&mut saved.lines()).unwrap();
            assert_eq!(saved, restored.encode_decoration());
            println!(
                "source_ice_decor_{region}_{label}_stage6_rng={} changed_cells={} disk_post={} save_reopen=true",
                traces.len(),
                expected.len(),
                t.decoration_post.len()
            );
            println!(
                "source_ice_decor_stage8_rng={} exact_ticks={} save_reopen=true",
                source_spring_rng.len(),
                source_ticks.len()
            );
        }
    }
}

use crate::world::NativeId;

#[test]
fn source_stage9_lichen_when_supplied() {
    let Ok(dir) = std::env::var("XYO_LICHEN_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let only = std::env::var("XYO_LICHEN_REGION").ok();
    for (region, ox, oz) in [("lush", 444, 212), ("ocean", 0, 0)] {
        if only.as_deref().is_some_and(|n| n != region) {
            continue;
        }
        for (label, order) in [("forward", [-1, 0, 1, 2]), ("reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v15()
                .unwrap()
                .enable_lichen()
                .unwrap();
            let source = std::fs::read_to_string(
                dir.join(format!("source-lichen-dynamic-{region}-{label}.tsv")),
            )
            .unwrap();
            let mut trace = BTreeMap::new();
            let mut expected = BTreeMap::new();
            let mut expected_all = BTreeMap::new();
            let mut old_trace = BTreeMap::new();
            let mut posts = Vec::new();
            for l in source.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "L" => {
                        trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5].contains("glow_lichen") {
                            expected.insert(q, p[5].to_owned());
                        }
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "P" => {
                        posts.push((
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        ));
                    }
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            let mismatches = trace
                .iter()
                .filter(|(k, v)| t.lichen_trace.get(k) != Some(v))
                .map(|(k, v)| (k, v, t.lichen_trace.get(k)))
                .collect::<Vec<_>>();
            assert!(
                mismatches.is_empty() && trace.len() == t.lichen_trace.len(),
                "Lichen RNG {region} {label}: mismatch {mismatches:?} actual {} expected {}",
                t.lichen_trace.len(),
                trace.len()
            );
            let mut actual = BTreeMap::new();
            for cx in ox..=ox + 1 {
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        if crate::lichen::is_lichen(b) {
                            let s = crate::palette::game_state(b);
                            actual.insert(
                                p,
                                format!(
                                    "Block{{{}}}[{}]",
                                    s.name,
                                    s.properties
                                        .iter()
                                        .map(|(k, v)| format!("{k}={v}"))
                                        .collect::<Vec<_>>()
                                        .join(",")
                                ),
                            );
                        }
                    }
                }
            }
            assert_eq!(actual, expected, "Lichen natural cells {region} {label}");
            assert_eq!(t.iron_trace, old_trace, "Prior feature RNG must stay exact");
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b) || crate::lichen::is_lichen(b) {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            assert_eq!(
                all, expected_all,
                "All source changed blocks {region} {label}"
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            // Compare original block-post mark multiplicity for the exact target two chunks.
            assert_eq!(got, posts, "Lichen source post marks {region} {label}");
            println!(
                "source_lichen_region={region} order={label} traces={} native_lichen={} source_post_marks={}",
                trace.len(),
                actual.len(),
                got.len()
            );
        }
    }
}

#[test]
fn source_large_dripstone_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_LARGE_DRIPSTONE_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let (mut count, mut all_count, mut large_count) = (0, 0, 0);
    for (region, ox, oz) in [("candidate-c", -191, 463), ("candidate-d", -731, -411)] {
        for (label, order) in [("", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v17()
                .unwrap();
            let txt = std::fs::read_to_string(dir.join(format!(
                "source-large-dripstone-combined-{region}{label}.tsv"
            )))
            .unwrap();
            let (mut trace, mut old_trace, mut lichen_trace, mut expected_all) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5] == "dripstone_block" {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b) || crate::lichen::is_lichen(b) {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            assert_eq!(got, posts, "Post order {region} {label}");
            assert!(expected_large > 0);
            count += trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_large_combined={region}{label} stage2_traces={} large_cells={expected_large} all_cells={} post_marks={}",
                trace.len(),
                all.len(),
                posts.len()
            );
        }
    }
    assert_eq!((count, large_count), (48, 118));
    println!(
        "large_native_stage2_origin_traces={count} exact_combined_changed_cells={all_count} large_cells={large_count}"
    );
}

#[test]
fn source_dripstone_cluster_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_DRIPSTONE_CLUSTER_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let (mut count, mut all_count, mut large_count) = (0, 0, 0);
    for (region, ox, oz) in [("candidate-c", -191, 463), ("candidate-d", -731, -411)] {
        for (label, order) in [("", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v18()
                .unwrap();
            let txt = std::fs::read_to_string(dir.join(format!(
                "source-dripstone-cluster-combined-{region}{label}.tsv"
            )))
            .unwrap();
            let (mut trace, mut cluster_trace, mut old_trace, mut lichen_trace, mut expected_all) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5].contains("pointed_dripstone") {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            assert_eq!(got, posts, "Post order {region} {label}");
            assert!(expected_large > 0);
            count += cluster_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_cluster_combined={region}{label} stage7_traces={} pointed_cells={expected_large} all_cells={} post_marks={}",
                cluster_trace.len(),
                all.len(),
                posts.len()
            );
        }
    }
    assert_eq!((count, large_count), (48, 184));
    println!(
        "cluster_native_stage7_origin_traces={count} exact_combined_changed_cells={all_count} large_cells={large_count}"
    );
}

#[test]
fn source_pointed_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_POINTED_GEN_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let (mut count, mut all_count, mut large_count) = (0, 0, 0);
    for (region, ox, oz) in [("candidate-c", -191, 463), ("candidate-d", -731, -411)] {
        for (label, order) in [("", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v19()
                .unwrap();
            let txt = std::fs::read_to_string(dir.join(format!(
                "source-pointed-worldgen-combined-{region}{label}.tsv"
            )))
            .unwrap();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5].contains("pointed_dripstone") {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            assert_eq!(got, posts, "Post order {region} {label}");
            assert!(expected_large > 0);
            count += pointed_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_pointed_combined={region}{label} stage7_traces={} pointed_cells={expected_large} all_cells={} post_marks={}",
                pointed_trace.len(),
                all.len(),
                posts.len()
            );
        }
    }
    assert_eq!((count, large_count), (48, 311));
    println!(
        "pointed_native_stage7_origin_traces={count} exact_combined_changed_cells={all_count} large_cells={large_count}"
    );
}

#[test]
fn source_freeze_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_FREEZE_WORLDGEN_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let (mut count, mut all_count, mut large_count) = (0, 0, 0);
    for (region, ox, oz) in [
        ("cold-east", 317, -345),
        ("cold-mid", -159, -27),
        ("snowy-plains", -191, -279),
    ] {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v20()
                .unwrap();
            let txt = std::fs::read_to_string(
                dir.join(format!("source-freeze-worldgen-{region}{label}.tsv")),
            )
            .unwrap();
            let mut freeze_trace = BTreeMap::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5] == "ice"
                            || p[5].contains("snowy=true")
                            || p[5].contains("minecraft:snow}")
                        {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            assert_eq!(got, posts, "Post order {region} {label}");
            count += freeze_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_pointed_combined={region}{label} stage10_traces={} freeze_states={expected_large} all_cells={} post_marks={}",
                freeze_trace.len(),
                all.len(),
                posts.len()
            );
        }
    }
    assert_eq!(count, 72);
    assert!(large_count >= 2750);
    println!(
        "freeze_native_stage10_origin_traces={count} exact_combined_changed_cells={all_count} large_cells={large_count}"
    );
}

#[test]
fn source_grass_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_GRASS_GENERATION_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let (mut count, mut all_count, mut large_count) = (0, 0, 0);
    for (region, ox, oz) in [
        ("plains", -381, -93),
        ("savanna", -159, 119),
        ("meadow", 793, 477),
    ] {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v21()
                .unwrap();
            let txt = std::fs::read_to_string(
                dir.join(format!("source-grass-combined-v2-{region}{label}.tsv")),
            )
            .unwrap();
            let mut freeze_trace = BTreeMap::new();
            let mut grass_trace = BTreeMap::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "V" => {
                        let i = p[3].parse::<usize>().unwrap();
                        assert_eq!(crate::grass_gen::INDICES[i], p[4].parse::<i32>().unwrap());
                        grass_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                i,
                            ),
                            (
                                p[5].parse::<bool>().unwrap(),
                                p[6].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5] == "short_grass" {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                grass_trace, t.grass_trace,
                "stage9 grass RNG {region} {label}"
            );
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            assert_eq!(got, posts, "Post order {region} {label}");
            count += grass_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_grass_combined={region}{label} stage9_grass_traces={} short_grass_states={expected_large} all_cells={} post_marks={}",
                grass_trace.len(),
                all.len(),
                posts.len()
            );
        }
    }
    assert_eq!(count, 120);
    assert_eq!(large_count, 594);
    assert_eq!(all_count, 59120);
    println!(
        "grass_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} large_cells={large_count}"
    );
}

#[test]
fn source_tall_grass_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_TALL_GRASS_GENERATION_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let (mut count, mut all_count, mut large_count) = (0, 0, 0);
    for (region, ox, oz) in [
        ("plains", -381, -93),
        ("savanna", -159, 119),
        ("meadow", 793, 477),
        ("savanna-positive", -160, 119),
    ] {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v22()
                .unwrap();
            let txt = std::fs::read_to_string(
                dir.join(format!("source-tall-grass-combined-{region}{label}.tsv")),
            )
            .unwrap();
            let mut freeze_trace = BTreeMap::new();
            let mut grass_trace = BTreeMap::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "V" => {
                        let i = p[3].parse::<usize>().unwrap();
                        assert_eq!(crate::grass_gen::INDICES[i], p[4].parse::<i32>().unwrap());
                        grass_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                i,
                            ),
                            (
                                p[5].parse::<bool>().unwrap(),
                                p[6].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5].starts_with("Block{minecraft:tall_grass}") {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                grass_trace, t.grass_trace,
                "stage9 grass RNG {region} {label}"
            );
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                    || crate::tall_grass::is_tall(b)
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            assert_eq!(got, posts, "Post order {region} {label}");
            count += grass_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_grass_combined={region}{label} stage9_grass_traces={} short_grass_states={expected_large} all_cells={} post_marks={}",
                grass_trace.len(),
                all.len(),
                posts.len()
            );
        }
    }
    assert_eq!((count, large_count, all_count), (252, 36, 78873));
    println!(
        "grass_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} large_cells={large_count}"
    );
}

#[test]
fn source_fern_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_FERN_GENERATION_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let (mut count, mut all_count, mut large_count) = (0, 0, 0);
    for (region, ox, oz) in [
        ("taiga", 571, -80),
        ("old-growth", 889, 384),
        ("jungle", -762, -14),
    ] {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v23()
                .unwrap();
            let txt = std::fs::read_to_string(
                dir.join(format!("source-fern-combined-{region}{label}.tsv")),
            )
            .unwrap();
            let mut freeze_trace = BTreeMap::new();
            let mut grass_trace = BTreeMap::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "V" => {
                        let i = p[3].parse::<usize>().unwrap();
                        assert_eq!(crate::grass_gen::INDICES[i], p[4].parse::<i32>().unwrap());
                        grass_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                i,
                            ),
                            (
                                p[5].parse::<bool>().unwrap(),
                                p[6].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5] == "fern" || p[5].starts_with("Block{minecraft:large_fern}") {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                grass_trace, t.grass_trace,
                "stage9 grass RNG {region} {label}"
            );
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                    || crate::tall_grass::is_tall(b)
                    || crate::fern::is_large(b)
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            assert_eq!(got, posts, "Post order {region} {label}");
            count += grass_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_fern_combined={region}{label} stage9_grass_traces={} fern_states={expected_large} all_cells={} post_marks={}",
                grass_trace.len(),
                all.len(),
                posts.len()
            );
        }
    }
    assert_eq!((count, large_count, all_count), (256, 142, 66423));
    println!(
        "fern_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} large_cells={large_count}"
    );
}

#[test]
fn source_plains_tree_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_HIVE_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let (mut count, mut all_count, mut large_count) = (0, 0, 0);
    for (region, ox, oz) in [("positive", -383, -95)] {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v24()
                .unwrap();
            let txt = std::fs::read_to_string(
                dir.join(format!("source-tree-combined-{region}{label}.tsv")),
            )
            .unwrap();
            let mut freeze_trace = BTreeMap::new();
            let mut grass_trace = BTreeMap::new();
            let mut tree_trace = BTreeMap::new();
            let mut source_requests = Vec::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "Q" => {
                        source_requests.push((
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<i32>().unwrap(),
                                p[4].parse::<i32>().unwrap(),
                                p[5].parse::<i32>().unwrap(),
                            ),
                        ));
                    }
                    "V" => {
                        let i = p[3].parse::<usize>().unwrap();
                        if i == 12 {
                            assert_eq!(p[4], "55");
                            tree_trace.insert(
                                (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        assert_eq!(crate::grass_gen::INDICES[i], p[4].parse::<i32>().unwrap());
                        grass_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                i,
                            ),
                            (
                                p[5].parse::<bool>().unwrap(),
                                p[6].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5].starts_with("Block{minecraft:oak_log}")
                            || p[5].starts_with("Block{minecraft:oak_leaves}")
                        {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                tree_trace, t.plain_tree_trace,
                "Original tree stage9 index 55 trace"
            );
            assert_eq!(
                source_requests, t.plain_leaf_requests,
                "Source tree leaf edge request order"
            );
            assert_eq!(
                grass_trace, t.grass_trace,
                "stage9 grass RNG {region} {label}"
            );
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                    || crate::tall_grass::is_tall(b)
                    || crate::fern::is_large(b)
                    || matches!(
                        b,
                        crate::world::LOG | crate::world::LOG_X | crate::world::LOG_Z
                    )
                    || crate::oak_leaves::is_leaf(b)
                    || crate::hive::profile(b).is_some()
                    || crate::decorators::is_decorator(b)
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            assert_eq!(got, posts, "Post order {region} {label}");
            count += grass_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_plains_tree_combined={region}{label} stage9_grass_traces={} oak_states={expected_large} all_cells={} post_marks={}",
                grass_trace.len(),
                all.len(),
                posts.len()
            );
        }
    }
    assert_eq!(large_count, 118);
    println!(
        "plains_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} large_cells={large_count}"
    );
}

#[test]
fn source_birch_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_BIRCH_WORLDGEN_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let mut queue_exact = true;
    let (mut count, mut all_count, mut large_count) = (0, 0, 0);
    for (region, ox, oz) in [("birch", 1110, 52), ("tall-birch", -319, -386)] {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v25()
                .unwrap();
            let txt =
                std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();
            let mut freeze_trace = BTreeMap::new();
            let mut grass_trace = BTreeMap::new();
            let mut tree_trace = BTreeMap::new();
            let mut birch_trace = BTreeMap::new();
            let mut source_requests = Vec::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "Q" => {
                        source_requests.push((
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<i32>().unwrap(),
                                p[4].parse::<i32>().unwrap(),
                                p[5].parse::<i32>().unwrap(),
                            ),
                            match (p[6], p[7]) {
                                ("birch_leaves", "1") => crate::birch_tree::LEAF_END,
                                ("oak_leaves", "1") => crate::world::LEAVES,
                                ("gravel", "2") => crate::world::GRAVEL,
                                ("sand", "2") => crate::world::SAND,
                                ("red_sand", "2") => crate::world::RED_SAND,
                                _ => panic!("Unsupported source tree tick row {l}"),
                            },
                        ));
                    }
                    "V" => {
                        let i = p[3].parse::<usize>().unwrap();
                        if i == 13 || i == 14 {
                            assert_eq!(p[4].parse::<i32>().unwrap(), if i == 13 { 26 } else { 27 });
                            birch_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 12 {
                            assert_eq!(p[4], "55");
                            tree_trace.insert(
                                (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        assert_eq!(crate::grass_gen::INDICES[i], p[4].parse::<i32>().unwrap());
                        grass_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                i,
                            ),
                            (
                                p[5].parse::<bool>().unwrap(),
                                p[6].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5].starts_with("Block{minecraft:birch_log}")
                            || p[5].starts_with("Block{minecraft:birch_leaves}")
                        {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                tree_trace, t.plain_tree_trace,
                "Original tree stage9 index 55 trace"
            );
            assert_eq!(
                birch_trace, t.birch_tree_trace,
                "Original birch stage9 RNG/order {region} {label}"
            );
            let req = t
                .plain_leaf_requests
                .iter()
                .copied()
                .zip(t.plain_leaf_species.iter().copied())
                .map(|((k, p), b)| (k, p, b))
                .collect::<Vec<_>>();
            if req != source_requests {
                queue_exact = false;
                let mut delta = BTreeMap::new();
                for &v in &req {
                    *delta.entry(v).or_insert(0i32) += 1;
                }
                for &v in &source_requests {
                    *delta.entry(v).or_insert(0i32) -= 1;
                }
                eprintln!(
                    "Q mismatch {region} {label} native={} source={} diff={:?}",
                    req.len(),
                    source_requests.len(),
                    delta
                        .iter()
                        .filter(|(_, n)| **n != 0)
                        .take(20)
                        .collect::<Vec<_>>()
                );
                if let Some((i, (a, b))) = req
                    .iter()
                    .zip(&source_requests)
                    .enumerate()
                    .find(|(_, (a, b))| a != b)
                {
                    eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")
                }
                let fmt = |v: &Vec<((i32, i32), (i32, i32, i32), NativeId)>| {
                    v.iter()
                        .map(|((cx, cz), (x, y, z), b)| format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n"))
                        .collect::<String>()
                };
                std::fs::write(
                    dir.join(format!("native-{region}{label}-requests.tsv")),
                    fmt(&req),
                )
                .unwrap();
            }
            assert_eq!(
                grass_trace, t.grass_trace,
                "stage9 grass RNG {region} {label}"
            );
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                    || crate::tall_grass::is_tall(b)
                    || crate::fern::is_large(b)
                    || matches!(
                        b,
                        crate::world::LOG | crate::world::LOG_X | crate::world::LOG_Z
                    )
                    || crate::birch_tree::log(b)
                    || crate::oak_leaves::is_leaf(b)
                    || crate::hive::profile(b).is_some()
                    || crate::decorators::is_decorator(b)
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            assert_eq!(got, posts, "Post order {region} {label}");
            count += grass_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_birch_combined={region}{label} stage9_grass_traces={} birch_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",
                grass_trace.len(),
                all.len(),
                posts.len(),
                source_requests.len(),
                source_requests
                    .iter()
                    .filter(|(_, _, id)| crate::falling::gravity_block(*id))
                    .count()
            );
        }
    }
    assert_eq!(large_count, 3201);
    assert_eq!(all_count, 52452);
    assert!(queue_exact, "Source leaf queue requires exact match");
    println!(
        "birch_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} large_cells={large_count}"
    );
}

#[test]
fn source_birch_tree_edge_gravity_pending_save_reopen_when_supplied() {
    let Ok(dir) = std::env::var("XYO_BIRCH_WORLDGEN_REFERENCE") else {
        return;
    };
    let table = std::path::PathBuf::from(dir).with_file_name("milestone-39dev-biome-reference");
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let open = |seed| SourceTerrain::open(&jar, None, &table, seed);
    let mut t = open(2641).unwrap().enable_v25().unwrap();
    for dx in [-1, 0, 1, 2] {
        for dz in -1..=1 {
            t.iron_origin((1110 + dx, 52 + dz)).unwrap();
        }
    }
    let exact = [(17751, 63, 821), (17752, 63, 822)];
    let got = t
        .plain_leaf_requests
        .iter()
        .copied()
        .zip(t.plain_leaf_species.iter().copied())
        .filter(|(_, id)| crate::falling::gravity_block(*id))
        .map(|((k, p), id)| (k, p, id))
        .collect::<Vec<_>>();
    assert_eq!(
        got,
        exact
            .into_iter()
            .map(|p| ((1109, 51), p, crate::world::GRAVEL))
            .collect::<Vec<_>>()
    );
    let mut w = crate::world::World::new_source(t);
    let p = crate::world::World::new(2641).spawn();
    let path = std::env::temp_dir().join(format!(
        "source-birch-edge-falling-{}.xyo",
        std::process::id()
    ));
    w.save(&path, &p).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    for (x, y, z) in exact {
        assert!(text.contains(&format!(
            "source_tree_leaf_request 1109 51 {x} {y} {z} {}",
            crate::world::GRAVEL
        )));
    }
    let (mut r, p) = crate::world::World::restore_with_source(&path, open).unwrap();
    w.flush_source_tree_runtime();
    r.flush_source_tree_runtime();
    assert_eq!(w.leaf_queue, r.leaf_queue);
    assert_eq!(w.falling, r.falling);
    assert_eq!(w.falling.pending.len(), 2);
    for (i, p) in exact.into_iter().enumerate() {
        assert_eq!(
            w.falling.pending.get(&(2, (i + 1) as u64)),
            Some(&(p, crate::world::GRAVEL))
        );
    }
    r.save(&path, &p).unwrap();
    let (r, _) = crate::world::World::restore_with_source(&path, open).unwrap();
    assert_eq!(w.falling, r.falling);
    assert_eq!(w.leaf_queue, r.leaf_queue);
    std::fs::remove_file(path).unwrap();
    println!(
        "source_birch_tree_edge_gravity_requests=2 source_delay_ticks=2 both_original_positions=true source_pending_and_runtime_queue_reopen_exact=true"
    );
}

#[test]
fn source_spruce_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_SPRUCE_WORLDGEN_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let mut queue_exact = true;
    let (mut count, mut all_count, mut large_count) = (0, 0, 0);
    for (region, ox, oz) in [
        ("taiga", 571, -80),
        ("snowy-taiga", 0, -464),
        ("old-pine", 886, 381),
        ("old-spruce", 108, 570),
        ("grove", -477, 397),
        ("snowy-plains", -189, -280),
    ] {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v26()
                .unwrap();
            let txt =
                std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();
            let mut freeze_trace = BTreeMap::new();
            let mut grass_trace = BTreeMap::new();
            let mut tree_trace = BTreeMap::new();
            let mut birch_trace = BTreeMap::new();
            let mut spruce_trace = BTreeMap::new();
            let mut source_requests = Vec::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "Q" => {
                        source_requests.push((
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<i32>().unwrap(),
                                p[4].parse::<i32>().unwrap(),
                                p[5].parse::<i32>().unwrap(),
                            ),
                            match (p[6], p[7]) {
                                ("birch_leaves", "1") => crate::birch_tree::LEAF_END,
                                ("spruce_leaves", "1") => crate::spruce_tree::LEAF_END,
                                ("farmland", "1") => crate::farmland_neighbor::KIND,
                                ("oak_leaves", "1") => crate::world::LEAVES,
                                ("gravel", "2") => crate::world::GRAVEL,
                                ("sand", "2") => crate::world::SAND,
                                ("red_sand", "2") => crate::world::RED_SAND,
                                _ => panic!("Unsupported source tree tick row {l}"),
                            },
                        ));
                    }
                    "V" => {
                        let i = p[3].parse::<usize>().unwrap();
                        if i >= 15 {
                            assert_eq!(p[4].parse::<i32>().unwrap(), [44, 45, 46, 47, 49][i - 15]);
                            spruce_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 13 || i == 14 {
                            assert_eq!(p[4].parse::<i32>().unwrap(), if i == 13 { 26 } else { 27 });
                            birch_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 12 {
                            assert_eq!(p[4], "55");
                            tree_trace.insert(
                                (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        assert_eq!(crate::grass_gen::INDICES[i], p[4].parse::<i32>().unwrap());
                        grass_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                i,
                            ),
                            (
                                p[5].parse::<bool>().unwrap(),
                                p[6].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5].starts_with("Block{minecraft:spruce_log}")
                            || p[5].starts_with("Block{minecraft:spruce_leaves}")
                        {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                tree_trace, t.plain_tree_trace,
                "Original tree stage9 index 55 trace"
            );
            assert_eq!(
                birch_trace, t.birch_tree_trace,
                "Original birch stage9 RNG/order {region} {label}"
            );
            assert_eq!(
                spruce_trace, t.spruce_tree_trace,
                "Original spruce stage9 RNG/order {region} {label}"
            );
            let req = t
                .plain_leaf_requests
                .iter()
                .copied()
                .zip(t.plain_leaf_species.iter().copied())
                .map(|((k, p), b)| (k, p, b))
                .collect::<Vec<_>>();
            if req != source_requests {
                queue_exact = false;
                let mut delta = BTreeMap::new();
                for &v in &req {
                    *delta.entry(v).or_insert(0i32) += 1;
                }
                for &v in &source_requests {
                    *delta.entry(v).or_insert(0i32) -= 1;
                }
                eprintln!(
                    "Q mismatch {region} {label} native={} source={} diff={:?}",
                    req.len(),
                    source_requests.len(),
                    delta
                        .iter()
                        .filter(|(_, n)| **n != 0)
                        .take(20)
                        .collect::<Vec<_>>()
                );
                if let Some((i, (a, b))) = req
                    .iter()
                    .zip(&source_requests)
                    .enumerate()
                    .find(|(_, (a, b))| a != b)
                {
                    eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")
                }
                let fmt = |v: &Vec<((i32, i32), (i32, i32, i32), NativeId)>| {
                    v.iter()
                        .map(|((cx, cz), (x, y, z), b)| format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n"))
                        .collect::<String>()
                };
                std::fs::write(
                    dir.join(format!("native-{region}{label}-requests.tsv")),
                    fmt(&req),
                )
                .unwrap();
            }
            assert_eq!(
                grass_trace, t.grass_trace,
                "stage9 grass RNG {region} {label}"
            );
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                    || crate::tall_grass::is_tall(b)
                    || crate::fern::is_large(b)
                    || matches!(
                        b,
                        crate::world::LOG | crate::world::LOG_X | crate::world::LOG_Z
                    )
                    || crate::birch_tree::log(b)
                    || crate::spruce_tree::log(b)
                    || crate::oak_leaves::is_leaf(b)
                    || crate::hive::profile(b).is_some()
                    || crate::decorators::is_decorator(b)
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            assert_eq!(got, posts, "Post order {region} {label}");
            count += grass_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_spruce_combined={region}{label} stage9_grass_traces={} spruce_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",
                grass_trace.len(),
                all.len(),
                posts.len(),
                source_requests.len(),
                source_requests
                    .iter()
                    .filter(|(_, _, id)| crate::falling::gravity_block(*id))
                    .count()
            );
        }
    }
    assert_eq!(large_count, 8188);
    assert_eq!(all_count, 139979);
    assert!(queue_exact, "Source leaf queue requires exact match");
    println!(
        "birch_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} large_cells={large_count}"
    );
}
#[test]
fn source_windswept_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_WINDSWEPT_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let mut queue_exact = true;
    let (mut count, mut all_count, mut large_count) = (0, 0, 0);
    for (region, ox, oz) in [
        ("hills", 890, -254),
        ("gravelly", 982, -397),
        ("hills-negative", 889, -252),
        ("hills-west", 876, -253),
        ("hills-high", 871, -253),
        ("hills-low", 885, -255),
        ("hills-gravelly-border", 982, -402),
    ] {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v27()
                .unwrap();
            let txt =
                std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();
            let mut freeze_trace = BTreeMap::new();
            let mut grass_trace = BTreeMap::new();
            let mut tree_trace = BTreeMap::new();
            let mut birch_trace = BTreeMap::new();
            let mut spruce_trace = BTreeMap::new();
            let mut source_requests = Vec::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "Q" => {
                        source_requests.push((
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<i32>().unwrap(),
                                p[4].parse::<i32>().unwrap(),
                                p[5].parse::<i32>().unwrap(),
                            ),
                            match (p[6], p[7]) {
                                ("birch_leaves", "1") => crate::birch_tree::LEAF_END,
                                ("spruce_leaves", "1") => crate::spruce_tree::LEAF_END,
                                ("farmland", "1") => crate::farmland_neighbor::KIND,
                                ("oak_leaves", "1") => crate::world::LEAVES,
                                ("gravel", "2") => crate::world::GRAVEL,
                                ("sand", "2") => crate::world::SAND,
                                ("red_sand", "2") => crate::world::RED_SAND,
                                _ => panic!("Unsupported source tree tick row {l}"),
                            },
                        ));
                    }
                    "V" => {
                        let i = p[3].parse::<usize>().unwrap();
                        if i >= 15 {
                            assert_eq!(
                                p[4].parse::<i32>().unwrap(),
                                [44, 45, 46, 47, 49, 48][i - 15]
                            );
                            spruce_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 13 || i == 14 {
                            assert_eq!(p[4].parse::<i32>().unwrap(), if i == 13 { 26 } else { 27 });
                            birch_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 12 {
                            assert_eq!(p[4], "55");
                            tree_trace.insert(
                                (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        assert_eq!(crate::grass_gen::INDICES[i], p[4].parse::<i32>().unwrap());
                        grass_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                i,
                            ),
                            (
                                p[5].parse::<bool>().unwrap(),
                                p[6].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if [
                            "Block{minecraft:spruce_log}",
                            "Block{minecraft:spruce_leaves}",
                            "Block{minecraft:oak_log}",
                            "Block{minecraft:oak_leaves}",
                        ]
                        .iter()
                        .any(|n| p[5].starts_with(n))
                        {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                tree_trace, t.plain_tree_trace,
                "Original tree stage9 index 55 trace"
            );
            assert_eq!(
                birch_trace, t.birch_tree_trace,
                "Original birch stage9 RNG/order {region} {label}"
            );
            assert_eq!(
                spruce_trace, t.spruce_tree_trace,
                "Original spruce stage9 RNG/order {region} {label}"
            );
            let req = t
                .plain_leaf_requests
                .iter()
                .copied()
                .zip(t.plain_leaf_species.iter().copied())
                .map(|((k, p), b)| (k, p, b))
                .collect::<Vec<_>>();
            if req != source_requests {
                queue_exact = false;
                let mut delta = BTreeMap::new();
                for &v in &req {
                    *delta.entry(v).or_insert(0i32) += 1;
                }
                for &v in &source_requests {
                    *delta.entry(v).or_insert(0i32) -= 1;
                }
                eprintln!(
                    "Q mismatch {region} {label} native={} source={} diff={:?}",
                    req.len(),
                    source_requests.len(),
                    delta
                        .iter()
                        .filter(|(_, n)| **n != 0)
                        .take(20)
                        .collect::<Vec<_>>()
                );
                if let Some((i, (a, b))) = req
                    .iter()
                    .zip(&source_requests)
                    .enumerate()
                    .find(|(_, (a, b))| a != b)
                {
                    eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")
                }
                let fmt = |v: &Vec<((i32, i32), (i32, i32, i32), NativeId)>| {
                    v.iter()
                        .map(|((cx, cz), (x, y, z), b)| format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n"))
                        .collect::<String>()
                };
                std::fs::write(
                    dir.join(format!("native-{region}{label}-requests.tsv")),
                    fmt(&req),
                )
                .unwrap();
            }
            assert_eq!(
                grass_trace, t.grass_trace,
                "stage9 grass RNG {region} {label}"
            );
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                    || crate::tall_grass::is_tall(b)
                    || crate::fern::is_large(b)
                    || matches!(
                        b,
                        crate::world::LOG | crate::world::LOG_X | crate::world::LOG_Z
                    )
                    || crate::birch_tree::log(b)
                    || crate::spruce_tree::log(b)
                    || crate::oak_leaves::is_leaf(b)
                    || crate::hive::profile(b).is_some()
                    || crate::decorators::vine(b).is_some()
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            assert_eq!(got, posts, "Post order {region} {label}");
            count += grass_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_windswept_combined={region}{label} stage9_grass_traces={} spruce_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",
                grass_trace.len(),
                all.len(),
                posts.len(),
                source_requests.len(),
                source_requests
                    .iter()
                    .filter(|(_, _, id)| crate::falling::gravity_block(*id))
                    .count()
            );
        }
    }
    assert_eq!(all_count, 137238);
    assert_eq!(large_count, 850);
    assert!(queue_exact, "Source leaf queue requires exact match");
    println!(
        "windswept_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} large_cells={large_count}"
    );
}

#[test]
fn source_flower_forest_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_FLOWER_FOREST_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let mut queue_exact = true;
    let (mut count, mut all_count, mut large_count) = (0, 0, 0);
    for (region, ox, oz) in [
        ("flower-east", 1111, 596),
        ("flower-low", 158, -305),
        ("flower-west", -223, -623),
        ("flower-hive", 1111, 595),
    ] {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v28()
                .unwrap();
            let txt =
                std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();
            let mut freeze_trace = BTreeMap::new();
            let mut grass_trace = BTreeMap::new();
            let mut tree_trace = BTreeMap::new();
            let mut birch_trace = BTreeMap::new();
            let mut spruce_trace = BTreeMap::new();
            let mut source_requests = Vec::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            let mut expected_hives = BTreeMap::new();
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "H" => {
                        let pos = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        let n = p[4].parse::<usize>().unwrap();
                        let occupied_ticks = p[5..]
                            .iter()
                            .map(|v| {
                                let (a, b) = v.split_once(',').unwrap();
                                (a.parse::<u16>().unwrap(), b.parse::<u16>().unwrap())
                            })
                            .collect::<Vec<_>>();
                        assert_eq!(n, occupied_ticks.len());
                        expected_hives.insert(
                            pos,
                            crate::oak_tree::HivePlan {
                                pos,
                                occupied_ticks,
                            },
                        );
                    }
                    "Q" => {
                        source_requests.push((
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<i32>().unwrap(),
                                p[4].parse::<i32>().unwrap(),
                                p[5].parse::<i32>().unwrap(),
                            ),
                            match (p[6], p[7]) {
                                ("birch_leaves", "1") => crate::birch_tree::LEAF_END,
                                ("spruce_leaves", "1") => crate::spruce_tree::LEAF_END,
                                ("farmland", "1") => crate::farmland_neighbor::KIND,
                                ("oak_leaves", "1") => crate::world::LEAVES,
                                ("gravel", "2") => crate::world::GRAVEL,
                                ("sand", "2") => crate::world::SAND,
                                ("red_sand", "2") => crate::world::RED_SAND,
                                _ => panic!("Unsupported source tree tick row {l}"),
                            },
                        ));
                    }
                    "V" => {
                        let i = p[3].parse::<usize>().unwrap();
                        if i >= 15 {
                            assert_eq!(
                                p[4].parse::<i32>().unwrap(),
                                [44, 45, 46, 47, 49, 48, 22][i - 15]
                            );
                            spruce_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 13 || i == 14 {
                            assert_eq!(p[4].parse::<i32>().unwrap(), if i == 13 { 26 } else { 27 });
                            birch_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 12 {
                            assert_eq!(p[4], "55");
                            tree_trace.insert(
                                (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        assert_eq!(crate::grass_gen::INDICES[i], p[4].parse::<i32>().unwrap());
                        grass_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                i,
                            ),
                            (
                                p[5].parse::<bool>().unwrap(),
                                p[6].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if [
                            "Block{minecraft:spruce_log}",
                            "Block{minecraft:spruce_leaves}",
                            "Block{minecraft:oak_log}",
                            "Block{minecraft:oak_leaves}",
                            "Block{minecraft:birch_log}",
                            "Block{minecraft:birch_leaves}",
                        ]
                        .iter()
                        .any(|n| p[5].starts_with(n))
                        {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                tree_trace, t.plain_tree_trace,
                "Original tree stage9 index 55 trace"
            );
            assert_eq!(
                birch_trace, t.birch_tree_trace,
                "Original birch stage9 RNG/order {region} {label}"
            );
            assert_eq!(
                spruce_trace, t.spruce_tree_trace,
                "Original spruce stage9 RNG/order {region} {label}"
            );
            let req = t
                .plain_leaf_requests
                .iter()
                .copied()
                .zip(t.plain_leaf_species.iter().copied())
                .map(|((k, p), b)| (k, p, b))
                .collect::<Vec<_>>();
            if req != source_requests {
                queue_exact = false;
                let mut delta = BTreeMap::new();
                for &v in &req {
                    *delta.entry(v).or_insert(0i32) += 1;
                }
                for &v in &source_requests {
                    *delta.entry(v).or_insert(0i32) -= 1;
                }
                eprintln!(
                    "Q mismatch {region} {label} native={} source={} diff={:?}",
                    req.len(),
                    source_requests.len(),
                    delta
                        .iter()
                        .filter(|(_, n)| **n != 0)
                        .take(20)
                        .collect::<Vec<_>>()
                );
                if let Some((i, (a, b))) = req
                    .iter()
                    .zip(&source_requests)
                    .enumerate()
                    .find(|(_, (a, b))| a != b)
                {
                    eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")
                }
                let fmt = |v: &Vec<((i32, i32), (i32, i32, i32), NativeId)>| {
                    v.iter()
                        .map(|((cx, cz), (x, y, z), b)| format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n"))
                        .collect::<String>()
                };
                std::fs::write(
                    dir.join(format!("native-{region}{label}-requests.tsv")),
                    fmt(&req),
                )
                .unwrap();
            }
            assert_eq!(
                grass_trace, t.grass_trace,
                "stage9 grass RNG {region} {label}"
            );
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                    || crate::tall_grass::is_tall(b)
                    || crate::fern::is_large(b)
                    || matches!(
                        b,
                        crate::world::LOG | crate::world::LOG_X | crate::world::LOG_Z
                    )
                    || crate::birch_tree::log(b)
                    || crate::spruce_tree::log(b)
                    || crate::oak_leaves::is_leaf(b)
                    || crate::hive::profile(b).is_some()
                    || crate::decorators::vine(b).is_some()
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            let actual_hives = t
                .plain_hives
                .iter()
                .filter(|(p, _)| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .map(|(p, h)| (*p, h.clone()))
                .collect::<BTreeMap<_, _>>();
            assert_eq!(
                actual_hives, expected_hives,
                "Source nest occupant payload {region} {label}"
            );
            assert_eq!(got, posts, "Post order {region} {label}");
            count += grass_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_flower_forest_combined={region}{label} stage9_grass_traces={} tree_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",
                grass_trace.len(),
                all.len(),
                posts.len(),
                source_requests.len(),
                source_requests
                    .iter()
                    .filter(|(_, _, id)| crate::falling::gravity_block(*id))
                    .count()
            );
        }
    }
    assert_eq!(all_count, 102518);
    assert_eq!(large_count, 5351);
    assert!(queue_exact, "Source leaf queue requires exact match");
    println!(
        "flower_forest_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} large_cells={large_count}"
    );
}

#[test]
fn source_forest_flowers_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_FOREST_FLOWER_WORLDGEN_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let mut queue_exact = true;
    let (mut count, mut all_count, mut large_count, mut flower_count) = (0, 0, 0, 0);
    for (region, ox, oz) in [
        ("flower-east", 1111, 596),
        ("flower-low", 158, -305),
        ("flower-west", -223, -623),
        ("flower-hive", 1111, 595),
    ] {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v29()
                .unwrap();
            let txt =
                std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();
            let mut freeze_trace = BTreeMap::new();
            let mut grass_trace = BTreeMap::new();
            let mut tree_trace = BTreeMap::new();
            let mut birch_trace = BTreeMap::new();
            let mut spruce_trace = BTreeMap::new();
            let mut source_requests = Vec::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            let mut expected_hives = BTreeMap::new();
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "H" => {
                        let pos = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        let n = p[4].parse::<usize>().unwrap();
                        let occupied_ticks = p[5..]
                            .iter()
                            .map(|v| {
                                let (a, b) = v.split_once(',').unwrap();
                                (a.parse::<u16>().unwrap(), b.parse::<u16>().unwrap())
                            })
                            .collect::<Vec<_>>();
                        assert_eq!(n, occupied_ticks.len());
                        expected_hives.insert(
                            pos,
                            crate::oak_tree::HivePlan {
                                pos,
                                occupied_ticks,
                            },
                        );
                    }
                    "Q" => {
                        source_requests.push((
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<i32>().unwrap(),
                                p[4].parse::<i32>().unwrap(),
                                p[5].parse::<i32>().unwrap(),
                            ),
                            match (p[6], p[7]) {
                                ("birch_leaves", "1") => crate::birch_tree::LEAF_END,
                                ("spruce_leaves", "1") => crate::spruce_tree::LEAF_END,
                                ("farmland", "1") => crate::farmland_neighbor::KIND,
                                ("oak_leaves", "1") => crate::world::LEAVES,
                                ("gravel", "2") => crate::world::GRAVEL,
                                ("sand", "2") => crate::world::SAND,
                                ("red_sand", "2") => crate::world::RED_SAND,
                                _ => panic!("Unsupported source tree tick row {l}"),
                            },
                        ));
                    }
                    "V" => {
                        let i = p[3].parse::<usize>().unwrap();
                        if i >= 15 {
                            assert_eq!(
                                p[4].parse::<i32>().unwrap(),
                                [44, 45, 46, 47, 49, 48, 22, 21][i - 15]
                            );
                            spruce_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 13 || i == 14 {
                            assert_eq!(p[4].parse::<i32>().unwrap(), if i == 13 { 26 } else { 27 });
                            birch_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 12 {
                            assert_eq!(p[4], "55");
                            tree_trace.insert(
                                (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        assert_eq!(crate::grass_gen::INDICES[i], p[4].parse::<i32>().unwrap());
                        grass_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                i,
                            ),
                            (
                                p[5].parse::<bool>().unwrap(),
                                p[6].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5].contains("lilac")
                            || p[5].contains("rose_bush")
                            || p[5].contains("peony")
                            || p[5].contains("lily_of_the_valley")
                        {
                            flower_count += 1;
                        }
                        if [
                            "Block{minecraft:spruce_log}",
                            "Block{minecraft:spruce_leaves}",
                            "Block{minecraft:oak_log}",
                            "Block{minecraft:oak_leaves}",
                            "Block{minecraft:birch_log}",
                            "Block{minecraft:birch_leaves}",
                        ]
                        .iter()
                        .any(|n| p[5].starts_with(n))
                        {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                tree_trace, t.plain_tree_trace,
                "Original tree stage9 index 55 trace"
            );
            assert_eq!(
                birch_trace, t.birch_tree_trace,
                "Original birch stage9 RNG/order {region} {label}"
            );
            assert_eq!(
                spruce_trace, t.spruce_tree_trace,
                "Original spruce stage9 RNG/order {region} {label}"
            );
            let req = t
                .plain_leaf_requests
                .iter()
                .copied()
                .zip(t.plain_leaf_species.iter().copied())
                .map(|((k, p), b)| (k, p, b))
                .collect::<Vec<_>>();
            if req != source_requests {
                queue_exact = false;
                let mut delta = BTreeMap::new();
                for &v in &req {
                    *delta.entry(v).or_insert(0i32) += 1;
                }
                for &v in &source_requests {
                    *delta.entry(v).or_insert(0i32) -= 1;
                }
                eprintln!(
                    "Q mismatch {region} {label} native={} source={} diff={:?}",
                    req.len(),
                    source_requests.len(),
                    delta
                        .iter()
                        .filter(|(_, n)| **n != 0)
                        .take(20)
                        .collect::<Vec<_>>()
                );
                if let Some((i, (a, b))) = req
                    .iter()
                    .zip(&source_requests)
                    .enumerate()
                    .find(|(_, (a, b))| a != b)
                {
                    eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")
                }
                let fmt = |v: &Vec<((i32, i32), (i32, i32, i32), NativeId)>| {
                    v.iter()
                        .map(|((cx, cz), (x, y, z), b)| format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n"))
                        .collect::<String>()
                };
                std::fs::write(
                    dir.join(format!("native-{region}{label}-requests.tsv")),
                    fmt(&req),
                )
                .unwrap();
            }
            assert_eq!(
                grass_trace, t.grass_trace,
                "stage9 grass RNG {region} {label}"
            );
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                    || crate::tall_grass::is_tall(b)
                    || crate::fern::is_large(b)
                    || crate::forest_flower::is_tall(b)
                    || matches!(
                        b,
                        crate::world::LOG | crate::world::LOG_X | crate::world::LOG_Z
                    )
                    || crate::birch_tree::log(b)
                    || crate::spruce_tree::log(b)
                    || crate::oak_leaves::is_leaf(b)
                    || crate::hive::profile(b).is_some()
                    || crate::decorators::vine(b).is_some()
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            let actual_hives = t
                .plain_hives
                .iter()
                .filter(|(p, _)| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .map(|(p, h)| (*p, h.clone()))
                .collect::<BTreeMap<_, _>>();
            assert_eq!(
                actual_hives, expected_hives,
                "Source nest occupant payload {region} {label}"
            );
            assert_eq!(got, posts, "Post order {region} {label}");
            count += grass_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_forest_flowers_combined={region}{label} stage9_grass_traces={} tree_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",
                grass_trace.len(),
                all.len(),
                posts.len(),
                source_requests.len(),
                source_requests
                    .iter()
                    .filter(|(_, _, id)| crate::falling::gravity_block(*id))
                    .count()
            );
        }
    }
    assert_eq!(all_count, 102506);
    assert_eq!(large_count, 5281);
    assert_eq!(flower_count, 64);
    assert!(queue_exact, "Source leaf queue requires exact match");
    println!(
        "forest_flowers_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} tree_cells={large_count} flower_cells={flower_count}"
    );
}

/// Original fixed-seed flower_flower_forest NoiseProvider uses a LegacyRandomSource
/// positional factory (not the normal world-seed Xoroshiro registry path).
pub struct SourceFlowerNoise(Normal);
impl SourceFlowerNoise {
    pub const NAMES: [&'static str; 11] = [
        "dandelion",
        "poppy",
        "allium",
        "azure_bluet",
        "red_tulip",
        "orange_tulip",
        "white_tulip",
        "pink_tulip",
        "oxeye_daisy",
        "cornflower",
        "lily_of_the_valley",
    ];
    pub fn load(r: &mut crate::assets::Reference) -> Result<Self> {
        let p =
            r.base_json("data/minecraft/worldgen/block_state_provider/flower_flower_forest.json")?;
        let states = Self::NAMES
            .iter()
            .map(|n| format!("minecraft:{n}"))
            .collect::<Vec<_>>();
        if p != serde_json::json!({"type":"minecraft:noise","noise":{"base_amplitude":0.955388882960065,"base_octave":0},"scale":0.020833334,"seed":2345,"states":states})
        {
            return Err("Unexpected original flower noise provider".into());
        }
        fn next_long(r: &mut LegacyBiomeRandom) -> u64 {
            let a = r.bits(32) as i32 as i64;
            let b = r.bits(32) as i32 as i64;
            a.wrapping_shl(32).wrapping_add(b) as u64
        }
        fn perlin(seed: u64) -> Perlin {
            let mut r = LegacyBiomeRandom::new(seed);
            let offset = std::array::from_fn(|_| {
                let a = r.bits(26) as u64;
                let b = r.bits(27) as u64;
                ((a << 27) + b) as f64 / 9007199254740992. * 256.
            });
            let mut perm = std::array::from_fn(|i| i as u8);
            for i in 0..256 {
                let j = i + r.int((256 - i) as u32) as usize;
                perm.swap(i, j);
            }
            Perlin { offset, perm }
        }
        let mut root = LegacyBiomeRandom::new(2345);
        let hash = "octave_0"
            .encode_utf16()
            .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(c as i32)) as i64
            as u64;
        let a = next_long(&mut root) ^ hash;
        let b = next_long(&mut root) ^ hash;
        let amp = 0.955388882960065f64;
        let sd = (0.2702247831245211 * amp).powi(2).sqrt();
        let norm = amp * 0.3333333333333333 / (sd * 2f64.sqrt());
        let v = (norm * amp) as f32;
        Ok(Self(Normal {
            layers: vec![(perlin(a), 1., v), (perlin(b), 1.0181268882175227, v)],
        }))
    }
    pub fn noise(&self, p: (i32, i32, i32)) -> f32 {
        let s = 0.020833334f32 as f64;
        self.0.get(p.0 as f64 * s, p.1 as f64 * s, p.2 as f64 * s)
    }
    pub fn name(&self, p: (i32, i32, i32)) -> &'static str {
        let n = self.noise(p);
        Self::NAMES[(((1. + n) / 2.).clamp(0., 0.9999) * 11.) as usize]
    }
}
#[test]
fn source_flower_noise_provider_when_supplied() {
    let Ok(d) = std::env::var("XYO_FLOWER_NOISE_REFERENCE") else {
        return;
    };
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let f = SourceFlowerNoise::load(&mut r).unwrap();
    let mut count = 0;
    let mut kinds = std::collections::BTreeSet::new();
    for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-flower-noise.tsv"))
        .unwrap()
        .lines()
    {
        let p = l.split('\t').collect::<Vec<_>>();
        if p[0] != "N" {
            continue;
        }
        let at = (
            p[1].parse().unwrap(),
            p[2].parse().unwrap(),
            p[3].parse().unwrap(),
        );
        let expected = u32::from_str_radix(p[4], 16).unwrap();
        let got = f.noise(at);
        assert_eq!(
            got.to_bits(),
            expected,
            "{l} got={got} expected={}",
            f32::from_bits(expected)
        );
        assert_eq!(f.name(at), p[5], "{l}");
        kinds.insert(f.name(at));
        count += 1
    }
    assert_eq!(count, 16384);
    assert_eq!(kinds.len(), 11);
    println!(
        "source_flower_noise_coordinates={count} source_float_bits_exact=true source_state_selection_exact=true all_flower_types={}",
        kinds.len()
    );
}

#[test]
fn source_noise_flowers_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_NOISE_FLOWER_WORLDGEN_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let mut queue_exact = true;
    let (mut count, mut all_count, mut large_count, mut flower_count) = (0, 0, 0, 0);
    for (region, ox, oz) in [
        ("flower-east", 1111, 596),
        ("flower-low", 158, -305),
        ("flower-west", -223, -623),
        ("flower-hive", 1111, 595),
    ] {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v30()
                .unwrap();
            let txt =
                std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();
            let mut freeze_trace = BTreeMap::new();
            let mut grass_trace = BTreeMap::new();
            let mut tree_trace = BTreeMap::new();
            let mut birch_trace = BTreeMap::new();
            let mut spruce_trace = BTreeMap::new();
            let mut source_requests = Vec::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            let mut expected_hives = BTreeMap::new();
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "H" => {
                        let pos = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        let n = p[4].parse::<usize>().unwrap();
                        let occupied_ticks = p[5..]
                            .iter()
                            .map(|v| {
                                let (a, b) = v.split_once(',').unwrap();
                                (a.parse::<u16>().unwrap(), b.parse::<u16>().unwrap())
                            })
                            .collect::<Vec<_>>();
                        assert_eq!(n, occupied_ticks.len());
                        expected_hives.insert(
                            pos,
                            crate::oak_tree::HivePlan {
                                pos,
                                occupied_ticks,
                            },
                        );
                    }
                    "Q" => {
                        source_requests.push((
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<i32>().unwrap(),
                                p[4].parse::<i32>().unwrap(),
                                p[5].parse::<i32>().unwrap(),
                            ),
                            match (p[6], p[7]) {
                                ("birch_leaves", "1") => crate::birch_tree::LEAF_END,
                                ("spruce_leaves", "1") => crate::spruce_tree::LEAF_END,
                                ("farmland", "1") => crate::farmland_neighbor::KIND,
                                ("oak_leaves", "1") => crate::world::LEAVES,
                                ("gravel", "2") => crate::world::GRAVEL,
                                ("sand", "2") => crate::world::SAND,
                                ("red_sand", "2") => crate::world::RED_SAND,
                                _ => panic!("Unsupported source tree tick row {l}"),
                            },
                        ));
                    }
                    "V" => {
                        let i = p[3].parse::<usize>().unwrap();
                        if i >= 15 {
                            assert_eq!(
                                p[4].parse::<i32>().unwrap(),
                                [44, 45, 46, 47, 49, 48, 22, 21, 23][i - 15]
                            );
                            spruce_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 13 || i == 14 {
                            assert_eq!(p[4].parse::<i32>().unwrap(), if i == 13 { 26 } else { 27 });
                            birch_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 12 {
                            assert_eq!(p[4], "55");
                            tree_trace.insert(
                                (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        assert_eq!(crate::grass_gen::INDICES[i], p[4].parse::<i32>().unwrap());
                        grass_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                i,
                            ),
                            (
                                p[5].parse::<bool>().unwrap(),
                                p[6].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5].contains("lilac")
                            || p[5].contains("rose_bush")
                            || p[5].contains("peony")
                            || p[5].contains("lily_of_the_valley")
                        {
                            flower_count += 1;
                        }
                        if [
                            "Block{minecraft:spruce_log}",
                            "Block{minecraft:spruce_leaves}",
                            "Block{minecraft:oak_log}",
                            "Block{minecraft:oak_leaves}",
                            "Block{minecraft:birch_log}",
                            "Block{minecraft:birch_leaves}",
                        ]
                        .iter()
                        .any(|n| p[5].starts_with(n))
                        {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                tree_trace, t.plain_tree_trace,
                "Original tree stage9 index 55 trace"
            );
            assert_eq!(
                birch_trace, t.birch_tree_trace,
                "Original birch stage9 RNG/order {region} {label}"
            );
            assert_eq!(
                spruce_trace, t.spruce_tree_trace,
                "Original spruce stage9 RNG/order {region} {label}"
            );
            let req = t
                .plain_leaf_requests
                .iter()
                .copied()
                .zip(t.plain_leaf_species.iter().copied())
                .map(|((k, p), b)| (k, p, b))
                .collect::<Vec<_>>();
            if req != source_requests {
                queue_exact = false;
                let mut delta = BTreeMap::new();
                for &v in &req {
                    *delta.entry(v).or_insert(0i32) += 1;
                }
                for &v in &source_requests {
                    *delta.entry(v).or_insert(0i32) -= 1;
                }
                eprintln!(
                    "Q mismatch {region} {label} native={} source={} diff={:?}",
                    req.len(),
                    source_requests.len(),
                    delta
                        .iter()
                        .filter(|(_, n)| **n != 0)
                        .take(20)
                        .collect::<Vec<_>>()
                );
                if let Some((i, (a, b))) = req
                    .iter()
                    .zip(&source_requests)
                    .enumerate()
                    .find(|(_, (a, b))| a != b)
                {
                    eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")
                }
                let fmt = |v: &Vec<((i32, i32), (i32, i32, i32), NativeId)>| {
                    v.iter()
                        .map(|((cx, cz), (x, y, z), b)| format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n"))
                        .collect::<String>()
                };
                std::fs::write(
                    dir.join(format!("native-{region}{label}-requests.tsv")),
                    fmt(&req),
                )
                .unwrap();
            }
            assert_eq!(
                grass_trace, t.grass_trace,
                "stage9 grass RNG {region} {label}"
            );
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                    || crate::tall_grass::is_tall(b)
                    || crate::fern::is_large(b)
                    || crate::forest_flower::is_tall(b)
                    || matches!(
                        b,
                        crate::world::LOG | crate::world::LOG_X | crate::world::LOG_Z
                    )
                    || crate::birch_tree::log(b)
                    || crate::spruce_tree::log(b)
                    || crate::oak_leaves::is_leaf(b)
                    || crate::hive::profile(b).is_some()
                    || crate::decorators::vine(b).is_some()
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            let actual_hives = t
                .plain_hives
                .iter()
                .filter(|(p, _)| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .map(|(p, h)| (*p, h.clone()))
                .collect::<BTreeMap<_, _>>();
            assert_eq!(
                actual_hives, expected_hives,
                "Source nest occupant payload {region} {label}"
            );
            assert_eq!(got, posts, "Post order {region} {label}");
            count += grass_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_noise_flowers_combined={region}{label} stage9_grass_traces={} tree_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",
                grass_trace.len(),
                all.len(),
                posts.len(),
                source_requests.len(),
                source_requests
                    .iter()
                    .filter(|(_, _, id)| crate::falling::gravity_block(*id))
                    .count()
            );
        }
    }
    assert!(all_count > 100000 && large_count > 5000 && flower_count > 0);
    assert!(queue_exact, "Source leaf queue requires exact match");
    println!(
        "noise_flowers_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} tree_cells={large_count} flower_cells={flower_count}"
    );
}
#[test]
fn source_moss_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_MOSS_WORLDGEN_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let mut queue_exact = true;
    let (mut count, mut all_count, mut large_count, mut flower_count) = (0, 0, 0, 0);
    for (region, ox, oz) in [
        ("moss-lush", 444, 212),
        ("moss-pale", 232, -56),
        ("moss-pale-west", -360, -376),
    ] {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v31()
                .unwrap();
            let txt =
                std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();
            let mut freeze_trace = BTreeMap::new();
            let mut grass_trace = BTreeMap::new();
            let mut tree_trace = BTreeMap::new();
            let mut birch_trace = BTreeMap::new();
            let mut spruce_trace = BTreeMap::new();
            let mut source_requests = Vec::new();
            let mut region_trace = BTreeMap::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            let mut expected_hives = BTreeMap::new();
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "M" => {
                        region_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            p[3].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "H" => {
                        let pos = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        let n = p[4].parse::<usize>().unwrap();
                        let occupied_ticks = p[5..]
                            .iter()
                            .map(|v| {
                                let (a, b) = v.split_once(',').unwrap();
                                (a.parse::<u16>().unwrap(), b.parse::<u16>().unwrap())
                            })
                            .collect::<Vec<_>>();
                        assert_eq!(n, occupied_ticks.len());
                        expected_hives.insert(
                            pos,
                            crate::oak_tree::HivePlan {
                                pos,
                                occupied_ticks,
                            },
                        );
                    }
                    "Q" => {
                        source_requests.push((
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<i32>().unwrap(),
                                p[4].parse::<i32>().unwrap(),
                                p[5].parse::<i32>().unwrap(),
                            ),
                            match (p[6], p[7]) {
                                ("birch_leaves", "1") => crate::birch_tree::LEAF_END,
                                ("spruce_leaves", "1") => crate::spruce_tree::LEAF_END,
                                ("farmland", "1") => crate::farmland_neighbor::KIND,
                                ("oak_leaves", "1") => crate::world::LEAVES,
                                ("gravel", "2") => crate::world::GRAVEL,
                                ("sand", "2") => crate::world::SAND,
                                ("red_sand", "2") => crate::world::RED_SAND,
                                _ => panic!("Unsupported source tree tick row {l}"),
                            },
                        ));
                    }
                    "V" => {
                        let i = p[3].parse::<usize>().unwrap();
                        if i >= 15 {
                            assert_eq!(
                                p[4].parse::<i32>().unwrap(),
                                [44, 45, 46, 47, 49, 48, 22, 21, 23, 17, 33][i - 15]
                            );
                            spruce_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 13 || i == 14 {
                            assert_eq!(p[4].parse::<i32>().unwrap(), if i == 13 { 26 } else { 27 });
                            birch_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 12 {
                            assert_eq!(p[4], "55");
                            tree_trace.insert(
                                (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        assert_eq!(crate::grass_gen::INDICES[i], p[4].parse::<i32>().unwrap());
                        grass_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                i,
                            ),
                            (
                                p[5].parse::<bool>().unwrap(),
                                p[6].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5].contains("moss_block") || p[5].contains("moss_carpet") {
                            flower_count += 1;
                        }
                        if [
                            "Block{minecraft:spruce_log}",
                            "Block{minecraft:spruce_leaves}",
                            "Block{minecraft:oak_log}",
                            "Block{minecraft:oak_leaves}",
                            "Block{minecraft:birch_log}",
                            "Block{minecraft:birch_leaves}",
                        ]
                        .iter()
                        .any(|n| p[5].starts_with(n))
                        {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            let mossdiff = spruce_trace
                .iter()
                .filter(|(k, v)| t.spruce_tree_trace.get(k) != Some(v))
                .collect::<Vec<_>>();
            let regiondiff = region_trace
                .iter()
                .filter(|(k, v)| t.moss_region_trace.get(k) != Some(v))
                .collect::<Vec<_>>();
            let ore_diff = old_trace
                .iter()
                .filter(|(k, v)| t.iron_trace.get(k) != Some(v))
                .collect::<Vec<_>>();
            eprintln!(
                "Moss trace diagnostic {region} {label} moss={mossdiff:?} region={regiondiff:?} ore={ore_diff:?}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                tree_trace, t.plain_tree_trace,
                "Original tree stage9 index 55 trace"
            );
            assert_eq!(
                birch_trace, t.birch_tree_trace,
                "Original birch stage9 RNG/order {region} {label}"
            );
            assert_eq!(
                region_trace, t.moss_region_trace,
                "Original region RNG {region} {label}"
            );
            assert_eq!(
                spruce_trace, t.spruce_tree_trace,
                "Original spruce stage9 RNG/order {region} {label}"
            );
            let req = t
                .plain_leaf_requests
                .iter()
                .copied()
                .zip(t.plain_leaf_species.iter().copied())
                .map(|((k, p), b)| (k, p, b))
                .collect::<Vec<_>>();
            if req != source_requests {
                queue_exact = false;
                let mut delta = BTreeMap::new();
                for &v in &req {
                    *delta.entry(v).or_insert(0i32) += 1;
                }
                for &v in &source_requests {
                    *delta.entry(v).or_insert(0i32) -= 1;
                }
                eprintln!(
                    "Q mismatch {region} {label} native={} source={} diff={:?}",
                    req.len(),
                    source_requests.len(),
                    delta
                        .iter()
                        .filter(|(_, n)| **n != 0)
                        .take(20)
                        .collect::<Vec<_>>()
                );
                if let Some((i, (a, b))) = req
                    .iter()
                    .zip(&source_requests)
                    .enumerate()
                    .find(|(_, (a, b))| a != b)
                {
                    eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")
                }
                let fmt = |v: &Vec<((i32, i32), (i32, i32, i32), NativeId)>| {
                    v.iter()
                        .map(|((cx, cz), (x, y, z), b)| format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n"))
                        .collect::<String>()
                };
                std::fs::write(
                    dir.join(format!("native-{region}{label}-requests.tsv")),
                    fmt(&req),
                )
                .unwrap();
            }
            assert_eq!(
                grass_trace, t.grass_trace,
                "stage9 grass RNG {region} {label}"
            );
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                    || crate::tall_grass::is_tall(b)
                    || crate::fern::is_large(b)
                    || crate::forest_flower::is_tall(b)
                    || crate::pale_carpet::decode(b).is_some()
                    || matches!(
                        b,
                        crate::world::LOG | crate::world::LOG_X | crate::world::LOG_Z
                    )
                    || crate::birch_tree::log(b)
                    || crate::spruce_tree::log(b)
                    || crate::oak_leaves::is_leaf(b)
                    || crate::hive::profile(b).is_some()
                    || crate::decorators::vine(b).is_some()
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            let actual_hives = t
                .plain_hives
                .iter()
                .filter(|(p, _)| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .map(|(p, h)| (*p, h.clone()))
                .collect::<BTreeMap<_, _>>();
            assert_eq!(
                actual_hives, expected_hives,
                "Source nest occupant payload {region} {label}"
            );
            assert_eq!(got, posts, "Post order {region} {label}");
            count += grass_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_moss_combined={region}{label} stage9_grass_traces={} tree_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",
                grass_trace.len(),
                all.len(),
                posts.len(),
                source_requests.len(),
                source_requests
                    .iter()
                    .filter(|(_, _, id)| crate::falling::gravity_block(*id))
                    .count()
            );
        }
    }
    assert!(all_count > 0 && flower_count > 0);
    assert!(queue_exact, "Source leaf queue requires exact match");
    println!(
        "moss_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} tree_cells={large_count} moss_cells={flower_count}"
    );
}
/// WorldGenRegion's original positional random stream is separate from feature RNG.
pub fn region_random(world_seed: u64, p: [i32; 3]) -> Xoroshiro {
    let mut root = Xoroshiro::new(world_seed);
    let mut named = root
        .fork_positional()
        .named("minecraft:worldgen_region_random");
    rng_at(named.fork_positional(), p)
}

#[test]
fn source_ceiling_moss_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_CEILING_MOSS_WORLDGEN_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let mut queue_exact = true;
    let (mut count, mut all_count, mut large_count, mut flower_count) = (0, 0, 0, 0);
    for (region, ox, oz) in [
        ("ceiling-moss-lush", 444, 212),
        ("ceiling-moss-pale", 232, -56),
        ("ceiling-moss-pale-west", -360, -376),
    ] {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v32()
                .unwrap();
            let txt =
                std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();
            let mut freeze_trace = BTreeMap::new();
            let mut grass_trace = BTreeMap::new();
            let mut tree_trace = BTreeMap::new();
            let mut birch_trace = BTreeMap::new();
            let mut spruce_trace = BTreeMap::new();
            let mut source_requests = Vec::new();
            let mut region_trace = BTreeMap::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            let mut expected_hives = BTreeMap::new();
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "M" => {
                        region_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            p[3].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "H" => {
                        let pos = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        let n = p[4].parse::<usize>().unwrap();
                        let occupied_ticks = p[5..]
                            .iter()
                            .map(|v| {
                                let (a, b) = v.split_once(',').unwrap();
                                (a.parse::<u16>().unwrap(), b.parse::<u16>().unwrap())
                            })
                            .collect::<Vec<_>>();
                        assert_eq!(n, occupied_ticks.len());
                        expected_hives.insert(
                            pos,
                            crate::oak_tree::HivePlan {
                                pos,
                                occupied_ticks,
                            },
                        );
                    }
                    "Q" => {
                        source_requests.push((
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<i32>().unwrap(),
                                p[4].parse::<i32>().unwrap(),
                                p[5].parse::<i32>().unwrap(),
                            ),
                            match (p[6], p[7]) {
                                ("birch_leaves", "1") => crate::birch_tree::LEAF_END,
                                ("spruce_leaves", "1") => crate::spruce_tree::LEAF_END,
                                ("farmland", "1") => crate::farmland_neighbor::KIND,
                                ("oak_leaves", "1") => crate::world::LEAVES,
                                ("gravel", "2") => crate::world::GRAVEL,
                                ("sand", "2") => crate::world::SAND,
                                ("red_sand", "2") => crate::world::RED_SAND,
                                _ => panic!("Unsupported source tree tick row {l}"),
                            },
                        ));
                    }
                    "V" => {
                        let i = p[3].parse::<usize>().unwrap();
                        if i >= 15 {
                            assert_eq!(
                                p[4].parse::<i32>().unwrap(),
                                [44, 45, 46, 47, 49, 48, 22, 21, 23, 17, 33, 30][i - 15]
                            );
                            spruce_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 13 || i == 14 {
                            assert_eq!(p[4].parse::<i32>().unwrap(), if i == 13 { 26 } else { 27 });
                            birch_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 12 {
                            assert_eq!(p[4], "55");
                            tree_trace.insert(
                                (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        assert_eq!(crate::grass_gen::INDICES[i], p[4].parse::<i32>().unwrap());
                        grass_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                i,
                            ),
                            (
                                p[5].parse::<bool>().unwrap(),
                                p[6].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if p[5].contains("moss_block") || p[5].contains("moss_carpet") {
                            flower_count += 1;
                        }
                        if [
                            "Block{minecraft:spruce_log}",
                            "Block{minecraft:spruce_leaves}",
                            "Block{minecraft:oak_log}",
                            "Block{minecraft:oak_leaves}",
                            "Block{minecraft:birch_log}",
                            "Block{minecraft:birch_leaves}",
                        ]
                        .iter()
                        .any(|n| p[5].starts_with(n))
                        {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            let mossdiff = spruce_trace
                .iter()
                .filter(|(k, v)| t.spruce_tree_trace.get(k) != Some(v))
                .collect::<Vec<_>>();
            let regiondiff = region_trace
                .iter()
                .filter(|(k, v)| t.moss_region_trace.get(k) != Some(v))
                .collect::<Vec<_>>();
            let ore_diff = old_trace
                .iter()
                .filter(|(k, v)| t.iron_trace.get(k) != Some(v))
                .collect::<Vec<_>>();
            eprintln!(
                "Moss trace diagnostic {region} {label} moss={mossdiff:?} region={regiondiff:?} ore={ore_diff:?}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                tree_trace, t.plain_tree_trace,
                "Original tree stage9 index 55 trace"
            );
            assert_eq!(
                birch_trace, t.birch_tree_trace,
                "Original birch stage9 RNG/order {region} {label}"
            );
            assert_eq!(
                region_trace, t.moss_region_trace,
                "Original region RNG {region} {label}"
            );
            assert_eq!(
                spruce_trace, t.spruce_tree_trace,
                "Original spruce stage9 RNG/order {region} {label}"
            );
            let req = t
                .plain_leaf_requests
                .iter()
                .copied()
                .zip(t.plain_leaf_species.iter().copied())
                .map(|((k, p), b)| (k, p, b))
                .collect::<Vec<_>>();
            if req != source_requests {
                queue_exact = false;
                let mut delta = BTreeMap::new();
                for &v in &req {
                    *delta.entry(v).or_insert(0i32) += 1;
                }
                for &v in &source_requests {
                    *delta.entry(v).or_insert(0i32) -= 1;
                }
                eprintln!(
                    "Q mismatch {region} {label} native={} source={} diff={:?}",
                    req.len(),
                    source_requests.len(),
                    delta
                        .iter()
                        .filter(|(_, n)| **n != 0)
                        .take(20)
                        .collect::<Vec<_>>()
                );
                if let Some((i, (a, b))) = req
                    .iter()
                    .zip(&source_requests)
                    .enumerate()
                    .find(|(_, (a, b))| a != b)
                {
                    eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")
                }
                let fmt = |v: &Vec<((i32, i32), (i32, i32, i32), NativeId)>| {
                    v.iter()
                        .map(|((cx, cz), (x, y, z), b)| format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n"))
                        .collect::<String>()
                };
                std::fs::write(
                    dir.join(format!("native-{region}{label}-requests.tsv")),
                    fmt(&req),
                )
                .unwrap();
            }
            assert_eq!(
                grass_trace, t.grass_trace,
                "stage9 grass RNG {region} {label}"
            );
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                    || crate::tall_grass::is_tall(b)
                    || crate::fern::is_large(b)
                    || crate::forest_flower::is_tall(b)
                    || crate::pale_carpet::decode(b).is_some()
                    || crate::cave_vines::decode(b).is_some()
                    || matches!(
                        b,
                        crate::world::LOG | crate::world::LOG_X | crate::world::LOG_Z
                    )
                    || crate::birch_tree::log(b)
                    || crate::spruce_tree::log(b)
                    || crate::oak_leaves::is_leaf(b)
                    || crate::hive::profile(b).is_some()
                    || crate::decorators::vine(b).is_some()
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            let actual_hives = t
                .plain_hives
                .iter()
                .filter(|(p, _)| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .map(|(p, h)| (*p, h.clone()))
                .collect::<BTreeMap<_, _>>();
            assert_eq!(
                actual_hives, expected_hives,
                "Source nest occupant payload {region} {label}"
            );
            assert_eq!(got, posts, "Post order {region} {label}");
            count += grass_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_moss_combined={region}{label} stage9_grass_traces={} tree_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",
                grass_trace.len(),
                all.len(),
                posts.len(),
                source_requests.len(),
                source_requests
                    .iter()
                    .filter(|(_, _, id)| crate::falling::gravity_block(*id))
                    .count()
            );
        }
    }
    assert!(all_count > 0 && flower_count > 0);
    assert!(queue_exact, "Source leaf queue requires exact match");
    println!(
        "moss_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} tree_cells={large_count} moss_cells={flower_count}"
    );
}

#[test]fn source_spore_worldgen_combined_when_supplied(){let Ok(dir)=std::env::var("XYO_SPORE_WORLDGEN_REFERENCE")else{return};let dir=std::path::PathBuf::from(dir);let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let table=dir.with_file_name("milestone-39dev-biome-reference");use std::collections::BTreeMap;let mut queue_exact=true;let(mut count,mut all_count,mut large_count,mut flower_count,mut spores)=(0,0,0,0,0);for(region,ox,oz)in[("spore-lush",444,212),("spore-lush-south",444,213),("spore-pale",232,-56),("spore-pale-west",-360,-376)]{for(label,order)in[("-forward",[-1,0,1,2]),("-reverse",[0,1,2,-1])]{let mut t=SourceTerrain::open(&jar,None,&table,2641).unwrap().enable_v33().unwrap();let txt=std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();let mut freeze_trace=BTreeMap::new();let mut grass_trace=BTreeMap::new();let mut tree_trace=BTreeMap::new();let mut birch_trace=BTreeMap::new();let mut spruce_trace=BTreeMap::new();let mut source_requests=Vec::new();let mut region_trace=BTreeMap::new();let(mut trace,mut cluster_trace,mut pointed_trace,mut old_trace,mut lichen_trace,mut expected_all)=(BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new());let mut posts=Vec::new();let mut expected_large=0;let mut expected_hives=BTreeMap::new();for l in txt.lines(){let p=l.split_whitespace().collect::<Vec<_>>();match p[0]{"M"=>{region_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),p[3].parse::<i64>().unwrap()as u64);},"H"=>{let pos=(p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap());let n=p[4].parse::<usize>().unwrap();let occupied_ticks=p[5..].iter().map(|v|{let(a,b)=v.split_once(',').unwrap();(a.parse::<u16>().unwrap(),b.parse::<u16>().unwrap())}).collect::<Vec<_>>();assert_eq!(n,occupied_ticks.len());expected_hives.insert(pos,crate::oak_tree::HivePlan{pos,occupied_ticks});},"Q"=>{source_requests.push(((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[3].parse::<i32>().unwrap(),p[4].parse::<i32>().unwrap(),p[5].parse::<i32>().unwrap()),match(p[6],p[7]){("birch_leaves","1")=>crate::birch_tree::LEAF_END,("spruce_leaves","1")=>crate::spruce_tree::LEAF_END,("farmland","1")=>crate::farmland_neighbor::KIND,("oak_leaves","1")=>crate::world::LEAVES,("gravel","2")=>crate::world::GRAVEL,("sand","2")=>crate::world::SAND,("red_sand","2")=>crate::world::RED_SAND,_=>panic!("Unsupported source tree tick row {l}")}));},"V"=>{let i=p[3].parse::<usize>().unwrap();if i>=15{assert_eq!(p[4].parse::<i32>().unwrap(),[44,45,46,47,49,48,22,21,23,17,33,30,35][i-15]);spruce_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}if i==13||i==14{assert_eq!(p[4].parse::<i32>().unwrap(),if i==13{26}else{27});birch_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}if i==12{assert_eq!(p[4],"55");tree_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}assert_eq!(crate::grass_gen::INDICES[i],p[4].parse::<i32>().unwrap());grass_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));},"Z"=>{freeze_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"T"=>{pointed_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"C"=>{cluster_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"G"|"L"=>{let map=if p[0]=="G"{&mut trace}else{&mut lichen_trace};map.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[3].parse::<bool>().unwrap(),p[4].parse::<i64>().unwrap()as u64));},"F"=>{old_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<usize>().unwrap()),p[5].parse::<i64>().unwrap()as u64);},"B"=>{let q=(p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap());expected_all.insert(q,(p[4].to_owned(),p[5].to_owned()));if p[5]=="spore_blossom"{spores+=1;}if p[5].contains("moss_block")||p[5].contains("moss_carpet"){flower_count+=1;}if ["Block{minecraft:spruce_log}","Block{minecraft:spruce_leaves}","Block{minecraft:oak_log}","Block{minecraft:oak_leaves}","Block{minecraft:birch_log}","Block{minecraft:birch_leaves}"].iter().any(|n|p[5].starts_with(n)){expected_large+=1;}},"P"=>posts.push((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap())),_=>{}}}for dx in order{for dz in -1..=1{t.iron_origin((ox+dx,oz+dz)).unwrap();}}assert_eq!(trace,t.large_trace,"large stage2 actual source RNG {region} {label}");assert_eq!(cluster_trace,t.cluster_trace,"cluster stage7 RNG {region} {label}");assert_eq!(pointed_trace,t.pointed_trace,"pointed stage7 RNG {region} {label}");let mossdiff=spruce_trace.iter().filter(|(k,v)|t.spruce_tree_trace.get(k)!=Some(v)).collect::<Vec<_>>();let regiondiff=region_trace.iter().filter(|(k,v)|t.moss_region_trace.get(k)!=Some(v)).collect::<Vec<_>>();let ore_diff=old_trace.iter().filter(|(k,v)|t.iron_trace.get(k)!=Some(v)).collect::<Vec<_>>();eprintln!("Moss trace diagnostic {region} {label} moss={mossdiff:?} region={regiondiff:?} ore={ore_diff:?}");assert_eq!(old_trace,t.iron_trace,"later ore RNG {region} {label}");assert_eq!(tree_trace,t.plain_tree_trace,"Original tree stage9 index 55 trace");assert_eq!(birch_trace,t.birch_tree_trace,"Original birch stage9 RNG/order {region} {label}");assert_eq!(region_trace,t.moss_region_trace,"Original region RNG {region} {label}");assert_eq!(spruce_trace,t.spruce_tree_trace,"Original spruce stage9 RNG/order {region} {label}");let req=t.plain_leaf_requests.iter().copied().zip(t.plain_leaf_species.iter().copied()).map(|((k,p),b)|(k,p,b)).collect::<Vec<_>>();if req!=source_requests{queue_exact=false;let mut delta=BTreeMap::new();for &v in &req{*delta.entry(v).or_insert(0i32)+=1;}for &v in &source_requests{*delta.entry(v).or_insert(0i32)-=1;}eprintln!("Q mismatch {region} {label} native={} source={} diff={:?}",req.len(),source_requests.len(),delta.iter().filter(|(_,n)|**n!=0).take(20).collect::<Vec<_>>());if let Some((i,(a,b)))=req.iter().zip(&source_requests).enumerate().find(|(_, (a,b))|a!=b){eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")}let fmt=|v:&Vec<((i32,i32),(i32,i32,i32),NativeId)>|v.iter().map(|((cx,cz),(x,y,z),b)|format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n")).collect::<String>();std::fs::write(dir.join(format!("native-{region}{label}-requests.tsv")),fmt(&req)).unwrap();}assert_eq!(grass_trace,t.grass_trace,"stage9 grass RNG {region} {label}");assert_eq!(freeze_trace,t.freeze_trace,"freeze stage10 RNG {region} {label}");assert_eq!(lichen_trace,t.lichen_trace,"later lichen RNG {region} {label}");let name=|b|{let st=crate::palette::game_state(b);if crate::world::ice_decor_state(b)||crate::lichen::is_lichen(b)||crate::pointed::profile(b).is_some()||crate::snowy::STATES.contains(&b)||crate::tall_grass::is_tall(b)||crate::fern::is_large(b)||crate::forest_flower::is_tall(b)||crate::pale_carpet::decode(b).is_some()||crate::cave_vines::decode(b).is_some()||matches!(b,crate::world::LOG|crate::world::LOG_X|crate::world::LOG_Z)||crate::birch_tree::log(b)||crate::spruce_tree::log(b)||crate::oak_leaves::is_leaf(b)||crate::hive::profile(b).is_some()||crate::decorators::vine(b).is_some(){format!("Block{{{}}}[{}]",st.name,st.properties.iter().map(|(k,v)|format!("{k}={v}")).collect::<Vec<_>>().join(","))}else{st.name.trim_start_matches("minecraft:").to_owned()}};let mut all=BTreeMap::new();for cx in ox..=ox+1{let raw=t.raw_chunk((cx,oz)).unwrap();if let Some(ch)=t.decoration_cells.get(&(cx,oz)){for(&p,&b)in ch{let a=raw[((p.0.rem_euclid(16)*16+p.2.rem_euclid(16))*384+p.1+64)as usize];let(a,b)=(name(a),name(b));if a!=b{all.insert(p,(a,b));}}}}let diff=all.iter().filter(|(k,v)|expected_all.get(k)!=Some(v)).take(5).collect::<Vec<_>>();let missing=expected_all.iter().filter(|(k,v)|all.get(k)!=Some(v)).take(5).collect::<Vec<_>>();assert!(all==expected_all,"combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",all.len(),expected_all.len());let mut got=t.decoration_post.iter().filter(|p|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).copied().collect::<Vec<_>>();got.sort_by_key(|p|(p.0.div_euclid(16),p.1.div_euclid(16)));let actual_hives=t.plain_hives.iter().filter(|(p,_)|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).map(|(p,h)|(*p,h.clone())).collect::<BTreeMap<_,_>>();assert_eq!(actual_hives,expected_hives,"Source nest occupant payload {region} {label}");assert_eq!(got,posts,"Post order {region} {label}");count+=grass_trace.len();all_count+=all.len();large_count+=expected_large;println!("source_moss_combined={region}{label} stage9_grass_traces={} tree_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",grass_trace.len(),all.len(),posts.len(),source_requests.len(),source_requests.iter().filter(|(_,_,id)|crate::falling::gravity_block(*id)).count());}}assert!(all_count>0&&flower_count>0&&spores>0);println!("source_spore_worldgen_states={spores}");assert!(queue_exact,"Source leaf queue requires exact match");println!("moss_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} tree_cells={large_count} moss_cells={flower_count}");}


#[test]fn source_standalone_vines_worldgen_combined_when_supplied(){let Ok(dir)=std::env::var("XYO_STANDALONE_VINES_WORLDGEN_REFERENCE")else{return};let dir=std::path::PathBuf::from(dir);let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let table=dir.with_file_name("milestone-39dev-biome-reference");use std::collections::BTreeMap;let mut queue_exact=true;let(mut count,mut all_count,mut large_count,mut flower_count,mut spores,mut vines)=(0,0,0,0,0,0);for(region,ox,oz)in[("standalone-vines-lush",444,212),("standalone-vines-lush-south",444,213),("standalone-vines-pale",232,-56),("standalone-vines-pale-west",-360,-376)]{for(label,order)in[("-forward",[-1,0,1,2]),("-reverse",[0,1,2,-1])]{let mut t=SourceTerrain::open(&jar,None,&table,2641).unwrap().enable_v34().unwrap();let txt=std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();let mut freeze_trace=BTreeMap::new();let mut grass_trace=BTreeMap::new();let mut tree_trace=BTreeMap::new();let mut birch_trace=BTreeMap::new();let mut spruce_trace=BTreeMap::new();let mut source_requests=Vec::new();let mut region_trace=BTreeMap::new();let(mut trace,mut cluster_trace,mut pointed_trace,mut old_trace,mut lichen_trace,mut expected_all)=(BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new());let mut posts=Vec::new();let mut expected_large=0;let mut expected_hives=BTreeMap::new();for l in txt.lines(){let p=l.split_whitespace().collect::<Vec<_>>();match p[0]{"M"=>{region_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),p[3].parse::<i64>().unwrap()as u64);},"H"=>{let pos=(p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap());let n=p[4].parse::<usize>().unwrap();let occupied_ticks=p[5..].iter().map(|v|{let(a,b)=v.split_once(',').unwrap();(a.parse::<u16>().unwrap(),b.parse::<u16>().unwrap())}).collect::<Vec<_>>();assert_eq!(n,occupied_ticks.len());expected_hives.insert(pos,crate::oak_tree::HivePlan{pos,occupied_ticks});},"Q"=>{source_requests.push(((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[3].parse::<i32>().unwrap(),p[4].parse::<i32>().unwrap(),p[5].parse::<i32>().unwrap()),match(p[6],p[7]){("birch_leaves","1")=>crate::birch_tree::LEAF_END,("spruce_leaves","1")=>crate::spruce_tree::LEAF_END,("farmland","1")=>crate::farmland_neighbor::KIND,("oak_leaves","1")=>crate::world::LEAVES,("gravel","2")=>crate::world::GRAVEL,("sand","2")=>crate::world::SAND,("red_sand","2")=>crate::world::RED_SAND,_=>panic!("Unsupported source tree tick row {l}")}));},"V"=>{let i=p[3].parse::<usize>().unwrap();if i>=15{assert_eq!(p[4].parse::<i32>().unwrap(),[44,45,46,47,49,48,22,21,23,17,33,30,35,31][i-15]);spruce_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}if i==13||i==14{assert_eq!(p[4].parse::<i32>().unwrap(),if i==13{26}else{27});birch_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}if i==12{assert_eq!(p[4],"55");tree_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}assert_eq!(crate::grass_gen::INDICES[i],p[4].parse::<i32>().unwrap());grass_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));},"Z"=>{freeze_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"T"=>{pointed_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"C"=>{cluster_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"G"|"L"=>{let map=if p[0]=="G"{&mut trace}else{&mut lichen_trace};map.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[3].parse::<bool>().unwrap(),p[4].parse::<i64>().unwrap()as u64));},"F"=>{old_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<usize>().unwrap()),p[5].parse::<i64>().unwrap()as u64);},"B"=>{let q=(p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap());expected_all.insert(q,(p[4].to_owned(),p[5].to_owned()));if p[5].starts_with("Block{minecraft:cave_vines"){vines+=1;}if p[5]=="spore_blossom"{spores+=1;}if p[5].contains("moss_block")||p[5].contains("moss_carpet"){flower_count+=1;}if ["Block{minecraft:spruce_log}","Block{minecraft:spruce_leaves}","Block{minecraft:oak_log}","Block{minecraft:oak_leaves}","Block{minecraft:birch_log}","Block{minecraft:birch_leaves}"].iter().any(|n|p[5].starts_with(n)){expected_large+=1;}},"P"=>posts.push((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap())),_=>{}}}for dx in order{for dz in -1..=1{t.iron_origin((ox+dx,oz+dz)).unwrap();}}assert_eq!(trace,t.large_trace,"large stage2 actual source RNG {region} {label}");assert_eq!(cluster_trace,t.cluster_trace,"cluster stage7 RNG {region} {label}");assert_eq!(pointed_trace,t.pointed_trace,"pointed stage7 RNG {region} {label}");let mossdiff=spruce_trace.iter().filter(|(k,v)|t.spruce_tree_trace.get(k)!=Some(v)).collect::<Vec<_>>();let regiondiff=region_trace.iter().filter(|(k,v)|t.moss_region_trace.get(k)!=Some(v)).collect::<Vec<_>>();let ore_diff=old_trace.iter().filter(|(k,v)|t.iron_trace.get(k)!=Some(v)).collect::<Vec<_>>();eprintln!("Moss trace diagnostic {region} {label} moss={mossdiff:?} region={regiondiff:?} ore={ore_diff:?}");assert_eq!(old_trace,t.iron_trace,"later ore RNG {region} {label}");assert_eq!(tree_trace,t.plain_tree_trace,"Original tree stage9 index 55 trace");assert_eq!(birch_trace,t.birch_tree_trace,"Original birch stage9 RNG/order {region} {label}");assert_eq!(region_trace,t.moss_region_trace,"Original region RNG {region} {label}");assert_eq!(spruce_trace,t.spruce_tree_trace,"Original spruce stage9 RNG/order {region} {label}");let req=t.plain_leaf_requests.iter().copied().zip(t.plain_leaf_species.iter().copied()).map(|((k,p),b)|(k,p,b)).collect::<Vec<_>>();if req!=source_requests{queue_exact=false;let mut delta=BTreeMap::new();for &v in &req{*delta.entry(v).or_insert(0i32)+=1;}for &v in &source_requests{*delta.entry(v).or_insert(0i32)-=1;}eprintln!("Q mismatch {region} {label} native={} source={} diff={:?}",req.len(),source_requests.len(),delta.iter().filter(|(_,n)|**n!=0).take(20).collect::<Vec<_>>());if let Some((i,(a,b)))=req.iter().zip(&source_requests).enumerate().find(|(_, (a,b))|a!=b){eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")}let fmt=|v:&Vec<((i32,i32),(i32,i32,i32),NativeId)>|v.iter().map(|((cx,cz),(x,y,z),b)|format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n")).collect::<String>();std::fs::write(dir.join(format!("native-{region}{label}-requests.tsv")),fmt(&req)).unwrap();}assert_eq!(grass_trace,t.grass_trace,"stage9 grass RNG {region} {label}");assert_eq!(freeze_trace,t.freeze_trace,"freeze stage10 RNG {region} {label}");assert_eq!(lichen_trace,t.lichen_trace,"later lichen RNG {region} {label}");let name=|b|{let st=crate::palette::game_state(b);if crate::world::ice_decor_state(b)||crate::lichen::is_lichen(b)||crate::pointed::profile(b).is_some()||crate::snowy::STATES.contains(&b)||crate::tall_grass::is_tall(b)||crate::fern::is_large(b)||crate::forest_flower::is_tall(b)||crate::pale_carpet::decode(b).is_some()||crate::cave_vines::decode(b).is_some()||matches!(b,crate::world::LOG|crate::world::LOG_X|crate::world::LOG_Z)||crate::birch_tree::log(b)||crate::spruce_tree::log(b)||crate::oak_leaves::is_leaf(b)||crate::hive::profile(b).is_some()||crate::decorators::vine(b).is_some(){format!("Block{{{}}}[{}]",st.name,st.properties.iter().map(|(k,v)|format!("{k}={v}")).collect::<Vec<_>>().join(","))}else{st.name.trim_start_matches("minecraft:").to_owned()}};let mut all=BTreeMap::new();for cx in ox..=ox+1{let raw=t.raw_chunk((cx,oz)).unwrap();if let Some(ch)=t.decoration_cells.get(&(cx,oz)){for(&p,&b)in ch{let a=raw[((p.0.rem_euclid(16)*16+p.2.rem_euclid(16))*384+p.1+64)as usize];let(a,b)=(name(a),name(b));if a!=b{all.insert(p,(a,b));}}}}let diff=all.iter().filter(|(k,v)|expected_all.get(k)!=Some(v)).take(5).collect::<Vec<_>>();let missing=expected_all.iter().filter(|(k,v)|all.get(k)!=Some(v)).take(5).collect::<Vec<_>>();assert!(all==expected_all,"combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",all.len(),expected_all.len());let mut got=t.decoration_post.iter().filter(|p|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).copied().collect::<Vec<_>>();got.sort_by_key(|p|(p.0.div_euclid(16),p.1.div_euclid(16)));let actual_hives=t.plain_hives.iter().filter(|(p,_)|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).map(|(p,h)|(*p,h.clone())).collect::<BTreeMap<_,_>>();assert_eq!(actual_hives,expected_hives,"Source nest occupant payload {region} {label}");assert_eq!(got,posts,"Post order {region} {label}");count+=grass_trace.len();all_count+=all.len();large_count+=expected_large;println!("source_moss_combined={region}{label} stage9_grass_traces={} tree_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",grass_trace.len(),all.len(),posts.len(),source_requests.len(),source_requests.iter().filter(|(_,_,id)|crate::falling::gravity_block(*id)).count());}}assert!(all_count>0&&flower_count>0&&vines>0);println!("source_standalone_worldgen_vine_states={vines} spore_states={spores}");assert!(queue_exact,"Source leaf queue requires exact match");println!("moss_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} tree_cells={large_count} moss_cells={flower_count}");}

#[test]fn source_classic_vines_worldgen_combined_when_supplied(){let Ok(dir)=std::env::var("XYO_CLASSIC_VINES_WORLDGEN_REFERENCE")else{return};let dir=std::path::PathBuf::from(dir);let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let table=dir.with_file_name("milestone-39dev-biome-reference");use std::collections::BTreeMap;let mut queue_exact=true;let(mut count,mut all_count,mut large_count,mut flower_count,mut spores,mut vines,mut classic)=(0,0,0,0,0,0,0);for(region,ox,oz)in[("classic-vines-lush",444,212),("classic-vines-lush-south",444,213),("classic-vines-pale",232,-56),("classic-vines-pale-west",-360,-376)]{for(label,order)in[("-forward",[-1,0,1,2]),("-reverse",[0,1,2,-1])]{let mut t=SourceTerrain::open(&jar,None,&table,2641).unwrap().enable_v35().unwrap();let txt=std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();let mut freeze_trace=BTreeMap::new();let mut grass_trace=BTreeMap::new();let mut tree_trace=BTreeMap::new();let mut birch_trace=BTreeMap::new();let mut spruce_trace=BTreeMap::new();let mut source_requests=Vec::new();let mut region_trace=BTreeMap::new();let(mut trace,mut cluster_trace,mut pointed_trace,mut old_trace,mut lichen_trace,mut expected_all)=(BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new());let mut posts=Vec::new();let mut expected_large=0;let mut expected_hives=BTreeMap::new();for l in txt.lines(){let p=l.split_whitespace().collect::<Vec<_>>();match p[0]{"M"=>{region_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),p[3].parse::<i64>().unwrap()as u64);},"H"=>{let pos=(p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap());let n=p[4].parse::<usize>().unwrap();let occupied_ticks=p[5..].iter().map(|v|{let(a,b)=v.split_once(',').unwrap();(a.parse::<u16>().unwrap(),b.parse::<u16>().unwrap())}).collect::<Vec<_>>();assert_eq!(n,occupied_ticks.len());expected_hives.insert(pos,crate::oak_tree::HivePlan{pos,occupied_ticks});},"Q"=>{source_requests.push(((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[3].parse::<i32>().unwrap(),p[4].parse::<i32>().unwrap(),p[5].parse::<i32>().unwrap()),match(p[6],p[7]){("birch_leaves","1")=>crate::birch_tree::LEAF_END,("spruce_leaves","1")=>crate::spruce_tree::LEAF_END,("farmland","1")=>crate::farmland_neighbor::KIND,("oak_leaves","1")=>crate::world::LEAVES,("gravel","2")=>crate::world::GRAVEL,("sand","2")=>crate::world::SAND,("red_sand","2")=>crate::world::RED_SAND,_=>panic!("Unsupported source tree tick row {l}")}));},"V"=>{let i=p[3].parse::<usize>().unwrap();if i>=15{assert_eq!(p[4].parse::<i32>().unwrap(),[44,45,46,47,49,48,22,21,23,17,33,30,35,31,36][i-15]);spruce_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}if i==13||i==14{assert_eq!(p[4].parse::<i32>().unwrap(),if i==13{26}else{27});birch_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}if i==12{assert_eq!(p[4],"55");tree_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}assert_eq!(crate::grass_gen::INDICES[i],p[4].parse::<i32>().unwrap());grass_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));},"Z"=>{freeze_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"T"=>{pointed_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"C"=>{cluster_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"G"|"L"=>{let map=if p[0]=="G"{&mut trace}else{&mut lichen_trace};map.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[3].parse::<bool>().unwrap(),p[4].parse::<i64>().unwrap()as u64));},"F"=>{old_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<usize>().unwrap()),p[5].parse::<i64>().unwrap()as u64);},"B"=>{let q=(p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap());expected_all.insert(q,(p[4].to_owned(),p[5].to_owned()));if p[5].starts_with("Block{minecraft:vine}"){classic+=1;}if p[5].starts_with("Block{minecraft:cave_vines"){vines+=1;}if p[5]=="spore_blossom"{spores+=1;}if p[5].contains("moss_block")||p[5].contains("moss_carpet"){flower_count+=1;}if ["Block{minecraft:spruce_log}","Block{minecraft:spruce_leaves}","Block{minecraft:oak_log}","Block{minecraft:oak_leaves}","Block{minecraft:birch_log}","Block{minecraft:birch_leaves}"].iter().any(|n|p[5].starts_with(n)){expected_large+=1;}},"P"=>posts.push((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap())),_=>{}}}for dx in order{for dz in -1..=1{t.iron_origin((ox+dx,oz+dz)).unwrap();}}assert_eq!(trace,t.large_trace,"large stage2 actual source RNG {region} {label}");assert_eq!(cluster_trace,t.cluster_trace,"cluster stage7 RNG {region} {label}");assert_eq!(pointed_trace,t.pointed_trace,"pointed stage7 RNG {region} {label}");let mossdiff=spruce_trace.iter().filter(|(k,v)|t.spruce_tree_trace.get(k)!=Some(v)).collect::<Vec<_>>();let regiondiff=region_trace.iter().filter(|(k,v)|t.moss_region_trace.get(k)!=Some(v)).collect::<Vec<_>>();let ore_diff=old_trace.iter().filter(|(k,v)|t.iron_trace.get(k)!=Some(v)).collect::<Vec<_>>();eprintln!("Moss trace diagnostic {region} {label} moss={mossdiff:?} region={regiondiff:?} ore={ore_diff:?}");assert_eq!(old_trace,t.iron_trace,"later ore RNG {region} {label}");assert_eq!(tree_trace,t.plain_tree_trace,"Original tree stage9 index 55 trace");assert_eq!(birch_trace,t.birch_tree_trace,"Original birch stage9 RNG/order {region} {label}");assert_eq!(region_trace,t.moss_region_trace,"Original region RNG {region} {label}");assert_eq!(spruce_trace,t.spruce_tree_trace,"Original spruce stage9 RNG/order {region} {label}");let req=t.plain_leaf_requests.iter().copied().zip(t.plain_leaf_species.iter().copied()).map(|((k,p),b)|(k,p,b)).collect::<Vec<_>>();if req!=source_requests{queue_exact=false;let mut delta=BTreeMap::new();for &v in &req{*delta.entry(v).or_insert(0i32)+=1;}for &v in &source_requests{*delta.entry(v).or_insert(0i32)-=1;}eprintln!("Q mismatch {region} {label} native={} source={} diff={:?}",req.len(),source_requests.len(),delta.iter().filter(|(_,n)|**n!=0).take(20).collect::<Vec<_>>());if let Some((i,(a,b)))=req.iter().zip(&source_requests).enumerate().find(|(_, (a,b))|a!=b){eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")}let fmt=|v:&Vec<((i32,i32),(i32,i32,i32),NativeId)>|v.iter().map(|((cx,cz),(x,y,z),b)|format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n")).collect::<String>();std::fs::write(dir.join(format!("native-{region}{label}-requests.tsv")),fmt(&req)).unwrap();}assert_eq!(grass_trace,t.grass_trace,"stage9 grass RNG {region} {label}");assert_eq!(freeze_trace,t.freeze_trace,"freeze stage10 RNG {region} {label}");assert_eq!(lichen_trace,t.lichen_trace,"later lichen RNG {region} {label}");let name=|b|{let st=crate::palette::game_state(b);if crate::world::ice_decor_state(b)||crate::lichen::is_lichen(b)||crate::pointed::profile(b).is_some()||crate::snowy::STATES.contains(&b)||crate::tall_grass::is_tall(b)||crate::fern::is_large(b)||crate::forest_flower::is_tall(b)||crate::pale_carpet::decode(b).is_some()||crate::cave_vines::decode(b).is_some()||matches!(b,crate::world::LOG|crate::world::LOG_X|crate::world::LOG_Z)||crate::birch_tree::log(b)||crate::spruce_tree::log(b)||crate::oak_leaves::is_leaf(b)||crate::hive::profile(b).is_some()||crate::decorators::vine(b).is_some(){format!("Block{{{}}}[{}]",st.name,st.properties.iter().map(|(k,v)|format!("{k}={v}")).collect::<Vec<_>>().join(","))}else{st.name.trim_start_matches("minecraft:").to_owned()}};let mut all=BTreeMap::new();for cx in ox..=ox+1{let raw=t.raw_chunk((cx,oz)).unwrap();if let Some(ch)=t.decoration_cells.get(&(cx,oz)){for(&p,&b)in ch{let a=raw[((p.0.rem_euclid(16)*16+p.2.rem_euclid(16))*384+p.1+64)as usize];let(a,b)=(name(a),name(b));if a!=b{all.insert(p,(a,b));}}}}let diff=all.iter().filter(|(k,v)|expected_all.get(k)!=Some(v)).take(5).collect::<Vec<_>>();let missing=expected_all.iter().filter(|(k,v)|all.get(k)!=Some(v)).take(5).collect::<Vec<_>>();assert!(all==expected_all,"combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",all.len(),expected_all.len());let mut got=t.decoration_post.iter().filter(|p|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).copied().collect::<Vec<_>>();got.sort_by_key(|p|(p.0.div_euclid(16),p.1.div_euclid(16)));let actual_hives=t.plain_hives.iter().filter(|(p,_)|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).map(|(p,h)|(*p,h.clone())).collect::<BTreeMap<_,_>>();assert_eq!(actual_hives,expected_hives,"Source nest occupant payload {region} {label}");assert_eq!(got,posts,"Post order {region} {label}");count+=grass_trace.len();all_count+=all.len();large_count+=expected_large;println!("source_moss_combined={region}{label} stage9_grass_traces={} tree_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",grass_trace.len(),all.len(),posts.len(),source_requests.len(),source_requests.iter().filter(|(_,_,id)|crate::falling::gravity_block(*id)).count());}}assert!(all_count>0&&flower_count>0&&vines>0&&classic>0);println!("source_classic_worldgen_vine_states={classic} standalone_vine_states={vines} spore_states={spores}");assert!(queue_exact,"Source leaf queue requires exact match");println!("moss_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} tree_cells={large_count} moss_cells={flower_count}");}

#[test]fn source_rooted_azalea_worldgen_combined_when_supplied(){let Ok(dir)=std::env::var("XYO_ROOTED_AZALEA_WORLDGEN_REFERENCE")else{return};let dir=std::path::PathBuf::from(dir);let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let table=dir.with_file_name("milestone-39dev-biome-reference");use std::collections::BTreeMap;let mut queue_exact=true;let(mut count,mut all_count,mut large_count,mut flower_count,mut spores,mut vines,mut classic,mut rooted,mut hanging,mut azalea)=(0,0,0,0,0,0,0,0,0,0);let mut regions=vec![("rooted-azalea-lush".to_owned(),444,212),("rooted-azalea-lush-south".to_owned(),444,213),("rooted-azalea-pale".to_owned(),232,-56),("rooted-azalea-pale-west".to_owned(),-360,-376)];let positive=std::fs::read_to_string(dir.join("positive-region.txt")).ok().filter(|s|s.trim().starts_with("positive-"));if let Some(s)=&positive{let x=s.trim().strip_prefix("positive-").unwrap();let split=x[1..].find('-').unwrap()+1;let(cx,cz)=(&x[..split],&x[split+1..]);regions.push((format!("rooted-azalea-positive-{x}"),cx.parse().unwrap(),cz.parse().unwrap()));}for(region,ox,oz)in regions{for(label,order)in[("-forward",[-1,0,1,2]),("-reverse",[0,1,2,-1])]{let mut t=SourceTerrain::open(&jar,None,&table,2641).unwrap().enable_v36().unwrap();let txt=std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();let mut freeze_trace=BTreeMap::new();let mut grass_trace=BTreeMap::new();let mut tree_trace=BTreeMap::new();let mut birch_trace=BTreeMap::new();let mut spruce_trace=BTreeMap::new();let mut source_requests=Vec::new();let mut region_trace=BTreeMap::new();let(mut trace,mut cluster_trace,mut pointed_trace,mut old_trace,mut lichen_trace,mut expected_all)=(BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new());let mut posts=Vec::new();let mut expected_large=0;let mut expected_hives=BTreeMap::new();for l in txt.lines(){let p=l.split_whitespace().collect::<Vec<_>>();match p[0]{"M"=>{region_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),p[3].parse::<i64>().unwrap()as u64);},"H"=>{let pos=(p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap());let n=p[4].parse::<usize>().unwrap();let occupied_ticks=p[5..].iter().map(|v|{let(a,b)=v.split_once(',').unwrap();(a.parse::<u16>().unwrap(),b.parse::<u16>().unwrap())}).collect::<Vec<_>>();assert_eq!(n,occupied_ticks.len());expected_hives.insert(pos,crate::oak_tree::HivePlan{pos,occupied_ticks});},"Q"=>{source_requests.push(((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[3].parse::<i32>().unwrap(),p[4].parse::<i32>().unwrap(),p[5].parse::<i32>().unwrap()),match(p[6],p[7]){("birch_leaves","1")=>crate::birch_tree::LEAF_END,("spruce_leaves","1")=>crate::spruce_tree::LEAF_END,("farmland","1")=>crate::farmland_neighbor::KIND,("oak_leaves","1")=>crate::world::LEAVES,("azalea_leaves","1")=>crate::azalea_leaf::END,("flowering_azalea_leaves","1")=>crate::azalea_leaf::FLOWER_END,("gravel","2")=>crate::world::GRAVEL,("sand","2")=>crate::world::SAND,("red_sand","2")=>crate::world::RED_SAND,_=>panic!("Unsupported source tree tick row {l}")}));},"V"=>{let i=p[3].parse::<usize>().unwrap();if i>=15{assert_eq!(p[4].parse::<i32>().unwrap(),[44,45,46,47,49,48,22,21,23,17,33,30,35,31,36,34][i-15]);spruce_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}if i==13||i==14{assert_eq!(p[4].parse::<i32>().unwrap(),if i==13{26}else{27});birch_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}if i==12{assert_eq!(p[4],"55");tree_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}assert_eq!(crate::grass_gen::INDICES[i],p[4].parse::<i32>().unwrap());grass_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));},"Z"=>{freeze_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"T"=>{pointed_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"C"=>{cluster_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"G"|"L"=>{let map=if p[0]=="G"{&mut trace}else{&mut lichen_trace};map.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[3].parse::<bool>().unwrap(),p[4].parse::<i64>().unwrap()as u64));},"F"=>{old_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<usize>().unwrap()),p[5].parse::<i64>().unwrap()as u64);},"B"=>{let q=(p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap());expected_all.insert(q,(p[4].to_owned(),p[5].to_owned()));if p[5]=="rooted_dirt"{rooted+=1;}if p[5].starts_with("Block{minecraft:hanging_roots}"){hanging+=1;}if p[5].starts_with("Block{minecraft:azalea_leaves}")||p[5].starts_with("Block{minecraft:flowering_azalea_leaves}"){azalea+=1;}if p[5].starts_with("Block{minecraft:vine}"){classic+=1;}if p[5].starts_with("Block{minecraft:cave_vines"){vines+=1;}if p[5]=="spore_blossom"{spores+=1;}if p[5].contains("moss_block")||p[5].contains("moss_carpet"){flower_count+=1;}if ["Block{minecraft:spruce_log}","Block{minecraft:spruce_leaves}","Block{minecraft:oak_log}","Block{minecraft:oak_leaves}","Block{minecraft:birch_log}","Block{minecraft:birch_leaves}"].iter().any(|n|p[5].starts_with(n)){expected_large+=1;}},"P"=>posts.push((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap())),_=>{}}}for dx in order{for dz in -1..=1{t.iron_origin((ox+dx,oz+dz)).unwrap();}}assert_eq!(trace,t.large_trace,"large stage2 actual source RNG {region} {label}");assert_eq!(cluster_trace,t.cluster_trace,"cluster stage7 RNG {region} {label}");assert_eq!(pointed_trace,t.pointed_trace,"pointed stage7 RNG {region} {label}");let mossdiff=spruce_trace.iter().filter(|(k,v)|t.spruce_tree_trace.get(k)!=Some(v)).collect::<Vec<_>>();let regiondiff=region_trace.iter().filter(|(k,v)|t.moss_region_trace.get(k)!=Some(v)).collect::<Vec<_>>();let ore_diff=old_trace.iter().filter(|(k,v)|t.iron_trace.get(k)!=Some(v)).collect::<Vec<_>>();eprintln!("Moss trace diagnostic {region} {label} moss={mossdiff:?} region={regiondiff:?} ore={ore_diff:?}");assert_eq!(old_trace,t.iron_trace,"later ore RNG {region} {label}");assert_eq!(tree_trace,t.plain_tree_trace,"Original tree stage9 index 55 trace");assert_eq!(birch_trace,t.birch_tree_trace,"Original birch stage9 RNG/order {region} {label}");assert_eq!(region_trace,t.moss_region_trace,"Original region RNG {region} {label}");assert_eq!(spruce_trace,t.spruce_tree_trace,"Original spruce stage9 RNG/order {region} {label}");let req=t.plain_leaf_requests.iter().copied().zip(t.plain_leaf_species.iter().copied()).map(|((k,p),b)|(k,p,b)).collect::<Vec<_>>();if req!=source_requests{queue_exact=false;let mut delta=BTreeMap::new();for &v in &req{*delta.entry(v).or_insert(0i32)+=1;}for &v in &source_requests{*delta.entry(v).or_insert(0i32)-=1;}eprintln!("Q mismatch {region} {label} native={} source={} diff={:?}",req.len(),source_requests.len(),delta.iter().filter(|(_,n)|**n!=0).take(20).collect::<Vec<_>>());if let Some((i,(a,b)))=req.iter().zip(&source_requests).enumerate().find(|(_, (a,b))|a!=b){eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")}let fmt=|v:&Vec<((i32,i32),(i32,i32,i32),NativeId)>|v.iter().map(|((cx,cz),(x,y,z),b)|format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n")).collect::<String>();std::fs::write(dir.join(format!("native-{region}{label}-requests.tsv")),fmt(&req)).unwrap();}assert_eq!(grass_trace,t.grass_trace,"stage9 grass RNG {region} {label}");assert_eq!(freeze_trace,t.freeze_trace,"freeze stage10 RNG {region} {label}");assert_eq!(lichen_trace,t.lichen_trace,"later lichen RNG {region} {label}");let name=|b|{let st=crate::palette::game_state(b);if crate::world::ice_decor_state(b)||crate::lichen::is_lichen(b)||crate::pointed::profile(b).is_some()||crate::snowy::STATES.contains(&b)||crate::tall_grass::is_tall(b)||crate::fern::is_large(b)||crate::forest_flower::is_tall(b)||crate::pale_carpet::decode(b).is_some()||crate::cave_vines::decode(b).is_some()||matches!(b,crate::world::LOG|crate::world::LOG_X|crate::world::LOG_Z)||crate::birch_tree::log(b)||crate::spruce_tree::log(b)||crate::oak_leaves::is_leaf(b)||crate::hive::profile(b).is_some()||crate::decorators::vine(b).is_some()||crate::hanging_roots::is_root(b){format!("Block{{{}}}[{}]",st.name,st.properties.iter().map(|(k,v)|format!("{k}={v}")).collect::<Vec<_>>().join(","))}else{st.name.trim_start_matches("minecraft:").to_owned()}};let mut all=BTreeMap::new();for cx in ox..=ox+1{let raw=t.raw_chunk((cx,oz)).unwrap();if let Some(ch)=t.decoration_cells.get(&(cx,oz)){for(&p,&b)in ch{let a=raw[((p.0.rem_euclid(16)*16+p.2.rem_euclid(16))*384+p.1+64)as usize];let(a,b)=(name(a),name(b));if a!=b{all.insert(p,(a,b));}}}}let diff=all.iter().filter(|(k,v)|expected_all.get(k)!=Some(v)).take(5).collect::<Vec<_>>();let missing=expected_all.iter().filter(|(k,v)|all.get(k)!=Some(v)).take(5).collect::<Vec<_>>();assert!(all==expected_all,"combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",all.len(),expected_all.len());let mut got=t.decoration_post.iter().filter(|p|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).copied().collect::<Vec<_>>();got.sort_by_key(|p|(p.0.div_euclid(16),p.1.div_euclid(16)));let actual_hives=t.plain_hives.iter().filter(|(p,_)|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).map(|(p,h)|(*p,h.clone())).collect::<BTreeMap<_,_>>();assert_eq!(actual_hives,expected_hives,"Source nest occupant payload {region} {label}");assert_eq!(got,posts,"Post order {region} {label}");count+=grass_trace.len();all_count+=all.len();large_count+=expected_large;println!("source_moss_combined={region}{label} stage9_grass_traces={} tree_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",grass_trace.len(),all.len(),posts.len(),source_requests.len(),source_requests.iter().filter(|(_,_,id)|crate::falling::gravity_block(*id)).count());}}assert!(all_count>0&&flower_count>0&&vines>0&&classic>0);if positive.is_some(){assert!(rooted>0&&hanging>0&&azalea>0,"Positive source fixture must contain actual roots and leaves")}println!("source_rooted_azalea_worldgen_states rooted_dirt={rooted} hanging_roots={hanging} azalea_leaves={azalea}");assert!(queue_exact,"Source leaf queue requires exact match");println!("moss_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} tree_cells={large_count} moss_cells={flower_count}");}

#[test]fn source_lush_clay_worldgen_combined_when_supplied(){let Ok(dir)=std::env::var("XYO_LUSH_CLAY_WORLDGEN_REFERENCE")else{return};let dir=std::path::PathBuf::from(dir);let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let table=dir.with_file_name("milestone-39dev-biome-reference");use std::collections::BTreeMap;let mut queue_exact=true;let mut clay_cells=0;let mut dripleaf_cells=0;let(mut count,mut all_count,mut large_count,mut flower_count,mut spores,mut vines,mut classic,mut rooted,mut hanging,mut azalea)=(0,0,0,0,0,0,0,0,0,0);let mut regions=vec![("lush-clay-v2-lush".to_owned(),444,212),("lush-clay-v2-lush-south".to_owned(),444,213),("lush-clay-v2-pale".to_owned(),232,-56),("lush-clay-v2-pale-west".to_owned(),-360,-376)];let positive=std::fs::read_to_string(dir.join("positive-region.txt")).ok().filter(|s|s.trim().starts_with("positive-"));if let Some(s)=&positive{let x=s.trim().strip_prefix("positive-").unwrap();let split=x[1..].find('-').unwrap()+1;let(cx,cz)=(&x[..split],&x[split+1..]);regions.push((format!("lush-clay-v2-positive-{x}"),cx.parse().unwrap(),cz.parse().unwrap()));}for(region,ox,oz)in regions{for(label,order)in[("-forward",[-1,0,1,2]),("-reverse",[0,1,2,-1])]{let mut t=SourceTerrain::open(&jar,None,&table,2641).unwrap().enable_v37().unwrap();let txt=std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();let mut freeze_trace=BTreeMap::new();let mut grass_trace=BTreeMap::new();let mut tree_trace=BTreeMap::new();let mut birch_trace=BTreeMap::new();let mut spruce_trace=BTreeMap::new();let mut source_requests=Vec::new();let mut region_trace=BTreeMap::new();let(mut trace,mut cluster_trace,mut pointed_trace,mut old_trace,mut lichen_trace,mut expected_all)=(BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new());let mut posts=Vec::new();let mut expected_large=0;let mut expected_hives=BTreeMap::new();for l in txt.lines(){let p=l.split_whitespace().collect::<Vec<_>>();match p[0]{"M"=>{region_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),p[3].parse::<i64>().unwrap()as u64);},"H"=>{let pos=(p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap());let n=p[4].parse::<usize>().unwrap();let occupied_ticks=p[5..].iter().map(|v|{let(a,b)=v.split_once(',').unwrap();(a.parse::<u16>().unwrap(),b.parse::<u16>().unwrap())}).collect::<Vec<_>>();assert_eq!(n,occupied_ticks.len());expected_hives.insert(pos,crate::oak_tree::HivePlan{pos,occupied_ticks});},"Q"=>{source_requests.push(((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[3].parse::<i32>().unwrap(),p[4].parse::<i32>().unwrap(),p[5].parse::<i32>().unwrap()),match(p[6],p[7]){("birch_leaves","1")=>crate::birch_tree::LEAF_END,("spruce_leaves","1")=>crate::spruce_tree::LEAF_END,("farmland","1")=>crate::farmland_neighbor::KIND,("oak_leaves","1")=>crate::world::LEAVES,("azalea_leaves","1")=>crate::azalea_leaf::END,("flowering_azalea_leaves","1")=>crate::azalea_leaf::FLOWER_END,("gravel","2")=>crate::world::GRAVEL,("sand","2")=>crate::world::SAND,("red_sand","2")=>crate::world::RED_SAND,_=>panic!("Unsupported source tree tick row {l}")}));},"V"=>{let i=p[3].parse::<usize>().unwrap();if i>=15{assert_eq!(p[4].parse::<i32>().unwrap(),[44,45,46,47,49,48,22,21,23,17,33,30,35,31,36,34,32][i-15]);spruce_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}if i==13||i==14{assert_eq!(p[4].parse::<i32>().unwrap(),if i==13{26}else{27});birch_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}if i==12{assert_eq!(p[4],"55");tree_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}assert_eq!(crate::grass_gen::INDICES[i],p[4].parse::<i32>().unwrap());grass_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));},"Z"=>{freeze_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"T"=>{pointed_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"C"=>{cluster_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"G"|"L"=>{let map=if p[0]=="G"{&mut trace}else{&mut lichen_trace};map.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[3].parse::<bool>().unwrap(),p[4].parse::<i64>().unwrap()as u64));},"F"=>{old_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<usize>().unwrap()),p[5].parse::<i64>().unwrap()as u64);},"B"=>{let q=(p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap());expected_all.insert(q,(p[4].to_owned(),p[5].to_owned()));if p[5]=="clay"{clay_cells+=1}if p[5].contains("dripleaf"){dripleaf_cells+=1}if p[5]=="rooted_dirt"{rooted+=1;}if p[5].starts_with("Block{minecraft:hanging_roots}"){hanging+=1;}if p[5].starts_with("Block{minecraft:azalea_leaves}")||p[5].starts_with("Block{minecraft:flowering_azalea_leaves}"){azalea+=1;}if p[5].starts_with("Block{minecraft:vine}"){classic+=1;}if p[5].starts_with("Block{minecraft:cave_vines"){vines+=1;}if p[5]=="spore_blossom"{spores+=1;}if p[5].contains("moss_block")||p[5].contains("moss_carpet"){flower_count+=1;}if ["Block{minecraft:spruce_log}","Block{minecraft:spruce_leaves}","Block{minecraft:oak_log}","Block{minecraft:oak_leaves}","Block{minecraft:birch_log}","Block{minecraft:birch_leaves}"].iter().any(|n|p[5].starts_with(n)){expected_large+=1;}},"P"=>posts.push((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap())),_=>{}}}for dx in order{for dz in -1..=1{t.iron_origin((ox+dx,oz+dz)).unwrap();}}assert_eq!(trace,t.large_trace,"large stage2 actual source RNG {region} {label}");assert_eq!(cluster_trace,t.cluster_trace,"cluster stage7 RNG {region} {label}");assert_eq!(pointed_trace,t.pointed_trace,"pointed stage7 RNG {region} {label}");let mossdiff=spruce_trace.iter().filter(|(k,v)|t.spruce_tree_trace.get(k)!=Some(v)).collect::<Vec<_>>();let regiondiff=region_trace.iter().filter(|(k,v)|t.moss_region_trace.get(k)!=Some(v)).collect::<Vec<_>>();let ore_diff=old_trace.iter().filter(|(k,v)|t.iron_trace.get(k)!=Some(v)).collect::<Vec<_>>();eprintln!("Moss trace diagnostic {region} {label} moss={mossdiff:?} region={regiondiff:?} ore={ore_diff:?}");assert_eq!(old_trace,t.iron_trace,"later ore RNG {region} {label}");assert_eq!(tree_trace,t.plain_tree_trace,"Original tree stage9 index 55 trace");assert_eq!(birch_trace,t.birch_tree_trace,"Original birch stage9 RNG/order {region} {label}");assert_eq!(region_trace,t.moss_region_trace,"Original region RNG {region} {label}");assert_eq!(spruce_trace,t.spruce_tree_trace,"Original spruce stage9 RNG/order {region} {label}");let req=t.plain_leaf_requests.iter().copied().zip(t.plain_leaf_species.iter().copied()).map(|((k,p),b)|(k,p,b)).collect::<Vec<_>>();if req!=source_requests{queue_exact=false;let mut delta=BTreeMap::new();for &v in &req{*delta.entry(v).or_insert(0i32)+=1;}for &v in &source_requests{*delta.entry(v).or_insert(0i32)-=1;}eprintln!("Q mismatch {region} {label} native={} source={} diff={:?}",req.len(),source_requests.len(),delta.iter().filter(|(_,n)|**n!=0).take(20).collect::<Vec<_>>());if let Some((i,(a,b)))=req.iter().zip(&source_requests).enumerate().find(|(_, (a,b))|a!=b){eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")}let fmt=|v:&Vec<((i32,i32),(i32,i32,i32),NativeId)>|v.iter().map(|((cx,cz),(x,y,z),b)|format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n")).collect::<String>();std::fs::write(dir.join(format!("native-{region}{label}-requests.tsv")),fmt(&req)).unwrap();}assert_eq!(grass_trace,t.grass_trace,"stage9 grass RNG {region} {label}");assert_eq!(freeze_trace,t.freeze_trace,"freeze stage10 RNG {region} {label}");assert_eq!(lichen_trace,t.lichen_trace,"later lichen RNG {region} {label}");let name=|b|{let st=crate::palette::game_state(b);if crate::world::ice_decor_state(b)||crate::lichen::is_lichen(b)||crate::pointed::profile(b).is_some()||crate::snowy::STATES.contains(&b)||crate::tall_grass::is_tall(b)||crate::fern::is_large(b)||crate::forest_flower::is_tall(b)||crate::pale_carpet::decode(b).is_some()||crate::cave_vines::decode(b).is_some()||matches!(b,crate::world::LOG|crate::world::LOG_X|crate::world::LOG_Z)||crate::birch_tree::log(b)||crate::spruce_tree::log(b)||crate::oak_leaves::is_leaf(b)||crate::hive::profile(b).is_some()||crate::decorators::vine(b).is_some()||crate::hanging_roots::is_root(b)||crate::dripleaf_runtime::is(b){format!("Block{{{}}}[{}]",st.name,st.properties.iter().map(|(k,v)|format!("{k}={v}")).collect::<Vec<_>>().join(","))}else{st.name.trim_start_matches("minecraft:").to_owned()}};let mut all=BTreeMap::new();for cx in ox..=ox+1{let raw=t.raw_chunk((cx,oz)).unwrap();if let Some(ch)=t.decoration_cells.get(&(cx,oz)){for(&p,&b)in ch{let a=raw[((p.0.rem_euclid(16)*16+p.2.rem_euclid(16))*384+p.1+64)as usize];let(a,b)=(name(a),name(b));if a!=b{all.insert(p,(a,b));}}}}let diff=all.iter().filter(|(k,v)|expected_all.get(k)!=Some(v)).take(5).collect::<Vec<_>>();let missing=expected_all.iter().filter(|(k,v)|all.get(k)!=Some(v)).take(5).collect::<Vec<_>>();assert!(all==expected_all,"combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",all.len(),expected_all.len());let mut got=t.decoration_post.iter().filter(|p|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).copied().collect::<Vec<_>>();got.sort_by_key(|p|(p.0.div_euclid(16),p.1.div_euclid(16)));let actual_hives=t.plain_hives.iter().filter(|(p,_)|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).map(|(p,h)|(*p,h.clone())).collect::<BTreeMap<_,_>>();assert_eq!(actual_hives,expected_hives,"Source nest occupant payload {region} {label}");assert_eq!(got,posts,"Post order {region} {label}");count+=grass_trace.len();all_count+=all.len();large_count+=expected_large;println!("source_moss_combined={region}{label} stage9_grass_traces={} tree_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",grass_trace.len(),all.len(),posts.len(),source_requests.len(),source_requests.iter().filter(|(_,_,id)|crate::falling::gravity_block(*id)).count());}}assert!(all_count>0&&flower_count>0&&vines>0&&classic>0);if positive.is_some(){assert!(rooted>0&&hanging>0&&azalea>0,"Positive source fixture must contain actual roots and leaves")}println!("source_lush_clay_worldgen_includes clay_cells={clay_cells} dripleaf_cells={dripleaf_cells}");assert!(clay_cells>0&&dripleaf_cells>0);println!("source_rooted_azalea_worldgen_states rooted_dirt={rooted} hanging_roots={hanging} azalea_leaves={azalea}");assert!(queue_exact,"Source leaf queue requires exact match");println!("moss_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} tree_cells={large_count} moss_cells={flower_count}");}

#[test]fn source_sugar_cane_worldgen_combined_when_supplied(){let Ok(dir)=std::env::var("XYO_SUGAR_CANE_WORLDGEN_REFERENCE")else{return};let dir=std::path::PathBuf::from(dir);let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let table=dir.with_file_name("milestone-39dev-biome-reference");use std::collections::BTreeMap;let mut queue_exact=true;let mut clay_cells=0;let mut dripleaf_cells=0;let(mut count,mut all_count,mut large_count,mut flower_count,mut spores,mut vines,mut classic,mut rooted,mut hanging,mut azalea)=(0,0,0,0,0,0,0,0,0,0);let regions=vec![("sugar-cane-lush",444,212),("sugar-cane-lush-south",444,213),("sugar-cane-pale",232,-56),("sugar-cane-pale-west",-360,-376),("sugar-cane-plains",-383,-95),("sugar-cane-birch-river",1110,52),("sugar-cane-flower",1112,595),("sugar-cane-positive-v2--384--101",-384,-101)];let mut cane_cells=0;for(region,ox,oz)in regions{for(label,order)in[("-forward",[-1,0,1,2]),("-reverse",[0,1,2,-1])]{let mut t=SourceTerrain::open(&jar,None,&table,2641).unwrap().enable_v38().unwrap();let txt=std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();let mut freeze_trace=BTreeMap::new();let mut grass_trace=BTreeMap::new();let mut tree_trace=BTreeMap::new();let mut birch_trace=BTreeMap::new();let mut spruce_trace=BTreeMap::new();let mut source_requests=Vec::new();let mut region_trace=BTreeMap::new();let(mut trace,mut cluster_trace,mut pointed_trace,mut old_trace,mut lichen_trace,mut expected_all)=(BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new());let mut posts=Vec::new();let mut expected_large=0;let mut expected_hives=BTreeMap::new();for l in txt.lines(){let p=l.split_whitespace().collect::<Vec<_>>();match p[0]{"M"=>{region_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),p[3].parse::<i64>().unwrap()as u64);},"H"=>{let pos=(p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap());let n=p[4].parse::<usize>().unwrap();let occupied_ticks=p[5..].iter().map(|v|{let(a,b)=v.split_once(',').unwrap();(a.parse::<u16>().unwrap(),b.parse::<u16>().unwrap())}).collect::<Vec<_>>();assert_eq!(n,occupied_ticks.len());expected_hives.insert(pos,crate::oak_tree::HivePlan{pos,occupied_ticks});},"Q"=>{source_requests.push(((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[3].parse::<i32>().unwrap(),p[4].parse::<i32>().unwrap(),p[5].parse::<i32>().unwrap()),match(p[6],p[7]){("birch_leaves","1")=>crate::birch_tree::LEAF_END,("spruce_leaves","1")=>crate::spruce_tree::LEAF_END,("farmland","1")=>crate::farmland_neighbor::KIND,("oak_leaves","1")=>crate::world::LEAVES,("azalea_leaves","1")=>crate::azalea_leaf::END,("flowering_azalea_leaves","1")=>crate::azalea_leaf::FLOWER_END,("gravel","2")=>crate::world::GRAVEL,("sand","2")=>crate::world::SAND,("red_sand","2")=>crate::world::RED_SAND,_=>panic!("Unsupported source tree tick row {l}")}));},"V"=>{let i=p[3].parse::<usize>().unwrap();if i>=15{assert_eq!(p[4].parse::<i32>().unwrap(),[44,45,46,47,49,48,22,21,23,17,33,30,35,31,36,34,32,91,79,78,81][i-15]);spruce_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}if i==13||i==14{assert_eq!(p[4].parse::<i32>().unwrap(),if i==13{26}else{27});birch_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}if i==12{assert_eq!(p[4],"55");tree_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}assert_eq!(crate::grass_gen::INDICES[i],p[4].parse::<i32>().unwrap());grass_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));},"Z"=>{freeze_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"T"=>{pointed_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"C"=>{cluster_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"G"|"L"=>{let map=if p[0]=="G"{&mut trace}else{&mut lichen_trace};map.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[3].parse::<bool>().unwrap(),p[4].parse::<i64>().unwrap()as u64));},"F"=>{old_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<usize>().unwrap()),p[5].parse::<i64>().unwrap()as u64);},"B"=>{let q=(p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap());expected_all.insert(q,(p[4].to_owned(),p[5].to_owned()));if p[5].starts_with("Block{minecraft:sugar_cane}"){cane_cells+=1;}if p[5]=="clay"{clay_cells+=1}if p[5].contains("dripleaf"){dripleaf_cells+=1}if p[5]=="rooted_dirt"{rooted+=1;}if p[5].starts_with("Block{minecraft:hanging_roots}"){hanging+=1;}if p[5].starts_with("Block{minecraft:azalea_leaves}")||p[5].starts_with("Block{minecraft:flowering_azalea_leaves}"){azalea+=1;}if p[5].starts_with("Block{minecraft:vine}"){classic+=1;}if p[5].starts_with("Block{minecraft:cave_vines"){vines+=1;}if p[5]=="spore_blossom"{spores+=1;}if p[5].contains("moss_block")||p[5].contains("moss_carpet"){flower_count+=1;}if ["Block{minecraft:spruce_log}","Block{minecraft:spruce_leaves}","Block{minecraft:oak_log}","Block{minecraft:oak_leaves}","Block{minecraft:birch_log}","Block{minecraft:birch_leaves}"].iter().any(|n|p[5].starts_with(n)){expected_large+=1;}},"P"=>posts.push((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap())),_=>{}}}for dx in order{for dz in -1..=1{t.iron_origin((ox+dx,oz+dz)).unwrap();}}assert_eq!(trace,t.large_trace,"large stage2 actual source RNG {region} {label}");assert_eq!(cluster_trace,t.cluster_trace,"cluster stage7 RNG {region} {label}");assert_eq!(pointed_trace,t.pointed_trace,"pointed stage7 RNG {region} {label}");let mossdiff=spruce_trace.iter().filter(|(k,v)|t.spruce_tree_trace.get(k)!=Some(v)).collect::<Vec<_>>();let regiondiff=region_trace.iter().filter(|(k,v)|t.moss_region_trace.get(k)!=Some(v)).collect::<Vec<_>>();let ore_diff=old_trace.iter().filter(|(k,v)|t.iron_trace.get(k)!=Some(v)).collect::<Vec<_>>();eprintln!("Moss trace diagnostic {region} {label} moss={mossdiff:?} region={regiondiff:?} ore={ore_diff:?}");assert_eq!(old_trace,t.iron_trace,"later ore RNG {region} {label}");assert_eq!(tree_trace,t.plain_tree_trace,"Original tree stage9 index 55 trace");assert_eq!(birch_trace,t.birch_tree_trace,"Original birch stage9 RNG/order {region} {label}");assert_eq!(region_trace,t.moss_region_trace,"Original region RNG {region} {label}");assert_eq!(spruce_trace,t.spruce_tree_trace,"Original spruce stage9 RNG/order {region} {label}");let req=t.plain_leaf_requests.iter().copied().zip(t.plain_leaf_species.iter().copied()).map(|((k,p),b)|(k,p,b)).collect::<Vec<_>>();if req!=source_requests{queue_exact=false;let mut delta=BTreeMap::new();for &v in &req{*delta.entry(v).or_insert(0i32)+=1;}for &v in &source_requests{*delta.entry(v).or_insert(0i32)-=1;}eprintln!("Q mismatch {region} {label} native={} source={} diff={:?}",req.len(),source_requests.len(),delta.iter().filter(|(_,n)|**n!=0).take(20).collect::<Vec<_>>());if let Some((i,(a,b)))=req.iter().zip(&source_requests).enumerate().find(|(_, (a,b))|a!=b){eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")}let fmt=|v:&Vec<((i32,i32),(i32,i32,i32),NativeId)>|v.iter().map(|((cx,cz),(x,y,z),b)|format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n")).collect::<String>();std::fs::write(dir.join(format!("native-{region}{label}-requests.tsv")),fmt(&req)).unwrap();}assert_eq!(grass_trace,t.grass_trace,"stage9 grass RNG {region} {label}");assert_eq!(freeze_trace,t.freeze_trace,"freeze stage10 RNG {region} {label}");assert_eq!(lichen_trace,t.lichen_trace,"later lichen RNG {region} {label}");let name=|b|{let st=crate::palette::game_state(b);if crate::world::ice_decor_state(b)||crate::lichen::is_lichen(b)||crate::pointed::profile(b).is_some()||crate::snowy::STATES.contains(&b)||crate::tall_grass::is_tall(b)||crate::fern::is_large(b)||crate::forest_flower::is_tall(b)||crate::pale_carpet::decode(b).is_some()||crate::cave_vines::decode(b).is_some()||matches!(b,crate::world::LOG|crate::world::LOG_X|crate::world::LOG_Z)||crate::birch_tree::log(b)||crate::spruce_tree::log(b)||crate::oak_leaves::is_leaf(b)||crate::hive::profile(b).is_some()||crate::decorators::vine(b).is_some()||crate::hanging_roots::is_root(b)||crate::dripleaf_runtime::is(b)||crate::sugar_cane::is(b){format!("Block{{{}}}[{}]",st.name,st.properties.iter().map(|(k,v)|format!("{k}={v}")).collect::<Vec<_>>().join(","))}else{st.name.trim_start_matches("minecraft:").to_owned()}};let mut all=BTreeMap::new();for cx in ox..=ox+1{let raw=t.raw_chunk((cx,oz)).unwrap();if let Some(ch)=t.decoration_cells.get(&(cx,oz)){for(&p,&b)in ch{let a=raw[((p.0.rem_euclid(16)*16+p.2.rem_euclid(16))*384+p.1+64)as usize];let(a,b)=(name(a),name(b));if a!=b{all.insert(p,(a,b));}}}}let diff=all.iter().filter(|(k,v)|expected_all.get(k)!=Some(v)).take(5).collect::<Vec<_>>();let missing=expected_all.iter().filter(|(k,v)|all.get(k)!=Some(v)).take(5).collect::<Vec<_>>();assert!(all==expected_all,"combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",all.len(),expected_all.len());let mut got=t.decoration_post.iter().filter(|p|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).copied().collect::<Vec<_>>();got.sort_by_key(|p|(p.0.div_euclid(16),p.1.div_euclid(16)));let actual_hives=t.plain_hives.iter().filter(|(p,_)|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).map(|(p,h)|(*p,h.clone())).collect::<BTreeMap<_,_>>();assert_eq!(actual_hives,expected_hives,"Source nest occupant payload {region} {label}");assert_eq!(got,posts,"Post order {region} {label}");count+=grass_trace.len();all_count+=all.len();large_count+=expected_large;println!("source_moss_combined={region}{label} stage9_grass_traces={} tree_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",grass_trace.len(),all.len(),posts.len(),source_requests.len(),source_requests.iter().filter(|(_,_,id)|crate::falling::gravity_block(*id)).count());}}assert!(all_count>0&&flower_count>0&&vines>0&&classic>0);assert_eq!(cane_cells,10,"exact source natural cane positive both orders");println!("source_sugar_cane_natural_cells={cane_cells}");println!("source_lush_clay_worldgen_includes clay_cells={clay_cells} dripleaf_cells={dripleaf_cells}");assert!(clay_cells>0&&dripleaf_cells>0);println!("source_rooted_azalea_worldgen_states rooted_dirt={rooted} hanging_roots={hanging} azalea_leaves={azalea}");assert!(queue_exact,"Source leaf queue requires exact match");println!("moss_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} tree_cells={large_count} moss_cells={flower_count}");}

#[test]fn source_cactus_worldgen_combined_when_supplied(){let Ok(dir)=std::env::var("XYO_CACTUS_WORLDGEN_REFERENCE")else{return};let dir=std::path::PathBuf::from(dir);let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let table=dir.with_file_name("milestone-39dev-biome-reference");use std::collections::BTreeMap;let mut queue_exact=true;let mut clay_cells=0;let mut dripleaf_cells=0;let(mut count,mut all_count,mut large_count,mut flower_count,mut spores,mut vines,mut classic,mut rooted,mut hanging,mut azalea)=(0,0,0,0,0,0,0,0,0,0);let regions=[("cactus-positive-105-141",105,141,"-forward",[-1,0,1,2]),("cactus-positive-106-140",106,140,"-forward",[-1,0,1,2]),("cactus-positive-475--254",475,-254,"-forward",[-1,0,1,2]),("cactus-positive-88-143",88,143,"-forward",[-1,0,1,2]),("cactus-positive-89-144",89,144,"-forward",[-1,0,1,2]),("cactus-positive-89-144",89,144,"-reverse",[0,1,2,-1]),("cactus-positive-91-148",91,148,"-forward",[-1,0,1,2])];let(mut cane_cells,mut cactus_cells,mut cactus_flowers,mut cactus_traces)=(0,0,0,0);for(region,ox,oz,label,order)in regions{let mut t=SourceTerrain::open(&jar,None,&table,2641).unwrap().enable_v39().unwrap();let txt=std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();let mut freeze_trace=BTreeMap::new();let mut grass_trace=BTreeMap::new();let mut tree_trace=BTreeMap::new();let mut birch_trace=BTreeMap::new();let mut spruce_trace=BTreeMap::new();let mut source_requests=Vec::new();let mut region_trace=BTreeMap::new();let(mut trace,mut cluster_trace,mut pointed_trace,mut old_trace,mut lichen_trace,mut expected_all)=(BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new(),BTreeMap::new());let mut posts=Vec::new();let mut expected_large=0;let mut expected_hives=BTreeMap::new();for l in txt.lines(){let p=l.split_whitespace().collect::<Vec<_>>();match p[0]{"M"=>{region_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),p[3].parse::<i64>().unwrap()as u64);},"H"=>{let pos=(p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap());let n=p[4].parse::<usize>().unwrap();let occupied_ticks=p[5..].iter().map(|v|{let(a,b)=v.split_once(',').unwrap();(a.parse::<u16>().unwrap(),b.parse::<u16>().unwrap())}).collect::<Vec<_>>();assert_eq!(n,occupied_ticks.len());expected_hives.insert(pos,crate::oak_tree::HivePlan{pos,occupied_ticks});},"Q"=>{source_requests.push(((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[3].parse::<i32>().unwrap(),p[4].parse::<i32>().unwrap(),p[5].parse::<i32>().unwrap()),match(p[6],p[7]){("birch_leaves","1")=>crate::birch_tree::LEAF_END,("spruce_leaves","1")=>crate::spruce_tree::LEAF_END,("farmland","1")=>crate::farmland_neighbor::KIND,("oak_leaves","1")=>crate::world::LEAVES,("azalea_leaves","1")=>crate::azalea_leaf::END,("flowering_azalea_leaves","1")=>crate::azalea_leaf::FLOWER_END,("gravel","2")=>crate::world::GRAVEL,("sand","2")=>crate::world::SAND,("red_sand","2")=>crate::world::RED_SAND,_=>panic!("Unsupported source tree tick row {l}")}));},"V"=>{let i=p[3].parse::<usize>().unwrap();if i>=15{if i>=36{cactus_traces+=1;}assert_eq!(p[4].parse::<i32>().unwrap(),[44,45,46,47,49,48,22,21,23,17,33,30,35,31,36,34,32,91,79,78,81,87,86][i-15]);spruce_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}if i==13||i==14{assert_eq!(p[4].parse::<i32>().unwrap(),if i==13{26}else{27});birch_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}if i==12{assert_eq!(p[4],"55");tree_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));continue}assert_eq!(crate::grass_gen::INDICES[i],p[4].parse::<i32>().unwrap());grass_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),i),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));},"Z"=>{freeze_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"T"=>{pointed_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"C"=>{cluster_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));},"G"|"L"=>{let map=if p[0]=="G"{&mut trace}else{&mut lichen_trace};map.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap()),(p[3].parse::<bool>().unwrap(),p[4].parse::<i64>().unwrap()as u64));},"F"=>{old_trace.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<usize>().unwrap()),p[5].parse::<i64>().unwrap()as u64);},"B"=>{let q=(p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap());expected_all.insert(q,(p[4].to_owned(),p[5].to_owned()));if p[5].starts_with("Block{minecraft:sugar_cane}"){cane_cells+=1;}if p[5]=="Block{minecraft:cactus}[age=0]"{cactus_cells+=1;}if p[5]=="cactus_flower"{cactus_flowers+=1;}if p[5]=="clay"{clay_cells+=1}if p[5].contains("dripleaf"){dripleaf_cells+=1}if p[5]=="rooted_dirt"{rooted+=1;}if p[5].starts_with("Block{minecraft:hanging_roots}"){hanging+=1;}if p[5].starts_with("Block{minecraft:azalea_leaves}")||p[5].starts_with("Block{minecraft:flowering_azalea_leaves}"){azalea+=1;}if p[5].starts_with("Block{minecraft:vine}"){classic+=1;}if p[5].starts_with("Block{minecraft:cave_vines"){vines+=1;}if p[5]=="spore_blossom"{spores+=1;}if p[5].contains("moss_block")||p[5].contains("moss_carpet"){flower_count+=1;}if ["Block{minecraft:spruce_log}","Block{minecraft:spruce_leaves}","Block{minecraft:oak_log}","Block{minecraft:oak_leaves}","Block{minecraft:birch_log}","Block{minecraft:birch_leaves}"].iter().any(|n|p[5].starts_with(n)){expected_large+=1;}},"P"=>posts.push((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<i32>().unwrap())),_=>{}}}for dx in order{for dz in -1..=1{t.iron_origin((ox+dx,oz+dz)).unwrap();}}assert_eq!(trace,t.large_trace,"large stage2 actual source RNG {region} {label}");assert_eq!(cluster_trace,t.cluster_trace,"cluster stage7 RNG {region} {label}");assert_eq!(pointed_trace,t.pointed_trace,"pointed stage7 RNG {region} {label}");let mossdiff=spruce_trace.iter().filter(|(k,v)|t.spruce_tree_trace.get(k)!=Some(v)).collect::<Vec<_>>();let regiondiff=region_trace.iter().filter(|(k,v)|t.moss_region_trace.get(k)!=Some(v)).collect::<Vec<_>>();let ore_diff=old_trace.iter().filter(|(k,v)|t.iron_trace.get(k)!=Some(v)).collect::<Vec<_>>();eprintln!("Moss trace diagnostic {region} {label} moss={mossdiff:?} region={regiondiff:?} ore={ore_diff:?}");assert_eq!(old_trace,t.iron_trace,"later ore RNG {region} {label}");assert_eq!(tree_trace,t.plain_tree_trace,"Original tree stage9 index 55 trace");assert_eq!(birch_trace,t.birch_tree_trace,"Original birch stage9 RNG/order {region} {label}");assert_eq!(region_trace,t.moss_region_trace,"Original region RNG {region} {label}");assert_eq!(spruce_trace,t.spruce_tree_trace,"Original spruce stage9 RNG/order {region} {label}");let req=t.plain_leaf_requests.iter().copied().zip(t.plain_leaf_species.iter().copied()).map(|((k,p),b)|(k,p,b)).collect::<Vec<_>>();if req!=source_requests{queue_exact=false;let mut delta=BTreeMap::new();for &v in &req{*delta.entry(v).or_insert(0i32)+=1;}for &v in &source_requests{*delta.entry(v).or_insert(0i32)-=1;}eprintln!("Q mismatch {region} {label} native={} source={} diff={:?}",req.len(),source_requests.len(),delta.iter().filter(|(_,n)|**n!=0).take(20).collect::<Vec<_>>());if let Some((i,(a,b)))=req.iter().zip(&source_requests).enumerate().find(|(_, (a,b))|a!=b){eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")}let fmt=|v:&Vec<((i32,i32),(i32,i32,i32),NativeId)>|v.iter().map(|((cx,cz),(x,y,z),b)|format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n")).collect::<String>();std::fs::write(dir.join(format!("native-{region}{label}-requests.tsv")),fmt(&req)).unwrap();}assert_eq!(grass_trace,t.grass_trace,"stage9 grass RNG {region} {label}");assert_eq!(freeze_trace,t.freeze_trace,"freeze stage10 RNG {region} {label}");assert_eq!(lichen_trace,t.lichen_trace,"later lichen RNG {region} {label}");let name=|b|{let st=crate::palette::game_state(b);if crate::world::ice_decor_state(b)||crate::lichen::is_lichen(b)||crate::pointed::profile(b).is_some()||crate::snowy::STATES.contains(&b)||crate::tall_grass::is_tall(b)||crate::fern::is_large(b)||crate::forest_flower::is_tall(b)||crate::pale_carpet::decode(b).is_some()||crate::cave_vines::decode(b).is_some()||matches!(b,crate::world::LOG|crate::world::LOG_X|crate::world::LOG_Z)||crate::birch_tree::log(b)||crate::spruce_tree::log(b)||crate::oak_leaves::is_leaf(b)||crate::hive::profile(b).is_some()||crate::decorators::vine(b).is_some()||crate::hanging_roots::is_root(b)||crate::dripleaf_runtime::is(b)||crate::sugar_cane::is(b)||crate::cactus::is_cactus(b){format!("Block{{{}}}[{}]",st.name,st.properties.iter().map(|(k,v)|format!("{k}={v}")).collect::<Vec<_>>().join(","))}else{st.name.trim_start_matches("minecraft:").to_owned()}};let mut all=BTreeMap::new();for cx in ox..=ox+1{let raw=t.raw_chunk((cx,oz)).unwrap();if let Some(ch)=t.decoration_cells.get(&(cx,oz)){for(&p,&b)in ch{let a=raw[((p.0.rem_euclid(16)*16+p.2.rem_euclid(16))*384+p.1+64)as usize];let(a,b)=(name(a),name(b));if a!=b{all.insert(p,(a,b));}}}}let diff=all.iter().filter(|(k,v)|expected_all.get(k)!=Some(v)).take(5).collect::<Vec<_>>();let missing=expected_all.iter().filter(|(k,v)|all.get(k)!=Some(v)).take(5).collect::<Vec<_>>();assert!(all==expected_all,"combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",all.len(),expected_all.len());let mut got=t.decoration_post.iter().filter(|p|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).copied().collect::<Vec<_>>();got.sort_by_key(|p|(p.0.div_euclid(16),p.1.div_euclid(16)));let actual_hives=t.plain_hives.iter().filter(|(p,_)|p.0.div_euclid(16)>=ox&&p.0.div_euclid(16)<=ox+1&&p.2.div_euclid(16)==oz).map(|(p,h)|(*p,h.clone())).collect::<BTreeMap<_,_>>();assert_eq!(actual_hives,expected_hives,"Source nest occupant payload {region} {label}");assert_eq!(got,posts,"Post order {region} {label}");count+=grass_trace.len();all_count+=all.len();large_count+=expected_large;println!("source_moss_combined={region}{label} stage9_grass_traces={} tree_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",grass_trace.len(),all.len(),posts.len(),source_requests.len(),source_requests.iter().filter(|(_,_,id)|crate::falling::gravity_block(*id)).count());}assert_eq!((count,all_count,cactus_cells,cactus_flowers,cactus_traces),(252,74628,14,0,117));assert!(queue_exact,"Source leaf queue requires exact match");println!("source_cactus_worldgen7_orders252_grass_traces117_cactus_traces74628_cells14_cactus_no_natural_flower_source_sample_exact=true cane={cane_cells} clay={clay_cells} dripleaf={dripleaf_cells} moss={flower_count} rooted={rooted} hanging={hanging} azalea={azalea} vines={vines} classic={classic} spores={spores} trees={large_count}");}

#[test]
fn source_dry_vegetation_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_DRY_VEGETATION_WORLDGEN_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let mut queue_exact = true;
    let mut clay_cells = 0;
    let mut dripleaf_cells = 0;
    let (
        mut count,
        mut all_count,
        mut large_count,
        mut flower_count,
        mut spores,
        mut vines,
        mut classic,
        mut rooted,
        mut hanging,
        mut azalea,
    ) = (0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    let regions=vec![("dry-positive-88-143",88,143),("dry-positive-89-144",89,144),("dry-positive-91-148",91,148),("dry-positive-105-141",105,141),("dry-positive-106-140",106,140),("dry-positive-475--254",475,-254),("dry-positive-886-381",886,381),("dry-positive-108-570",108,570)];
    let mut dry_cells=0;
    let mut cactus_cells=0;
    let mut cane_cells = 0;
    for (region, ox, oz) in regions {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v40()
                .unwrap();
            let txt =
                std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();
            let mut freeze_trace = BTreeMap::new();
            let mut grass_trace = BTreeMap::new();
            let mut tree_trace = BTreeMap::new();
            let mut birch_trace = BTreeMap::new();
            let mut spruce_trace = BTreeMap::new();
            let mut source_requests = Vec::new();
            let mut region_trace = BTreeMap::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            let mut expected_hives = BTreeMap::new();
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "M" => {
                        region_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            p[3].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "H" => {
                        let pos = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        let n = p[4].parse::<usize>().unwrap();
                        let occupied_ticks = p[5..]
                            .iter()
                            .map(|v| {
                                let (a, b) = v.split_once(',').unwrap();
                                (a.parse::<u16>().unwrap(), b.parse::<u16>().unwrap())
                            })
                            .collect::<Vec<_>>();
                        assert_eq!(n, occupied_ticks.len());
                        expected_hives.insert(
                            pos,
                            crate::oak_tree::HivePlan {
                                pos,
                                occupied_ticks,
                            },
                        );
                    }
                    "Q" => {
                        source_requests.push((
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<i32>().unwrap(),
                                p[4].parse::<i32>().unwrap(),
                                p[5].parse::<i32>().unwrap(),
                            ),
                            match (p[6], p[7]) {
                                ("birch_leaves", "1") => crate::birch_tree::LEAF_END,
                                ("spruce_leaves", "1") => crate::spruce_tree::LEAF_END,
                                ("farmland", "1") => crate::farmland_neighbor::KIND,
                                ("oak_leaves", "1") => crate::world::LEAVES,
                                ("azalea_leaves", "1") => crate::azalea_leaf::END,
                                ("flowering_azalea_leaves", "1") => crate::azalea_leaf::FLOWER_END,
                                ("gravel", "2") => crate::world::GRAVEL,
                                ("sand", "2") => crate::world::SAND,
                                ("red_sand", "2") => crate::world::RED_SAND,
                                _ => panic!("Unsupported source tree tick row {l}"),
                            },
                        ));
                    }
                    "V" => {
                        let i = p[3].parse::<usize>().unwrap();
                        if i >= 15 {
                            assert_eq!(
                                p[4].parse::<i32>().unwrap(),
                                [
                                    44, 45, 46, 47, 49, 48, 22, 21, 23, 17, 33, 30, 35, 31, 36, 34,
                                    32, 91, 79, 78, 81,87,86,65,73,75,74,72
                                ][i - 15]
                            );
                            spruce_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 13 || i == 14 {
                            assert_eq!(p[4].parse::<i32>().unwrap(), if i == 13 { 26 } else { 27 });
                            birch_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 12 {
                            assert_eq!(p[4], "55");
                            tree_trace.insert(
                                (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        assert_eq!(crate::grass_gen::INDICES[i], p[4].parse::<i32>().unwrap());
                        grass_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                i,
                            ),
                            (
                                p[5].parse::<bool>().unwrap(),
                                p[6].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if matches!(p[5],"dead_bush"|"short_dry_grass"|"tall_dry_grass"){dry_cells+=1;}
                        if p[5].starts_with("Block{minecraft:cactus}") || p[5]=="cactus_flower"{cactus_cells+=1;}
                        if p[5].starts_with("Block{minecraft:sugar_cane}") {
                            cane_cells += 1;
                        }
                        if p[5] == "clay" {
                            clay_cells += 1
                        }
                        if p[5].contains("dripleaf") {
                            dripleaf_cells += 1
                        }
                        if p[5] == "rooted_dirt" {
                            rooted += 1;
                        }
                        if p[5].starts_with("Block{minecraft:hanging_roots}") {
                            hanging += 1;
                        }
                        if p[5].starts_with("Block{minecraft:azalea_leaves}")
                            || p[5].starts_with("Block{minecraft:flowering_azalea_leaves}")
                        {
                            azalea += 1;
                        }
                        if p[5].starts_with("Block{minecraft:vine}") {
                            classic += 1;
                        }
                        if p[5].starts_with("Block{minecraft:cave_vines") {
                            vines += 1;
                        }
                        if p[5] == "spore_blossom" {
                            spores += 1;
                        }
                        if p[5].contains("moss_block") || p[5].contains("moss_carpet") {
                            flower_count += 1;
                        }
                        if [
                            "Block{minecraft:spruce_log}",
                            "Block{minecraft:spruce_leaves}",
                            "Block{minecraft:oak_log}",
                            "Block{minecraft:oak_leaves}",
                            "Block{minecraft:birch_log}",
                            "Block{minecraft:birch_leaves}",
                        ]
                        .iter()
                        .any(|n| p[5].starts_with(n))
                        {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            let mossdiff = spruce_trace
                .iter()
                .filter(|(k, v)| t.spruce_tree_trace.get(k) != Some(v))
                .collect::<Vec<_>>();
            let regiondiff = region_trace
                .iter()
                .filter(|(k, v)| t.moss_region_trace.get(k) != Some(v))
                .collect::<Vec<_>>();
            let ore_diff = old_trace
                .iter()
                .filter(|(k, v)| t.iron_trace.get(k) != Some(v))
                .collect::<Vec<_>>();
            eprintln!(
                "Moss trace diagnostic {region} {label} moss={mossdiff:?} region={regiondiff:?} ore={ore_diff:?}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                tree_trace, t.plain_tree_trace,
                "Original tree stage9 index 55 trace"
            );
            assert_eq!(
                birch_trace, t.birch_tree_trace,
                "Original birch stage9 RNG/order {region} {label}"
            );
            assert_eq!(
                region_trace, t.moss_region_trace,
                "Original region RNG {region} {label}"
            );
            assert_eq!(
                spruce_trace, t.spruce_tree_trace,
                "Original spruce stage9 RNG/order {region} {label}"
            );
            let req = t
                .plain_leaf_requests
                .iter()
                .copied()
                .zip(t.plain_leaf_species.iter().copied())
                .map(|((k, p), b)| (k, p, b))
                .collect::<Vec<_>>();
            if req != source_requests {
                queue_exact = false;
                let mut delta = BTreeMap::new();
                for &v in &req {
                    *delta.entry(v).or_insert(0i32) += 1;
                }
                for &v in &source_requests {
                    *delta.entry(v).or_insert(0i32) -= 1;
                }
                eprintln!(
                    "Q mismatch {region} {label} native={} source={} diff={:?}",
                    req.len(),
                    source_requests.len(),
                    delta
                        .iter()
                        .filter(|(_, n)| **n != 0)
                        .take(20)
                        .collect::<Vec<_>>()
                );
                if let Some((i, (a, b))) = req
                    .iter()
                    .zip(&source_requests)
                    .enumerate()
                    .find(|(_, (a, b))| a != b)
                {
                    eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")
                }
                let fmt = |v: &Vec<((i32, i32), (i32, i32, i32), NativeId)>| {
                    v.iter()
                        .map(|((cx, cz), (x, y, z), b)| format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n"))
                        .collect::<String>()
                };
                std::fs::write(
                    dir.join(format!("native-{region}{label}-requests.tsv")),
                    fmt(&req),
                )
                .unwrap();
            }
            assert_eq!(
                grass_trace, t.grass_trace,
                "stage9 grass RNG {region} {label}"
            );
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                    || crate::tall_grass::is_tall(b)
                    || crate::fern::is_large(b)
                    || crate::forest_flower::is_tall(b)
                    || crate::pale_carpet::decode(b).is_some()
                    || crate::cave_vines::decode(b).is_some()
                    || matches!(
                        b,
                        crate::world::LOG | crate::world::LOG_X | crate::world::LOG_Z
                    )
                    || crate::birch_tree::log(b)
                    || crate::spruce_tree::log(b)
                    || crate::oak_leaves::is_leaf(b)
                    || crate::hive::profile(b).is_some()
                    || crate::decorators::vine(b).is_some()
                    || crate::hanging_roots::is_root(b)
                    || crate::dripleaf_runtime::is(b)
                    || crate::sugar_cane::is(b)
                    || crate::cactus::is_cactus(b)
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            let actual_hives = t
                .plain_hives
                .iter()
                .filter(|(p, _)| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .map(|(p, h)| (*p, h.clone()))
                .collect::<BTreeMap<_, _>>();
            assert_eq!(
                actual_hives, expected_hives,
                "Source nest occupant payload {region} {label}"
            );
            assert_eq!(got, posts, "Post order {region} {label}");
            count += grass_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_moss_combined={region}{label} stage9_grass_traces={} tree_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",
                grass_trace.len(),
                all.len(),
                posts.len(),
                source_requests.len(),
                source_requests
                    .iter()
                    .filter(|(_, _, id)| crate::falling::gravity_block(*id))
                    .count()
            );
        }
    }
    assert!(all_count>0);
    assert_eq!(dry_cells,218);
    println!("source_dry_vegetation_natural_cells={dry_cells} cactus_cells={cactus_cells} cane_cells={cane_cells}");
    assert!(queue_exact, "Source leaf queue requires exact match");
    println!(
        "moss_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} tree_cells={large_count} moss_cells={flower_count}"
    );
}

#[test]
fn source_savanna_worldgen_combined_when_supplied() {
    let Ok(dir) = std::env::var("XYO_SAVANNA_WORLDGEN_REFERENCE") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table = dir.with_file_name("milestone-39dev-biome-reference");
    use std::collections::BTreeMap;
    let mut queue_exact = true;
    let mut clay_cells = 0;
    let mut dripleaf_cells = 0;
    let (
        mut count,
        mut all_count,
        mut large_count,
        mut flower_count,
        mut spores,
        mut vines,
        mut classic,
        mut rooted,
        mut hanging,
        mut azalea,
    ) = (0, 0, 0, 0, 0, 0, 0, 0, 0, 0);
    let regions=vec![("savanna-160-118",-160,118),("plateau-508-398",-508,-398),("windswept508-212",508,212),("windswept510-212",510,212),("windswept507-212",507,212)];
    let mut dry_cells=0;let mut acacia_cells=0;let mut windswept_acacia=0;
    let mut cactus_cells=0;
    let mut cane_cells = 0;
    for (region, ox, oz) in regions {
        for (label, order) in [("-forward", [-1, 0, 1, 2]), ("-reverse", [0, 1, 2, -1])] {
            let mut t = SourceTerrain::open(&jar, None, &table, 2641)
                .unwrap()
                .enable_v41()
                .unwrap();
            let txt =
                std::fs::read_to_string(dir.join(format!("source-{region}{label}.tsv"))).unwrap();
            let mut freeze_trace = BTreeMap::new();
            let mut grass_trace = BTreeMap::new();
            let mut tree_trace = BTreeMap::new();
            let mut birch_trace = BTreeMap::new();
            let mut spruce_trace = BTreeMap::new();
            let mut source_requests = Vec::new();
            let mut region_trace = BTreeMap::new();
            let (
                mut trace,
                mut cluster_trace,
                mut pointed_trace,
                mut old_trace,
                mut lichen_trace,
                mut expected_all,
            ) = (
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
                BTreeMap::new(),
            );
            let mut posts = Vec::new();
            let mut expected_large = 0;
            let mut expected_hives = BTreeMap::new();
            for l in txt.lines() {
                let p = l.split_whitespace().collect::<Vec<_>>();
                match p[0] {
                    "M" => {
                        region_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            p[3].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "H" => {
                        let pos = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        let n = p[4].parse::<usize>().unwrap();
                        let occupied_ticks = p[5..]
                            .iter()
                            .map(|v| {
                                let (a, b) = v.split_once(',').unwrap();
                                (a.parse::<u16>().unwrap(), b.parse::<u16>().unwrap())
                            })
                            .collect::<Vec<_>>();
                        assert_eq!(n, occupied_ticks.len());
                        expected_hives.insert(
                            pos,
                            crate::oak_tree::HivePlan {
                                pos,
                                occupied_ticks,
                            },
                        );
                    }
                    "Q" => {
                        source_requests.push((
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<i32>().unwrap(),
                                p[4].parse::<i32>().unwrap(),
                                p[5].parse::<i32>().unwrap(),
                            ),
                            match (p[6], p[7]) {
                                ("birch_leaves", "1") => crate::birch_tree::LEAF_END,
                                ("spruce_leaves", "1") => crate::spruce_tree::LEAF_END,
                                ("acacia_leaves","1")=>crate::acacia_tree::LEAF_END,
                                ("farmland", "1") => crate::farmland_neighbor::KIND,
                                ("oak_leaves", "1") => crate::world::LEAVES,
                                ("azalea_leaves", "1") => crate::azalea_leaf::END,
                                ("flowering_azalea_leaves", "1") => crate::azalea_leaf::FLOWER_END,
                                ("gravel", "2") => crate::world::GRAVEL,
                                ("sand", "2") => crate::world::SAND,
                                ("red_sand", "2") => crate::world::RED_SAND,
                                _ => panic!("Unsupported source tree tick row {l}"),
                            },
                        ));
                    }
                    "V" => {
                        let i = p[3].parse::<usize>().unwrap();
                        if i >= 15 {
                            assert_eq!(
                                p[4].parse::<i32>().unwrap(),
                                [
                                    44, 45, 46, 47, 49, 48, 22, 21, 23, 17, 33, 30, 35, 31, 36, 34,
                                    32, 91, 79, 78, 81,87,86,65,73,75,74,72,12,1
                                ][i - 15]
                            );
                            spruce_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 13 || i == 14 {
                            assert_eq!(p[4].parse::<i32>().unwrap(), if i == 13 { 26 } else { 27 });
                            birch_trace.insert(
                                (
                                    p[1].parse::<i32>().unwrap(),
                                    p[2].parse::<i32>().unwrap(),
                                    i,
                                ),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        if i == 12 {
                            assert_eq!(p[4], "55");
                            tree_trace.insert(
                                (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                                (
                                    p[5].parse::<bool>().unwrap(),
                                    p[6].parse::<i64>().unwrap() as u64,
                                ),
                            );
                            continue;
                        }
                        assert_eq!(crate::grass_gen::INDICES[i], p[4].parse::<i32>().unwrap());
                        grass_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                i,
                            ),
                            (
                                p[5].parse::<bool>().unwrap(),
                                p[6].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "Z" => {
                        freeze_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "T" => {
                        pointed_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "C" => {
                        cluster_trace.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[4].parse::<bool>().unwrap(),
                                p[5].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "G" | "L" => {
                        let map = if p[0] == "G" {
                            &mut trace
                        } else {
                            &mut lichen_trace
                        };
                        map.insert(
                            (p[1].parse::<i32>().unwrap(), p[2].parse::<i32>().unwrap()),
                            (
                                p[3].parse::<bool>().unwrap(),
                                p[4].parse::<i64>().unwrap() as u64,
                            ),
                        );
                    }
                    "F" => {
                        old_trace.insert(
                            (
                                p[1].parse::<i32>().unwrap(),
                                p[2].parse::<i32>().unwrap(),
                                p[3].parse::<usize>().unwrap(),
                            ),
                            p[5].parse::<i64>().unwrap() as u64,
                        );
                    }
                    "B" => {
                        let q = (
                            p[1].parse::<i32>().unwrap(),
                            p[2].parse::<i32>().unwrap(),
                            p[3].parse::<i32>().unwrap(),
                        );
                        expected_all.insert(q, (p[4].to_owned(), p[5].to_owned()));
                        if matches!(p[5],"dead_bush"|"short_dry_grass"|"tall_dry_grass"){dry_cells+=1;}if p[5].starts_with("Block{minecraft:acacia_log}")||p[5].starts_with("Block{minecraft:acacia_leaves}"){acacia_cells+=1;if region.starts_with("windswept"){windswept_acacia+=1;}}
                        if p[5].starts_with("Block{minecraft:cactus}") || p[5]=="cactus_flower"{cactus_cells+=1;}
                        if p[5].starts_with("Block{minecraft:sugar_cane}") {
                            cane_cells += 1;
                        }
                        if p[5] == "clay" {
                            clay_cells += 1
                        }
                        if p[5].contains("dripleaf") {
                            dripleaf_cells += 1
                        }
                        if p[5] == "rooted_dirt" {
                            rooted += 1;
                        }
                        if p[5].starts_with("Block{minecraft:hanging_roots}") {
                            hanging += 1;
                        }
                        if p[5].starts_with("Block{minecraft:azalea_leaves}")
                            || p[5].starts_with("Block{minecraft:flowering_azalea_leaves}")
                        {
                            azalea += 1;
                        }
                        if p[5].starts_with("Block{minecraft:vine}") {
                            classic += 1;
                        }
                        if p[5].starts_with("Block{minecraft:cave_vines") {
                            vines += 1;
                        }
                        if p[5] == "spore_blossom" {
                            spores += 1;
                        }
                        if p[5].contains("moss_block") || p[5].contains("moss_carpet") {
                            flower_count += 1;
                        }
                        if [
                            "Block{minecraft:spruce_log}",
                            "Block{minecraft:spruce_leaves}","Block{minecraft:acacia_log}","Block{minecraft:acacia_leaves}",
                            "Block{minecraft:oak_log}",
                            "Block{minecraft:oak_leaves}",
                            "Block{minecraft:birch_log}",
                            "Block{minecraft:birch_leaves}",
                        ]
                        .iter()
                        .any(|n| p[5].starts_with(n))
                        {
                            expected_large += 1;
                        }
                    }
                    "P" => posts.push((
                        p[1].parse::<i32>().unwrap(),
                        p[2].parse::<i32>().unwrap(),
                        p[3].parse::<i32>().unwrap(),
                    )),
                    _ => {}
                }
            }
            for dx in order {
                for dz in -1..=1 {
                    t.iron_origin((ox + dx, oz + dz)).unwrap();
                }
            }
            assert_eq!(
                trace, t.large_trace,
                "large stage2 actual source RNG {region} {label}"
            );
            assert_eq!(
                cluster_trace, t.cluster_trace,
                "cluster stage7 RNG {region} {label}"
            );
            assert_eq!(
                pointed_trace, t.pointed_trace,
                "pointed stage7 RNG {region} {label}"
            );
            let mossdiff = spruce_trace
                .iter()
                .filter(|(k, v)| t.spruce_tree_trace.get(k) != Some(v))
                .collect::<Vec<_>>();
            let regiondiff = region_trace
                .iter()
                .filter(|(k, v)| t.moss_region_trace.get(k) != Some(v))
                .collect::<Vec<_>>();
            let ore_diff = old_trace
                .iter()
                .filter(|(k, v)| t.iron_trace.get(k) != Some(v))
                .collect::<Vec<_>>();
            eprintln!(
                "Moss trace diagnostic {region} {label} moss={mossdiff:?} region={regiondiff:?} ore={ore_diff:?}"
            );
            assert_eq!(old_trace, t.iron_trace, "later ore RNG {region} {label}");
            assert_eq!(
                tree_trace, t.plain_tree_trace,
                "Original tree stage9 index 55 trace"
            );
            assert_eq!(
                birch_trace, t.birch_tree_trace,
                "Original birch stage9 RNG/order {region} {label}"
            );
            assert_eq!(
                region_trace, t.moss_region_trace,
                "Original region RNG {region} {label}"
            );
            assert_eq!(
                spruce_trace, t.spruce_tree_trace,
                "Original spruce stage9 RNG/order {region} {label}"
            );
            let req = t
                .plain_leaf_requests
                .iter()
                .copied()
                .zip(t.plain_leaf_species.iter().copied())
                .map(|((k, p), b)| (k, p, b))
                .collect::<Vec<_>>();
            if req != source_requests {
                queue_exact = false;
                let mut delta = BTreeMap::new();
                for &v in &req {
                    *delta.entry(v).or_insert(0i32) += 1;
                }
                for &v in &source_requests {
                    *delta.entry(v).or_insert(0i32) -= 1;
                }
                eprintln!(
                    "Q mismatch {region} {label} native={} source={} diff={:?}",
                    req.len(),
                    source_requests.len(),
                    delta
                        .iter()
                        .filter(|(_, n)| **n != 0)
                        .take(20)
                        .collect::<Vec<_>>()
                );
                if let Some((i, (a, b))) = req
                    .iter()
                    .zip(&source_requests)
                    .enumerate()
                    .find(|(_, (a, b))| a != b)
                {
                    eprintln!("Q first mismatch {i}: native {a:?} source {b:?}")
                }
                let fmt = |v: &Vec<((i32, i32), (i32, i32, i32), NativeId)>| {
                    v.iter()
                        .map(|((cx, cz), (x, y, z), b)| format!("{cx}\t{cz}\t{x}\t{y}\t{z}\t{b}\n"))
                        .collect::<String>()
                };
                std::fs::write(
                    dir.join(format!("native-{region}{label}-requests.tsv")),
                    fmt(&req),
                )
                .unwrap();
            }
            assert_eq!(
                grass_trace, t.grass_trace,
                "stage9 grass RNG {region} {label}"
            );
            assert_eq!(
                freeze_trace, t.freeze_trace,
                "freeze stage10 RNG {region} {label}"
            );
            assert_eq!(
                lichen_trace, t.lichen_trace,
                "later lichen RNG {region} {label}"
            );
            let name = |b| {
                let st = crate::palette::game_state(b);
                if crate::world::ice_decor_state(b)
                    || crate::lichen::is_lichen(b)
                    || crate::pointed::profile(b).is_some()
                    || crate::snowy::STATES.contains(&b)
                    || crate::tall_grass::is_tall(b)
                    || crate::fern::is_large(b)
                    || crate::forest_flower::is_tall(b)
                    || crate::pale_carpet::decode(b).is_some()
                    || crate::cave_vines::decode(b).is_some()
                    || matches!(
                        b,
                        crate::world::LOG | crate::world::LOG_X | crate::world::LOG_Z
                    )
                    || crate::birch_tree::log(b)
                    || crate::spruce_tree::log(b)
                    || crate::acacia_tree::log(b)
                    || crate::oak_leaves::is_leaf(b)
                    || crate::hive::profile(b).is_some()
                    || crate::decorators::vine(b).is_some()
                    || crate::hanging_roots::is_root(b)
                    || crate::dripleaf_runtime::is(b)
                    || crate::sugar_cane::is(b)
                    || crate::cactus::is_cactus(b)
                {
                    format!(
                        "Block{{{}}}[{}]",
                        st.name,
                        st.properties
                            .iter()
                            .map(|(k, v)| format!("{k}={v}"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    st.name.trim_start_matches("minecraft:").to_owned()
                }
            };
            let mut all = BTreeMap::new();
            for cx in ox..=ox + 1 {
                let raw = t.raw_chunk((cx, oz)).unwrap();
                if let Some(ch) = t.decoration_cells.get(&(cx, oz)) {
                    for (&p, &b) in ch {
                        let a = raw[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384
                            + p.1
                            + 64) as usize];
                        let (a, b) = (name(a), name(b));
                        if a != b {
                            all.insert(p, (a, b));
                        }
                    }
                }
            }
            let diff = all
                .iter()
                .filter(|(k, v)| expected_all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            let missing = expected_all
                .iter()
                .filter(|(k, v)| all.get(k) != Some(v))
                .take(5)
                .collect::<Vec<_>>();
            assert!(
                all == expected_all,
                "combined stage2 {region} {label} actual {} expected {} diff {diff:?} missing {missing:?}",
                all.len(),
                expected_all.len()
            );
            let mut got = t
                .decoration_post
                .iter()
                .filter(|p| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .copied()
                .collect::<Vec<_>>();
            got.sort_by_key(|p| (p.0.div_euclid(16), p.1.div_euclid(16)));
            let actual_hives = t
                .plain_hives
                .iter()
                .filter(|(p, _)| {
                    p.0.div_euclid(16) >= ox
                        && p.0.div_euclid(16) <= ox + 1
                        && p.2.div_euclid(16) == oz
                })
                .map(|(p, h)| (*p, h.clone()))
                .collect::<BTreeMap<_, _>>();
            assert_eq!(
                actual_hives, expected_hives,
                "Source nest occupant payload {region} {label}"
            );
            assert_eq!(got, posts, "Post order {region} {label}");
            count += grass_trace.len();
            all_count += all.len();
            large_count += expected_large;
            println!(
                "source_moss_combined={region}{label} stage9_grass_traces={} tree_states={expected_large} all_cells={} post_marks={} source_tree_tick_requests={} gravity_requests={}",
                grass_trace.len(),
                all.len(),
                posts.len(),
                source_requests.len(),
                source_requests
                    .iter()
                    .filter(|(_, _, id)| crate::falling::gravity_block(*id))
                    .count()
            );
        }
    }
    assert!(all_count>0);
    assert!(acacia_cells>0);assert!(windswept_acacia>0);println!("source_savanna_acacia_cells={acacia_cells} windswept_acacia={windswept_acacia} preserved_dry={dry_cells} cactus={cactus_cells} cane={cane_cells}");
    assert!(queue_exact, "Source leaf queue requires exact match");
    println!(
        "moss_native_stage9_origin_traces={count} exact_combined_changed_cells={all_count} tree_cells={large_count} moss_cells={flower_count}"
    );
}

