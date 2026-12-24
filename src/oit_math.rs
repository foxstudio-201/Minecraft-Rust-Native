// Independently expressed math from local Minecraft 26.4.1 OIT shaders.
// Sums represent real eight-bin/two-target source configuration.
// This is not a claim that the live framebuffer OIT pipeline is connected.
pub const BINS: usize = 8;
pub fn absorbance(trans: f32) -> f32 {
    (-trans.max(0.0001).ln()).clamp(0., 4.)
}
pub fn transmittance(abs: f32) -> f32 {
    (-abs).exp().clamp(0.0001, 1.)
}
pub fn normalized_depth(linear: f32, nearest: f32, farthest: f32) -> f32 {
    let range = (farthest - nearest).max(0.0001);
    let d = (linear - nearest).clamp(0., range);
    let high = (BINS as f32 - 2.) / BINS as f32;
    if high * range <= 10. {
        d / range
    } else if d <= 10. {
        d / 10. * high
    } else {
        high + (d - 10.) / (range - 10.) * (1. - high)
    }
}
pub fn add_transmittance(trans: f32, depth: f32) -> [f32; BINS] {
    let a = absorbance(trans);
    let f = depth * (BINS - 1) as f32;
    let i = f.floor() as usize;
    std::array::from_fn(|j| {
        if j > i {
            a
        } else if j == i {
            a * (1. - f.fract())
        } else {
            0.
        }
    })
}
pub fn sample_absorbance(bins: [f32; BINS], d: f32, current: f32) -> f32 {
    if bins[BINS - 1] == 0. {
        return 0.;
    }
    let depth = d * (BINS - 1) as f32;
    let within = depth.fract();
    let b = (depth.floor() as usize).min(BINS - 1);
    let sb = bins[b] - current * (1. - within);
    let sa = if b >= 1 { bins[b - 1] } else { 0. };
    let t = if depth >= BINS as f32 { 1. } else { within };
    sa * (1. - t) + sb * t
}
pub fn source_transmittance(bins: [f32; BINS], d: f32, current: f32) -> f32 {
    transmittance(sample_absorbance(bins, d, absorbance(current)))
}
pub fn accumulation(color: [f32; 4], depth: f32, bins: [f32; BINS], additive: bool) -> [f32; 4] {
    let t = source_transmittance(bins, depth, if additive { 1. } else { 1. - color[3] });
    [
        color[0] * color[3] * t,
        color[1] * color[3] * t,
        color[2] * color[3] * t,
        if additive { 0. } else { color[3] * t },
    ]
}
pub fn composite(acc: [f32; 4], bins: [f32; BINS]) -> Option<[f32; 4]> {
    let t = source_transmittance(bins, 100000., 1.);
    let coverage = 1. - if t < 0.02 { 0. } else { t };
    if coverage < 0.00001 && acc[0] + acc[1] + acc[2] < 0.00001 {
        return None;
    }
    let n = if acc[3] > 0.00001 {
        coverage / acc[3]
    } else {
        1.
    };
    Some([acc[0] * n, acc[1] * n, acc[2] * n, coverage])
}
#[derive(Clone, Copy, Debug)]
pub struct Fragment {
    pub linear: f32,
    pub source_device: f32,
    pub color: [f32; 4],
    pub additive: bool,
}
#[derive(Clone, Copy, Debug)]
pub struct Pixel {
    pub bins: [f32; BINS],
    pub accumulation: [f32; 4],
    pub nearest: f32,
    pub farthest: f32,
    pub nearest_device: f32,
    pub opaque_device: f32,
    pub composite: Option<[f32; 4]>,
}
pub fn pixel(fragments: &[Fragment], opaque_scene_depth: f32) -> Option<Pixel> {
    let mut nearest = f32::INFINITY;
    let mut farthest = 0f32;
    let mut nearest_device = 0f32;
    let mut opaque_device = opaque_scene_depth;
    for f in fragments
        .iter()
        .filter(|f| f.source_device >= opaque_scene_depth && f.color[3] >= 0.01)
    {
        nearest = nearest.min(f.linear);
        farthest = farthest.max(f.linear);
        nearest_device = nearest_device.max(f.source_device);
        if f.color[3] > 0.99 {
            opaque_device = opaque_device.max(f.source_device)
        }
    }
    if !nearest.is_finite() {
        return None;
    }
    if opaque_device > opaque_scene_depth {
        if let Some(f) = fragments.iter().find(|f| f.source_device == opaque_device) {
            farthest = farthest.min(f.linear)
        }
    }
    let mut bins = [0.; BINS];
    for f in fragments
        .iter()
        .filter(|f| f.source_device >= opaque_device && !f.additive)
    {
        let d = normalized_depth(f.linear, nearest, farthest);
        let a = add_transmittance(1. - f.color[3], d);
        for i in 0..BINS {
            bins[i] += a[i]
        }
    }
    let mut acc = [0.; 4];
    for f in fragments
        .iter()
        .filter(|f| f.source_device >= opaque_device)
    {
        let d = normalized_depth(f.linear, nearest, farthest);
        let c = accumulation(f.color, d, bins, f.additive);
        for i in 0..4 {
            acc[i] += c[i]
        }
    }
    Some(Pixel {
        bins,
        accumulation: acc,
        nearest,
        farthest,
        nearest_device,
        opaque_device,
        composite: composite(acc, bins),
    })
}
