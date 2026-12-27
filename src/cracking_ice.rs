//! Original 26.4.1 CrackingIceBlock states and event RNG. Shared world mutation,
//! support, rendering and actual gameplay integration are separate; no full parity claim.
use crate::{source_catalog::{BLOCK_BASE,ITEM_BASE},world::NativeId,weather::LegacyWeatherRng};
pub const FROSTED:NativeId=BLOCK_BASE+17647;
pub const BRITTLE:NativeId=BLOCK_BASE+17651;
pub const END:NativeId=BRITTLE+3;
pub const BRITTLE_ITEM:NativeId=ITEM_BASE+809;
pub fn kind(id:NativeId)->Option<NativeId>{
 if (FROSTED..BRITTLE).contains(&id){Some(FROSTED)}else if (BRITTLE..=END).contains(&id){Some(BRITTLE)}else{None}
}
pub fn is(id:NativeId)->bool{kind(id).is_some()}
pub fn age(id:NativeId)->Option<u8>{kind(id).map(|k|(id-k)as u8)}
pub fn state_id(st:&crate::palette::State)->Option<NativeId>{
 let k=match st.name.as_str(){"minecraft:frosted_ice"=>FROSTED,"minecraft:brittle_ice"=>BRITTLE,_=>return None};
 if st.properties.len()!=1{return None}
 let a=st.properties.get("age")?.parse::<u32>().ok()?;
 (a<=3).then_some(k+a)
}
/// Actual FrostedIceBlock.onPlace uses Level.random on every accepted source
/// onPlace call; advancing an age with flags2 has an original observed onPlace.
pub fn frost_place_delay(rng:&mut LegacyWeatherRng)->u64 {60+rng.bounded(61)as u64}
/// Actual explicit FrostedIceBlock retry tick (draw even if pending dedup).
pub fn frost_tick_delay(rng:&mut LegacyWeatherRng)->u64 {20+rng.bounded(21)as u64}
/// Source decision order: unconditional first RNG draw before neighbors and raw light.
pub fn frost_should_crack(a:u8,neighbors:usize,brightness:u8,damp:u8,rng:&mut LegacyWeatherRng)->bool{
 assert!(a<=3&&neighbors<=6&&brightness<=15&&damp<=15);
 let trial=rng.bounded(3)==0;
 (trial||neighbors<4)&&(brightness as i32>11-a as i32-damp as i32)
}
pub fn frost_neighbor_should_melt(changed_kind:NativeId,same_neighbors:usize)->bool{
 changed_kind==FROSTED&&same_neighbors<2
}
pub const BRITTLE_STEP_DELAY:u64=24;

// Original Direction.values order, distinct from NeighborUpdater.UPDATE_ORDER.
pub const MELT_DIRECTIONS:[crate::world::Pos;6]=[(0,-1,0),(0,1,0),(0,0,-1),(0,0,1),(-1,0,0),(1,0,0)];
pub fn on_place(w:&mut crate::world::World,p:crate::world::Pos,b:NativeId){if kind(b)==Some(FROSTED){let delay=frost_place_delay(&mut w.weather_rng);w.leaf_queue.schedule_kind(p,FROSTED,delay);}}


