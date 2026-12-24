//! Source-faithful classic atmospheric color (no potion effects), compared to
//! original AtmosphericFogEnvironment.getBaseColor and FogRenderer.computeFogColor.
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn rgb_mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| mix(a[i], b[i], t))
}
fn source_sin(v: f64) -> f32 {
    let i = ((v.abs() * 10430.378350470453 + 0.5) as u64 & 65535) as usize;
    let a = match i {
        0 | 32768 => 0.,
        16384 => 1.,
        49152 => -1.,
        _ => (i as f64 * std::f64::consts::PI * 2. / 65536.).sin() as f32,
    };
    if v < 0. { -a } else { a }
}
pub struct AtmosphericInput {
    pub fog: [f32; 3],
    pub sky: [f32; 3],
    pub sunset: [f32; 4],
    pub angle: f32,
    pub forward_x: f32,
    pub sky_end: f32,
    pub render_chunks: i32,
    pub rain: f32,
    pub thunder: f32,
}
impl AtmosphericInput {
    pub fn base_color(&self) -> [f32; 3] {
        let mut fog = self.fog;
        if self.render_chunks >= 4 {
            let sign = if source_sin((self.angle * 0.017453292f32) as f64) > 0. {
                -1.
            } else {
                1.
            };
            let dir = self.forward_x * sign;
            if dir > 0. && self.sunset[3] > 0. {
                fog = rgb_mix(
                    fog,
                    self.sunset[..3].try_into().unwrap(),
                    dir * self.sunset[3],
                );
            }
        }
        let mut sky = self.sky;
        if self.rain > 0. {
            let rb = 1. - self.rain * 0.5;
            let blue = 1. - self.rain * 0.4;
            sky[0] *= rb;
            sky[1] *= rb;
            sky[2] *= blue;
        }
        if self.thunder > 0. {
            let scale = 1. - self.thunder * 0.5;
            sky = sky.map(|v| v * scale)
        }
        let t = (self.sky_end / 16.).min(self.render_chunks as f32) / 32.;
        let v = mix(0.25, 1., t.clamp(0., 1.));
        let amount = 1. - (v as f64).powf(0.25) as f32;
        rgb_mix(fog, sky, amount)
    }
    pub fn world_color(&self, y: f32, min_y: i32, flat: bool, darken: f32) -> [f32; 4] {
        let onset = if flat { 1. } else { 32. };
        let darkness = ((onset + min_y as f32 - y) / onset).clamp(0., 1.);
        let mut c = self.base_color();
        if darkness > 0. {
            let v = 1. - darkness;
            let s = v * v;
            c = c.map(|v| v * s)
        }
        if darken > 0. {
            for (i, v) in c.iter_mut().enumerate() {
                *v = mix(*v, *v * [0.7, 0.6, 0.6][i], darken)
            }
        }
        [c[0], c[1], c[2], 1.]
    }
}
#[test]
fn original_atmospheric_fog_color_when_supplied() {
    let Ok(q) = std::env::var("XYO_ATMOSPHERIC_FOG_REFERENCE") else {
        return;
    };
    let q = std::path::PathBuf::from(q);
    let mut n = 0;
    let mut max = 0f32;
    for l in std::fs::read_to_string(q.join("source-atmospheric-fog-color.tsv"))
        .unwrap()
        .lines()
    {
        let p = l.split_whitespace().collect::<Vec<_>>();
        if p[0] == "D" {
            assert_eq!(&p[1..], &["0.0", "1024.0", "512.0", "2048.0", "96.0"]);
            continue;
        }
        let a = AtmosphericInput {
            fog: [0.75, 0.84, 1.],
            sky: [0.47, 0.65, 1.],
            sunset: [1., 0.27, 0.05, 0.8],
            angle: p[3].parse().unwrap(),
            forward_x: p[4].parse().unwrap(),
            sky_end: 512.,
            render_chunks: p[2].parse().unwrap(),
            rain: p[6].parse().unwrap(),
            thunder: p[7].parse().unwrap(),
        };
        let base = a.base_color();
        let finalc = a.world_color(p[5].parse().unwrap(), -64, p[1] == "true", 0.);
        for (a, b) in base.into_iter().chain(finalc).zip(&p[8..]) {
            let e = (a - b.parse::<f32>().unwrap()).abs();
            assert!(
                e <= 0.000002,
                "Source atmospheric fog mismatch {l} actual {a} error {e}"
            );
            max = max.max(e)
        }
        n += 1;
    }
    assert_eq!(n, 21600);
    println!(
        "actual_source_atmospheric_fog_color_cases={n}\nsource_fog_base_and_world_color_max_abs_error={max}"
    );
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FogRanges {
    pub environmental_start: f32,
    pub environmental_end: f32,
    pub distance_start: f32,
    pub distance_end: f32,
    pub sky_end: f32,
    pub cloud_end: f32,
}
#[derive(Clone, Copy, Default)]
pub struct RainFog {
    pub multiplier: f32,
}
impl RainFog {
    pub fn update(&mut self, rain: f32, skylight: u8, precipitation: bool, delta: f32) {
        let sky = ((skylight as f32 - 8.) / 7.).clamp(0., 1.);
        let target = rain * sky * if precipitation { 1. } else { 0.5 };
        self.multiplier += (target - self.multiplier) * delta * 0.2;
    }
    pub fn ranges(
        &self,
        rd: i32,
        cr: i32,
        start: f32,
        end: f32,
        sky: f32,
        cloud: f32,
        boss: bool,
    ) -> FogRanges {
        let dist = (rd * 16) as f32;
        let mut a = FogRanges {
            environmental_start: start + (-160.) * self.multiplier,
            environmental_end: 96f32.min(end).max(end + (-256.) * self.multiplier),
            distance_start: dist - (dist / 10.).clamp(4., 64.),
            distance_end: dist,
            sky_end: dist.min(sky),
            cloud_end: ((cr * 16) as f32).min(cloud),
        };
        if boss {
            a.environmental_start = a.environmental_start.min(10.);
            a.environmental_end = a.environmental_end.min(96.);
            a.sky_end = a.environmental_end;
            a.cloud_end = a.environmental_end
        }
        a
    }
}
pub fn fog_vertex_distances(view_relative: [f32; 3]) -> [f32; 2] {
    let [x, y, z] = view_relative;
    [
        (x * x + y * y + z * z).sqrt(),
        (x * x + z * z).sqrt().max(y.abs()),
    ]
}
pub fn fog_strength(v: [f32; 2], r: FogRanges) -> f32 {
    fn linear(d: f32, s: f32, e: f32) -> f32 {
        if d <= s {
            0.
        } else if d >= e {
            1.
        } else {
            (d - s) / (e - s)
        }
    }
    linear(v[0], r.environmental_start, r.environmental_end).max(linear(
        v[1],
        r.distance_start,
        r.distance_end,
    ))
}
#[test]
fn actual_original_atmospheric_ranges_when_supplied() {
    let Ok(q) = std::env::var("XYO_ATMOSPHERIC_FOG_REFERENCE") else {
        return;
    };
    let q = std::path::PathBuf::from(q);
    let mut seq = -1;
    let mut state = RainFog::default();
    let mut n = 0;
    for l in std::fs::read_to_string(q.join("source-atmospheric-fog-range.tsv"))
        .unwrap()
        .lines()
    {
        let p = l.split_whitespace().collect::<Vec<_>>();
        let s = p[0].parse::<i32>().unwrap();
        if s != seq {
            seq = s;
            state = RainFog::default()
        };
        let v = |i: usize| p[i].parse::<f32>().unwrap();
        assert_eq!(
            state.multiplier.to_bits(),
            v(10).to_bits(),
            "Source rain fog old state {l}"
        );
        state.update(v(8), p[7].parse().unwrap(), p[6] == "true", v(9));
        assert_eq!(
            state.multiplier.to_bits(),
            v(11).to_bits(),
            "Original rain fog update {l}"
        );
        let a = state.ranges(
            p[2].parse().unwrap(),
            p[3].parse().unwrap(),
            v(4),
            v(5),
            512.,
            2048.,
            false,
        );
        for (a, b) in [
            a.environmental_start,
            a.environmental_end,
            a.distance_start,
            a.distance_end,
            a.sky_end,
            a.cloud_end,
        ]
        .into_iter()
        .zip(&p[12..])
        {
            assert_eq!(
                a.to_bits(),
                b.parse::<f32>().unwrap().to_bits(),
                "Original fog range {l}"
            )
        }
        n += 1;
    }
    assert_eq!(n, 5760);
    println!(
        "actual_source_fog_range_sequence_steps={n}\nsource_rain_fog_multiplier_and_ranges_bit_mismatches=0"
    );
}
fn source_cos(v: f64) -> f32 {
    let i = ((v.abs() * 10430.378350470453 + 16384. + 0.5) as u64 & 65535) as usize;
    match i {
        0 | 32768 => 0.,
        16384 => 1.,
        49152 => -1.,
        _ => (i as f64 * std::f64::consts::PI * 2. / 65536.).sin() as f32,
    }
}
pub fn sky_disc_vertices(y: f32) -> [[f32; 3]; 10] {
    let mut out = [[0., y, 0.]; 10];
    for i in 0..9 {
        let a = ((-180 + 45 * i as i32) as f32 * 0.017453292f32) as f64;
        out[i + 1] = [y.signum() * 512. * source_cos(a), y, 512. * source_sin(a)]
    }
    out
}
#[test]
fn original_sky_disc_when_supplied() {
    let Ok(q) = std::env::var("XYO_ATMOSPHERIC_FOG_REFERENCE") else {
        return;
    };
    let q = std::path::PathBuf::from(q);
    let mut n = 0;
    for l in std::fs::read_to_string(q.join("source-sky-disc.tsv"))
        .unwrap()
        .lines()
    {
        let p = l.split_whitespace().collect::<Vec<_>>();
        let a = sky_disc_vertices(p[0].parse().unwrap())[p[1].parse::<usize>().unwrap()];
        for (a, b) in a.into_iter().zip(&p[2..]) {
            assert_eq!(
                a.to_bits(),
                b.parse::<f32>().unwrap().to_bits(),
                "Source original sky disc {l}"
            )
        }
        n += 1
    }
    assert_eq!(n, 20);
    println!("source_sky_disc_vertices={n} bit-exact");
}
pub fn source_smoothstep(lo: f32, hi: f32, x: f32) -> f32 {
    let t = ((x - lo) / (hi - lo)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
/// Original source three distinct terrain fog settings. The clouds branch MUST
/// only be exposed after real OIT/cloud depth target integration, not this math.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImprovedFogMode {
    Off,
    Sky,
    SkyClouds,
}
pub fn native_terrain_fog_color(
    color: [f32; 4],
    fog: [f32; 4],
    d: [f32; 2],
    r: FogRanges,
    visibility: f32,
    mode: ImprovedFogMode,
    sky: [f32; 3],
    cloud_premult: [f32; 4],
    terrain_depth: f32,
    cloud_depth: f32,
) -> [f32; 4] {
    fn linear(d: f32, s: f32, e: f32) -> f32 {
        if d <= s {
            0.
        } else if d >= e {
            1.
        } else {
            (d - s) / (e - s)
        }
    }
    let env = linear(d[0], r.environmental_start, r.environmental_end);
    let rd = linear(d[1], r.distance_start, r.distance_end);
    let env_bg = source_smoothstep(0.9, 1., env);
    let f = env.max(rd);
    let bg = env_bg.max(rd);
    let original = color[..3].try_into().unwrap();
    let fog_rgb = fog[..3].try_into().unwrap();
    let rgb = if bg > 0. || visibility < 1. {
        let background = match mode {
            ImprovedFogMode::Off => fog_rgb,
            ImprovedFogMode::Sky => sky,
            ImprovedFogMode::SkyClouds => {
                let a = cloud_premult[3];
                let c = std::array::from_fn(|i| cloud_premult[i] / if a > 0. { a } else { 1. });
                let behind = if cloud_depth >= terrain_depth { 1. } else { 0. };
                rgb_mix(sky, c, a * behind)
            }
        };
        let target = if mode == ImprovedFogMode::Off {
            fog_rgb
        } else {
            rgb_mix(fog_rgb, background, bg)
        };
        rgb_mix(background, rgb_mix(original, target, f), visibility)
    } else {
        rgb_mix(original, fog_rgb, f)
    };
    [rgb[0], rgb[1], rgb[2], color[3]]
}
#[derive(Clone, Copy, Debug)]
pub struct AtmosphericFrame {
    pub color: [f32; 4],
    pub ranges: FogRanges,
    pub sky_occluder: [f32; 2],
}
