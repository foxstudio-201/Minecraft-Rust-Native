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
fn average(center: f32, first: f32, second: f32, diagonal: f32) -> f32 {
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
#[derive(Debug)]
pub struct Animation {
    pub width: u32,
    pub height: u32,
    pub sequence: Vec<(usize, u32)>,
    pub interpolate: bool,
    pub pixels: Vec<Vec<u8>>,
}
impl Animation {
    pub fn load(r: &mut crate::assets::Reference, name: &str, animated: bool) -> Result<Self> {
        let path = format!("assets/minecraft/textures/block/{name}.png");
        let data = r.read(&path)?;
        let mut decoder = png::Decoder::new(std::io::Cursor::new(data));
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
        let mut buffer = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut buffer).map_err(|e| e.to_string())?;
        let (sw, sh) = (info.width, info.height);
        if sw == 0 || sh == 0 || sw > 4096 || sh > 16384 {
            return Err("Unsupported source fluid atlas dimensions".into());
        }
        let meta: serde_json::Value = if animated {
            serde_json::from_slice(&r.read(&format!("{path}.mcmeta"))?)
                .map_err(|e| e.to_string())?
        } else {
            serde_json::json!({})
        };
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
            sequence,
            interpolate: a["interpolate"].as_bool().unwrap_or(false),
            pixels,
        })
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