#[cfg(test)]
#[test]
fn source_cracking_ice_event_random_decisions_when_supplied(){
 use sha2::{Digest,Sha256};
 let Ok(file)=std::env::var("XYO_CRACKING_ICE_LIFECYCLE_FILE")else{return};
 let bytes=std::fs::read(file).unwrap();
 assert_eq!(format!("{:X}",Sha256::digest(&bytes)),"CABE8D1840D63240251ED2FC147216B3D3737F0004C07836FDC635D58E66E6C7");
 let mut c=[0usize;5];
 let cat=crate::source_catalog::installed().unwrap();
 for line in std::str::from_utf8(&bytes).unwrap().lines(){
  let f=line.split('\t').collect::<Vec<_>>();
  let n=|i:usize|f[i].parse::<u32>().unwrap();
  match f[0]{
   "P"=>{let k=if n(1)==0{FROSTED}else{BRITTLE};let id=k+n(2);assert_eq!(id-BLOCK_BASE,n(4));assert_eq!(state_id(cat.source_block(id).unwrap()),Some(id));let mut rng=LegacyWeatherRng::seeded(n(3)as u64);let d=if k==FROSTED{frost_place_delay(&mut rng)as i64}else{-1};assert_eq!(d,f[5].parse::<i64>().unwrap(),"{line}");assert_eq!(rng.next_long(),f[6].parse::<i64>().unwrap(),"{line}");c[0]+=1;}
   "F"=>{let a=n(6)as u8;let mut rng=LegacyWeatherRng::seeded(n(7)as u64);let yes=frost_should_crack(a,n(5)as usize,n(4)as u8,n(8)as u8,&mut rng);
     let(id,delay)=if yes&&a==3{c[3]+=1;(89,-1)}else if yes{let initial=frost_place_delay(&mut rng);let _explicit=frost_tick_delay(&mut rng);c[1]+=1;(FROSTED-BLOCK_BASE+a as u32+1,initial as i64)}else{c[2]+=1;(FROSTED-BLOCK_BASE+a as u32,frost_tick_delay(&mut rng)as i64)};
     assert_eq!((id,delay),(n(9),f[10].parse::<i64>().unwrap()),"{line}");assert_eq!(rng.next_long(),f[11].parse::<i64>().unwrap(),"{line}");}
   "V"=>{assert!(is(BLOCK_BASE+n(1)));c[4]+=1;}
   "N"|"S"|"A"=>{} // Actual world/neighbor/tick lifecycle is a distinct test.
   _=>panic!("Unexpected source lifecycle row {line}"),
  }
 }
 assert_eq!(c,[24,33,27,12,112]);
 assert_eq!(cat.source_item(BRITTLE_ITEM),Some("minecraft:brittle_ice"));
 assert_eq!(cat.source_item_id("minecraft:frosted_ice"),None);
 println!("source_cracking_ice_original_state_and_rng_pure_decisions={} placements24 progresses33 retries27 terminal12; actual_world_lifecycle_separate=true",c.iter().sum::<usize>());
}

