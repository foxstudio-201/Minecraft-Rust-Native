use crate::{lightdata, world::Pos};
use std::path::Path;
type Result<T> = std::result::Result<T, String>;
const D: [Pos; 6] = [
    (1, 0, 0),
    (-1, 0, 0),
    (0, 1, 0),
    (0, -1, 0),
    (0, 0, 1),
    (0, 0, -1),
];
// Source BlockModelLighter.AdjacencyInfo (direction, first axis pair, second axis pair).
const CORNERS: [[usize; 4]; 6] = [
    [3, 2, 5, 4],
    [2, 3, 5, 4],
    [0, 1, 5, 4],
    [1, 0, 5, 4],
    [1, 0, 3, 2],
    [2, 3, 0, 1],
];
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub packed: u32,
    pub shade: f32,
    pub permeable: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vertex {
    pub light: u32,
    pub brightness: u8,
}
fn add(p: Pos, q: Pos) -> Pos {
    (p.0 + q.0, p.1 + q.1, p.2 + q.2)
}
fn offset(p: Pos, d: usize) -> Pos {
    add(p, D[d])
}
pub fn full_cube(
    face: usize,
    p: Pos,
    vertex: [f32; 3],
    cell: impl Fn(Pos) -> Cell,
    shade: bool,
) -> Vertex {
    let base = offset(p, face);
    let dirs = CORNERS[face];
    let axis_sign = |d: usize| {
        let v = D[d];
        if v.0 != 0 {
            vertex[0] == if v.0 > 0 { 1. } else { 0. }
        } else if v.1 != 0 {
            vertex[1] == if v.1 > 0 { 1. } else { 0. }
        } else {
            vertex[2] == if v.2 > 0 { 1. } else { 0. }
        }
    };
    let a = if axis_sign(dirs[0]) { dirs[0] } else { dirs[1] };
    let b = if axis_sign(dirs[2]) { dirs[2] } else { dirs[3] };
    let ca = cell(offset(base, a));
    let cb = cell(offset(base, b));
    let center = cell(base);
    let diag = if cell(offset(offset(base, a), face)).permeable
        || cell(offset(offset(base, b), face)).permeable
    {
        cell(offset(offset(base, a), b))
    } else {
        cell(offset(base, dirs[0]))
    };
    let light = lightdata::smooth_blend(cb.packed, ca.packed, diag.packed, center.packed);
    let ao = ((cb.shade + ca.shade + diag.shade + center.shade) * 0.25 * 255.) as u8;
    let brightness = (ao as f32 * if shade { lightdata::CARDINAL[face] } else { 1. }) as u8;
    Vertex { light, brightness }
}
pub fn sample_table(table: &[[u8; 3]; 256], packed: u32) -> [f32; 3] {
    let uv = lightdata::sample_uv(packed);
    let x = (uv[0] * 16. - 0.5).clamp(0., 15.);
    let y = (uv[1] * 16. - 0.5).clamp(0., 15.);
    let xi = x.floor() as usize;
    let yi = y.floor() as usize;
    let xj = (xi + 1).min(15);
    let yj = (yi + 1).min(15);
    let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
    std::array::from_fn(|i| {
        lerp(
            lerp(
                table[yi * 16 + xi][i] as f32,
                table[yi * 16 + xj][i] as f32,
                x.fract(),
            ),
            lerp(
                table[yj * 16 + xi][i] as f32,
                table[yj * 16 + xj][i] as f32,
                x.fract(),
            ),
            y.fract(),
        ) / 255.
    })
}
pub fn verify(dir: &Path) -> Result<String> {
    let geom = std::fs::read_to_string(dir.join("geometry.tsv")).map_err(|e| e.to_string())?;
    let mut verts = [[[0f32; 3]; 4]; 6];
    for (f, row) in geom.lines().enumerate() {
        let a = row
            .split_whitespace()
            .map(|v| v.parse::<usize>().map_err(|e| e.to_string()))
            .collect::<Result<Vec<_>>>()?;
        if a.len() != 21 || f >= 6 || a[0] != f || a[1..5] != CORNERS[f] {
            return Err("Source AO geometry mismatch".into());
        }
        for v in 0..4 {
            for k in 0..3 {
                verts[f][v][k] = a[9 + v * 3 + k] as f32;
            }
        }
    }
    let data = std::fs::read(dir.join("ao.bin")).map_err(|e| e.to_string())?;
    let mut offset = 0;
    let mut read = |n: usize| -> Result<&[u8]> {
        let s = data.get(offset..offset + n).ok_or("AO input truncated")?;
        offset += n;
        Ok(s)
    };
    let cases = u32::from_be_bytes(read(4)?.try_into().unwrap());
    let mut count = 0;
    for case in 0..cases {
        let mut cells = Vec::with_capacity(125);
        for _ in 0..125 {
            let a = read(10)?;
            let b = a[1].max(a[3]);
            let s = a[2];
            let packed = if a[4] != 0 {
                lightdata::pack(15, 15)
            } else {
                lightdata::pack(b as u32, s as u32)
            };
            let shade = f32::from_be_bytes(a[6..10].try_into().unwrap());
            cells.push(Cell {
                packed,
                shade,
                permeable: a[5] != 0,
            });
        }
        let cell = |p: Pos| cells[((p.1 + 2) * 25 + (p.2 + 2) * 5 + p.0 + 2) as usize];
        for f in 0..6 {
            for i in 0..4 {
                let row = read(6)?;
                let expected = Vertex {
                    light: u32::from_be_bytes(row[..4].try_into().unwrap()),
                    brightness: u16::from_be_bytes(row[4..].try_into().unwrap()) as u8,
                };
                let got = full_cube(f, (0, 0, 0), verts[f][i], cell, true);
                if got != expected {
                    return Err(format!(
                        "AO mismatch case={case} face={f} vert={i} source={expected:?} native={got:?}"
                    ));
                }
                count += 1;
            }
        }
    }
    if offset != data.len() {
        return Err("AO trailing data".into());
    }
    Ok(format!(
        "actual_source=BlockModelLighter.prepareQuadAmbientOcclusion\nfull_cube_fixture_cases={cases}\noriginal_face_vertex_order=PASS\ncompared_vertices={count}\npacked_light_exact=PASS\nbrightness_exact=PASS\n"
    ))
}

