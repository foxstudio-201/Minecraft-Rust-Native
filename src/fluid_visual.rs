//! Source 26.4.1 fluid vertex lighting: direction shade, packed max of two
//! vertically adjacent cells, and BiomeColors radius-two water resolver.
use crate::{assets::Reference, fluid::{FluidKind,SurfaceFace}, world::{World,Pos}};
use std::collections::{BTreeMap,HashMap};

pub struct WaterColors { colors:BTreeMap<String,[u8;3]> }
impl WaterColors {
    pub fn load(source:&mut Reference)->Result<Self,String>{
        let mut colors=BTreeMap::new();
        for path in source.base_biome_paths(){
            let data=source.base_json(&path)?;
            let id=format!("minecraft:{}",path.strip_prefix("data/minecraft/worldgen/biome/").ok_or("Invalid biome path")?.strip_suffix(".json").ok_or("Invalid biome JSON path")?);
            let color=u32::from_str_radix(data["effects"]["water_color"].as_str().ok_or("Missing original biome water color")?.trim_start_matches('#'),16).map_err(|e|e.to_string())?;
            colors.insert(id,[(color>>16) as u8,(color>>8) as u8,color as u8]);
        }
        if colors.len()!=68{return Err(format!("Original water biome profile incomplete: {}",colors.len()));}
        Ok(Self{colors})
    }
    pub fn uniform(&self,biome:&str)->[u8;3]{*self.colors.get(biome).unwrap_or_else(||panic!("Missing source water color {biome}"))}
    pub fn average(p:Pos, radius:i32, mut sample:impl FnMut(Pos)->[u8;3])->[u8;3]{
        assert!(radius>=0);
        let mut sum=[0u32;3];
        for z in p.2-radius..=p.2+radius {for x in p.0-radius..=p.0+radius{
            let c=sample((x,p.1,z)); for i in 0..3{sum[i]+=c[i] as u32;}
        }}
        let side=(2*radius+1) as u32;sum.map(|v|(v/(side*side))as u8)
    }
    pub fn world(&self,w:&World,p:Pos,cache:&mut HashMap<Pos,[u8;3]>)->[u8;3]{
        Self::average(p,2,|q|*cache.entry(q).or_insert_with(||{
            let biome=w.visual_biome(q.0,q.1,q.2).unwrap_or_else(||"minecraft:plains".into());
            self.uniform(&biome)
        }))
    }
}

/// Original LightCoordsUtil.getLightCoords: emissive fullbright, otherwise
/// state emission raises block component only (not sky).
pub fn packed_cell(block:u8,sky:u8,emission:u8,emissive:bool)->u32{
    if emissive{crate::lightdata::pack(15,15)}else{crate::lightdata::pack(block.max(emission)as u32,sky as u32)}
}

/// The reverse-wound top quad has DOWN normal but keeps top light.
/// Identify the physical bottom by normal AND winding, not cull normal alone.
pub fn packed_face(p:Pos,face:&SurfaceFace,mut light:impl FnMut(Pos)->u32)->u32{
    let q=if face.normal=="DOWN"&&!face.reversed{(p.0,p.1-1,p.2)}else{p};
    crate::lightdata::maximum(light(q),light((q.0,q.1+1,q.2)))
}
/// Exact source byte shade carried on the fluid quad. Source color and lightmap
/// texture multipliers are deliberately separate; alpha remains texture alpha.
pub fn face_rgb(kind:FluidKind,tint:[u8;3],shade:u8,light:[f32;3])->[f32;3]{
    let tint=if kind==FluidKind::Water{tint}else{[255;3]};
    std::array::from_fn(|i| (tint[i] as f32/255.)*(shade as f32/255.)*light[i])
}

/// CardinalLighting.DEFAULT/NETHER. Native active world is Overworld; Nether
/// source values remain covered without asserting dimension gameplay.
pub fn source_shade(normal:&str,reversed_top:bool,nether:bool)->u8 {
    let up=if nether{0.9f32}else{1.};
    let value=match normal{
        "UP"=>up,"DOWN"=>if reversed_top{up}else if nether{0.9}else{0.5},
        "NORTH"|"SOUTH"=>up*0.8,"WEST"|"EAST"=>up*0.6,
        _=>panic!("Invalid source face direction {normal}")
    };
    (value*255.).round() as u8
}