// Source slight melt is one age write or terminal replacement. Frosted level
// scope is the implemented Normal Overworld; no evaporation-dimension claim.
fn slight(w:&mut crate::world::World,p:crate::world::Pos,b:NativeId)->bool{
 let k=kind(b).expect("Original cracking ice state");
 if age(b).unwrap()<3 {assert!(w.set_cracking_ice_age_state(p,b+1));false}
 else {assert!(w.set(p,if k==FROSTED{crate::world::WATER_START}else{crate::world::AIR}));true}
}
fn propagate(w:&mut crate::world::World,p:crate::world::Pos,k:NativeId){
 for (x,y,z) in MELT_DIRECTIONS{
  let q=(p.0+x,p.1+y,p.2+z);let b=w.get(q.0,q.1,q.2);
  if kind(b)!=Some(k){continue}
  if !slight(w,q,b){
   let delay=if k==FROSTED{frost_tick_delay(&mut w.weather_rng)}else{BRITTLE_STEP_DELAY};
   w.leaf_queue.schedule_kind(q,k,delay);
  }
 }
}
pub fn scheduled_frost(w:&mut crate::world::World,p:crate::world::Pos,raw_brightness:u8){
 let b=w.get(p.0,p.1,p.2);if kind(b)!=Some(FROSTED){return}
 let a=age(b).unwrap();
 let neighbors=MELT_DIRECTIONS.iter().filter(|&&(x,y,z)|kind(w.get(p.0+x,p.1+y,p.2+z))==Some(FROSTED)).count();
 // All eight source states actual lightDampening=1, source max raw
 // brightness provided by native source world lighting at the scheduled cell.
 if frost_should_crack(a,neighbors,raw_brightness,1,&mut w.weather_rng){
  if slight(w,p,b){propagate(w,p,FROSTED);return}
 }
 let delay=frost_tick_delay(&mut w.weather_rng);
 w.leaf_queue.schedule_kind(p,FROSTED,delay);
}
/// Source stepOn's pending block-tick gate; eligibility is checked by the
/// caller's actual player movement, not guessed from all entity types.
pub fn brittle_step(w:&mut crate::world::World,p:crate::world::Pos)->bool{
 let b=w.get(p.0,p.1,p.2);
 if kind(b)!=Some(BRITTLE)||w.leaf_queue.contains_kind_at(p,BRITTLE){return false}
 if slight(w,p,b){propagate(w,p,BRITTLE)}
 // Source always schedules this, including after terminal target AIR.
 w.leaf_queue.schedule_kind(p,BRITTLE,BRITTLE_STEP_DELAY);true
}
#[cfg(test)]
pub(crate) fn source_raw_id(b:NativeId)->u32{
 crate::source_catalog::installed().unwrap().source_block_id(crate::palette::game_state(b)).unwrap()-BLOCK_BASE
}
#[cfg(test)]
pub(crate) fn source_pending_delay(w:&crate::world::World,p:crate::world::Pos,k:NativeId)->i64{
 let prefix=format!("leaf_tick {} {} {} ",p.0,p.1,p.2);
 w.leaf_queue.encode().lines().filter(|l|l.starts_with(&prefix)).find_map(|l|{
 let v=l.split_whitespace().collect::<Vec<_>>();(v.len()==7&&v[6].parse::<u32>().ok()==Some(k)).then(||v[4].parse::<u64>().unwrap()as i64-w.leaf_queue.tick as i64)
 }).unwrap_or(-1)
}
#[cfg(test)]
pub(crate) fn source_fixture_direction(s:&str)->crate::world::Pos{
 MELT_DIRECTIONS[["down","up","north","south","west","east"].iter().position(|&v|v==s).unwrap()]
}
#[cfg(test)]
fn source_fixture_world()->crate::world::World{
 use crate::world::*;
 let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;65]});
 w.load_chunk((0,0));w.load_chunk((1,0));w
}
#[cfg(test)]
fn source_fixture_setup(w:&mut crate::world::World,p:crate::world::Pos,b:NativeId,adjacent:usize){
 assert!(w.set(p,b));let k=kind(b).unwrap();
 for &(x,y,z) in MELT_DIRECTIONS.iter().take(adjacent){assert!(w.set((p.0+x,p.1+y,p.2+z),k));}
 w.leaf_queue=Default::default();
}
#[test]
fn source_cracking_ice_actual_world_lifecycle_when_supplied(){
 use crate::world::*;use sha2::{Digest,Sha256};
 let Ok(file)=std::env::var("XYO_CRACKING_ICE_LIFECYCLE_FILE")else{return};let bytes=std::fs::read(file).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&bytes)),"CABE8D1840D63240251ED2FC147216B3D3737F0004C07836FDC635D58E66E6C7");
 let target=(16,112,8);let mut world=None;let mut c=[0usize;5];let mut reopens=0;
 for line in std::str::from_utf8(&bytes).unwrap().lines(){let f=line.split('\t').collect::<Vec<_>>();let n=|i:usize|f[i].parse::<u32>().unwrap();
  match f[0]{
   "P"=>{let k=if n(1)==0{FROSTED}else{BRITTLE};let mut w=source_fixture_world();w.weather_rng=LegacyWeatherRng::seeded(n(3)as u64);assert!(w.set(target,k+n(2)));assert_eq!(source_raw_id(w.get(target.0,target.1,target.2)),n(4),"{line}");assert_eq!(source_pending_delay(&w,target,k),f[5].parse::<i64>().unwrap(),"{line}");assert_eq!({let mut r=w.weather_rng;r.next_long()},f[6].parse::<i64>().unwrap(),"{line}");
    if k==FROSTED{let save=std::env::temp_dir().join(format!("cracking-ice-source-place-{}-{}.xyo",std::process::id(),c[0]));assert!(!save.exists());let p=w.spawn_survival();let queue=w.leaf_queue.clone();let rng=w.weather_rng;w.save(&save,&p).unwrap();let(mut reopened,_)=World::restore(&save).unwrap();reopened.load_chunk((0,0));reopened.load_chunk((1,0));assert_eq!(reopened.leaf_queue,queue);assert_eq!(reopened.weather_rng,rng);assert_eq!(reopened.get(target.0,target.1,target.2),k+n(2));std::fs::remove_file(save).unwrap();reopens+=1;}
    c[0]+=1;},
   "F"=>{let mut w=source_fixture_world();source_fixture_setup(&mut w,target,FROSTED+n(6),n(5)as usize);w.weather_rng=LegacyWeatherRng::seeded(n(7)as u64);
    scheduled_frost(&mut w,target,n(4)as u8);assert_eq!(source_raw_id(w.get(target.0,target.1,target.2)),n(9),"{line}");assert_eq!(source_pending_delay(&w,target,FROSTED),f[10].parse::<i64>().unwrap(),"{line}");assert_eq!({let mut r=w.weather_rng;r.next_long()},f[11].parse::<i64>().unwrap(),"{line}");world=Some(w);c[1]+=1;},
   "N"=>{let w=world.as_ref().unwrap();let(x,y,z)=source_fixture_direction(f[2]);let p=(target.0+x,target.1+y,target.2+z);assert_eq!(source_raw_id(w.get(p.0,p.1,p.2)),n(3),"{line}");assert_eq!(source_pending_delay(w,p,FROSTED),f[4].parse::<i64>().unwrap(),"{line}");c[2]+=1;},
   "S"=>{let mut w=source_fixture_world();source_fixture_setup(&mut w,target,BRITTLE+n(1),n(2)as usize);w.weather_rng=LegacyWeatherRng::seeded(2641);
    for tick in 0..=n(3){let _=brittle_step(&mut w,target);if tick<n(3){w.advance_leaf_tick();}}
    assert_eq!(source_raw_id(w.get(target.0,target.1,target.2)),n(4),"{line}");assert_eq!(source_pending_delay(&w,target,BRITTLE),f[5].parse::<i64>().unwrap(),"{line}");assert_eq!({let mut r=w.weather_rng;r.next_long()},f[6].parse::<i64>().unwrap(),"{line}");
    if n(3)==0{let save=std::env::temp_dir().join(format!("cracking-ice-source-step-{}-{}.xyo",std::process::id(),c[3]));assert!(!save.exists());let p=w.spawn_survival();let queue=w.leaf_queue.clone();let rng=w.weather_rng;let state=w.get(target.0,target.1,target.2);w.save(&save,&p).unwrap();let(mut reopened,_)=World::restore(&save).unwrap();reopened.load_chunk((0,0));reopened.load_chunk((1,0));assert_eq!(reopened.leaf_queue,queue);assert_eq!(reopened.weather_rng,rng);assert_eq!(reopened.get(target.0,target.1,target.2),state);std::fs::remove_file(save).unwrap();reopens+=1;}
    world=Some(w);c[3]+=1;},
   "A"=>{let w=world.as_ref().unwrap();let(x,y,z)=source_fixture_direction(f[4]);let p=(target.0+x,target.1+y,target.2+z);assert_eq!(source_raw_id(w.get(p.0,p.1,p.2)),n(5),"{line}");assert_eq!(source_pending_delay(w,p,BRITTLE),f[6].parse::<i64>().unwrap(),"{line}");c[4]+=1;},
   "V"=>{} // source actual render/cull separate
   _=>panic!("{line}"),
  }
 }
 assert_eq!(c,[24,72,432,60,360]);assert_eq!(reopens,24);
 println!("source_cracking_ice_actual_native_placement24_frost72_neighbor432_brittle60_neighbor360_pending24_save_reopen_state_rng_exact=true");
}
/// Original grounded player step dispatch uses the legacy block below the
/// actual feet, not every block overlapped by the player's collision box.
/// Source current scope: local Normal Survival player, no multiplayer spawn
/// protection or mob behavior claim. Sneaking is not a brittle-step exemption.
pub fn legacy_foot_position(p:&crate::world::Player)->crate::world::Pos{
 let at=p.physical_position();
 (at[0].floor()as i32,(at[1]-0.2f32 as f64).floor()as i32,at[2].floor()as i32)
}
pub fn player_step(w:&mut crate::world::World,p:&crate::world::Player)->bool{
 if !p.grounded||p.health<=0.{return false}
 let foot=legacy_foot_position(p);brittle_step(w,foot)
}

