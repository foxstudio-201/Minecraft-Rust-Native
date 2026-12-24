//! CPU implementation of the original 26.4.1 CloudRenderer face stream.
//! The original cloud PNG is read at runtime and never bundled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relative {
    Above,
    Inside,
    Below,
}
pub struct CloudMask {
    w: usize,
    h: usize,
    cells: Vec<bool>,
}
impl CloudMask {
    pub fn from_alpha(w: usize, h: usize, alpha: &[u8]) -> Option<Self> {
        if w == 0 || h == 0 || alpha.len() != w * h {
            return None;
        }
        Some(Self {
            w,
            h,
            cells: alpha.iter().map(|&a| a >= 10).collect(),
        })
    }
    fn occupied(&self, x: i32, z: i32) -> bool {
        self.cells
            [z.rem_euclid(self.h as i32) as usize * self.w + x.rem_euclid(self.w as i32) as usize]
    }
    fn encode(out: &mut Vec<u8>, x: i32, z: i32, dir: u8, flags: u8) {
        out.extend([
            (x >> 1) as i8 as u8,
            (z >> 1) as i8 as u8,
            dir | flags | ((x & 1) as u8) << 7 | ((z & 1) as u8) << 6,
        ]);
    }
    fn cell(
        &self,
        out: &mut Vec<u8>,
        rel: Relative,
        cx: i32,
        cz: i32,
        x: i32,
        z: i32,
        fancy: bool,
    ) {
        let (px, pz) = (cx + x, cz + z);
        if !self.occupied(px, pz) {
            return;
        }
        if !fancy {
            Self::encode(out, x, z, 0, 32);
            return;
        }
        if rel != Relative::Below {
            Self::encode(out, x, z, 1, 0)
        }
        if rel != Relative::Above {
            Self::encode(out, x, z, 0, 0)
        }
        if z > 0 && !self.occupied(px, pz - 1) {
            Self::encode(out, x, z, 2, 0)
        }
        if z < 0 && !self.occupied(px, pz + 1) {
            Self::encode(out, x, z, 3, 0)
        }
        if x > 0 && !self.occupied(px - 1, pz) {
            Self::encode(out, x, z, 4, 0)
        }
        if x < 0 && !self.occupied(px + 1, pz) {
            Self::encode(out, x, z, 5, 0)
        }
        if x.abs() <= 1 && z.abs() <= 1 {
            for d in 0..6 {
                Self::encode(out, x, z, d, 16)
            }
        }
    }
    pub fn mesh(&self, rel: Relative, cx: i32, cz: i32, radius: i32, fancy: bool) -> Vec<u8> {
        assert!((0..=255).contains(&radius));
        let mut out = Vec::new();
        for diag in 0..=2 * radius {
            for x in -diag..=diag {
                let z = diag - x.abs();
                if z > radius || x * x + z * z > radius * radius {
                    continue;
                }
                if z != 0 {
                    self.cell(&mut out, rel, cx, cz, x, -z, fancy)
                }
                self.cell(&mut out, rel, cx, cz, x, z, fancy)
            }
        }
        out
    }
    pub fn occupied_count(&self) -> usize {
        self.cells.iter().filter(|&&x| x).count()
    }
}
// Source shader packs local corner positions, direction, face winding and shade.
#[derive(Clone, Copy, Debug)]
pub struct CloudFace {
    pub x: i32,
    pub z: i32,
    pub direction: u8,
    pub inside: bool,
    pub top_color: bool,
}
impl CloudFace {
    pub fn decode(p: &[u8]) -> Self {
        Self {
            x: ((p[0] as i8 as i32) << 1) | (((p[2] & 128) >> 7) as i32),
            z: ((p[1] as i8 as i32) << 1) | (((p[2] & 64) >> 6) as i32),
            direction: p[2] & 7,
            inside: p[2] & 16 != 0,
            top_color: p[2] & 32 != 0,
        }
    }
    pub fn vertices(self, offset: [f32; 3], cell: [f32; 3]) -> [[f32; 3]; 4] {
        std::array::from_fn(|i| {
            let j = self.direction as usize * 4 + if self.inside { 3 - i } else { i };
            let p = [
                ((0xF03CC3 >> j) & 1) as f32,
                ((0x6666F0 >> j) & 1) as f32,
                ((0xC3F066 >> j) & 1) as f32,
            ];
            [
                p[0] * cell[0] + self.x as f32 * cell[0] + offset[0],
                p[1] * cell[1] + offset[1],
                p[2] * cell[2] + self.z as f32 * cell[2] + offset[2],
            ]
        })
    }
    pub fn shade(self) -> f32 {
        if self.top_color {
            1.
        } else {
            [0.7, 1., 0.8, 0.8, 0.9, 0.9][self.direction as usize]
        }
    }
}
fn decode_b64(data: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let mut n = 0u32;
    let mut bits = 0;
    for c in data.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' => break,
            _ => panic!("Invalid base64"),
        };
        n = (n << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((n >> bits) as u8)
        }
    }
    out
}
pub fn verify(path: &std::path::Path, mask: &CloudMask) -> Result<String, String> {
    let mut rows = 0;
    let mut faces = 0;
    for line in std::fs::read_to_string(path)
        .map_err(|e| e.to_string())?
        .lines()
    {
        let p = line.split('\t').collect::<Vec<_>>();
        if p[0] == "T" {
            if (mask.w, mask.h, mask.occupied_count())
                != (
                    p[1].parse().unwrap(),
                    p[2].parse().unwrap(),
                    p[3].parse().unwrap(),
                )
            {
                return Err("Original cloud alpha occupancy differs".into());
            };
            continue;
        }
        let rel = match p[2] {
            "ABOVE_CLOUDS" => Relative::Above,
            "INSIDE_CLOUDS" => Relative::Inside,
            "BELOW_CLOUDS" => Relative::Below,
            _ => return Err("Bad source relative".into()),
        };
        let actual = mask.mesh(
            rel,
            p[4].parse().unwrap(),
            p[5].parse().unwrap(),
            p[6].parse().unwrap(),
            p[3] == "true",
        );
        let expected = decode_b64(p[8]);
        if actual != expected {
            return Err(format!(
                "Source cloud faces row {} expected {} got {}, first diff {:?}",
                p[1],
                expected.len(),
                actual.len(),
                actual.iter().zip(&expected).position(|(a, b)| a != b)
            ));
        }
        assert_eq!(actual.len() / 3, p[7].parse::<usize>().unwrap());
        rows += 1;
        faces += actual.len() / 3;
    }
    if rows != 180 {
        return Err("Incomplete original cloud mesh fixture".into());
    }
    Ok(format!(
        "source_cloud_mesh_cases={rows}\nsource_cloud_faces={faces}\nsource_cloud_encoded_byte_mismatches=0\nsource_cloud_texture_occupied={}\n",
        mask.occupied_count()
    ))
}
#[test]
fn original_cloud_faces_when_supplied() {
    let Ok(dir) = std::env::var("XYO_CLOUD_REFERENCE") else {
        return;
    };
    let q = std::path::PathBuf::from(dir);
    let alpha = std::fs::read(q.join("cloud-alpha.bin")).unwrap();
    let mask = CloudMask::from_alpha(256, 256, &alpha).unwrap();
    println!(
        "{}",
        verify(&q.join("source-cloud-mesh.tsv"), &mask).unwrap()
    );
}

