//! Original SplashParticle -> WaterDropParticle client implementation. The
//! source constructor RNG is independent of the entity entry RNG.
use crate::{collision::Bounds,weather::LegacyWeatherRng,wet_effects::BubbleSpawn};
#[derive(Clone,Copy,Debug)]
pub struct SplashParticle{pub position:[f64;3],pub previous:[f64;3],pub velocity:[f64;3],pub bounds:Bounds,pub size:f32,pub lifetime:i32,pub on_ground:bool,pub stopped:bool,pub removed:bool,pub random:LegacyWeatherRng}
impl SplashParticle{
 pub fn spawn(s:BubbleSpawn,mut r:LegacyWeatherRng)->Self{
   let _=r.next_float();let mut v=std::array::from_fn::<f64,3,_>(|_|((r.next_float()*2.-1.)*0.4f32)as f64);
   let speed=((r.next_float()+r.next_float()+1.)*0.15f32)as f64;let len=(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();if len>0.{for a in &mut v{*a=*a/len*speed*(0.4f32 as f64);}}v[1]+=0.1f32 as f64;
   let size=0.1f32*(r.next_float()*0.5+0.5)*2.;v[0]*=0.3f32 as f64;v[2]*=0.3f32 as f64;v[1]=(r.next_float()*0.2+0.1)as f64;let lifetime=(8./(r.next_float()as f64*0.8+0.2))as i32;
   if s.velocity[1]==0.&&(s.velocity[0]!=0.||s.velocity[2]!=0.){v=[s.velocity[0],0.1,s.velocity[2]];}
   let mut min=s.pos;let mut max=s.pos;let half=(0.2f32/2.)as f64;let width=0.01f32 as f64;for i in [0,2]{min[i]=((s.pos[i]-half)+(s.pos[i]+half)-width)/2.;max[i]=min[i]+width}max[1]+=width;
   Self{position:s.pos,previous:s.pos,velocity:v,bounds:Bounds{min,max},size,lifetime,on_ground:false,stopped:false,removed:false,random:r}
 }
 pub fn tick_with(&mut self,collide:impl FnOnce(Bounds,[f64;3])->[f64;3],surface:impl FnOnce([f64;3])->f64){
   if self.removed{return}self.previous=self.position;let old=self.lifetime;self.lifetime-=1;if old<=0{self.removed=true;return}
   self.velocity[1]-=0.04f32 as f64;
   if !self.stopped{let req=self.velocity;let d=if req!=[0.;3]&&req.iter().map(|v|v*v).sum::<f64>()<10000.{collide(self.bounds,req)}else{req};if d!=[0.;3]{for i in 0..3{self.bounds.min[i]+=d[i];self.bounds.max[i]+=d[i];}self.position=[(self.bounds.min[0]+self.bounds.max[0])*0.5,self.bounds.min[1],(self.bounds.min[2]+self.bounds.max[2])*0.5];}let eps=1e-5f32 as f64;if req[1].abs()>=eps&&d[1].abs()<eps{self.stopped=true;}self.on_ground=req[1]!=d[1]&&req[1]<0.;for i in [0,2]{if req[i]!=d[i]{self.velocity[i]=0.;}}}
   for v in &mut self.velocity{*v*=0.98f32 as f64;}if self.on_ground{if self.random.next_float()<0.5{self.removed=true;}self.velocity[0]*=0.7f32 as f64;self.velocity[2]*=0.7f32 as f64;}
   let h=surface(self.position);if h>0.&&self.position[1]<self.position[1].floor()+h{self.removed=true;}
 }
 pub fn tick(&mut self,w:&crate::world::World){self.tick_with(|b,d|crate::wet_effects::particle_collide(w,b,d),|p|source_surface(w,p))}
}
fn source_surface(w:&crate::world::World,p:[f64;3])->f64{
 use crate::world::*;let q=(p[0].floor()as i32,p[1].floor()as i32,p[2].floor()as i32);let id=w.client_render_get(q.0,q.1,q.2);let mut height=0f64;
 let x=p[0]-q.0 as f64;let z=p[2]-q.2 as f64;
 for(a,mut b)in w.client_collision_boxes(q).into_iter().flatten(){if crate::wet_fence_stairs::is_fence(id){b[1]=1.5;}if id==MUD{b[1]=0.875;}if x>=a[0]as f64&&x<b[0]as f64&&z>=a[2]as f64&&z<b[2]as f64{height=height.max(b[1]as f64)}}
 if let Some((kind,level))=contained_fluid(id){let h=if contained_fluid(w.client_render_get(q.0,q.1+1,q.2)).is_some_and(|(k,_)|k==kind){1.}else{crate::fluid::own_height(level)as f64};height=height.max(h);}
 height
}
pub fn load_sprites(r:&mut crate::assets::Reference)->Result<Vec<crate::assets::Image>,String>{let j:serde_json::Value=serde_json::from_slice(&r.read("assets/minecraft/particles/splash.json")?).map_err(|e|e.to_string())?;let n=j["textures"].as_array().ok_or("Missing original splash sprites")?;if n.is_empty(){return Err("Empty splash sprite source".into())}n.iter().map(|v|{let id=v.as_str().ok_or("Invalid source splash sprite")?;let(ns,path)=id.split_once(':').unwrap_or(("minecraft",id));crate::assets::png(r.read(&format!("assets/{ns}/textures/particle/{path}.png"))?)}).collect()}
#[test]
fn original_splash_particle_ticks_when_supplied(){
 use sha2::{Digest,Sha256};let Ok(path)=std::env::var("XYO_SOURCE_SPLASH_PARTICLE")else{return};let bytes=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&bytes)),"3907E048F7A8DD477D0BB17CA4BF95415A3B018D204F32DCFBBCC5D421D5075D");let rows=std::str::from_utf8(&bytes).unwrap().lines().map(|l|l.split('\t').collect::<Vec<_>>()).collect::<Vec<_>>();let mut cases=0;let mut ticks=0;
 for c in rows.iter().filter(|r|r[0]=="C"){let scene=c[2].parse::<usize>().unwrap();let mut particle=None::<SplashParticle>;for r in rows.iter().filter(|r|r[0]=="T"&&r[1]==c[1]){let f=|i:usize|r[i].parse::<f64>().unwrap();let v=|i|[f(i),f(i+1),f(i+2)];assert_eq!((r[12].parse::<f32>().unwrap(),r[13].parse::<f32>().unwrap(),r[20].parse::<f32>().unwrap()),(0.01,0.01,0.04));assert_eq!(r[14],"0");assert_eq!(r[17],"true");
  if r[2]=="0"{particle=Some(SplashParticle{position:v(3),previous:v(6),velocity:v(9),bounds:Bounds{min:v(21),max:v(24)},size:c[10].parse().unwrap(),lifetime:r[15].parse().unwrap(),on_ground:r[16]=="true",stopped:r[18]=="true",removed:r[19]=="true",random:LegacyWeatherRng::seeded(c[12].parse().unwrap())});cases+=1;}else{particle.as_mut().unwrap().tick_with(|b,d|{let shape=match scene{3=>Some(Bounds{min:[4.,160.,4.],max:[13.,161.,13.]}),4=>Some(Bounds{min:[4.,160.,4.],max:[13.,160.5,13.]}),_=>None};shape.map_or(d,|s|crate::collision::sweep(b,d,&[s]))},|pos|{if pos[1].floor()!=160.{0.}else{match scene{1|4=>(8f32/9f32)as f64,2=>(1f32/9f32)as f64,3=>1.,_=>0.}}});}
  let p=particle.unwrap();assert_eq!((p.lifetime,p.on_ground,p.stopped,p.removed),(r[15].parse().unwrap(),r[16]=="true",r[18]=="true",r[19]=="true"),"{r:?}");for(a,b)in [(p.position,v(3)),(p.previous,v(6)),(p.velocity,v(9)),(p.bounds.min,v(21)),(p.bounds.max,v(24))]{for i in 0..3{assert!((a[i]-b[i]).abs()<2e-12,"{r:?} {a:?} {b:?}");}}ticks+=1;}
 let mut p=particle.unwrap();let r=rows.iter().find(|r|r[0]=="R"&&r[1]==c[1]).unwrap();assert_eq!(p.random.next_long(),r[2].parse::<i64>().unwrap(),"{r:?}");}
 assert_eq!((cases,ticks),(30,362));println!("original_splash_particle30_cases_362_observed_init_ticks_and_rng_exact=true");
}