#[test]
fn source_cracking_ice_actual_queue_motion_when_supplied(){
 use crate::world::*;use crate::collision::{self,Bounds};use sha2::{Digest,Sha256};
 let Ok(file)=std::env::var("XYO_CRACKING_ICE_QUEUE_MOTION_FILE")else{return};
 let bytes=std::fs::read(file).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&bytes)),"E23DE5EB56F988A783280BC0858BC1A1CFDDD2FA97CFA1B9242691D6AAEB22E5");
 let target=(16,112,8);let water_delay=|w:&World|w.water_queue.pending.iter().find_map(|(&(due,_),&at)|(at==target).then_some(due as i64-w.water_tick as i64)).unwrap_or(-1);
 let mut world=None;let mut current_tick=0u32;let mut c=[0usize;4];
 for line in std::str::from_utf8(&bytes).unwrap().lines(){let f=line.split('\t').collect::<Vec<_>>();let n=|i:usize|f[i].parse::<u32>().unwrap();
 match f[0]{
  "C"=>{let scene=n(1);let mut w=source_fixture_world();w.begin_water_clock();w.weather_rng=LegacyWeatherRng::seeded(2641);
   match scene{0=>assert!(w.set(target,FROSTED+2)),1|2=>{assert!(w.set(target,BRITTLE+if scene==1{1}else{3}));assert!(brittle_step(&mut w,target));},3=>{assert!(w.set(target,WATER_START));assert!(w.set((target.0-1,target.1,target.2),BLUE_ICE));},_=>unreachable!()}
   assert_eq!(source_raw_id(w.get(target.0,target.1,target.2)),n(3),"{line}");
   assert_eq!(usize::from(w.leaf_queue.has_kind(FROSTED))+usize::from(w.leaf_queue.has_kind(BRITTLE)),n(4)as usize);
   assert_eq!(w.water_queue.pending.len(),n(5)as usize);
   let save=std::env::temp_dir().join(format!("cracking-ice-source-nbt-relative-{}-{scene}.xyo",std::process::id()));assert!(!save.exists());let p=w.spawn_survival();let queue=w.leaf_queue.clone();let water=(w.water_queue.pending.clone(),w.water_queue.sequence);let rng=w.weather_rng;
   w.save(&save,&p).unwrap();let(mut reopened,_)=World::restore(&save).unwrap();reopened.load_chunk((0,0));reopened.load_chunk((1,0));assert_eq!(reopened.leaf_queue,queue);assert_eq!((&reopened.water_queue.pending,reopened.water_queue.sequence),(&water.0,water.1));assert_eq!(reopened.weather_rng,rng);assert_eq!(source_raw_id(reopened.get(target.0,target.1,target.2)),n(3));std::fs::remove_file(save).unwrap();
   world=Some(reopened);current_tick=0;c[0]+=1;},
  "Q"=>{let w=world.as_ref().unwrap();let delay=match f[3]{"minecraft:frosted_ice"=>source_pending_delay(w,target,FROSTED),"minecraft:brittle_ice"=>source_pending_delay(w,target,BRITTLE),"minecraft:water"=>water_delay(w),_=>panic!("{line}")};assert_eq!(delay,f[4].parse::<i64>().unwrap());assert_eq!(f[5],"NORMAL");c[1]+=1;},
  "T"=>{let w=world.as_mut().unwrap();while current_tick<n(2){w.advance_leaf_tick();w.advance_water_tick();current_tick+=1;}
   assert_eq!(source_raw_id(w.get(target.0,target.1,target.2)),n(3),"{line}");
   assert_eq!(w.leaf_queue.contains_kind_at(target,FROSTED),f[4]=="true","{line}");assert_eq!(w.leaf_queue.contains_kind_at(target,BRITTLE),f[5]=="true","{line}");assert_eq!(water_delay(w)>=0,f[6]=="true","{line}");assert_eq!({let mut r=w.weather_rng;r.next_long()},f[7].parse::<i64>().unwrap(),"{line}");c[2]+=1;},
  "M"=>{let mut w=source_fixture_world();assert!(w.set(target,BRITTLE+n(1)));assert!(w.set((target.0+1,target.1,target.2),STONE));w.leaf_queue=Default::default();w.weather_rng=LegacyWeatherRng::seeded(2641);
   let mut p=w.spawn_survival();let from=[f[3].parse::<f64>().unwrap(),f[4].parse::<f64>().unwrap(),8.5];p.motion_position=Some(from);p.x=from[0]as f32;p.y=from[1]as f32;p.z=from[2]as f32;p.grounded=false;p.pose=crate::world::PlayerPose::Standing;
   // Actual source controlled ServerPlayer.move(0,-.08,0); shift in control4
   // is intentionally not a different source pose in that original fixture.
   let d=collision::resolve(&w,Bounds::player_pose(from[0],from[1],from[2],p.pose),[0.,-0.08,0.],false,0.6);
   let at=std::array::from_fn(|i|from[i]+d[i]);p.motion_position=Some(at);p.x=at[0]as f32;p.y=at[1]as f32;p.z=at[2]as f32;p.grounded=d[1]!=-0.08;
   assert!((at[0]-f[5].parse::<f64>().unwrap()).abs()<1e-9,"{line}");assert!((at[1]-f[6].parse::<f64>().unwrap()).abs()<1e-9,"{line}");assert_eq!(p.grounded,f[7]=="true","{line}");
   let foot=legacy_foot_position(&p);assert_eq!(format!("BlockPos{{x={}, y={}, z={}}}",foot.0,foot.1,foot.2),f[8],"{line}");let _=player_step(&mut w,&p);
   assert_eq!(source_raw_id(w.get(target.0,target.1,target.2)),n(9),"{line}");assert_eq!(w.leaf_queue.contains_kind_at(target,BRITTLE),f[10]=="true","{line}");assert_eq!({let mut r=w.weather_rng;r.next_long()},f[11].parse::<i64>().unwrap(),"{line}");c[3]+=1;},
  _=>panic!("{line}")
 }}
 assert_eq!(c,[4,4,24,24]);println!("source_cracking_ice_original_chunk_NBT4_actual_native_save_restore_due_stale_ticks24_player_motion_effects24_legacy_foot_sneak_edge_exact=true");
}
pub fn verify_loot(r:&mut crate::assets::Reference)->bool{r.base_json("data/minecraft/loot_table/blocks/frosted_ice.json").ok()==Some(serde_json::json!({"type":"minecraft:block","random_sequence":"minecraft:blocks/frosted_ice"}))&&r.base_json("data/minecraft/loot_table/blocks/brittle_ice.json").ok()==Some(serde_json::json!({"type":"minecraft:block","pools":[{"condition":"minecraft:tool/can_silk_touch","entries":[{"type":"minecraft:item","name":"minecraft:brittle_ice"}],"rolls":1}],"random_sequence":"minecraft:blocks/brittle_ice"}))}

