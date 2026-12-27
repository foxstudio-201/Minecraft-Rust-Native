//! Exact source fluid render shape metadata independent of simulation collision.
//! The original renderer uses isSolid for height, face occlusion shapes for
//! visibility, isSolidRender for backward tops and HalfTransparent/Leaves for overlay.
use crate::{fluid::{FluidKind, SurfaceFace},world::{self,NativeId,Pos,World}};
use std::collections::BTreeMap;
use std::sync::OnceLock;
const DIR:[&str;6]=["DOWN","UP","NORTH","SOUTH","WEST","EAST"];
#[derive(Clone,Copy,PartialEq,Eq,Debug)]enum ShapeKind{Empty,Full,Other}
#[derive(Clone,Debug,PartialEq)]struct Face{kind:ShapeKind,own:bool,solid_water:bool,solid_lava:bool,sturdy:bool,boxes:Vec<[f32;6]>}
impl Face{
    fn occludes(&self,d:usize,h:f32)->bool{
        match self.kind{ShapeKind::Empty=>false,ShapeKind::Full=>d!=1||h==1.,ShapeKind::Other=>{
            // Original Shapes.blockOccludes: touching the boundary and no
            // uncovered points on the source projected fluid rectangle.
            if h<=0.||d==1&&h<1.{return false}
            let axes=match d{0|1=>[0,2],2|3=>[0,1],_=>[2,1]};
            let limits=if d<=1{[1.,1.]}else{[1.,h]};
            let mut cuts=[vec![0.,limits[0]],vec![0.,limits[1]]];
            for b in &self.boxes{for k in 0..2{cuts[k].push(b[axes[k]].clamp(0.,limits[k]));cuts[k].push(b[axes[k]+3].clamp(0.,limits[k]));}}
            for c in &mut cuts{c.sort_by(f32::total_cmp);c.dedup_by(|a,b|(*a-*b).abs()<1.0e-7);}
            for a in cuts[0].windows(2){for b in cuts[1].windows(2){let u=(a[0]+a[1])*0.5;let v=(b[0]+b[1])*0.5;if !self.boxes.iter().any(|q|u>=q[axes[0]]&&u<=q[axes[0]+3]&&v>=q[axes[1]]&&v<=q[axes[1]+3]){return false}}}
            true
        }}
    }
    fn flow_solid(&self,k:FluidKind)->bool{if k==FluidKind::Water{self.solid_water}else{self.solid_lava}}
}
#[derive(Clone,Debug,PartialEq)]struct Profile{solid:bool,can_occlude:bool,solid_render:bool,overlay:bool,blocks_flow:bool,fluid:Option<FluidKind>,amount:u8,height:f32,falling:bool,emissive:bool,emission:u8,faces:[Face;6]}
struct ProfileSet{raw_map:Vec<Option<usize>>,profiles:Vec<Profile>}
impl ProfileSet{
    fn raw(&self,id:u32)->&Profile{&self.profiles[self.raw_map.get(id as usize).copied().flatten().unwrap_or_else(||panic!("Source fluid render state profile missing raw registry {id}"))]}
    fn native(&self,w:&World,p:Pos,b:NativeId)->&Profile{
        let cat=crate::source_catalog::installed().expect("Source state registry needed for fluid rendering");
        let mut state=None;
        // Legacy native dynamic fence/stair IDs share render states derived
        // from loaded-neighbour connections, not generated neighbour chunks.
        if let Some((f,top))=world::stair_state(b){let s=crate::palette::game_state(b);let mut props=s.properties.clone();props.insert("shape".into(),world::SHAPES[w.client_stair_shape(p,f,top)].into());state=Some(crate::palette::State::new(&s.name,props).unwrap());}
        else if crate::wet_fence_stairs::is_fence(b){let s=crate::palette::game_state(b);let mut props=s.properties.clone();let m=w.client_fence_mask(p);for (i,d) in world::FACING.iter().enumerate(){props.insert((*d).into(),(m&(1<<i)!=0).to_string());}state=Some(crate::palette::State::new(&s.name,props).unwrap());}
        static LEGACY:OnceLock<Vec<u32>>=OnceLock::new();
        let raw=if let Some(s)=state{cat.source_block_id(&s).expect("Source dynamic fluid neighbor registry")-crate::source_catalog::BLOCK_BASE}else if b>=crate::source_catalog::BLOCK_BASE{b-crate::source_catalog::BLOCK_BASE}else{LEGACY.get_or_init(||(0..=world::MAX_STATE).map(|b|cat.source_block_id(crate::palette::game_state(b)).expect("Source fluid neighbor registry")-crate::source_catalog::BLOCK_BASE).collect())[b as usize]};self.raw(raw)
    }
}
fn flag(x:&str)->bool{x.parse().expect("source fluid bool")}
fn parse_shape(s:&str)->ShapeKind{match s{"EMPTY"=>ShapeKind::Empty,"FULL"=>ShapeKind::Full,"OTHER"=>ShapeKind::Other,_=>panic!("Source fluid shape kind {s}")}}
fn parse_face(v:&[&str])->Face{let count=v[9].parse::<usize>().unwrap();let boxes=v[10..10+count].iter().map(|x|x.split(',').map(|v|v.parse::<f32>().unwrap()).collect::<Vec<_>>().try_into().unwrap()).collect();Face{kind:parse_shape(v[4]),own:flag(v[5]),solid_water:flag(v[6]),solid_lava:flag(v[7]),sturdy:flag(v[8]),boxes}}
fn parse_v2(raw:&str,verify:bool)->ProfileSet{
    let mut map=BTreeMap::new();let mut building=None::<(u32,Profile,usize)>;let empty=Face{kind:ShapeKind::Empty,own:false,solid_water:false,solid_lava:false,sturdy:false,boxes:Vec::new()};let mut heights=Vec::<f32>::new();let mut decisions=0;
    let mut end=false;
    for l in raw.lines(){let v=l.split('\t').collect::<Vec<_>>();match v[0]{
        "H"=>heights=v[1..].iter().map(|x|x.parse().unwrap()).collect(),
        "B"=>{assert!(building.is_none());building=Some((v[3].parse().unwrap(),Profile{solid:flag(v[4]),can_occlude:flag(v[5]),solid_render:flag(v[6]),overlay:flag(v[7]),blocks_flow:flag(v[8]),fluid:match v[9]{"minecraft:water"=>Some(FluidKind::Water),"minecraft:lava"=>Some(FluidKind::Lava),"minecraft:empty"=>None,_=>panic!("Source fluid type {}",v[9])},amount:v[10].parse().unwrap(),height:v[11].parse().unwrap(),falling:flag(v[12]),emissive:flag(v[13]),emission:v[14].parse().unwrap(),faces:std::array::from_fn(|_|empty.clone())},0));},
        "F"=>{let (id,p,done)=building.as_mut().unwrap();assert_eq!(*id,v[2].parse::<u32>().unwrap());let d=DIR.iter().position(|x|x.eq_ignore_ascii_case(v[3])).unwrap();assert_eq!(d,*done);let f=parse_face(&v);if verify{let expected=v.last().unwrap().as_bytes();assert_eq!(expected.len(),heights.len());for(i,h)in heights.iter().enumerate(){assert_eq!(f.occludes(d,*h),expected[i]==b'1',"Source face raw{id} direction{} height{h} {l}",DIR[d]);decisions+=1;}}p.faces[d]=f;*done+=1;if *done==6{let (raw,prof,_)=building.take().unwrap();assert!(map.insert(raw,prof).is_none());}},
        "R"=>{},"END"=>end=true,_=>panic!("Unexpected source fluid profile row {l}")
    }}assert!(end&&building.is_none());assert_eq!(map.len(),1011);if verify{assert_eq!(decisions,1011*6*13);println!("source_fluid_state_profile_1011_all_face_height_decisions={decisions}")};let mut raw_map=vec![None;37840];let mut profiles=Vec::new();for (id,p) in map{raw_map[id as usize]=Some(profiles.len());profiles.push(p);}ProfileSet{raw_map,profiles}
}
fn parse_compact(raw:&str)->ProfileSet{
    let mut profiles=Vec::new();let mut raw_map=Vec::new();let mut end=false;
    for row in raw.lines(){let v=row.split('\t').collect::<Vec<_>>();match v[0]{
        "U"=>{assert_eq!(v[1].parse::<usize>().unwrap(),profiles.len());assert_eq!(v.len(),19);let faces=std::array::from_fn(|d|{let f=v[13+d].split(';').collect::<Vec<_>>();assert!(f[0].eq_ignore_ascii_case(DIR[d]));let count=f[6].parse::<usize>().unwrap();assert_eq!(f.len(),7+count);Face{kind:parse_shape(f[1]),own:flag(f[2]),solid_water:flag(f[3]),solid_lava:flag(f[4]),sturdy:flag(f[5]),boxes:f[7..].iter().map(|x|x.split(',').map(|v|v.parse::<f32>().unwrap()).collect::<Vec<_>>().try_into().unwrap()).collect()}});profiles.push(Profile{solid:flag(v[2]),can_occlude:flag(v[3]),solid_render:flag(v[4]),overlay:flag(v[5]),blocks_flow:flag(v[6]),fluid:match v[7]{"minecraft:water"=>Some(FluidKind::Water),"minecraft:lava"=>Some(FluidKind::Lava),"minecraft:empty"=>None,_=>panic!("Source fluid type {}",v[7])},amount:v[8].parse().unwrap(),height:v[9].parse().unwrap(),falling:flag(v[10]),emissive:flag(v[11]),emission:v[12].parse().unwrap(),faces});},
        "I"=>{assert_eq!(v[1].parse::<usize>().unwrap(),raw_map.len());let p=v[2].parse::<usize>().unwrap();assert!(p<profiles.len());raw_map.push(Some(p));},
        "END"=>{assert_eq!(v[1].parse::<usize>().unwrap(),raw_map.len());assert_eq!(v[2].parse::<usize>().unwrap(),profiles.len());end=true;},_=>panic!("Invalid compact fluid source profile {row}")
    }}assert!(end);assert_eq!((raw_map.len(),profiles.len()),(37840,636));ProfileSet{raw_map,profiles}
}
static SOURCE:OnceLock<ProfileSet>=OnceLock::new();
fn installed()->&'static ProfileSet{SOURCE.get_or_init(||{
    use sha2::{Sha256,Digest};
    #[cfg(test)]let override_path=std::env::var("XYO_SOURCE_FLUID_COMPACT_PROFILE").ok().map(std::path::PathBuf::from);
    #[cfg(not(test))]let override_path:Option<std::path::PathBuf>=None;
    let path=override_path.unwrap_or_else(||std::env::current_exe().unwrap().parent().unwrap().join("source-data/fluid-render-2641/source-fluid-compact-registry-v2.tsv"));
    let raw=std::fs::read(path).expect("Exact source fluid rendering profile required");assert_eq!(format!("{:X}",Sha256::digest(&raw)),"8A6FFE5F4006AA1B5C930D7727B1AD12F935D41FDA6CC3D9AC33248F8246157D");parse_compact(std::str::from_utf8(&raw).unwrap())
})}
pub fn installed_profile_counts()->(usize,usize){let p=installed();(p.raw_map.len(),p.profiles.len())}
fn height(c:&Profile,a:&Profile,k:FluidKind)->f32{if c.fluid==Some(k){if a.fluid==Some(k){1.}else{c.height}}else if c.solid{-1.}else{0.}}
fn corners(s:[&Profile;27],k:FluidKind)->[f32;4]{let h=|i:usize|height(s[9+i],s[18+i],k);let c=h(4);if c>=1.{return [1.;4]}let(n,so,e,w)=(h(1),h(7),h(5),h(3));[crate::fluid::average(c,n,w,h(0)),crate::fluid::average(c,so,w,h(6)),crate::fluid::average(c,so,e,h(8)),crate::fluid::average(c,n,e,h(2))]}
fn normalize(v:[f64;3])->[f64;3]{let len=(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();if len<0.000009999999747378752{[0.;3]}else{v.map(|x|x/len)}}
fn flow(s:[&Profile;27],k:FluidKind)->[f64;3]{
    let own=s[13].height;let mut out=[0.;3];
    for (i,x,z) in [(10,0f32,-1f32),(14,1.,0.),(16,0.,1.),(12,-1.,0.)]{
        if s[i].fluid.is_some_and(|f|f!=k){continue}
        let h=if s[i].fluid==Some(k){s[i].height}else{0.};
        let delta=if h>0.{own-h}else if !s[i].blocks_flow&&s[i-9].fluid==Some(k){own-(s[i-9].height-8./9.)}else{0.};
        out[0]+=(x*delta)as f64;out[2]+=(z*delta)as f64;
    }
    if s[13].falling&&[(10,2),(16,3),(12,4),(14,5),(19,2),(25,3),(21,4),(23,5)].iter().any(|&(i,d)|s[i].faces[d].flow_solid(k)){out=normalize(out);out[1]-=6.;}
    normalize(out)
}
fn faces(s:[&Profile;27],k:FluidKind)->Vec<SurfaceFace>{
    let mut h=corners(s,k);let center=s[13];let same=|i:usize|s[i].fluid==Some(k);let show=|i:usize,d:usize|!same(i)&&!center.faces[d].own;
    let top=show(22,1)&&!s[22].faces[1].occludes(1,h.iter().copied().fold(1.,f32::min));
    let bottom=show(4,0)&&!s[4].faces[0].occludes(0,8./9.);let by=if bottom{0.001}else{0.};let mut out=Vec::new();
    let mut emit=|d:usize,vertices:[[f32;3];4],shade:u8,overlay:bool,back:bool|{out.push(SurfaceFace{normal:DIR[d],vertices,shade,overlay,reversed:false});if back{out.push(SurfaceFace{normal:DIR[d^1],vertices:[vertices[0],vertices[3],vertices[2],vertices[1]],shade,overlay,reversed:true})}};
    if top{h.iter_mut().for_each(|x|*x-=0.001);emit(1,[[0.,h[0],0.],[0.,h[1],1.],[1.,h[2],1.],[1.,h[3],0.]],255,false,(18..27).any(|i|!same(i)&&!s[i].solid_render));}
    if bottom{emit(0,[[0.,by,0.],[1.,by,0.],[1.,by,1.],[0.,by,1.]],128,false,false);}
    for(i,d,a,b,xz,shade)in[(10,2,0,3,[[0.,0.001],[1.,0.001]],204),(14,5,3,2,[[0.999,0.],[0.999,1.]],153),(16,3,2,1,[[1.,0.999],[0.,0.999]],204),(12,4,1,0,[[0.001,1.],[0.001,0.]],153)]{
        if !show(i,d)||s[i].faces[d].occludes(d,h[a].max(h[b])){continue}
        let overlay=k==FluidKind::Water&&s[i].overlay;emit(d,[[xz[0][0],h[a],xz[0][1]],[xz[1][0],h[b],xz[1][1]],[xz[1][0],by,xz[1][1]],[xz[0][0],by,xz[0][1]]],shade,overlay,!overlay);
    }
    out
}
/// Original FluidState body/camera heights and FlowingFluid current, from the same
/// installed source registry used for terrain materials. Gameplay normal-world
/// queries only read loaded cells; flat source diagnostics are finite pure fixtures.
#[derive(Clone,Copy,Debug)]
pub(crate) struct EntityFluidSample {pub kind:FluidKind,pub body_height:f32,pub camera_height:f32,pub current:[f64;3]}
pub(crate) fn entity_fluid_sample(w:&World,p:Pos)->Option<EntityFluidSample>{
    let profiles=installed();let state=|q:Pos|profiles.native(w,q,w.client_render_get(q.0,q.1,q.2));
    let center=state(p);let kind=center.fluid?;let above=state((p.0,p.1+1,p.2));
    let body_height=if above.fluid==Some(kind){1.}else{center.height};
    let camera_height=crate::fluid_fog::fluid_height(fog_cell(center,false),fog_cell(above,false));
    let mut cells=[profiles.raw(0);27];let mut i=0;for dy in -1..=1{for dz in -1..=1{for dx in -1..=1{cells[i]=state((p.0+dx,p.1+dy,p.2+dz));i+=1;}}}
    Some(EntityFluidSample{kind,body_height,camera_height,current:flow(cells,kind)})
}
pub fn world_faces(w:&World,p:Pos,k:FluidKind)->Vec<(SurfaceFace,usize,[[f32;2];4])>{let profiles=installed();let mut s=[profiles.raw(0);27];let mut i=0;for dy in -1..=1{for dz in -1..=1{for dx in -1..=1{let q=(p.0+dx,p.1+dy,p.2+dz);s[i]=profiles.native(w,q,w.client_render_get(q.0,q.1,q.2));i+=1;}}}assert_eq!(s[13].fluid,Some(k),"Native fluid/source state mismatch {p:?}");let angle=flow(s,k);faces(s,k).into_iter().map(|f|{let(tex,uv)=crate::fluid::face_texture(&f,k,angle);(f,tex,uv)}).collect()}
/// Camera medium queries source loaded-state fluid and original bottom-face sturdiness.
fn fog_cell(f:&Profile,powder:bool)->crate::fluid_fog::FogCell{
    use crate::fluid_fog::{FogCell,Medium};let medium=match f.fluid{Some(FluidKind::Water)=>Medium::Water,Some(FluidKind::Lava)=>Medium::Lava,None if powder=>Medium::PowderSnow,None=>Medium::None};let level=if f.falling{8}else{8-f.amount.min(8)};FogCell{medium,level,bottom_sturdy:f.faces[0].sturdy}
}
pub fn camera_cell(w:&World,p:Pos)->crate::fluid_fog::FogCell{let b=w.client_render_get(p.0,p.1,p.2);fog_cell(installed().native(w,p,b),b==world::POWDER_SNOW)}
#[test]fn original_waterlogged_camera_when_supplied(){use sha2::{Digest,Sha256};let Ok(path)=std::env::var("XYO_SOURCE_WATERLOGGED_CAMERA")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"ECAE0586364BB4B8590C9536F54365D03BD7FFA4ED83A44856D6BDEC3A940778");let profiles=installed();let mut n=[0usize;2];for l in std::str::from_utf8(&raw).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();let (id,above)=if v[0]=="H"{(v[2].parse().unwrap(),v[3].parse::<u8>().unwrap())}else{(v[1].parse().unwrap(),v[2].parse::<u8>().unwrap())};let own=fog_cell(profiles.raw(id),false);let a=fog_cell(profiles.raw(match above{0=>0,1=>1,2=>89,_=>panic!()}),false);if v[0]=="H"{assert_eq!(crate::fluid_fog::fluid_height(own,a).to_bits(),v[4].parse::<f32>().unwrap().to_bits());n[0]+=1;}else{let actual=crate::fluid_fog::camera_medium([0.5,v[3].parse().unwrap(),0.5],0.,0.,70.,1280./720.,|q|if q==[0,64,0]{own}else if q==[0,65,0]{a}else{crate::fluid_fog::AIR});assert_eq!(actual==crate::fluid_fog::Medium::Water,v[4]=="WATER","{l}");n[1]+=1;}}assert_eq!(n,[714,4998]);println!("source_waterlogged_camera_238_states_714_heights_4998_actual_medium_cases_exact=true");}

#[test]fn original_fluid_state_profile_face_heights_when_supplied(){let Ok(path)=std::env::var("XYO_SOURCE_FLUID_STATE_PROFILE")else{return};let raw=std::fs::read_to_string(path).unwrap();use sha2::{Sha256,Digest};assert_eq!(format!("{:X}",Sha256::digest(raw.as_bytes())),"6BF74F343167DE2C75AFAFF4A3773A8528F5E53297BF56BBFD0687D549AE85A8");let subset=parse_v2(&raw,true);let full=installed();let mut n=0;for(i,index)in subset.raw_map.iter().enumerate(){if index.is_some(){assert_eq!(subset.raw(i as u32),full.raw(i as u32),"Source compact raw {i}");n+=1;}}assert_eq!(n,1011);let mut r=0;for row in raw.lines().filter(|l|l.starts_with("R\t")){let v=row.split('\t').collect::<Vec<_>>();let k=if v[1]=="0"{FluidKind::Water}else{FluidKind::Lava};let prof=full.raw(v[6].parse().unwrap());assert_eq!(prof.solid_render,flag(v[7]));assert_eq!(prof.fluid!=Some(k)&&!prof.solid_render,flag(v[8]),"{row}");r+=1;}assert_eq!(r,180);println!("source_fluid_compact_registry_37840_raw_636_unique_1011_independent_state_profiles_6066_faces_180_backward_controls_exact=true");}
#[test]fn original_fluid_geometry_tesselation_when_supplied(){
    use sha2::{Sha256,Digest};let Ok(path)=std::env::var("XYO_SOURCE_FLUID_VISUAL_LIGHT")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"DCCF652085772CE7F969DE0667F73A3EF450BC124A53F1C0FA3F00A9C38794C0");
    let profiles=installed();let mut current=Vec::<(SurfaceFace,usize,[[f32;2];4])>::new();let(mut n,mut cases,mut index)=(0,0,0);let mut case_line=String::new();let mut max=0f32;
    for l in std::str::from_utf8(&raw).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();match v[0]{"C"=>{
        assert_eq!(index,current.len(),"Source previous {case_line}");index=0;case_line=l.to_owned();let k=if v[2]=="0"{FluidKind::Water}else{FluidKind::Lava};let geom=v[3].parse::<usize>().unwrap();let mut s=[profiles.raw(0);27];s[13]=profiles.raw(v[7].parse().unwrap());s[14]=profiles.raw(v[8].parse().unwrap());if geom==4{s[22]=profiles.raw(if k==FluidKind::Water{89}else{105});}if geom==5{s[4]=profiles.raw(1);}
        let f=flow(s,k);current=faces(s,k).into_iter().map(|q|{let(t,uv)=crate::fluid::face_texture(&q,k,f);(q,t,uv)}).collect();cases+=1;
    },"Q"=>{let(q,t,uv)=&current[index];assert_eq!(index,v[2].parse::<usize>().unwrap());assert!(q.normal.eq_ignore_ascii_case(v[4]),"{case_line} {l} {q:?}");let(o,w)=[(0.,16.),(16.,32.),(48.,16.),(64.,16.),(80.,32.)][*t];for i in 0..4{for j in 0..3{let a=q.vertices[i][j];let b=v[10+i*5+j].parse::<f32>().unwrap();max=max.max((a-b).abs());assert!((a-b).abs()<=1e-7,"Source actual geometry {case_line} {l} {q:?}");}let expected=[(o+uv[i][0]*w)/256.,uv[i][1]*w/64.];for j in 0..2{let b=v[13+i*5+j].parse::<f32>().unwrap();max=max.max((expected[j]-b).abs());assert!((expected[j]-b).abs()<=1e-7,"Source actual UV {case_line} {l} texture={t} uv={uv:?}");}}index+=1;n+=1;},_=>{}}}
    assert_eq!(index,current.len());assert_eq!((cases,n),(256,2624));println!("source_fluid_geometry_256_actual_source_cases_2624_quads_max={max} all_original_positions_and_UV=true wet_stairs_source_only_not_native_placement=true");
}

