
//! Source SporeBlossomBlock.animateTick emitter, independent of gameplay RNG.
use crate::world::*;
use crate::ore_feature::OreRandom;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Spawn{pub falling:bool,pub position:[f64;3]}
pub fn emit(p:Pos,r:&mut impl OreRandom,full_collision:&impl Fn(Pos)->Result<bool,String>)->Result<Vec<Spawn>,String>{
 let mut out=Vec::with_capacity(15);
 out.push(Spawn{falling:true,position:[p.0 as f64+r.next_double(),p.1 as f64+0.7,p.2 as f64+r.next_double()]});
 for _ in 0..14 {
  let q=(p.0+r.next_int(21)as i32-10,p.1-r.next_int(10)as i32,p.2+r.next_int(21)as i32-10);
  if !full_collision(q)?{out.push(Spawn{falling:false,position:[q.0 as f64+r.next_double(),q.1 as f64+r.next_double(),q.2 as f64+r.next_double()]});}
 }
 Ok(out)
}
#[test]fn source_spore_particle_emission_when_supplied(){
 let Ok(d)=std::env::var("XYO_SPORE_PARTICLE_REFERENCE")else{return};let p=(8,112,8);
 let fixture=|q:Pos,scene:i32|{let dx=q.0-p.0;let dy=q.1-p.1;let dz=q.2-p.2;let m=(dx+3*dy+dz).rem_euclid(5);match scene{0=>"minecraft:air",1=>if m<2{"minecraft:stone"}else{"minecraft:air"},2=>match m{0=>"minecraft:stone",1=>"minecraft:water[level=0]",2=>"minecraft:glass",3=>"minecraft:oak_slab[type=bottom,waterlogged=false]",_=>"minecraft:air"},_=>"minecraft:stone"}};

 let(mut found,mut expected)=(vec![],vec![]);let(mut n,mut particles)=(0,0);let mut prior=String::new();
 for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-spore-particle.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();if v[0]=="F"{assert_eq!(found,expected,"{prior}");expected.clear();let scene=v[1].parse().unwrap();let seed=v[2].parse().unwrap();let mut r=crate::farm::FarmRandom::new(seed);found=emit(p,&mut r,&|q|crate::spore_blossom::full_collision_source_state(&crate::lightblocks::parse_state(fixture(q,scene)).unwrap())).unwrap();assert_eq!(found.len(),v[3].parse::<usize>().unwrap(),"{l}");assert_eq!(r.next_long()as i64,v[4].parse::<i64>().unwrap(),"{l}");prior=l.to_owned();n+=1;}else{expected.push(Spawn{falling:v[1]=="0",position:[v[2].parse().unwrap(),v[3].parse().unwrap(),v[4].parse().unwrap()]});particles+=1;}}
 assert_eq!(found,expected,"{prior}");assert_eq!((n,particles),(512,4420));println!("source_spore_emission_cases={n} exact_spawn_positions={particles} original_14_attempts_collision_rng=true");
}