#[test]
fn source_cracking_ice_mining_when_supplied(){
 use crate::world::*;use sha2::{Digest,Sha256};
 let Ok(file)=std::env::var("XYO_CRACKING_ICE_MINING_FILE") else{return};let bytes=std::fs::read(file).unwrap();assert_eq!(format!("{:x}",Sha256::digest(&bytes)),"79f11b11379ce044434b3ca86a2eb13d6bb2f8fb78a69d1d529f916db01aa130");
 let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let mut r=crate::assets::Reference::open(&jar,None,&[]).unwrap();assert!(verify_loot(&mut r));let loot=crate::mining::Loot::load(&mut r);let mut n=0;let mut silk_deferred=0;
 for l in std::str::from_utf8(&bytes).unwrap().lines(){let f=l.split('\t').collect::<Vec<_>>();if f[0]!="D"{continue}let t=f[4].parse::<usize>().unwrap();if t==6{silk_deferred+=1;continue}let item=[AIR,WOODEN_PICKAXE,STONE_PICKAXE,IRON_PICKAXE,crate::lichen::SHEARS,WOODEN_SHOVEL][t];let b=(if f[1]=="0"{FROSTED}else{BRITTLE})+f[2].parse::<u32>().unwrap();let source=crate::palette::game_state(b);let progress=if t==0{crate::mining::progress(&source.name,true,false)}else{crate::tool::progress_for(item,&source.name,true,false)}.unwrap();assert!((progress-f[6].parse::<f32>().unwrap()).abs()<1e-7,"{l} progress");assert_eq!(f[5],"true");assert_eq!(f[10],"{}");
 let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;65]});w.load_chunk((0,0));if f[3]=="0"{w.set((8,110,8),STONE);}w.set((8,111,8),b);let mut p=w.spawn();p.x=8.5;p.y=109.88;p.z=12.;p.yaw=0.;p.pitch=0.;p.motion_position=None;p.motion_velocity=None;p.grounded=true;p.eye_water=false;p.selected=0;assert_eq!(w.hit(p.eye(),p.direction(),4.5).map(|h|h.block),Some((8,111,8)));
 p.set_inventory_stack(27,ItemStack::new(item,1));let mut mine=crate::mining::Controller::default();let mut broke=false;for _ in 0..100{if mine.tick(&mut w,&mut p,true,&loot){broke=true;break}}assert!(broke,"{l} actual break");assert_eq!(w.get(8,111,8),if f[8]=="89"{WATER_START}else{assert_eq!(f[8],"0");AIR},"{l} actual result");assert_eq!(p.inventory_stack(27).damage,f[9].parse::<u16>().unwrap());assert!(w.drops.is_empty(),"{l} no ordinary drop");n+=1;
 }assert_eq!((n,silk_deferred),(96,16));println!("original_cracking_ice_normal_mining96 progress_result_actual_wear_no_drop_exact=true Silk_touch16_deferred_no_enchantment_runtime_claim=true source_server_delayed_ticks_distinct_from_client_controller=true");
}

