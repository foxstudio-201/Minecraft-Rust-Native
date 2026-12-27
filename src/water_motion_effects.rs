//! Source Entity water entry sensing and movement-emission state.
//! The transient tracker starts fresh after entity construction / NBT load.
//! This module does not mutate world fluid or motion; presentation consumes events.
use crate::{travel::Immersion,weather::LegacyWeatherRng,wet_effects::BubbleSpawn};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WaterActor { Player, Item }
impl WaterActor {
    pub fn width(self)->f32 {match self{Self::Player=>0.6,Self::Item=>0.25}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum MotionSound { PlayerSplash,PlayerSplashHigh,GenericSplash,PlayerSwim,WetStoneStep,ItemBurn,ItemExtinguish }
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct MotionCue {pub sound:MotionSound,pub position:[f64;3],pub volume:f32,pub pitch:f32}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum EntryParticleKind { Bubble,Splash }
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct EntryParticle {pub kind:EntryParticleKind,pub spawn:BubbleSpawn}
#[derive(Clone,Debug,PartialEq)]
pub struct EntryEvent {pub cue:MotionCue,pub particles:Vec<EntryParticle>}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct EntryTracker {pub first_tick:bool,pub was_water:bool,pub stroke:StrokeState}
impl Default for EntryTracker {fn default()->Self{Self{first_tick:true,was_water:false,stroke:StrokeState::default()}}}
impl EntryTracker {
    pub fn update(&mut self,actor:WaterActor,position:[f64;3],velocity:[f64;3],wet:Immersion,random:&mut LegacyWeatherRng)->Option<EntryEvent>{
        let in_water=wet.water_height>0.;let entered=in_water&&!self.was_water;self.was_water=in_water;
        if self.first_tick||!entered{return None}
        let surface=wet.water_surface.expect("Original qualifying water tracker must have fluid surface");
        Some(entry(actor,position,velocity,surface,random))
    }
    pub fn finish_first_tick(&mut self){self.first_tick=false;}
}
fn motion_volume(velocity:[f64;3],scale:f32)->f32 {
    let [x,y,z]=velocity;let norm=(x*x*(0.2f32 as f64)+y*y+z*z*(0.2f32 as f64)).sqrt() as f32;
    (norm*scale).min(1.)
}
fn pitch(random:&mut LegacyWeatherRng)->f32{1f32+(random.next_float()-random.next_float())*0.4f32}
pub fn entry(actor:WaterActor,position:[f64;3],velocity:[f64;3],surface:f32,random:&mut LegacyWeatherRng)->EntryEvent{
    let volume=motion_volume(velocity,0.2);
    let sound=match(actor,volume<0.25){(WaterActor::Player,true)=>MotionSound::PlayerSplash,(WaterActor::Player,false)=>MotionSound::PlayerSplashHigh,(WaterActor::Item,_)=>MotionSound::GenericSplash};
    let cue=MotionCue{sound,position,volume,pitch:pitch(random)};
    let width=actor.width();let mut particles=Vec::new();let n=(1f32+width*20f32).ceil() as usize;
    for _ in 0..n {
        let x=position[0]+(random.next_double()*2.-1.)*(width as f64);
        let z=position[2]+(random.next_double()*2.-1.)*(width as f64);
        let vy=velocity[1]-random.next_double()*(0.2f32 as f64);
        particles.push(EntryParticle{kind:EntryParticleKind::Bubble,spawn:BubbleSpawn{pos:[x,surface as f64,z],velocity:[velocity[0],vy,velocity[2]]}});
    }
    for _ in 0..n {
        let x=position[0]+(random.next_double()*2.-1.)*(width as f64);
        let z=position[2]+(random.next_double()*2.-1.)*(width as f64);
        particles.push(EntryParticle{kind:EntryParticleKind::Splash,spawn:BubbleSpawn{pos:[x,surface as f64,z],velocity}});
    }
    EntryEvent{cue,particles}
}
pub fn swim_cue(position:[f64;3],velocity:[f64;3],random:&mut LegacyWeatherRng)->MotionCue {
    MotionCue{sound:MotionSound::PlayerSwim,position,volume:motion_volume(velocity,0.35),pitch:pitch(random)}
}
#[test]
fn original_water_entry_when_supplied(){
    use sha2::{Digest,Sha256};use crate::world::*;
    let Ok(path)=std::env::var("XYO_SOURCE_WATER_ENTRY")else{return};let bytes=std::fs::read(path).unwrap();
    assert_eq!(format!("{:X}",Sha256::digest(&bytes)),"EAEE18D56A3A91AB866A44C6F2202989E8C54B8BAAEA451844426AF99494DDE4");
    let rows=std::str::from_utf8(&bytes).unwrap().lines().map(|l|l.split('\t').collect::<Vec<_>>()).collect::<Vec<_>>();
    let vec=|r:&[&str],i:usize|std::array::from_fn::<f64,3,_>(|j|r[i+j].parse().unwrap());
    let close=|a:[f64;3],b:[f64;3],r:&[&str]|{for i in 0..3{assert!((a[i]-b[i]).abs()<2e-12,"{r:?}: {a:?} != {b:?}")}};
    let(mut cases,mut ticks,mut particles,mut cues,mut events)=(0,0,0,0,0);
    for c in rows.iter().filter(|r|r[0]=="C"){
        let id=c[1];let actor=if c[2]=="0"{WaterActor::Player}else{WaterActor::Item};let scene=c[3].parse::<usize>().unwrap();let velocity=vec(c,8);assert_eq!(actor.width(),c[7].parse::<f32>().unwrap());
        let mut world=World::new_flat(0,FlatSpec{min:-64,height:384,layers:vec![AIR]});
        for x in 5..=11{for z in 5..=11{world.edits.insert((x,159,z),STONE);if(7..=9).contains(&x)&&(7..=9).contains(&z){world.edits.insert((x,160,z),match scene{0|1=>WATER_START,2=>WATER_START+7,3=>SLAB_WET_BOTTOM,4=>LAVA_START,_=>unreachable!()});if scene==1{world.edits.insert((x,161,z),WATER_START);}}}}
        let mut rng=LegacyWeatherRng::seeded(c[6].parse().unwrap());let mut tracker=EntryTracker::default();
        for t in rows.iter().filter(|r|r[0]=="T"&&r[1]==id){
            let pos=vec(t,5);let wet=if actor==WaterActor::Player{crate::travel::immersion_pose(&world,pos,velocity,PlayerPose::Standing)}else{let mut body=crate::drops::spawn_block((8,160,8),ItemStack::new(APPLE,1),0,2641).body;body.pos=pos;body.velocity=velocity;body.immersion(&world)};
            assert_eq!((wet.water||wet.lava,wet.water,wet.lava),(t[8]=="true",t[9]=="true",t[10]=="true"),"{t:?}");
            let cell=wet.water_cell.map_or("-".to_owned(),|(x,y,z)|format!("{x},{y},{z}"));assert_eq!(cell,t[11],"{t:?}");assert_eq!(tracker.first_tick,t[3]=="true");
            close(std::array::from_fn(|i|velocity[i]+wet.impulse[i]),vec(t,12),t);
            let event=tracker.update(actor,pos,velocity,wet,&mut rng);tracker.finish_first_tick();
            let s=rows.iter().find(|r|r[0]=="S"&&r[1]==id&&r[2]==t[2]);let g=rows.iter().find(|r|r[0]=="G"&&r[1]==id&&r[2]==t[2]);
            let p=rows.iter().filter(|r|r[0]=="P"&&r[1]==id&&r[2]==t[2]).collect::<Vec<_>>();
            match(event,s,g){(Some(a),Some(s),Some(g))=>{
                assert_eq!(s[3],match a.cue.sound{MotionSound::PlayerSplash=>"minecraft:entity.player.splash",MotionSound::PlayerSplashHigh=>"minecraft:entity.player.splash.high_speed",MotionSound::GenericSplash=>"minecraft:entity.generic.splash",_=>panic!()});
                assert_eq!((a.cue.volume,a.cue.pitch),(s[4].parse().unwrap(),s[5].parse().unwrap()),"{s:?}");assert_eq!(g[3],"minecraft:splash");close(a.cue.position,vec(g,4),g);
                assert_eq!(a.particles.len(),p.len());for(e,r)in a.particles.iter().zip(p){assert_eq!(r[4],if e.kind==EntryParticleKind::Bubble{"minecraft:bubble"}else{"minecraft:splash"});close(e.spawn.pos,vec(r,5),r);close(e.spawn.velocity,vec(r,8),r);particles+=1;}cues+=1;events+=1;
            },(None,None,None)=>{assert!(p.is_empty());},_=>panic!("source entry mismatch {t:?}")}
            ticks+=1;
        }
        let r=rows.iter().find(|r|r[0]=="R"&&r[1]==id).unwrap();assert_eq!(rng.next_long(),r[2].parse::<i64>().unwrap(),"{r:?}");cases+=1;
    }
    assert_eq!((cases,ticks,particles,cues,events),(100,600,2280,120,120));
    println!("original_water_entry100_cases_600_updates_2280_particles_120_sound_and_game_events_rng_exact=true");
}
/// Source movement emission counters, not a timer. Dry qualifying steps still
/// advance next_step even if ordinary non-water sound rendering is unimplemented.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct StrokeState {pub move_dist:f32,pub fly_dist:f32,pub next_step:f32}
impl Default for StrokeState{fn default()->Self{Self{move_dist:0.,fly_dist:0.,next_step:1.}}}
#[derive(Clone,Copy,Debug,Default)]
pub struct StrokeOutcome {pub water:Option<MotionCue>,pub wet_stone:Option<MotionCue>,pub swim_event:bool,pub normal_step:bool}
impl StrokeState{
 pub fn observe(&mut self,position:[f64;3],displacement:[f64;3],movement_velocity:[f64;3],emits:bool,on_air:bool,climbable:bool,step_eligible:bool,water:bool,stone:bool,random:&mut LegacyWeatherRng)->StrokeOutcome{
  let mut out=StrokeOutcome::default();if !emits{return out}
  let [x,y,z]=displacement;let full=(x*x+y*y+z*z).sqrt();let horizontal=(x*x+z*z).sqrt();
  self.move_dist+=(if climbable{full}else{horizontal}*(0.6f32 as f64))as f32;self.fly_dist+=(full*(0.6f32 as f64))as f32;
  if self.move_dist<=self.next_step||on_air{return out}
  if step_eligible||water{self.next_step=(self.move_dist as i32+1)as f32;}
  if step_eligible{out.normal_step=true;if water{out.water=Some(swim_cue(position,movement_velocity,random));if stone{out.wet_stone=Some(MotionCue{sound:MotionSound::WetStoneStep,position,volume:0.05,pitch:0.8});}}}
  else if water{out.water=Some(swim_cue(position,movement_velocity,random));out.swim_event=true;}
  out
 }
}
#[test]
fn original_water_stroke_when_supplied(){
    use sha2::{Digest,Sha256};let Ok(path)=std::env::var("XYO_SOURCE_WATER_STROKE")else{return};let bytes=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&bytes)),"369E8263E56655CFF5DAECDCBF2DB3C6B9D094EF311073E6D132AB333150426D");
    let rows=std::str::from_utf8(&bytes).unwrap().lines().map(|l|l.split('\t').collect::<Vec<_>>()).collect::<Vec<_>>();let mut counts=[0usize;4];
    for c in rows.iter().filter(|r|r[0]=="C"){
      let id=c[1];let mut st=StrokeState::default();let mut rng=LegacyWeatherRng::seeded(2641);assert_eq!((st.move_dist,st.next_step),(c[5].parse().unwrap(),c[6].parse().unwrap()));
      for t in rows.iter().filter(|r|r[0]=="T"&&r[1]==id){
        assert_eq!((st.move_dist,st.next_step),(t[17].parse().unwrap(),t[19].parse().unwrap()),"{t:?}");
        let actual: [f64;3]=std::array::from_fn(|i|t[6+i].parse().unwrap());let mut vel:[f64;3]=std::array::from_fn(|i|t[3+i].parse().unwrap());if t[11]=="true"&&actual[1]==0.{vel[1]=0.;}
        let water=t[9]=="true";let stone=t[14]=="minecraft:stone";let result=st.observe([0.;3],actual,vel,t[12]=="ALL",t[14]=="minecraft:air",false,t[10]=="false"&&t[11]=="true",water,stone,&mut rng);
        assert_eq!((st.move_dist,st.next_step,st.fly_dist),(t[18].parse().unwrap(),t[20].parse().unwrap(),t[21].parse().unwrap()),"{t:?}");
        let source=rows.iter().filter(|r|r[0]=="S"&&r[1]==id&&r[2]==t[2]).collect::<Vec<_>>();let swim=source.iter().find(|r|r[3]=="minecraft:entity.player.swim");match(result.water,swim){(Some(a),Some(s))=>{assert_eq!((a.volume,a.pitch),(s[4].parse().unwrap(),s[5].parse().unwrap()),"{s:?}");counts[2]+=1},(None,None)=>{},_=>panic!("water stroke {t:?}")};
        let wet_stone=source.iter().find(|r|r[3]=="minecraft:block.stone.step"&&water);match(result.wet_stone,wet_stone){(Some(a),Some(s))=>{assert_eq!((a.volume,a.pitch),(s[4].parse().unwrap(),s[5].parse().unwrap()));},(None,None)=>{},_=>panic!("wet stone {t:?}")};
        let g=rows.iter().find(|r|r[0]=="G"&&r[1]==id&&r[2]==t[2]);assert_eq!(result.swim_event,g.is_some());if let Some(g)=g{assert_eq!(g[3],"minecraft:swim");counts[3]+=1};assert_eq!(result.normal_step,source.iter().any(|s|s[3]=="minecraft:block.stone.step"));counts[1]+=1;
      }
      let r=rows.iter().find(|r|r[0]=="R"&&r[1]==id).unwrap();assert_eq!(rng.next_long(),r[2].parse::<i64>().unwrap());counts[0]+=1;
    }
    assert_eq!(counts,[14,672,34,17]);println!("original_water_stroke14_cases_672_ticks_34_swim_cues_17_swim_events_and_rng_exact=true");
}
/// Source getOnPos small offset; currently supported ordinary stable block
/// support (including fence overheight), not a new entity support subsystem.
pub fn on_block(w:&crate::world::World,pos:[f64;3],pose:crate::world::PlayerPose,grounded:bool)->crate::world::NativeId{
 let cell=(pos[0].floor()as i32,(pos[1]-1e-5f32 as f64).floor()as i32,pos[2].floor()as i32);let ordinary=w.get(cell.0,cell.1,cell.2);
 if !grounded{return ordinary}
 let b=crate::collision::Bounds::player_pose(pos[0],pos[1],pos[2],pose);let mut support=None::<(f64,crate::world::NativeId)>;
 for x in b.min[0].floor()as i32..=b.max[0].floor()as i32{for y in cell.1-1..=cell.1{for z in b.min[2].floor()as i32..=b.max[2].floor()as i32{
    let block=w.get(x,y,z);for (a,mut c) in w.collision_boxes((x,y,z)).into_iter().flatten(){if crate::wet_fence_stairs::is_fence(block){c[1]=1.5;}if block==crate::world::MUD{c[1]=0.875;}let top=y as f64+c[1]as f64;if (top-pos[1]).abs()>1e-8||b.max[0]<=x as f64+a[0]as f64||b.min[0]>=x as f64+c[0]as f64||b.max[2]<=z as f64+a[2]as f64||b.min[2]>=z as f64+c[2]as f64{continue}let distance=(pos[0]-x as f64-0.5).powi(2)+(pos[1]-y as f64-0.5).powi(2)+(pos[2]-z as f64-0.5).powi(2);if support.is_none_or(|(d,_)|distance<d){support=Some((distance,block));}}
 }}}
 support.map_or(ordinary,|(_,b)|b)
}
