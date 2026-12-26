// Independently implemented local 26.4.1 source camera medium selection and fog.
// Source Camera.calculateFogType uses strict eye water, then near-plane 5 samples
// for lava/powder snow. Source-local player water vision ramps at 100/600 ticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medium {
    None,
    Water,
    Lava,
    PowderSnow,
}
#[derive(Clone, Copy, Debug)]
pub struct FogCell {
    pub medium: Medium,
    pub level: u8,
    pub bottom_sturdy: bool,
}
pub const AIR: FogCell = FogCell {
    medium: Medium::None,
    level: 0,
    bottom_sturdy: false,
};
pub fn fluid_height(cell: FogCell, above: FogCell) -> f32 {
    if cell.medium == Medium::None || cell.medium == Medium::PowderSnow {
        return 0.;
    }
    if above.medium == cell.medium || cell.level == 0 && above.bottom_sturdy {
        return 1.;
    }
    (if cell.level >= 8 { 8 } else { 8 - cell.level }) as f32 / 9.
}
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| a[i] + b[i])
}
fn mul(a: [f64; 3], s: f64) -> [f64; 3] {
    a.map(|v| v * s)
}
fn block(p: [f64; 3]) -> [i32; 3] {
    p.map(|v| v.floor() as i32)
}
pub fn near_samples(eye: [f64; 3], yaw: f32, pitch: f32, fov: f32, aspect: f64) -> [[f64; 3]; 5] {
    let (s, c) = yaw.to_radians().sin_cos();
    let (v, h) = pitch.to_radians().sin_cos();
    let n = 0.05f32 as f64;
    let top = ((fov * 0.017453292f32) as f64 * 0.5).tan() * n;
    let f = mul([s * h, v, -c * h].map(f64::from), n);
    let left = mul([-c, 0., -s].map(f64::from), top * aspect);
    let up = mul([-s * v, h, c * v].map(f64::from), top);
    [
        add(eye, f),
        add(eye, add(add(f, up), left)),
        add(eye, add(add(f, up), mul(left, -1.))),
        add(eye, add(add(f, mul(up, -1.)), left)),
        add(eye, add(add(f, mul(up, -1.)), mul(left, -1.))),
    ]
}
pub fn camera_medium(
    eye: [f64; 3],
    yaw: f32,
    pitch: f32,
    fov: f32,
    aspect: f64,
    mut cell: impl FnMut([i32; 3]) -> FogCell,
) -> Medium {
    let p = block(eye);
    let c = cell(p);
    if c.medium == Medium::Water {
        let a = cell([p[0], p[1] + 1, p[2]]);
        if eye[1] < (p[1] as f32 + fluid_height(c, a)) as f64 {
            return Medium::Water;
        }
    }
    for point in near_samples(eye, yaw, pitch, fov, aspect) {
        let p = block(point);
        let c = cell(p);
        match c.medium {
            Medium::Lava => {
                let a = cell([p[0], p[1] + 1, p[2]]);
                if point[1] <= (p[1] as f32 + fluid_height(c, a)) as f64 {
                    return Medium::Lava;
                }
            }
            Medium::PowderSnow => return Medium::PowderSnow,
            _ => {}
        }
    }
    Medium::None
}
pub fn water_vision(ticks: u16, eye: bool) -> f32 {
    if !eye {
        return 0.;
    }
    let f = ticks as f32;
    if f >= 600. {
        return 1.;
    }
    let a = (f / 100.).clamp(0., 1.);
    let b = if f < 100. {
        0.
    } else {
        ((f - 100.) / 500.).clamp(0., 1.)
    };
    a * 0.6 + b * 0.39999998
}
pub fn water_vision_tick(ticks: u16, eye: bool, spectator: bool) -> u16 {
    if eye {
        (ticks + if spectator { 10 } else { 1 }).min(600)
    } else {
        ticks.saturating_sub(10)
    }
}
#[derive(Clone, Copy, Debug)]
pub struct MediumFog {
    pub color: [f32; 4],
    pub ranges: [f32; 6],
}
pub fn medium_fog(
    m: Medium,
    y: f32,
    min_y: i32,
    flat: bool,
    rd: i32,
    vision: f32,
    spectator: bool,
    fire: bool,
    water_color: [f32; 3],
    water_start: f32,
    water_end: f32,
) -> Option<MediumFog> {
    let distance = (rd * 16) as f32;
    let (start, end, mut color) = match m {
        Medium::Water => (water_start, water_end * vision.max(0.25), water_color),
        Medium::Lava => {
            let (s, e) = if spectator {
                (-8., distance * 0.5)
            } else if fire {
                (0., 5.)
            } else {
                (0.25, 1.)
            };
            (s, e, [153. / 255., 25. / 255., 0.])
        }
        Medium::PowderSnow => {
            let (s, e) = if spectator {
                (-8., distance * 0.5)
            } else {
                (0., 2.)
            };
            (s, e, [159. / 255., 187. / 255., 204. / 255.])
        }
        Medium::None => return None,
    };
    if m == Medium::Water {
        let onset = if flat { 1. } else { 32. };
        let d = ((min_y as f32 + onset - y) / onset).clamp(0., 1.);
        if d > 0. {
            let k = 1. - d;
            color = color.map(|v| v * (k * k))
        }
        if color.into_iter().all(|v| v != 0.) {
            let scale = 1. / color.into_iter().fold(0., f32::max);
            color = color.map(|v| v + (v * scale - v) * vision);
        }
    }
    Some(MediumFog {
        color: [color[0], color[1], color[2], 1.],
        ranges: [
            start,
            end,
            distance - (distance / 10.).clamp(4., 64.),
            distance,
            end,
            end,
        ],
    })
}
#[test]
fn source_fluid_geometry_and_fog_when_supplied() {
    let Ok(p) = std::env::var("XYO_FLUID_FOG_REFERENCE") else {
        return;
    };
    use sha2::{Sha256,Digest};let source=std::fs::read(&p).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&source)),"83046969A2E087872073FC067BC0A886F9543CF0733800623EDD8EA61E9892BA");
    let mut n = [0; 3];
    let mut max = 0f32;
    let mut err = 0;
    let mut first = String::new();
    for l in std::fs::read_to_string(p).unwrap().lines() {
        let a = l.split_whitespace().collect::<Vec<_>>();
        let m = |s: &str| match s {
            "WATER" => Medium::Water,
            "LAVA" => Medium::Lava,
            "POWDER_SNOW" => Medium::PowderSnow,
            _ => Medium::None,
        };
        let cell = |kind: i32, level: u8| FogCell {
            medium: [Medium::Water, Medium::Lava, Medium::PowderSnow][kind as usize],
            level,
            bottom_sturdy: false,
        };
        let above = |k: i32, c: FogCell| {
            if k == 1 {
                FogCell {
                    bottom_sturdy: true,
                    ..AIR
                }
            } else if k == 2 && c.medium != Medium::PowderSnow {
                FogCell { level: 0, ..c }
            } else {
                AIR
            }
        };
        match a[0] {
            "H" => {
                let c = cell(a[1].parse().unwrap(), a[2].parse().unwrap());
                let h = fluid_height(c, above(a[3].parse().unwrap(), c));
                assert_eq!(h.to_bits(), a[5].parse::<f32>().unwrap().to_bits(), "{l}");
                n[0] += 1
            }
            "C" => {
                let c = cell(a[1].parse().unwrap(), a[2].parse().unwrap());
                let ab = above(a[3].parse().unwrap(), c);
                let actual = camera_medium(
                    [a[7].parse().unwrap(), a[8].parse().unwrap(), 0.5],
                    a[5].parse().unwrap(),
                    a[6].parse().unwrap(),
                    a[4].parse().unwrap(),
                    1280. / 720.,
                    |p| {
                        if p == [0, 64, 0] {
                            c
                        } else if p == [0, 65, 0] {
                            ab
                        } else {
                            AIR
                        }
                    },
                );
                if actual != m(a[9]) {
                    err += 1;
                    if first.is_empty() {
                        first = format!("{l} actual={actual:?}")
                    }
                }
                n[1] += 1
            }
            "F" => {
                let medium = m(a[1]);
                let ticks = a[5].parse::<u16>().unwrap();
                let vision = water_vision(ticks, medium == Medium::Water);
                let expected_vision = a[7].parse::<f32>().unwrap();
                assert_eq!(vision.to_bits(), expected_vision.to_bits(), "{l}");
                let r = medium_fog(
                    medium,
                    a[6].parse().unwrap(),
                    -64,
                    false,
                    a[2].parse().unwrap(),
                    vision,
                    a[3] == "true",
                    a[4] == "true",
                    [0.02, 0.3, 0.5],
                    -8.,
                    96.,
                )
                .unwrap();
                for (x, s) in r
                    .ranges
                    .into_iter()
                    .chain(r.color[..3].iter().copied())
                    .zip(&a[8..])
                {
                    let e = (x - s.parse::<f32>().unwrap()).abs();
                    max = max.max(e);
                    assert!(e <= 0.000001, "{l} actual {r:?} err {e}")
                }
                n[2] += 1
            }
            _ => {}
        }
    }
    assert_eq!(n, [96, 48600, 2400]);
    assert_eq!(err, 0, "first camera mismatch {first}");
    println!(
        "source_camera_fluid_height_cases={}\nsource_camera_medium_cases={}\nsource_fluid_fog_cases={}\nsource_max_abs_error={max}",
        n[0], n[1], n[2]
    )
}