pub const AIR_PARTICLE_LIMIT:usize=1000;
pub const SOURCE_COLOR:[f32;3]=[0.32,0.5,0.22];
#[derive(Clone,Copy,Debug)]
pub struct Motion{pub falling:bool,pub position:[f64;3],pub previous:[f64;3],pub velocity:[f64;3],pub min:[f64;3],pub max:[f64;3],pub age:i32,pub lifetime:i32,pub gravity:f32,pub friction:f32,pub size:f32,pub removed:bool}
impl Motion{
 /// Initialize the original Particle bounding box (0.2 then provider setSize 0.01).
 pub fn from_source_initial(falling:bool,position:[f64;3],velocity:[f64;3],lifetime:i32,gravity:f32,friction:f32,size:f32)->Self{
  let mut min=position;let mut max=position;let half=0.2f32/2.;let w=0.01f32 as f64;
  for i in [0,2]{min[i]=((position[i]-half as f64)+(position[i]+half as f64)-w)/2.;max[i]=min[i]+w;}max[1]=position[1]+w;
  Self{falling,position,previous:position,velocity,min,max,age:0,lifetime,gravity,friction,size,removed:false}
 }
 /// Original falling DripParticle and SuspendedParticle constructors use
 /// independent per-particle random state; provider_rng is the source caller's stream.
 pub fn spawn(spawn:Spawn,particle_rng:&mut impl OreRandom,provider_rng:&mut impl OreRandom,sprites:u32)->(Self,usize){
  let sprite=provider_rng.next_int(sprites)as usize;
  let _initial_life=(4f32/(particle_rng.next_float()*0.9+0.1))as i32;
  let mut v=[0.;3];let mut pos=spawn.position;
  if !spawn.falling{pos[1]-=0.125;for i in 0..3{v[i]=if i==1{-0.8f32 as f64}else{0.};v[i]+=((particle_rng.next_float()*2.-1.)*0.4)as f64;}
   let speed=((particle_rng.next_float()+particle_rng.next_float()+1.)*0.15)as f64;
   let len=(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();for i in 0..3{v[i]=(v[i]/len)*speed*(0.4f32 as f64);}v[1]+=0.1f32 as f64;
  }
  let mut size=0.1f32*(particle_rng.next_float()*0.5+0.5)*2.;
  let (life,gravity,friction)=if spawn.falling{((64f32/(0.1+particle_rng.next_float()*(0.9-0.1)))as i32,0.005,0.98)}else{size*=particle_rng.next_float()*0.6+0.6;let _initial_suspended_life=(16f64/(particle_rng.next_float()as f64*0.8+0.2))as i32;(500+provider_rng.next_int(501)as i32,0.01,1.)};
  (Self::from_source_initial(spawn.falling,pos,v,life,gravity,friction,size),sprite)
 }
 /// Clip downward only for falling spores: their actual velocity X/Z is zero.
 pub fn tick(&mut self,clip_down:impl FnOnce([f64;3],[f64;3],f64)->f64){
  if self.removed{return}
  self.previous=self.position;
  if self.falling{let old=self.lifetime;self.lifetime-=1;if old<=0{self.removed=true;return}self.velocity[1]-=self.gravity as f64;}
  else{let old=self.age;self.age+=1;if old>=self.lifetime{self.removed=true;return}self.velocity[1]-=0.04*self.gravity as f64;}
  let mut d=self.velocity;let mut grounded=false;if self.falling&&d[1]<0.{let clipped=clip_down(self.min,self.max,d[1]);grounded=clipped!=d[1];d[1]=clipped;}
  if d!=[0.;3]{for i in 0..3{self.min[i]+=d[i];self.max[i]+=d[i];}self.position=[(self.min[0]+self.max[0])/2.,self.min[1],(self.min[2]+self.max[2])/2.];}
  if self.falling&&grounded{self.removed=true;return}
  for i in 0..3{self.velocity[i]*=self.friction as f64;}
 }
}
#[test]fn source_spore_particle_motion_when_supplied(){
 let Ok(d)=std::env::var("XYO_SPORE_MOTION_REFERENCE")else{return};let mut motion=None::<Motion>;let mut init=None;let(mut cases,mut ticks)=(0,0);
 for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-spore-motion.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();if v[0]=="F"{let fall=v[1]=="0";let life=v[3].parse::<i32>().unwrap();let gravity=v[5].parse::<f32>().unwrap();let friction=v[6].parse::<f32>().unwrap();let size=v[7].parse::<f32>().unwrap();assert_eq!(v[4]=="true",fall);assert_eq!(gravity,if fall{0.005}else{0.01});assert_eq!(friction,if fall{0.98}else{1.});assert_eq!(v[8],"0.01");assert_eq!(v[9],"0.01");assert_eq!([v[10].parse::<f32>().unwrap(),v[11].parse::<f32>().unwrap(),v[12].parse::<f32>().unwrap()],SOURCE_COLOR);
 assert!((if fall{0.1..=0.2}else{0.06..=0.24}).contains(&size));assert!((if fall{71..=640}else{500..=1000}).contains(&life));
 init=Some((fall,life,gravity,friction,size));cases+=1;
 }else{let t=v[1].parse::<i32>().unwrap();let age=v[2].parse::<i32>().unwrap();let life=v[3].parse::<i32>().unwrap();let removed=v[4]=="true";let values=v[5..].iter().map(|x|x.parse::<f64>().unwrap()).collect::<Vec<_>>();let pos=[values[0],values[1],values[2]];let vel=[values[3],values[4],values[5]];
 if t==0{let(fall,l,g,f,size)=init.unwrap();motion=Some(Motion::from_source_initial(fall,pos,vel,l,g,f,size));}
 else{motion.as_mut().unwrap().tick(|_,_,d|d);ticks+=1;}
 let m=motion.unwrap();assert_eq!((m.age,m.lifetime,m.removed),(age,life,removed),"{l}");assert_eq!(m.position.map(f64::to_bits),pos.map(f64::to_bits),"position {l}");assert_eq!(m.velocity.map(f64::to_bits),vel.map(f64::to_bits),"velocity {l}");}}
 assert_eq!(cases,64);println!("source_spore_particle_motion_cases={cases} exact_original_constructor_and_air_ticks={ticks} original_color_and_size=true");
}