#[test]
fn original_fluid_light_tint_shade_when_supplied(){
    use sha2::{Sha256,Digest};
    let Ok(path)=std::env::var("XYO_SOURCE_FLUID_VISUAL_LIGHT")else{return};
    let raw=std::fs::read(path).unwrap();
    assert_eq!(format!("{:X}",Sha256::digest(&raw)),"DCCF652085772CE7F969DE0667F73A3EF450BC124A53F1C0FA3F00A9C38794C0");
    let mut jar=Reference::open(&std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),None,&[]).unwrap();
    let colors=WaterColors::load(&mut jar).unwrap();
    let (mut id,mut kind,mut dim,mut tint)=(0usize,FluidKind::Water,false,[255;3]);
    let mut p=[0u32;3];let(mut b,mut c,mut n,mut q)=(0,0,0,0);
    for l in std::str::from_utf8(&raw).unwrap().lines(){
        let v=l.split('\t').collect::<Vec<_>>();
        let num=|i:usize|v[i].parse::<u32>().unwrap();let rgb=|i:usize|{let x=u32::from_str_radix(v[i],16).unwrap();[(x>>16)as u8,(x>>8)as u8,x as u8]};
        match v[0]{
            "B"=>{assert_eq!(colors.uniform(v[1]),rgb(2));assert_eq!(rgb(2),rgb(3));b+=1},
            "C"=>{id=num(1)as usize;kind=if num(2)==0{FluidKind::Water}else{FluidKind::Lava};dim=num(5)==1;tint=if kind==FluidKind::Water{colors.uniform(v[6])}else{[255;3]};c+=1;},
            "P"=>{assert_eq!(num(1)as usize,id);let i=(v[2].parse::<i32>().unwrap()+1)as usize;p[i]=packed_cell(num(5)as u8,num(4)as u8,num(7)as u8,v[6].parse().unwrap());assert_eq!(p[i],num(8),"{l}");n+=1;},
            "Q"=>{assert_eq!(num(1)as usize,id);assert_eq!(rgb(5),tint,"{l}");assert_eq!(v[3],if kind==FluidKind::Water{"TRANSLUCENT"}else{"SOLID"});
                let normal=match v[4]{"up"=>"UP","down"=>"DOWN","north"=>"NORTH","south"=>"SOUTH","west"=>"WEST","east"=>"EAST",_=>panic!()};
                // Actual original lower face is the only downward quad whose y
                // vertices all lie at the .001 bottom plane. Reverse top kept.
                let verts=std::array::from_fn(|j|std::array::from_fn(|k|v[10+j*5+k].parse::<f32>().unwrap()));
                let reversed=normal=="DOWN"&&verts.iter().any(|v:&[f32;3]|v[1]>0.0011);
                let shade=source_shade(normal,reversed,dim);assert_eq!(shade,num(6)as u8,"{l}");
                let face=SurfaceFace{normal,vertices:verts,shade,overlay:false,reversed};
                let packed=packed_face((0,0,0),&face,|pos|p[(pos.1+1)as usize]);assert_eq!(packed,num(7),"{l}");assert_eq!(crate::lightdata::block(packed),num(8));assert_eq!(crate::lightdata::sky(packed),num(9));q+=1;
            },"A"|"L"=>{},_=>panic!("{l}")
        }
    }
    assert_eq!((b,c,n,q),(68,256,768,2624));println!("original_fluid_visual_light_68_biomes_256_cases_768_cells_2624_quads_source_shade_and_packed_exact=true");
}
#[test]
fn original_water_biome_blend_when_supplied(){
    use sha2::{Sha256,Digest};let Ok(path)=std::env::var("XYO_SOURCE_WATER_BIOME_BLEND")else{return};let raw=std::fs::read(path).unwrap();
    assert_eq!(format!("{:X}",Sha256::digest(&raw)),"C053C3F0372574E5CD6D2A06ACFA70A60665A864D16F28843F0F4530FC7F6283");
    let mut jar=Reference::open(&std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),None,&[]).unwrap();let colors=WaterColors::load(&mut jar).unwrap();let mut palette=[[0u8;3];4];let mut n=0;
    let rgb=|x:&str|{let u=u32::from_str_radix(x,16).unwrap();[(u>>16)as u8,(u>>8)as u8,u as u8]};
    for l in std::str::from_utf8(&raw).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();let num=|i:usize|v[i].parse::<i32>().unwrap();match v[0]{"B"=>{let x=colors.uniform(&format!("minecraft:{}",v[2]));assert_eq!(x,rgb(v[3]));palette[num(1)as usize]=x;},"C"=>{
        let(r,pat,p)=(num(1),num(2),(num(3),num(4),num(5)));let mut calls=0;
        let actual=WaterColors::average(p,r,|(x,y,z)|{calls+=1;assert_eq!(y,p.1);palette[match pat{0=>0,1=>if x<0{1}else{2},2=>(x+z).rem_euclid(3),3=>(x*31+z*17+y).rem_euclid(4),_=>panic!()}as usize]});
        assert_eq!(actual,rgb(v[7]),"{l}");assert_eq!(actual,rgb(v[8]),"{l}");assert_eq!(calls,num(6));n+=1;},_=>panic!()}}
    assert_eq!(n,128);println!("original_water_biome_blend_128_cases_radius0_to7_exact_rgb=true");
}