/// Source CloudRenderer.prepare camera arithmetic, audited against 26.4.1 bytecode.
/// The geometry oracle separately invokes the real source buildMesh.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CloudPosition {
    pub center: [i32; 2],
    pub offset: [f32; 3],
    pub relative: Relative,
    pub radius: i32,
    pub cell: [f32; 3],
}
impl CloudMask {
    pub fn camera_position(
        &self,
        camera: [f64; 3],
        game_time: i64,
        partial: f32,
        height: f32,
        cloud_range: i32,
    ) -> CloudPosition {
        let y = (height as f64 - camera[1]) as f32;
        let relative = if y + 4. < 0. {
            Relative::Above
        } else if y > 0. {
            Relative::Below
        } else {
            Relative::Inside
        };
        let clock = (game_time % (self.w as i64 * 400)) as f32 + partial;
        let mut x = camera[0] + (clock * 0.030000001f32) as f64;
        let mut z = camera[2] + 3.9600000381469727f64;
        let period_x = self.w as f64 * 12.;
        let period_z = self.h as f64 * 12.;
        x -= (x / period_x).floor() * period_x;
        z -= (z / period_z).floor() * period_z;
        let cx = (x / 12.).floor() as i32;
        let cz = (z / 12.).floor() as i32;
        let ox = (x - (cx as f32 * 12.) as f64) as f32;
        let oz = (z - (cz as f32 * 12.) as f64) as f32;
        CloudPosition {
            center: [cx, cz],
            offset: [-ox, y, -oz],
            relative,
            radius: ((cloud_range * 16) as f32 / 12.).ceil() as i32,
            cell: [12., 4., 12.],
        }
    }
}
pub fn cloud_vertex_alpha(color_alpha: f32, position: [f32; 3], fog_end: f32) -> f32 {
    let distance =
        (position[0] * position[0] + position[1] * position[1] + position[2] * position[2]).sqrt();
    color_alpha * (1. - (distance / fog_end).clamp(0., 1.))
}
#[test]
fn original_cloud_prepare_when_supplied() {
    let Ok(dir) = std::env::var("XYO_CLOUD_REFERENCE") else {
        return;
    };
    let q = std::path::PathBuf::from(dir);
    let alpha = std::fs::read(q.join("cloud-alpha.bin")).unwrap();
    let mask = CloudMask::from_alpha(256, 256, &alpha).unwrap();
    let mut n = 0;
    let mut faces = 0usize;
    for l in std::fs::read_to_string(q.join("source-cloud-prepare.tsv"))
        .unwrap()
        .lines()
    {
        let p = l.split_whitespace().collect::<Vec<_>>();
        let camera = [
            p[2].parse().unwrap(),
            p[3].parse().unwrap(),
            p[4].parse().unwrap(),
        ];
        let v = mask.camera_position(
            camera,
            p[5].parse().unwrap(),
            p[6].parse().unwrap(),
            p[7].parse().unwrap(),
            128,
        );
        let rel = match p[10] {
            "ABOVE_CLOUDS" => Relative::Above,
            "INSIDE_CLOUDS" => Relative::Inside,
            "BELOW_CLOUDS" => Relative::Below,
            _ => panic!(),
        };
        assert_eq!(
            (v.center, v.relative, v.radius),
            (
                [p[8].parse::<i32>().unwrap(), p[9].parse::<i32>().unwrap()],
                rel,
                171
            ),
            "Source cloud camera {l}"
        );
        let values = [
            1.,
            1.,
            1.,
            0.8,
            v.offset[0],
            v.offset[1],
            v.offset[2],
            v.cell[0],
            v.cell[1],
            v.cell[2],
        ];
        for (a, b) in values.iter().zip(&p[12..]) {
            assert_eq!(
                a.to_bits(),
                b.parse::<f32>().unwrap().to_bits(),
                "Source cloud UBO {l}"
            )
        }
        let count = mask
            .mesh(v.relative, v.center[0], v.center[1], v.radius, true)
            .len()
            / 3;
        assert_eq!(count, p[11].parse::<usize>().unwrap());
        faces += count;
        n += 1;
    }
    assert_eq!(n, 120);
    println!(
        "actual_source_cloud_prepare_cases={n}\nactual_source_cloud_uniform_bit_mismatches=0\nactual_source_cloud_prepare_faces={faces}"
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloudVertex {
    pub position: [f32; 3],
    pub shade: [f32; 4],
}
pub struct CloudRuntime {
    mask: CloudMask,
    pub position: Option<CloudPosition>,
    pub vertices: Vec<CloudVertex>,
    pub fancy: bool,
    pub color: [f32; 4],
    pub fog_end: f32,
    last: Option<(Relative, [i32; 2], i32, bool)>,
    pub rebuilds: usize,
    pub encoded_faces: usize,
}
impl CloudRuntime {
    pub fn from_reference(r: &mut crate::assets::Reference) -> Result<Self, String> {
        let image =
            crate::assets::png(r.read("assets/minecraft/textures/environment/clouds.png")?)?;
        if image.width > 4096 || image.height > 4096 {
            return Err("Cloud resource texture exceeds source loader bounds".into());
        }
        let alpha = image.rgba.chunks_exact(4).map(|p| p[3]).collect::<Vec<_>>();
        let mask = CloudMask::from_alpha(image.width, image.height, &alpha)
            .ok_or("Malformed original cloud texture")?;
        Ok(Self {
            mask,
            position: None,
            vertices: Vec::new(),
            fancy: true,
            color: [0.; 4],
            fog_end: 0.,
            last: None,
            rebuilds: 0,
            encoded_faces: 0,
        })
    }
    pub fn clear(&mut self) {
        self.position = None
    }
    pub fn prepare(
        &mut self,
        camera: [f64; 3],
        clock: i64,
        partial: f32,
        env: [f32; 6],
        range: i32,
        fancy: bool,
    ) -> Result<(), String> {
        if !(2..=128).contains(&range) {
            return Err("Cloud range outside exact original option limits 2..128".into());
        }
        // ARGB.colorFromVector4f floors 8-bit channels before CloudRenderer.prepare writes UBO.
        self.color = cloud_rgba(packed_cloud_color(env[..4].try_into().unwrap()));
        self.fog_end = env[5].min((range * 16) as f32);
        self.fancy = fancy;
        let p = self
            .mask
            .camera_position(camera, clock, partial, env[4], range);
        let key = (p.relative, p.center, p.radius, fancy);
        if self.last != Some(key) {
            let faces = self
                .mask
                .mesh(p.relative, p.center[0], p.center[1], p.radius, fancy);
            self.encoded_faces = faces.len() / 3;
            self.vertices.clear();
            self.vertices.reserve(self.encoded_faces * 6);
            for bytes in faces.chunks_exact(3) {
                let f = CloudFace::decode(bytes);
                let vs = f.vertices([0.; 3], p.cell);
                let shade = f.shade();
                for i in [0, 1, 2, 2, 3, 0] {
                    self.vertices.push(CloudVertex {
                        position: vs[i],
                        shade: [shade, shade, shade, 1.],
                    })
                }
            }
            self.last = Some(key);
            self.rebuilds += 1;
        }
        self.position = Some(p);
        Ok(())
    }
    pub fn source_projection(render_distance: i32, cloud_range: i32) -> (f64, f64) {
        (
            0.05,
            ((render_distance * 16 * 4).max(cloud_range * 16)) as f64,
        )
    }
}

/// Original Projection.getMatrix uses reversed near/far. Negating the GL
/// depth row provides identical XY/visibility and the complementary depth
/// representation used by the native conventional GL_LEQUAL depth buffer.
pub fn source_gl_projection(rd: i32, cr: i32, fov: f32, width: i32, height: i32) -> [f32; 16] {
    let near = 0.05f32;
    let far = (rd * 16 * 4).max(cr * 16) as f32;
    let f = 1. / (fov * 0.017453292f32 * 0.5).tan();
    let aspect = width as f32 / height as f32;
    let m22 = -(far + near) / (far - near);
    let m32 = -(2. * far * near) / (far - near);
    [
        f / aspect,
        0.,
        0.,
        0.,
        0.,
        f,
        0.,
        0.,
        0.,
        0.,
        m22,
        -1.,
        0.,
        0.,
        m32,
        0.,
    ]
}
#[test]
fn original_cloud_projection_when_supplied() {
    let Ok(q) = std::env::var("XYO_CLOUD_REFERENCE") else {
        return;
    };
    let q = std::path::PathBuf::from(q);
    let mut n = 0;
    let mut max = 0f32;
    for l in std::fs::read_to_string(q.join("source-cloud-projection.tsv"))
        .unwrap()
        .lines()
    {
        let p = l.split_whitespace().collect::<Vec<_>>();
        let a = source_gl_projection(
            p[0].parse().unwrap(),
            p[1].parse().unwrap(),
            p[2].parse().unwrap(),
            p[3].parse().unwrap(),
            p[4].parse().unwrap(),
        );
        let expected = [
            p[7].parse().unwrap(),
            p[8].parse().unwrap(),
            -p[9].parse::<f32>().unwrap(),
            p[10].parse().unwrap(),
            -p[11].parse::<f32>().unwrap(),
        ];
        for (a, b) in [a[0], a[5], a[10], a[11], a[14]].into_iter().zip(expected) {
            let e = (a - b).abs();
            assert!(e <= 0.000002, "Original projection {l}: {a} {b}");
            max = max.max(e)
        }
        n += 1;
    }
    assert_eq!(n, 240);
    println!(
        "source_original_cloud_projection_cases={n}\nsource_gl_complementary_projection_max_abs_error={max}"
    );
}

/// Source EnvironmentAttributeProbe also tracks cloud tint/height/fog through
/// partial tick interpolation, while the texture scroll uses gameTime+partial.
pub struct CloudProbe {
    tick: Option<i64>,
    last: Option<[f32; 6]>,
    current: Option<[f32; 6]>,
}
impl CloudProbe {
    pub fn new() -> Self {
        Self {
            tick: None,
            last: None,
            current: None,
        }
    }
    pub fn sample(
        &mut self,
        tick: i64,
        partial: f32,
        eval: impl FnOnce() -> Result<[f32; 6], String>,
    ) -> Result<[f32; 6], String> {
        if self.tick != Some(tick) {
            let current = eval()?;
            self.last = if self.tick.is_some_and(|t| t.checked_add(1) == Some(tick)) {
                self.current
            } else {
                None
            };
            self.current = Some(current);
            self.tick = Some(tick)
        }
        let b = self.current.ok_or("Cloud probe missing source value")?;
        let a = self.last.unwrap_or(b);
        Ok(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * partial))
    }
}
pub fn packed_cloud_color(v: [f32; 4]) -> u32 {
    let c = v.map(|v| (v * 255.).floor() as u32);
    (c[3] << 24) | (c[0] << 16) | (c[1] << 8) | c[2]
}
pub fn cloud_rgba(i: u32) -> [f32; 4] {
    [
        ((i >> 16) & 255) as f32 / 255.,
        ((i >> 8) & 255) as f32 / 255.,
        (i & 255) as f32 / 255.,
        ((i >> 24) & 255) as f32 / 255.,
    ]
}
#[test]
fn original_cloud_packed_and_partial_when_supplied() {
    let Ok(q) = std::env::var("XYO_CLOUD_REFERENCE") else {
        return;
    };
    let q = std::path::PathBuf::from(q);
    let source = std::fs::read(q.join("cloud-values.bin")).unwrap();
    let packed = std::fs::read(q.join("source-cloud-packed-colors.bin")).unwrap();
    let mut at = 0;
    let mut read = || {
        let n = u32::from_be_bytes(source[at..at + 4].try_into().unwrap());
        at += 4;
        n
    };
    assert_eq!(read(), 3);
    let mut rows = 0;
    for _ in 0..3 {
        let n = read();
        for _ in 0..n {
            read();
            read();
            let n = read();
            for _ in 0..n {
                let c = std::array::from_fn(|_| f32::from_bits(read()));
                read();
                read();
                let expected =
                    u32::from_be_bytes(packed[rows * 4..rows * 4 + 4].try_into().unwrap());
                assert_eq!(
                    packed_cloud_color(c),
                    expected,
                    "Source ARGB packing {rows}"
                );
                rows += 1;
            }
        }
    }
    assert_eq!(rows, 120002);
    assert_eq!(packed.len(), rows * 4);
    let mut samples = 0;
    let mut max = 0f32;
    for l in std::fs::read_to_string(q.join("source-cloud-partial-color.tsv"))
        .unwrap()
        .lines()
    {
        let p = l.split_whitespace().collect::<Vec<_>>();
        let a = std::array::from_fn::<_, 6, _>(|i| {
            if i < 4 {
                p[i + 1].parse::<f32>().unwrap()
            } else {
                1.
            }
        });
        let b = std::array::from_fn::<_, 6, _>(|i| {
            if i < 4 {
                p[i + 5].parse::<f32>().unwrap()
            } else {
                1.
            }
        });
        let mut probe = CloudProbe::new();
        probe.sample(1, 1., || Ok(a)).unwrap();
        let c = probe.sample(2, p[0].parse().unwrap(), || Ok(b)).unwrap();
        for (a, b) in c[..4].iter().zip(&p[9..13]) {
            let e = (*a - b.parse::<f32>().unwrap()).abs();
            assert!(e <= 0.000002, "Source cloud partial color {l}");
            max = max.max(e)
        }
        assert_eq!(
            packed_cloud_color(c[..4].try_into().unwrap()),
            p[13].parse::<i32>().unwrap() as u32,
            "Source interpolated ARGB {l}"
        );
        samples += 1;
    }
    assert_eq!(samples, 4960);
    println!(
        "source_cloud_packed_colors={rows}\nsource_cloud_partial_color_cases={samples}\nsource_cloud_partial_color_max_abs_error={max}"
    );
}
#[test]
fn original_cloud_resourcepack_overlay_when_supplied() {
    let Ok(q) = std::env::var("XYO_CLOUD_REFERENCE") else {
        return;
    };
    let q = std::path::PathBuf::from(q);
    let jar = std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let mut r = crate::assets::Reference::open(&jar, None, &[]).unwrap();
    let base = CloudRuntime::from_reference(&mut r).unwrap();
    assert_eq!(base.mask.occupied_count(), 18103);
    // Isolated synthetic resourcepack for testing resource precedence only; never
    // installed in a user profile, distributed, or used as the default artwork.
    let p = q.join("cloud-pack-overlay-fixture");
    std::fs::create_dir_all(p.join("assets/minecraft/textures/environment")).unwrap();
    std::fs::write(
        p.join("pack.mcmeta"),
        r#"{"pack":{"pack_format":104,"description":"Isolated clouds threshold QA"}}"#,
    )
    .unwrap();
    let file =
        std::fs::File::create(p.join("assets/minecraft/textures/environment/clouds.png")).unwrap();
    let mut a = png::Encoder::new(file, 2, 2);
    a.set_color(png::ColorType::Rgba);
    a.set_depth(png::BitDepth::Eight);
    let mut w = a.write_header().unwrap();
    w.write_image_data(&[
        255, 255, 255, 0, 255, 255, 255, 9, 255, 255, 255, 10, 255, 255, 255, 255,
    ])
    .unwrap();
    drop(w);
    let mut r = crate::assets::Reference::open(&jar, None, &[p]).unwrap();
    let x = CloudRuntime::from_reference(&mut r).unwrap();
    assert_eq!((x.mask.w, x.mask.h, x.mask.occupied_count()), (2, 2, 2));
    println!(
        "Original cloud asset occupancy18103, source alpha threshold and resourcepack precedence verified"
    );
}