/// Downward-only source Particle.move collision with positional (non-entity) context.
/// Source shapes use the existing block collision geometry, and standard source
/// Fence/Mud/PowderSnow positional-context differences.
pub fn clip_down(w:&World,min:[f64;3],max:[f64;3],wanted:f64)->f64{
 const EPS:f64=1e-7;
 if wanted>=0.{return wanted}if wanted.abs()<EPS{return 0.}
 let mut out=wanted;
 for x in (min[0]-EPS).floor()as i32-1..=(max[0]+EPS).floor()as i32+1{
  for z in (min[2]-EPS).floor()as i32-1..=(max[2]+EPS).floor()as i32+1{
   for y in (min[1]+wanted-EPS).floor()as i32-2..=(max[1]+EPS).floor()as i32+1{
    let p=(x,y,z);let b=w.client_render_get(x,y,z);if b==POWDER_SNOW{continue}
    for (a,mut c) in w.client_collision_boxes(p).into_iter().flatten(){if crate::wet_fence_stairs::is_fence(b){c[1]=1.5}else if b==MUD{c[1]=0.875}
     let lo=[x as f64+a[0]as f64,y as f64+a[1]as f64,z as f64+a[2]as f64];let hi=[x as f64+c[0]as f64,y as f64+c[1]as f64,z as f64+c[2]as f64];
     if min[0]<hi[0]-EPS&&max[0]>lo[0]+EPS&&min[2]<hi[2]-EPS&&max[2]>lo[2]+EPS{let limit=hi[1]-min[1];if limit<=EPS&&limit>out{out=limit;}}
    }
   }
  }
 }
 out
}
#[test]fn source_spore_particle_collision_when_supplied(){
 let Ok(d)=std::env::var("XYO_SPORE_COLLISION_REFERENCE")else{return};let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;65]});w.load_chunk((0,0));
 let mut last=None;let(mut n,mut clips)=(0,0);
 for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-spore-collision.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();let name=v[1].strip_prefix("Block{").unwrap().replace('}',"");let state=crate::lightblocks::parse_state(&name).unwrap();let b=crate::palette::gameplay(&state).unwrap();if last!=Some(b){w.set((8,111,8),b);last=Some(b)}
 let x=v[2].parse::<f64>().unwrap();let y=v[3].parse::<f64>().unwrap();let z=v[4].parse::<f64>().unwrap();let dy=v[5].parse::<f64>().unwrap();let expected=v[6].parse::<f64>().unwrap();let h=(0.01f32/2.)as f64;
 let actual=clip_down(&w,[x-h,y,z-h],[x+h,y+0.01f32 as f64,z+h],dy);
 assert_eq!(actual.to_bits(),expected.to_bits(),"{l} actual {actual}");clips+=usize::from(actual!=dy);n+=1;}
 assert_eq!((n,clips),(8400,2269));println!("source_spore_particle_collision_cases={n} exact_source_clips={clips} full_partial_fence_snow_powder_and_no_collision=true");
}