/// Original ordinary BlockItem placement checks the actual replacement and
/// collision context before any world write. Frosted ice has no source item.
pub fn place_brittle(w:&mut crate::world::World,p:&crate::world::Player,clicked:crate::world::Pos,face:crate::world::Pos)->bool{
 let replacing=crate::ice_placement::replaceable(w,clicked,BRITTLE_ITEM,face,true);
 let q=if replacing{clicked}else{(clicked.0+face.0,clicked.1+face.1,clicked.2+face.2)};
 if !replacing&&!crate::ice_placement::replaceable(w,q,BRITTLE_ITEM,face,false){return false}
 if !crate::collision::full_block_placement_unobstructed(p.physical_position(),p.pose,q){return false}
 w.set(q,BRITTLE)
}

/// Same actual survival right-click path after the normal hit test; explicit
/// BlockPlaceContext probes can call this without inventing a different ray.
pub fn place_brittle_survival(w:&mut crate::world::World,p:&mut crate::world::Player,clicked:crate::world::Pos,face:crate::world::Pos)->bool{
 let stack=p.inventory_stack(27+p.selected);if stack.id!=BRITTLE_ITEM||stack.count==0{return false}
 if !place_brittle(w,p,clicked,face){return false}
 p.set_inventory_stack(27+p.selected,crate::world::ItemStack::new(BRITTLE_ITEM,crate::mining::consume_placement(stack.count,true)));true
}
#[test]
fn source_cracking_ice_placement_when_supplied(){
 use crate::world::*;use sha2::{Digest,Sha256};let Ok(file)=std::env::var("XYO_BRITTLE_ICE_PLACEMENT_FILE")else{return};let raw=std::fs::read(file).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"5C51CE335BB035EA25F929D316C5F2521BD635A6EB8126C16DB25DE420A3EA86");
 let target=(16,112,8);let base=(16,111,8);let setup=|mode:usize,control:usize|{
 let mut w=source_fixture_world();w.begin_water_clock();w.weather_rng=LegacyWeatherRng::seeded(2641);assert!(w.set(base,STONE));let b=[AIR,WATER_START,WATER_START+1,SNOW_START,crate::ice_block::BLOCK,FROSTED+2,BRITTLE+2,BLUE_ICE][mode];if b!=AIR{assert!(w.set(target,b));}w.weather_rng=LegacyWeatherRng::seeded(2641);
 let mut p=w.spawn_survival();p.x=16.5;p.y=112.+if control==0{0.35}else{1.1};p.z=8.5;p.motion_position=None;p.motion_velocity=None;p.pose=PlayerPose::Standing;p.pitch=-89.;p.yaw=0.;p.selected=0;p.set_inventory_stack(27,ItemStack::new(BRITTLE_ITEM,2));(w,p)
 };
 let delays=|w:&World|{let fluid=w.water_queue.pending.iter().find_map(|(&(due,_),&at)|(at==target).then_some(due as i64-w.water_tick as i64)).unwrap_or(-1);[source_pending_delay(w,target,FROSTED),source_pending_delay(w,target,BRITTLE),fluid,fluid]};
 let mut n=0;let mut rays=0;
 for l in std::str::from_utf8(&raw).unwrap().lines(){let f=l.split('\t').collect::<Vec<_>>();assert_eq!(f[0],"P");let mode=f[1].parse::<usize>().unwrap();let control=f[2].parse::<usize>().unwrap();let (mut w,mut p)=setup(mode,control);assert_eq!(source_raw_id(w.get(16,112,8)),f[3].parse::<u32>().unwrap());assert_eq!(crate::ice_placement::source_replaceable(&w,target)==Some(true)||mode==3,f[4]=="true","{l} replaceability");
 assert_eq!(crate::collision::full_block_placement_unobstructed(p.physical_position(),p.pose,target),f[5]=="true","{l} collision");assert_eq!(delays(&w),std::array::from_fn(|i|f[9+i].parse::<i64>().unwrap()),"{l} initial queues");assert_eq!({let mut rng=w.weather_rng;rng.next_long()},f[17].parse::<i64>().unwrap());
 let ok=place_brittle_survival(&mut w,&mut p,base,(0,1,0));assert_eq!(ok,f[6].starts_with("Success"),"{l} actual context");assert_eq!(p.inventory_stack(27).count,f[7].parse::<u8>().unwrap());assert_eq!(source_raw_id(w.get(16,112,8)),f[8].parse::<u32>().unwrap());assert_eq!(delays(&w),std::array::from_fn(|i|f[13+i].parse::<i64>().unwrap()),"{l} after queues");assert_eq!({let mut rng=w.weather_rng;rng.next_long()},f[18].parse::<i64>().unwrap());n+=1;
 // Original source fixed placement context uses hidden support behind a
 // nonreplaceable collider for modes4..7. Don't fake equivalent visible ray.
 if mode<4{let(mut w,mut p)=setup(mode,control);let hit=w.hit(p.eye(),p.direction(),5.).unwrap();assert!(hit.block==base||hit.block==target,"{l} genuine click {hit:?}");assert_eq!(w.interact_item(&mut p,true),ok,"{l} genuine right-click");assert_eq!(p.inventory_stack(27).count,f[7].parse::<u8>().unwrap());assert_eq!(source_raw_id(w.get(16,112,8)),f[8].parse::<u32>().unwrap());assert_eq!(delays(&w),std::array::from_fn(|i|f[13+i].parse::<i64>().unwrap()));rays+=1;}
 }assert_eq!((n,rays),(16,8));println!("source_brittle_ice_placement16_actual_contexts8_real_rightclicks_source_collision_replaceability_water_pending_retained_frost_old_queue_rng_and_count_exact=true");
}
