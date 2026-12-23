use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use std::path::Path;
type Result<T> = std::result::Result<T, String>;
const SIZE: usize = 2048;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    bytes: Box<[u8]>,
}
impl Layer {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != SIZE {
            return Err(format!("Light nibble layer must contain {SIZE} bytes"));
        }
        Ok(Self {
            bytes: bytes.to_vec().into_boxed_slice(),
        })
    }
    pub fn filled(level: u8) -> Self {
        let n = level & 15;
        Self {
            bytes: vec![n | (n << 4); SIZE].into_boxed_slice(),
        }
    }
    pub fn get(&self, x: usize, y: usize, z: usize) -> Option<u8> {
        if x > 15 || y > 15 || z > 15 {
            return None;
        }
        let index = (y << 8) | (z << 4) | x;
        Some((self.bytes[index >> 1] >> (4 * (index & 1))) & 15)
    }
    pub fn set(&mut self, x: usize, y: usize, z: usize, level: u8) -> Result<()> {
        if x > 15 || y > 15 || z > 15 {
            return Err("Light coordinate outside section".into());
        }
        let i = (y << 8) | (z << 4) | x;
        let shift = 4 * (i & 1);
        let b = &mut self.bytes[i >> 1];
        *b = (*b & !(15 << shift)) | ((level & 15) << shift);
        Ok(())
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn json(&self) -> Value {
        json!(self.bytes.as_ref())
    }
    pub fn parse(v: &Value) -> Result<Self> {
        let values = v.as_array().ok_or("Light layer JSON must be byte array")?;
        let bytes = values
            .iter()
            .map(|n| {
                n.as_u64()
                    .and_then(|n| u8::try_from(n).ok())
                    .ok_or("Invalid light layer byte".into())
            })
            .collect::<Result<Vec<_>>>()?;
        Self::from_bytes(&bytes)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SectionLight {
    pub sky: Option<Layer>,
    pub block: Option<Layer>,
}
impl SectionLight {
    pub fn json(&self) -> Value {
        json!({"sky":self.sky.as_ref().map(Layer::json),"block":self.block.as_ref().map(Layer::json)})
    }
    pub fn parse(v: &Value) -> Result<Self> {
        Ok(Self {
            sky: if v["sky"].is_null() {
                None
            } else {
                Some(Layer::parse(&v["sky"])?)
            },
            block: if v["block"].is_null() {
                None
            } else {
                Some(Layer::parse(&v["block"])?)
            },
        })
    }
}

pub fn pack(block: u32, sky: u32) -> u32 {
    (block << 4) | (sky << 20)
}
pub fn block(p: u32) -> u32 {
    (p >> 4) & 15
}
pub fn sky(p: u32) -> u32 {
    (p >> 20) & 15
}
pub fn smooth_pack(b: u32, s: u32) -> u32 {
    (b & 255) | ((s & 255) << 16)
}
pub fn smooth_block(v: u32) -> u32 {
    v & 255
}
pub fn smooth_sky(v: u32) -> u32 {
    (v >> 16) & 255
}
pub fn maximum(a: u32, b: u32) -> u32 {
    pack(block(a).max(block(b)), sky(a).max(sky(b)))
}
pub fn with_emission(a: u32, e: u32) -> u32 {
    if e == 0 {
        a
    } else {
        pack(block(a).max(e), sky(a).max(e))
    }
}
pub fn smooth_emission(v: u32, e: f32) -> u32 {
    smooth_pack(
        (smooth_block(v) + (e.clamp(0., 1.) * 240.) as u32).min(240),
        smooth_sky(v),
    )
}
pub fn smooth_blend(mut a: u32, mut b: u32, mut c: u32, d: u32) -> u32 {
    if sky(d) > 2 || block(d) > 2 {
        let repair = |v: u32| {
            if v == 0 {
                d
            } else if sky(v) == 0 {
                v | (d & 0xff0000)
            } else {
                v
            }
        };
        a = repair(a);
        b = repair(b);
        c = repair(c);
    }
    ((a + b + c + d) >> 2) & 0xff00ff
}
pub fn weighted(v: [u32; 4], w: [f32; 4]) -> u32 {
    let sum = |extract: fn(u32) -> u32| -> u32 {
        ((extract(v[0]) as f32 * w[0])
            + (extract(v[1]) as f32 * w[1])
            + (extract(v[2]) as f32 * w[2])
            + (extract(v[3]) as f32 * w[3])) as u32
    };
    smooth_pack(sum(smooth_block), sum(smooth_sky))
}
pub const CARDINAL: [f32; 6] = [0.6, 0.6, 1., 0.5, 0.8, 0.8];
pub const NETHER: [f32; 6] = [0.6, 0.6, 0.9, 0.9, 0.8, 0.8];
pub fn flat_factor(face: usize) -> f32 {
    (CARDINAL[face] * 255.).floor() / 255.
}
// RG8_UNORM terrain light coordinate input, cell center and clamping specified by sample_lightmap.glsl.
pub fn sample_uv(v: u32) -> [f32; 2] {
    [smooth_block(v), smooth_sky(v)]
        .map(|i| (i as f32 / 255. + 0.5 / 16.).clamp(0.5 / 16., 15.5 / 16.))
}

pub fn oracle(path: &Path) -> Result<String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let data = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
    let mut counts = [0usize; 7];
    let mut layer = Layer::filled(7);
    let mut expected_bytes = None;
    for (line_no, line) in data.lines().enumerate() {
        let p = line.split_whitespace().collect::<Vec<_>>();
        if p.is_empty() {
            continue;
        }
        let num = |i: usize| {
            p.get(i)
                .ok_or("Oracle field missing")?
                .parse::<i64>()
                .map(|v| v as u32)
                .map_err(|_| "Oracle field invalid")
        };
        let result = match p[0] {
            "pack" => {
                counts[0] += 1;
                let v = pack(num(1)?, num(2)?);
                v == num(3)? && block(v) == num(4)? && sky(v) == num(5)?
            }
            "blend" => {
                counts[1] += 1;
                let (a, b, c, d) = (num(1)?, num(2)?, num(3)?, num(4)?);
                smooth_blend(a, b, c, d) == num(6)?
                    && maximum(a, b) == num(7)?
                    && with_emission(a, num(5)?) == num(8)?
            }
            "weighted" => {
                counts[2] += 1;
                weighted(
                    [num(1)?, num(2)?, num(3)?, num(4)?],
                    [0.125, 0.25, 0.375, 0.25],
                ) == num(5)?
            }
            "emission" => {
                counts[3] += 1;
                smooth_emission(num(1)?, f32::from_bits(num(2)?)) == num(3)?
            }
            "cardinal" | "nether" => {
                counts[4] += 1;
                let values = if p[0] == "cardinal" { CARDINAL } else { NETHER };
                (0..6).all(|i| num(i + 1).ok() == Some(values[i].to_bits()))
            }
            "nibble" => {
                counts[5] += 1;
                let x = num(1)? as usize;
                let y = num(2)? as usize;
                let z = num(3)? as usize;
                let value = ((x * 3 + y * 5 + z * 7) & 15) as u8;
                layer.set(x, y, z, value)?;
                layer.get(x, y, z) == Some(num(4)? as u8)
            }
            "bytes" => {
                counts[6] += 1;
                expected_bytes = Some(p.get(1).ok_or("Missing byte hex")?.to_string());
                true
            }
            _ => return Err("Unknown oracle data row".into()),
        };
        if !result {
            return Err(format!(
                "Original Java comparison failed at line {}: {line}",
                line_no + 1
            ));
        }
    }
    let encoded = layer
        .bytes()
        .iter()
        .map(|v| format!("{v:02x}"))
        .collect::<String>();
    if Some(encoded) != expected_bytes || counts != [256, 2048, 2048, 2048, 2, 4096, 1] {
        return Err(format!(
            "Incomplete original Java oracle or light array mismatch {counts:?}"
        ));
    }
    Ok(format!(
        "reference_oracle_sha1={:x}\npack_pairs=256 PASS\nblend_max_emission_cases=2048 PASS\nweighted_cases=2048 PASS\nsmooth_emission_cases=2048 PASS\ncardinal_default_nether=2 PASS\nnibble_cells=4096 PASS\nraw_layer_bytes=2048 PASS\n",
        Sha1::digest(bytes)
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nibble_and_coordinates() {
        let mut l = Layer::filled(7);
        l.set(0, 0, 0, 2).unwrap();
        l.set(1, 0, 0, 9).unwrap();
        assert_eq!(l.bytes()[0], 0x92);
        assert_eq!(l.get(2, 0, 0), Some(7));
        assert_eq!(l.get(16, 0, 0), None);
        assert!(Layer::from_bytes(&[0; 10]).is_err());
        assert_eq!(Layer::parse(&l.json()).unwrap(), l);
        assert_eq!(pack(15, 15), 15728880);
        assert_eq!(smooth_blend(0, 0, 0, pack(3, 15)), pack(3, 15));
        assert_eq!(
            smooth_emission(smooth_pack(200, 123), 1.),
            smooth_pack(240, 123)
        );
        let uv = sample_uv(smooth_pack(0, 240));
        assert_eq!(uv[0], 0.03125);
        assert!((uv[1] - 0.96875).abs() < 1e-6);
    }
}