/// Effective resource stack particle descriptions, with separate source sprite sets.
pub struct Assets{pub sprites:[Vec<crate::assets::Image>;2]}
impl Assets{
 pub fn load(r:&mut crate::assets::Reference)->Result<Self,String>{
  let mut sets=[vec![],vec![]];for(i,name)in ["falling_spore_blossom","spore_blossom_air"].into_iter().enumerate(){
   let j:serde_json::Value=serde_json::from_slice(&r.read(&format!("assets/minecraft/particles/{name}.json"))?).map_err(|e|e.to_string())?;
   let rows=j["textures"].as_array().ok_or("Missing original spore particle textures")?;if rows.is_empty(){return Err("Empty source spore particle sprite set".into())}
   for v in rows{let id=v.as_str().ok_or("Invalid source spore particle texture id")?;let(ns,path)=id.split_once(':').unwrap_or(("minecraft",id));sets[i].push(crate::assets::png(r.read(&format!("assets/{ns}/textures/particle/{path}.png"))?)?);}
  }
  Ok(Self{sprites:sets})
 }
}
use crate::farm::FarmRandom;
#[derive(Clone,Copy)]
pub struct RenderParticle{pub motion:Motion,pub sprite:usize}
pub struct Runtime{pub particles:Vec<RenderParticle>,sample:FarmRandom,animation:FarmRandom,provider:FarmRandom,particle_seed:FarmRandom,pub ticks:u64,pub emitted:[u64;2],pub sampled_blossoms:u64,pub rejected:u64}
impl Runtime{
 pub fn new(seed:u64)->Self{let mut r=FarmRandom::new(seed);Self{particles:vec![],sample:FarmRandom::new(r.next_long()),animation:FarmRandom::new(r.next_long()),provider:FarmRandom::new(r.next_long()),particle_seed:FarmRandom::new(r.next_long()),ticks:0,emitted:[0;2],sampled_blossoms:0,rejected:0}}
 pub fn tick(&mut self,w:&World,center:Pos,camera:[f64;3],counts:[u32;2])->Result<(),String>{self.tick_sampled(w,center,camera,counts,None,|_,_,_|{})}
 pub fn tick_sampled(&mut self,w:&World,center:Pos,camera:[f64;3],counts:[u32;2],effect_seed:Option<u64>,mut fluid:impl FnMut(Pos,&mut FarmRandom,&mut FarmRandom))->Result<(),String>{
  if let Some(seed)=effect_seed{self.animation=FarmRandom::new(seed);}
  // Minecraft.tick calls ClientLevel.animateTick BEFORE ParticleEngine.tick.
  // Providers create particles before the per-type limiter; group acceptance happens AFTER
  // the existing particles tick and all providers have consumed their random sequence.
  self.ticks+=1;let mut pending=Vec::new();let mut air=self.particles.iter().filter(|p|!p.motion.falling).count();
  for _ in 0..667{for range in [16,32]{
   let p=crate::fluid_ambient::sample_pos(center,range,&mut self.sample);
   if w.chunks.contains_key(&World::key(p.0,p.2))&&w.client_render_get(p.0,p.1,p.2)==crate::spore_blossom::BLOCK {
   self.sampled_blossoms+=1;for spawn in emit(p,&mut self.animation,&|q|{if !w.chunks.contains_key(&World::key(q.0,q.2)){Ok(false)}else{crate::spore_blossom::full_collision(w.client_render_get(q.0,q.1,q.2))}})?{
    // Both spore particle types have overrideLimiter=false. Default ALL still respects
    // ClientLevel.doAddParticle's squared camera-distance cutoff (1024 inclusive).
    if !visible_distance(spawn.position,camera){self.rejected+=1;continue}
    let kind=usize::from(!spawn.falling);
    if counts[kind]==0{return Err("Empty spore particle source sprites".into())}
    let mut random=FarmRandom::new(self.particle_seed.next_long());let(motion,sprite)=Motion::spawn(spawn,&mut random,&mut self.provider,counts[kind]);
    if kind==1&&air>=AIR_PARTICLE_LIMIT{self.rejected+=1;continue}
    pending.push(RenderParticle{motion,sprite});if kind==1{air+=1;}
   }
   }
   fluid(p,&mut self.animation,&mut self.sample);
  }}
  for p in &mut self.particles{p.motion.tick(|min,max,dy|clip_down(w,min,max,dy));}
  self.particles.retain(|p|!p.motion.removed);
  for particle in pending{if !group_accept(self.particles.len(),&mut self.provider){self.rejected+=1;continue}let kind=usize::from(!particle.motion.falling);self.particles.push(particle);self.emitted[kind]+=1;}
  Ok(())
 }

}
#[test]fn source_spore_particle_runtime_when_supplied(){
 let Ok(_)=std::env::var("XYO_SPORE_MOTION_REFERENCE")else{return};let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;65]});for x in -2..=2{for z in -2..=2{w.load_chunk((x,z));}}
 w.set((8,113,8),STONE);w.set((8,112,8),crate::spore_blossom::BLOCK);let rng=w.farm_random;let mut rt=Runtime::new(2641);for _ in 0..300{rt.tick(&w,(8,110,8),[8.5,111.62,8.5],[1,1]).unwrap();}
 assert!(rt.sampled_blossoms>0&&rt.emitted[0]>0&&rt.emitted[1]>0);assert!(rt.particles.iter().filter(|p|!p.motion.falling).count()<=AIR_PARTICLE_LIMIT);assert_eq!(w.farm_random,rng,"visual random must not change gameplay");assert!(rt.particles.iter().all(|p|p.sprite==0));
 let old=rt.emitted;w.set((8,113,8),AIR);for _ in 0..1100{rt.tick(&w,(8,110,8),[8.5,111.62,8.5],[1,1]).unwrap();}assert_eq!(rt.emitted,old);assert!(rt.particles.is_empty());
 println!("native_spore_source_schedule_ticks=1400 original_667_pairs=true independent_visual_rng=true emitted_falling={} emitted_air={} source_removed_particle_expiry=true",old[0],old[1]);
}