/// Original translucent quad distance in local section coordinates.
pub fn distance_squared(center:[f32;3],camera:[f32;3])->f32{let x=center[0]-camera[0];let y=center[1]-camera[1];let z=center[2]-camera[2];x*x+(y*y+z*z)}

/// Source SectionBufferBuilder packed cell + decoded baked vertices.
pub fn section_quad_center(cell:[i32;3],v0:[f32;3],v2:[f32;3])->[f32;3]{std::array::from_fn(|i|{let off=cell[i].rem_euclid(16)as f32;((off+v0[i])+(off+v2[i]))*0.5})}

/// Actual original TranslucencyPointOfView: each component indicates camera
/// section relative to mesh section, clamped to -1..1.
pub fn translucency_pov(section:[i32;3],camera:[f64;3])->[i8;3]{std::array::from_fn(|i|((camera[i].floor()as i32).div_euclid(16)-section[i]).clamp(-1,1)as i8)}
pub fn axis_aligned(pov:[i8;3])->bool{pov.contains(&0)}
/// Source SectionOcclusionGraph passes 32 to Octree.visitNodes. Each
/// leaf tests the camera section center against its AABB expanded by
/// 32 with strict inequalities (origin+16 is the exclusive upper bound).
pub fn source_section_nearby(camera_section:[i32;3],section:[i32;3])->bool{
    let center=camera_section.map(|v|v as f64*16.+8.);let min=section.map(|v|v as f64*16.);let max=min.map(|v|v+16.);
    source_octree_close(center,min,max,32.)
}
fn source_octree_close(center:[f64;3],min:[f64;3],max:[f64;3],range:f64)->bool{
    (0..3).all(|i|center[i]>min[i]-range&&center[i]<max[i]+range)
}
#[derive(Debug)]struct SortedSection {centers:Vec<[f32;3]>,order:Vec<usize>,pov:[i8;3]}
#[derive(Debug,Default)]pub struct ClassicSortCache{world:Option<u64>,last_block:Option<[i32;3]>,cursor:usize,sections:BTreeMap<[i32;3],SortedSection>}
impl ClassicSortCache{
    /// Source scheduling on Native's existing visible-section subset. Near
    /// sections checked each frame, cyclic budget checks the rest. Native
    /// executes the scheduled sort synchronously; Java asynchronous completion
    /// latency is not asserted. Returned order is stable original distance sort.
    pub fn orders(&mut self,world:u64,visible:&[[i32;3]],centers:&BTreeMap<[i32;3],Vec<[f32;3]>>,camera:[f32;3],nearby:impl Fn([i32;3])->bool,advance:bool)->BTreeMap<[i32;3],Vec<usize>>{
        if !advance{assert_eq!(self.world,Some(world));return centers.iter().map(|(k,c)|{let old=self.sections.get(k).expect("Actual classic draw order was not captured");assert_eq!(&old.centers,c,"Classic QA geometry changed between draw and readback");(*k,old.order.clone())}).collect();}
        if self.world!=Some(world){*self=Self::default();self.world=Some(world);}
        if visible.is_empty(){return BTreeMap::new()}
        let block=camera.map(|v|v.floor()as i32);let changed=self.last_block!=Some(block);self.last_block=Some(block);
        let mut selected=std::collections::BTreeSet::new();for &k in visible{if nearby(k){selected.insert(k);}}
        self.cursor%=visible.len();let budget=(visible.len()/8).max(15);for _ in 0..budget{let index=self.cursor%visible.len();selected.insert(visible[index]);self.cursor+=1;}
        self.sections.retain(|k,_|centers.contains_key(k));
        let mut out=BTreeMap::new();for(&section,values)in centers{let pov=translucency_pov(section,camera.map(f64::from));let should=self.sections.get(&section).is_none_or(|old|old.centers!=*values||selected.contains(&section)&&(old.pov!=pov||changed&&(axis_aligned(pov)||nearby(section))));
            if should{let local=std::array::from_fn(|i|camera[i]-section[i]as f32*16.);let mut order=(0..values.len()).collect::<Vec<_>>();order.sort_by(|&a,&b|distance_squared(values[b],local).total_cmp(&distance_squared(values[a],local)));self.sections.insert(section,SortedSection{centers:values.clone(),order,pov});}
            out.insert(section,self.sections[&section].order.clone());
        }out
    }
}
#[test]fn original_translucency_pov_when_supplied(){use sha2::{Digest,Sha256};let Ok(path)=std::env::var("XYO_SOURCE_WATER_FRAME_SCHEDULER")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"1B4710EB65062B9931197F3ED1C20941E2F6467B5055AE041C4E07FE89D93F14");let mut n=0;for row in std::str::from_utf8(&raw).unwrap().lines().filter(|l|l.starts_with("P\t")){let v=row.split('\t').collect::<Vec<_>>();let section=std::array::from_fn(|i|v[2+i].parse::<i32>().unwrap());let camera=std::array::from_fn(|i|v[5+i].parse::<f64>().unwrap());let pov=translucency_pov(section,camera);let wanted=std::array::from_fn(|i|v[8+i].parse::<i8>().unwrap());assert_eq!(pov,wanted,"{row}");assert_eq!(axis_aligned(pov),v[11].parse::<bool>().unwrap(),"{row}");n+=1;}assert_eq!(n,1944);println!("source_translucency_pov1944_original_axis_aligned_exact=true");
    let path=std::env::var("XYO_SOURCE_WATER_NEARBY_OCTREE").expect("Actual original nearby source");
    let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"2BEC5DE865CE87E78477B7C8774F10DC13935EA5D8C4EA890CE90F31CABDC16C");
    let(mut n,mut near,mut e)=(0,0,0);let mut cameras=BTreeMap::new();
    for row in std::str::from_utf8(&raw).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();
        match v[0]{"N"=>{let case=v[1].parse::<usize>().unwrap();let camera=std::array::from_fn(|i|v[3+i].parse::<i32>().unwrap());let center:[f64;3]=std::array::from_fn(|i|v[6+i].parse::<f64>().unwrap());let min:[f64;3]=std::array::from_fn(|i|v[11+i].parse().unwrap());let max:[f64;3]=std::array::from_fn(|i|v[14+i].parse().unwrap());let section=min.map(|x|(x as i32).div_euclid(16));assert_eq!(center,camera.map(|x|x as f64*16.+8.));assert_eq!(max,min.map(|x|x+16.));let expect=v[17].parse::<bool>().unwrap();assert_eq!(expect,v[18].parse::<bool>().unwrap());assert_eq!(source_section_nearby(camera,section),expect,"{row}");assert_eq!(source_octree_close(center,min,max,32.),expect,"{row}");cameras.insert(case,center);n+=1;near+=usize::from(expect);}
            "E"=>{let case=v[1].parse::<usize>().unwrap();let axis=v[2].parse::<usize>().unwrap();let side=v[3].parse::<i32>().unwrap();let eps=v[4].parse::<f64>().unwrap();let center=cameras[&case];let mut min=center.map(|x|x-8.);let mut max=center.map(|x|x+8.);if side<0{min[axis]=center[axis]+32.-eps;max[axis]=min[axis]+16.;}else{max[axis]=center[axis]-32.-eps;min[axis]=max[axis]-16.;}assert_eq!(source_octree_close(center,min,max,32.),v[5].parse::<bool>().unwrap(),"{row}");e+=1;}
            _=>panic!("Unknown original nearby row {row}")
        }
    }assert_eq!((n,near,e),(1715,625,90));println!("source_octree_nearby1715_leaves_625_near_90_strict_boundary_exact=true");
}