#[test]fn source_full_cube_dispatch_vertices_when_supplied(){
    let Ok(dir)=std::env::var("XYO_FULL_CUBE_AO_REFERENCE")else{return};
    let dir=std::path::Path::new(&dir);
    #[derive(Clone,Copy)]struct Raw{cell:Cell,block:u8,sky:u8,emission:u8,emissive:bool}
    let mut scenes=std::collections::BTreeMap::<(usize,String),std::collections::BTreeMap<Pos,Raw>>::new();
    let mut flags=std::collections::BTreeMap::new();
    for l in std::fs::read_to_string(dir.join("source-full-cube-ao-models.tsv")).unwrap().lines().skip(1){
        let a=l.split('\t').collect::<Vec<_>>();flags.insert(a[0].to_owned(),(a[2].parse::<bool>().unwrap(),a[3].parse::<u8>().unwrap()));
    }
    for l in std::fs::read_to_string(dir.join("source-full-cube-ao-cells.tsv")).unwrap().lines().skip(1){
        let a=l.split('\t').collect::<Vec<_>>();let key=(a[0].parse::<usize>().unwrap(),a[1].to_owned());
        let p=(a[2].parse::<i32>().unwrap(),a[3].parse::<i32>().unwrap(),a[4].parse::<i32>().unwrap());
        let block=a[6].parse::<u8>().unwrap();let sky=a[7].parse::<u8>().unwrap();let emission=a[8].parse::<u8>().unwrap();let emissive=a[9].parse::<bool>().unwrap();
        let packed=if emissive{lightdata::pack(15,15)}else{lightdata::pack(block.max(emission)as u32,sky as u32)};
        scenes.entry(key).or_default().insert(p,Raw{cell:Cell{packed,shade:a[11].parse().unwrap(),permeable:a[10].parse().unwrap()},block,sky,emission,emissive});
    }
    let(mut count,mut smooth,mut flat)=(0,0,0);
    for l in std::fs::read_to_string(dir.join("source-full-cube-ao-vertices.tsv")).unwrap().lines().skip(1){
        let a=l.split('\t').collect::<Vec<_>>();let key=(a[0].parse::<usize>().unwrap(),a[1].to_owned());let cells=&scenes[&key];
        let face=a[5].parse::<usize>().unwrap();let v=[a[7].parse::<f32>().unwrap(),a[8].parse::<f32>().unwrap(),a[9].parse::<f32>().unwrap()];
        let option=a[2].parse::<bool>().unwrap();let (model_ao,emission)=flags[&key.1];let ao=option&&model_ao&&emission==0;
        assert_eq!(model_ao,a[3].parse::<bool>().unwrap());assert_eq!(ao,a[4].parse::<bool>().unwrap());
        let got=if ao{smooth+=1;full_cube(face,(0,0,0),v,|p|cells[&p].cell,true)}else{
            flat+=1;let center=cells[&(0,0,0)];let neighbor=cells[&D[face]];
            let packed=if center.emissive{lightdata::pack(15,15)}else{lightdata::pack(neighbor.block.max(center.emission)as u32,neighbor.sky as u32)};
            Vertex{light:packed,brightness:(lightdata::CARDINAL[face]*255.)as u8}
        };
        let expected=Vertex{light:a[10].parse().unwrap(),brightness:a[11].parse::<u16>().unwrap()as u8};
        assert_eq!(got,expected,"source AO dispatch vertex {l}");count+=1;
    }
    assert_eq!((count,smooth,flat),(15360,6912,8448));println!("source_model_dispatch_vertices={count} smooth={smooth} flat={flat} packed_light_brightness_exact=true");
}