/// Source ScreenEffectRenderer WaterOverlay: integer ARGB, source player yaw
/// and pitch, a repeated full-screen texture. Camera medium is independent.
#[derive(Clone,Copy,Debug,PartialEq)]pub struct WaterScreenOverlay{pub argb:u32,pub uv:[[f32;2];4]}
pub fn overlay_brightness(level:u8,ambient:f32)->f32{let x=level as f32/15.;let f=x/(4.-3.*x);ambient+(1.-ambient)*f}
pub fn water_screen_overlay(level:u8,ambient:f32,source_yaw:f32,source_pitch:f32)->WaterScreenOverlay{
    let b=(overlay_brightness(level,ambient)*255.)as u32;
    let u=-source_yaw/64.;let v=source_pitch/64.;WaterScreenOverlay{argb:0x19000000|(b<<16)|(b<<8)|b,uv:[[u+4.,v+4.],[u,v+4.],[u,v],[u+4.,v]]}
}
#[test]fn original_underwater_screen_overlay_when_supplied(){
    use sha2::{Sha256,Digest};let Ok(path)=std::env::var("XYO_SOURCE_UNDERWATER_OVERLAY")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"E2688E00454C3511889173060804DC11CA1E7685F32FC236925FD9E9426BBE30");let(mut c,mut verts)=(0,0);let mut overlay=water_screen_overlay(0,0.,0.,0.);let mut max=0f32;let pos=[[-1.,-1.,-0.5],[1.,-1.,-0.5],[1.,1.,-0.5],[-1.,1.,-0.5]];
    for row in std::str::from_utf8(&raw).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();let f=|i:usize|v[i].parse::<f32>().unwrap();match v[0]{"C"=>{let ambient=match v[2]{"minecraft:overworld"|"minecraft:overworld_caves"=>0.,"minecraft:the_end"=>0.25,"minecraft:the_nether"=>0.1,_=>panic!()};let light=v[3].parse::<u8>().unwrap();let val=overlay_brightness(light,ambient);max=max.max((val-f(6)).abs());assert!((val-f(6)).abs()<1e-7,"{row}");overlay=water_screen_overlay(light,ambient,f(4),f(5));assert_eq!(overlay.argb,u32::from_str_radix(v[7],16).unwrap(),"{row}");assert_eq!(overlay.uv[2],[f(8),f(9)]);c+=1;},"V"=>{let i=v[2].parse::<usize>().unwrap();assert_eq!(pos[i],[f(3),f(4),f(5)]);assert_eq!(overlay.uv[i],[f(6),f(7)]);assert_eq!(overlay.argb,u32::from_str_radix(v[8],16).unwrap());verts+=1;},_=>panic!()}}
    assert_eq!((c,verts),(1600,6400));println!("source_underwater_overlay1600_cases_6400_vertices_exact_argb_uv=true brightness_max={max}");
}