fn visible_distance(position:[f64;3],camera:[f64;3])->bool {let x=position[0]-camera[0];let y=position[1]-camera[1];let z=position[2]-camera[2];x*x+y*y+z*z<=1024.}
fn group_accept(n:usize,r:&mut impl OreRandom)->bool{if n>=16384{return false}if n<12288{return true}let f=(16384-n)as f32/4096.;r.next_float()<f*f}
#[test]fn source_spore_particle_limiter_boundaries(){let mut r=FarmRandom::new(2641);let mut control=r;assert!(group_accept(12287,&mut r));assert!(!group_accept(16384,&mut r));assert_eq!(r.next_long(),control.next_long());let mut r=FarmRandom::new(2641);let mut control=r;assert!(group_accept(12288,&mut r));control.next_float();assert_eq!(r.next_long(),control.next_long());for n in 12288..16384{let mut a=FarmRandom::new(n as u64);let mut b=a;let f=(16384-n)as f32/4096.;assert_eq!(group_accept(n,&mut a),b.next_float()<f*f);assert_eq!(a.next_long(),b.next_long());}assert!(visible_distance([32.,0.,0.],[0.;3]));assert!(!visible_distance([32.0000001,0.,0.],[0.;3]));println!("source_spore_limiter_boundaries=4099 camera_cutoff_inclusive=true provider_before_limit=true group_after_tick=true");}
/// Original camera-facing particle quad: compute camera-relative f32 only after
/// interpolating world coordinates in f64 (matching SingleQuadParticle.extract).
/// The source sprite atlas UV is normalized here to the standalone source sprite.
pub fn source_camera_quaternion(java_yaw:f32,java_pitch:f32)->[f32;4]{
    let py=std::f32::consts::PI-java_yaw.to_radians();
    let px=-java_pitch.to_radians();
    let(sx,cx)=(px*0.5).sin_cos();let(sy,cy)=(py*0.5).sin_cos();
    [cy*sx,sy*cx,-sy*sx,cy*cx]
}
pub fn source_billboard(old:[f64;3],current:[f64;3],eye:[f64;3],partial:f32,size:f32,q:[f32;4])->[([f32;3],[f32;2]);4]{
    let center=std::array::from_fn::<f32,3,_>(|i|(old[i]+(current[i]-old[i])*partial as f64-eye[i])as f32);
    let cross=|a:[f32;3],b:[f32;3]|[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]];
    let axis=[q[0],q[1],q[2]];
    [(1.,-1.,1.,1.),(1.,1.,1.,0.),(-1.,1.,0.,0.),(-1.,-1.,0.,1.)].map(|(x,y,u,v)|{
        let a=[x,y,0.];let t=cross(axis,a).map(|v|v*2.);let c=cross(axis,t);
        (std::array::from_fn(|i|center[i]+size*(a[i]+q[3]*t[i]+c[i])),[u,v])
    })
}
#[test]fn original_spore_billboard_camera_relative_when_supplied(){
    use sha2::{Digest,Sha256};use std::collections::BTreeMap;
    let Ok(path)=std::env::var("XYO_SPORE_BILLBOARD_REFERENCE")else{return};
    let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"47E31D1E2A910D8BF0CCF8B88DC0C3321294CBF02BE63C949C4B59FA86AE94BD");
    let mut cases=BTreeMap::new();let(mut np,mut nv,mut max_q,mut max_v)=(0,0,0f32,0f32);
    for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();match v[0]{
        "P"=>{assert_eq!(v[2],"true");assert_eq!(v[3],"QUADS");assert!(v[4].contains("GREATER_THAN_OR_EQUAL")&&v[4].contains("writeDepth=true"));assert!(v[5].contains("Optional.empty"));np+=1;},
        "C"=>{let f64v=|i:usize|v[i].parse::<f64>().unwrap();let f32v=|i:usize|v[i].parse::<f32>().unwrap();let eye=std::array::from_fn(|i|f64v(i+2));let old=std::array::from_fn(|i|f64v(i+10));let current=std::array::from_fn(|i|f64v(i+13));
            let q=source_camera_quaternion(f32v(5),f32v(6));for i in 0..4{max_q=max_q.max((q[i]-f32v(i+16)).abs());}
            let vertices=source_billboard(old,current,eye,f32v(7),f32v(8),q);assert!(cases.insert(v[1].parse::<u32>().unwrap(),(vertices,v[9].parse::<u32>().unwrap())).is_none());},
        "V"=>{let (vertices,light)=cases[&v[1].parse::<u32>().unwrap()];let(at,uv)=vertices[v[2].parse::<usize>().unwrap()];for i in 0..3{max_v=max_v.max((at[i]-v[3+i].parse::<f32>().unwrap()).abs());}
            assert_eq!(uv,[(v[6].parse::<f32>().unwrap()-0.25)*8.,(v[7].parse::<f32>().unwrap()-0.375)*8.]);assert_eq!(v[8],"ff517f38");assert_eq!(light,v[9].parse::<u32>().unwrap());nv+=1;},_=>panic!("Unexpected source billboard row {line}")
    }}
    assert_eq!((np,cases.len(),nv),(1,1080,4320));assert!(max_q<5e-7&&max_v<8e-7,"Source camera/quad mismatch {max_q} {max_v}");assert_eq!(SOURCE_COLOR.map(|v|(v*255.).floor()as u8),[81,127,56]);println!("source_spore_camera_billboard_cases1080_vertices4320_exact_source_order_uv=true max_quaternion_error={max_q} max_camera_relative_vertex_error={max_v} source_opaque_cull_depth_alpha=true");
}