#[test]fn original_classic_mixed_sort_when_supplied(){use sha2::{Digest,Sha256};let Ok(path)=std::env::var("XYO_SOURCE_WATER_CLASSIC_TICK")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"9DFF5125B0E462A765C33871048D09FD7BC1755035BF8D60F4E94276FF0E4A50");let profiles=installed();let mut samples=[profiles.raw(0);27];samples[13]=profiles.raw(89);let water=faces(samples,FluidKind::Water);assert_eq!(water.len(),11);let cube=[[[0.,0.,0.],[0.,0.,1.],[1.,0.,1.],[1.,0.,0.]],[[0.,1.,0.],[1.,1.,0.],[1.,1.,1.],[0.,1.,1.]],[[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.]],[[1.,0.,1.],[0.,0.,1.],[0.,1.,1.],[1.,1.,1.]],[[0.,0.,1.],[0.,0.,0.],[0.,1.,0.],[0.,1.,1.]],[[1.,0.,0.],[1.,0.,1.],[1.,1.,1.],[1.,1.,0.]]];let mut centers=Vec::new();let mut order=Vec::<usize>::new();let(mut q,mut c,mut n)=(0,0,0);for row in std::str::from_utf8(&raw).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();let num=|i:usize|v[i].parse::<usize>().unwrap();let f=|i:usize|v[i].parse::<f32>().unwrap();match v[0]{"Q"=>{let i=num(1);assert_eq!(i,centers.len());let verts=if i<11{water[i].vertices}else{cube[i-11]};let center=crate::fluid_visual::section_quad_center([num(3)as i32,num(4)as i32,num(5)as i32],verts[0],verts[2]);assert_eq!(center,[f(6),f(7),f(8)],"{row}");centers.push(center);q+=1;},"C"=>{let camera=[f(2),f(3),f(4)];order=(0..centers.len()).collect();order.sort_by(|&a,&b|crate::fluid_visual::distance_squared(centers[b],camera).total_cmp(&crate::fluid_visual::distance_squared(centers[a],camera)));c+=1;},"O"=>{assert_eq!(order[num(2)],num(3),"{row}");n+=1;},_=>{}}}assert_eq!((q,c,n),(17,6,102));println!("source_classic_mixed_quad17_centers_6_cameras_102_sorted_indices_stable_ties_exact=true");}
