// Private isolated void source model, NOT actual player movement/Save/Runtime.
// Original Entity.checkBelowWorld strict y<minY-64 and LivingEntity.onBelowWorld
// damage amount4 from actual Java 26.4.1. Shared DamageSource/cooldown still separate.
#[derive(Clone,Copy,Debug,Default)]pub struct IsolatedVoidDamage{last_accepted:Option<u64>,pub attempts:u64}
impl IsolatedVoidDamage{
 pub fn below(min_y:i32,y:f64)->bool{y<(min_y as f64-64.)}
 pub fn observe(&mut self,min_y:i32,y:f64,tick:u64,health:&mut f32)->bool{
  if !Self::below(min_y,y){return false}self.attempts+=1;
  if *health>0.&&self.last_accepted.is_none_or(|t|tick.saturating_sub(t)>=10){*health=(*health-4.).max(0.);self.last_accepted=Some(tick);return true}false
 }
}
#[test]fn original_void_threshold_and_isolated_health_trace_when_supplied(){
 use sha2::{Digest,Sha256};let Ok(file)=std::env::var("XYO_VOID_PLAYER_REFERENCE")else{return};let raw=std::fs::read(file).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"DA83274054FFCD5D5B5486C5631CC22B013D7C5A5FFA34321F1AE669192A9A11");let mut direct=0;let mut ticks=0;let mut accepted=0;let mut by_mode=std::collections::BTreeMap::new();for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();match v[0]{"V"=>{let mut state=IsolatedVoidDamage::default();let mut h=20.;let hit=state.observe(v[2].parse().unwrap(),v[3].parse().unwrap(),1,&mut h);assert_eq!(hit,v[4]=="1");assert_eq!(state.attempts,v[4].parse::<u64>().unwrap());assert_eq!(h,v[7].parse::<f32>().unwrap());direct+=1;},"T"=>{let tick=v[2].parse::<u64>().unwrap();let (state,h)=by_mode.entry(v[1]).or_insert_with(||(IsolatedVoidDamage::default(),20f32));if tick>0&&state.observe(-64,v[3].parse().unwrap(),tick,h){accepted+=1;}assert_eq!(*h,v[4].parse::<f32>().unwrap());assert_eq!(state.attempts,v[6].parse::<u64>().unwrap());ticks+=1;},_=>panic!("Unexpected original source row {line}")}}
 assert_eq!((direct,ticks,accepted),(18,183,15));println!("source_void_threshold18_isolated_health_trace183_accepted15_exact=true not_native_motion_or_shared_damage=true");
}
// Source actual cooldown/reopening oracle: only isolated out_of_world equal amount4.
// Actual LivingEntity general damage sources/lastHurt dominance still not modeled.
#[derive(Clone,Copy,Debug,Default,PartialEq)]pub struct IsolatedVoidCooldown{pub hurt:u32,pub cooldown:u32,pub last_hurt:f32,pub attempts:u64}
impl IsolatedVoidCooldown{
 pub fn load_hurt_only(hurt:u32)->Self{Self{hurt,..Self::default()}}
 pub fn observe_cactus_post_movement(&mut self,health:&mut f32)->bool{
  if *health<=0.{return false}let amount=1.0f32;if self.cooldown>10{if amount<=self.last_hurt{return false}*health=(*health-(amount-self.last_hurt)).max(0.);self.last_hurt=amount;return true}
  *health=(*health-amount).max(0.);self.cooldown=20;self.hurt=10;self.last_hurt=amount;true
 }
 // Actual ServerPlayer.tick decrements cooldown before doTick; the generic
 // Player probe's post-tick cooldown order is retained in observe for its oracle.
 pub fn observe_server_tick(&mut self,min_y:i32,y:f64,health:&mut f32)->bool{
  self.cooldown=self.cooldown.saturating_sub(1);let mut hit=false;
  if IsolatedVoidDamage::below(min_y,y){self.attempts+=1;if *health>0.&&self.cooldown<=10{*health=(*health-4.).max(0.);self.hurt=10;self.cooldown=20;self.last_hurt=4.;hit=true;}}
  self.hurt=self.hurt.saturating_sub(1);hit
 }
 pub fn observe(&mut self,min_y:i32,y:f64,health:&mut f32)->bool{let mut hit=false;if IsolatedVoidDamage::below(min_y,y){self.attempts+=1;if *health>0.&&self.cooldown<=10{*health=(*health-4.).max(0.);self.hurt=10;self.cooldown=20;self.last_hurt=4.;hit=true;}}self.hurt=self.hurt.saturating_sub(1);self.cooldown=self.cooldown.saturating_sub(1);hit}
}
#[test]fn original_void_reopen_and_reentry_cooldown_when_supplied(){use sha2::{Digest,Sha256};let Ok(file)=std::env::var("XYO_VOID_REOPEN_REFERENCE")else{return};let raw=std::fs::read(file).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"9B5D16A159BEB7E5D8320400A359B0E4870DC9D2CE52526BD2940DE730064D45");let mut by_case=std::collections::BTreeMap::new();let(mut steps,mut initial,mut loaded,mut accepted,mut nbt)=(0,0,0,0,0);for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();if v[0]=="S"{nbt+=1;continue}assert_eq!(v[0],"T");let phase=v[2];if matches!(phase,"initial"|"loaded"){let h=v[11].parse::<f32>().unwrap();let state=IsolatedVoidCooldown::load_hurt_only(v[12].parse().unwrap());assert_eq!((&v[13..16]),["0","0.00000000","0"]);by_case.insert(v[1],(state,h));if phase=="initial"{initial+=1}else{loaded+=1}continue}assert_eq!(phase,"tick");let(state,h)=by_case.get_mut(v[1]).unwrap();let hit=state.observe(-64,v[6].parse().unwrap(),h);assert_eq!((*h,state.hurt,state.cooldown,state.last_hurt,state.attempts,hit),(v[11].parse().unwrap(),v[12].parse().unwrap(),v[13].parse().unwrap(),v[14].parse().unwrap(),v[15].parse().unwrap(),v[16]=="true"));steps+=1;if hit{accepted+=1}}
 assert_eq!((steps,initial,loaded,accepted,nbt,by_case.len()),(205,7,2,24,2,7));println!("source_void_reopen_reentry_isolated_cooldown_205_ticks_2_nbt_24_hits_exact=true not_native_motion_or_shared_damage=true");}
// Exact original pre-movement boundary check and NBT vertical bound. This is
// source data/math only; live Native movement and shared health still deferred.
pub fn source_loaded_y(y:f64)->f64{y.clamp(-20_000_000.,20_000_000.)}
#[test]fn original_void_pre_movement_boundary_and_vertical_nbt_when_supplied(){
 use sha2::{Digest,Sha256};use std::collections::BTreeMap;
 let Ok(file)=std::env::var("XYO_VOID_BOUNDARY_REFERENCE")else{return};let raw=std::fs::read(file).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"AE987B24123FAC777EE08242EBEDBAB098CAB7E59196428C319BE1442C30EF39");
 let mut cases=BTreeMap::new();let(mut ticks,mut calls,mut accepted,mut nbt)=(0,0,0,0);let mut max_motion=0f64;
 for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();match v[0]{
 "T"=>{let key=(v[1],v[2],v[3]);let tick=v[4].parse::<u64>().unwrap();if tick==1{assert!(cases.insert(key,(IsolatedVoidCooldown::default(),20f32)).is_none());}
 let(state,h)=cases.get_mut(&key).unwrap();let f=|i:usize|v[i].parse::<f64>().unwrap();let pre_y=f(5);let pre_vy=f(6);assert_eq!(*h,v[7].parse::<f32>().unwrap());let before=state.attempts;let hit=state.observe(-64,pre_y,h);let call=state.attempts-before;assert_eq!(call,v[11].parse::<u64>().unwrap());assert_eq!(hit,v[12]=="true");if call==1{assert_eq!(f(13),pre_y);assert_eq!(v[14],"minecraft:out_of_world");}else{assert!(f(13).is_nan());assert_eq!(v[14],"");}assert_eq!((*h,state.hurt,state.cooldown),(v[10].parse().unwrap(),v[15].parse().unwrap(),v[16].parse().unwrap()));let y=pre_y+pre_vy;let vy=if v[1]=="SPECTATOR"{pre_vy*0.6}else{(pre_vy-0.08)*0.98f32 as f64};max_motion=max_motion.max((y-f(8)).abs()).max((vy-f(9)).abs());ticks+=1;calls+=call;accepted+=usize::from(hit);},
 "S"=>{assert_eq!(source_loaded_y(v[1].parse().unwrap()),v[2].parse::<f64>().unwrap());assert_eq!(v[3].parse::<f64>().unwrap(),-0.3);assert_eq!(v[5],"0");nbt+=1;},_=>panic!("Unexpected original void boundary row {line}")
 }}
 assert_eq!((cases.len(),ticks,calls,accepted,nbt),(27,162,85,19,7));assert!(max_motion<5e-11,"Source motion math {max_motion}");println!("source_void_pre_movement_boundary_cases27_ticks162_attempts85_accepted{accepted}_vertical_nbt7_exact=true max_freefall_error={max_motion} not_actual_native_motion=true");
}

#[cfg(test)]
fn verify_native_server_void_row(p:&crate::world::Player,v:&[&str])->(f64,f64){
 let f=|i:usize|v[i].parse::<f64>().unwrap();assert_eq!((p.health,p.food,p.saturation,p.death_view.death_time,p.death_view.hurt_time,p.death_view.hurt_duration,p.death_view.hurt_dir,p.void_damage.cooldown,p.void_damage.attempts),(f(9) as f32,v[10].parse().unwrap(),f(11) as f32,v[12].parse().unwrap(),v[13].parse().unwrap(),v[14].parse().unwrap(),f(15) as f32,v[16].parse().unwrap(),v[17].parse().unwrap()),"{}",v.join("\t"));assert_eq!(p.void_damage.hurt,p.death_view.hurt_time as u32);assert_eq!(p.selected,v[24].parse::<usize>().unwrap());assert_eq!(p.inventory_stack(27).count,v[23].parse::<u8>().unwrap());assert_eq!(p.pose.eye(),f(27) as f32);assert_eq!(v[21],"0");assert_eq!(v[22],"0");assert_eq!(v[25],"false");
 let max_pos=(0..3).map(|i|(p.physical_position()[i]-f(3+i)).abs()).fold(0f64,f64::max);let max_vel=(0..3).map(|i|(p.motion_velocity.unwrap()[i]-f(6+i)).abs()).fold(0f64,f64::max);(max_pos,max_vel)
}
#[cfg(test)]
fn source_server_void_probe_init(w:&crate::world::World,v:&[&str])->crate::world::Player{
 use crate::world::*;let f=|i:usize|v[i].parse::<f64>().unwrap();let mut p=w.spawn_survival();p.x=f(3) as f32;p.y=f(4) as f32;p.z=f(5) as f32;p.motion_position=Some([f(3),f(4),f(5)]);p.motion_velocity=Some([f(6),f(7),f(8)]);p.grounded=false;p.health=f(9) as f32;p.food=v[10].parse().unwrap();p.saturation=f(11) as f32;p.set_inventory_stack(27,ItemStack::new(DIRT,3));p.selected=2;p
}
#[test]
fn actual_native_survival_void_boundary_and_legacy_keep_rule_when_supplied(){
 use crate::world::*;use sha2::{Sha256,Digest};let Ok(path)=std::env::var("XYO_SERVER_PLAYER_VOID_BOUNDARY_REOPEN_REFERENCE")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"E3B23D6EBDC20A4E52CE91CF5C263DF03C7C371303C0BCC2BA08A03C4927661C");
 let w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![AIR]});let mut p=w.spawn_survival();let(mut rows,mut initial,mut calls,mut accepts)=(0,0,0,0);let mut max_error=0f64;let mut prev_accepts=0u32;
 for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();if v[0]!="T"||!v[1].starts_with("boundary_"){continue}let t=v[2].parse::<u32>().unwrap();if t==0{p=source_server_void_probe_init(&w,&v);initial+=1;prev_accepts=0;}else{let before=p.void_damage.attempts;let h=p.health;w.travel_tick_controls_with_regen(&mut p,0.,0.,false,false,false,true,false);let a=v[18].parse::<u32>().unwrap();assert_eq!(p.health<h,a>prev_accepts);prev_accepts=a;calls+=p.void_damage.attempts-before;accepts+=usize::from(p.health<h);rows+=1;}let(pos,vel)=verify_native_server_void_row(&p,&v);max_error=max_error.max(pos).max(vel);}
 assert_eq!((rows,initial),(54,9));assert!(max_error<5e-11,"Actual ServerPlayer source boundary pos/vel {max_error}");println!("actual_native_survival_void_boundary54_source_ServerPlayer_attempts{calls}_accepted{accepts}_max_motion={max_error} explicit_regen_disabled_cooldown20_exact=true");
}
#[test]
fn actual_native_void_save_reopen_and_rule_preservation_when_supplied(){
 use crate::world::*;use sha2::{Sha256,Digest};let(Ok(path),Ok(out))=(std::env::var("XYO_SERVER_PLAYER_VOID_BOUNDARY_REOPEN_REFERENCE"),std::env::var("XYO_VOID_ACTUAL_OUTPUT"))else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"E3B23D6EBDC20A4E52CE91CF5C263DF03C7C371303C0BCC2BA08A03C4927661C");let legacy_dir=std::path::PathBuf::from(std::env::var("XYO_VOID_ACTUAL_LEGACY_DIR").expect("Genuine prior v91 source save fixtures"));let dir=std::path::PathBuf::from(out);assert!(!dir.exists());std::fs::create_dir_all(&dir).unwrap();
 let build=||World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![AIR]});let(mut actual_ticks,mut loaded_count,mut source_nbt,mut initial_count)=(0,0,0,0);let mut max_error=0f64;
 for legacy_read in [false,true]{for rule in [None,Some(false),Some(true)]{let mut w=build();w.death_rule=rule.map(|keep|{let mut r=crate::death_rule::DeathRule::fresh(2641);r.keep=keep;r});let stored_rule=w.death_rule;let mut p=w.spawn_survival();let mut prev_accepts=0u32;
  for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();if v[1].starts_with("boundary_"){continue}let t=v[2].parse::<u32>().unwrap();
   if v[0]=="N"{assert!(v[3].contains(&format!("HurtTime:{}s",p.death_view.hurt_time)));let name=format!("{rule:?}-{}.xyo",v[1]);let file=dir.join(if legacy_read{format!("legacy-read-{name}")}else{name.clone()});w.save(&file,&p).unwrap();let data=std::fs::read_to_string(&file).unwrap();assert!(data.starts_with("XYO_VOXEL_WORLD 97\nfluid_survival_base 91\n"));assert_eq!(p.fire_ticks,-20);assert!(data.contains("\nplayer_fire -20\n"));let original_file=legacy_dir.join(&name);let original_bytes=std::fs::read(&original_file).unwrap();assert!(original_bytes.starts_with(b"XYO_VOXEL_WORLD 91\n"));let normalized=data.replacen("XYO_VOXEL_WORLD 97\nfluid_survival_base 91\n","XYO_VOXEL_WORLD 91\n",1).replacen("\nplayer_fire -20\n","\n",1);assert_eq!(normalized.as_bytes(),original_bytes.as_slice(),"Genuine v91 and actual v97 ordered source save records {name}");assert_eq!(data.contains(&format!("death_rule none unknown 0 {}\n",p.death_view.hurt_time)),rule.is_none());(w,p)=World::restore(if legacy_read{&original_file}else{&file}).unwrap();assert_eq!(p.fire_ticks,if legacy_read{0}else{-20});assert_eq!(std::fs::read(&original_file).unwrap(),original_bytes);assert_eq!(w.death_rule,stored_rule);assert_eq!(p.inventory_stack(28),ItemStack::new(WOODEN_PICKAXE,1).with_damage(7));assert_eq!(p.death_camera_previous_position,None);source_nbt+=1;continue}
   assert_eq!(v[0],"T");let regen=v[1].contains("_true_");
   if t==0{p=source_server_void_probe_init(&w,&v);p.set_inventory_stack(28,ItemStack::new(WOODEN_PICKAXE,1).with_damage(7));prev_accepts=0;initial_count+=1;}
   else if v[1].ends_with("_loaded"){assert_eq!(p.void_damage.cooldown,0);assert_eq!(p.death_view.hurt_duration,0);assert_eq!(p.death_view.hurt_dir,0.);prev_accepts=0;loaded_count+=1;}
   else{if v[1].starts_with("reentry_"){let back=v[1].rsplit('_').next().unwrap().parse::<u32>().unwrap();if (2..back).contains(&t)||t==back{let y=if t<back{-127.9}else{-129.};p.x=8.5;p.y=y as f32;p.z=8.5;p.motion_position=Some([8.5,y,8.5]);p.motion_velocity=Some([0.;3]);p.grounded=false;}}
    let h=p.health;if regen{w.travel_tick_controls(&mut p,0.,0.,false,false,false,true);}else{w.travel_tick_controls_with_regen(&mut p,0.,0.,false,false,false,true,false);}let a=v[18].parse::<u32>().unwrap();assert_eq!(p.health<h,a>prev_accepts);prev_accepts=a;actual_ticks+=1;}
   let(pos,vel)=verify_native_server_void_row(&p,&v);max_error=max_error.max(pos).max(vel);assert_eq!(p.inventory_stack(28),ItemStack::new(WOODEN_PICKAXE,1).with_damage(7));assert_eq!(w.death_rule,stored_rule);
  }}}
 assert_eq!((actual_ticks,loaded_count,source_nbt,initial_count),(2280,24,24,84));assert!(max_error<5e-11,"Actual ServerPlayer source reopen/reentry motion {max_error}");println!("actual_native_void_reopen_ticks{actual_ticks}_source_ServerPlayer_loaded24_legacy_none_and_both_explicit_rules_retained_inventory_wear_exact=true genuine_v91_files12_actual_v97_wrappers24_ordered_records_exact=true cooldown20_default_and_disabled_regen max_motion={max_error}");
}
#[test]
fn actual_native_item_void_source_removal_boundary_when_supplied(){
 use crate::world::*;use sha2::{Sha256,Digest};
 let Ok(file)=std::env::var("XYO_VOID_ITEM_SOURCE_REFERENCE")else{return};
 let raw=std::fs::read(file).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"B719CCA6BF8B1B783A499A21C1820865E0668EE1BC77CA6D4BAED4ADDA8D448B");
 let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![AIR]});let mut actor=w.spawn_survival();actor.x=-20.;actor.y=112.;actor.z=-20.;actor.motion_position=None;
 let(mut rows,mut removed,mut survived,mut max_error)=(0,0,0,0f64);
 for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();if v[0]!="T"{continue}let f=|i:usize|v[i].parse::<f64>().unwrap();let phase=v[3].parse::<u8>().unwrap();let tick=v[4].parse::<u32>().unwrap();
  if tick==1{w.drops.clear();let mut item=crate::drops::spawn_block((8,-128,8),ItemStack::new(DIRT,3),0,2641);item.body.pos=[8.5,f(1),8.5];item.body.velocity=[0.,f(2),0.];item.body.delay=40;item.body.phase=phase;item.tick_count=0;w.drops.push(item);}
  assert_eq!(w.drops.len(),1);let pre=w.drops[0].body;assert!((pre.pos[1]-f(5)).abs()<5e-11&&(pre.velocity[1]-f(6)).abs()<5e-11,"Source pre item {line}");
  w.tick_drops(&mut actor);let gone=v[9]=="true";assert_eq!(w.drops.is_empty(),gone,"Source collection removal {line}");assert_eq!(gone,f(5)< -128.);
  if gone{assert_eq!(v[10],"DISCARDED");removed+=1;}else{let d=&w.drops[0];assert_eq!(d.stack,ItemStack::new(DIRT,3));assert_eq!(d.tick_count,tick);max_error=max_error.max((d.body.pos[1]-f(7)).abs()).max((d.body.velocity[1]-f(8)).abs());survived+=1;}rows+=1;
 }
 assert_eq!((rows,removed,survived),(104,40,64));assert!(max_error<5e-11,"Native source item surviving position {max_error}");println!("actual_native_item_void_boundary104_source_removed40_survived64_pre_movement_exact=true max_surviving_motion={max_error}");
}
#[test]
fn actual_native_void_death_drop_discard_and_keep_rule_when_supplied(){
 use crate::{world::*,death_rule::{DeathRule,Menu,Phase,Cause}};
 let Ok(dir)=std::env::var("XYO_VOID_DEATH_RULE_OUTPUT")else{return};
 let dir=std::path::PathBuf::from(dir);assert!(!dir.exists());std::fs::create_dir_all(&dir).unwrap();
 for keep in [false,true]{
  let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;175]});w.death_rule=Some(DeathRule::fresh(2641));w.death_rule.as_mut().unwrap().keep=keep;let mut p=w.spawn_survival();p.x=8.5;p.y=-129.;p.z=8.5;p.motion_position=Some([8.5,-129.,8.5]);p.motion_velocity=Some([0.;3]);p.grounded=false;p.food=17;p.saturation=0.;
  p.set_inventory_stack(27,ItemStack::new(DIRT,3));p.set_inventory_stack(28,ItemStack::new(WOODEN_PICKAXE,1).with_damage(7));
  for t in 1..=41{w.travel_tick_controls(&mut p,0.,0.,false,false,false,true);assert_eq!(p.health<=0.,t==41);}
  assert_eq!(p.death_cause,Cause::Void);assert_eq!((p.death_view.death_time,p.death_view.hurt_time,p.death_view.hurt_duration,p.death_view.hurt_dir),(1,9,10,0.));assert!(w.process_player_death(&mut p,Menu::None).unwrap());assert_eq!(w.death_rule.unwrap().phase,Phase::DeadEquipmentProcessed);assert_eq!(w.drops.len(),if keep{0}else{2});assert!(w.drops.iter().all(|d|d.body.pos[1]< -128.));
  let path=dir.join(format!("void-rule-{keep}.xyo"));w.save(&path,&p).unwrap();let(mut w,mut p)=World::restore(&path).unwrap();assert_eq!(p.health,0.);assert_eq!(p.death_cause,Cause::Void);assert_eq!(p.death_view,crate::death_camera::DeathView::from_persisted(1,9));assert_eq!(p.death_camera_previous_position,None);assert_eq!(w.drops.len(),if keep{0}else{2});assert!(!w.process_player_death(&mut p,Menu::None).unwrap());
  w.tick_drops(&mut p);assert!(w.drops.is_empty());assert!(w.respawn_player_runtime(&mut p).unwrap());assert_eq!(p.health,20.);assert_eq!(p.death_cause,Cause::Unknown);assert_eq!(p.void_damage,IsolatedVoidCooldown::default());assert_eq!(p.inventory_stack(27),if keep{ItemStack::new(DIRT,3)}else{ItemStack::EMPTY});assert_eq!(p.inventory_stack(28),if keep{ItemStack::new(WOODEN_PICKAXE,1).with_damage(7)}else{ItemStack::EMPTY});w.save(&path,&p).unwrap();let(w,p)=World::restore(&path).unwrap();assert!(w.drops.is_empty());assert_eq!(p.inventory_stack(27).count,if keep{3}else{0});
 }
 println!("actual_native_void_death_source_low_food17_control41ticks_keep_false_two_drops_discard_pre_movement_after_reopen_keep_true_wear_and_inventory_preserved_exact=true");
}

#[test]
fn actual_native_server_player_void_death_residual_motion_when_supplied(){
 use crate::{world::*,death_rule::Cause};use sha2::{Sha256,Digest};
 let Ok(path)=std::env::var("XYO_SERVER_PLAYER_VOID_DEATH_MOTION_REFERENCE")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"6F01413FE941894B380089205ABEE94E0A4B71969C548014C2C750345C2C36C4");
 let w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![AIR]});let mut p=w.spawn_survival();let(mut rows,mut initial,mut post,mut deaths)=(0,0,0,0);let(mut max_pos,mut max_vel,mut max_eye)=(0f64,0f64,0f64);let mut old=[0.;3];
 for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();assert_eq!(v[0],"T");let f=|i:usize|v[i].parse::<f64>().unwrap();let sp:[f64;3]=std::array::from_fn(|i|f(4+i));let sv:[f64;3]=std::array::from_fn(|i|f(7+i));let t=v[3].parse::<u32>().unwrap();
  if v[2].starts_with("before_"){p=w.spawn_survival();p.x=sp[0] as f32;p.y=sp[1] as f32;p.z=sp[2] as f32;p.motion_position=Some(sp);p.motion_velocity=Some(sv);p.health=1.;p.saturation=0.;p.food=17;p.grounded=false;p.yaw=f(1) as f32-180.;old=sp;initial+=1;}
  else{assert!(v[2].starts_with("post_"));if t==1{w.travel_tick_controls(&mut p,1.,1.,true,true,false,true);assert_eq!(p.death_cause,Cause::Void);deaths+=1;}else{w.tick_dead_player(&mut p);}post+=1;}
  assert_eq!((p.health,p.death_view.death_time,p.death_view.hurt_time,p.death_view.hurt_duration,p.death_view.hurt_dir),(f(10) as f32,v[11].parse().unwrap(),v[12].parse().unwrap(),v[13].parse().unwrap(),f(14) as f32));assert_eq!(p.grounded,v[19]=="true");assert_eq!(v[20]=="true",t==20);assert_eq!(p.pose,PlayerPose::Standing);assert_eq!(p.pose.eye(),f(18) as f32);
  for i in 0..3{if t<20{max_pos=max_pos.max((p.physical_position()[i]-sp[i]).abs());max_vel=max_vel.max((p.motion_velocity.unwrap()[i]-sv[i]).abs());if t>0{let eye=old[i]+0.5*(sp[i]-old[i])+if i==1{p.pose.eye() as f64}else{0.};max_eye=max_eye.max((p.death_camera_eye(0.5)[i]-eye).abs());}}else{assert_eq!(sp[i],old[i],"Source server removes before movement, local remains active");}}
  old=sp;rows+=1;
 }
 assert_eq!((rows,initial,post,deaths),(189,9,180,9));assert!(max_pos<5e-11&&max_vel<5e-11&&max_eye<5e-11,"Actual ServerPlayer void lethal/residual source pos={max_pos} vel={max_vel} eye={max_eye}");println!("actual_source_server_player_void_death_9cases189_rows171_post_motion_ticks_and9_server_removal_controls_no_generic_rebound_source_t1_death1_hurt9=true same_tick_held_movement_and_jump_suppressed=true max_pos={max_pos} max_vel={max_vel} camera_midpoint_max={max_eye}");
}
#[test]
fn actual_native_full_server_player_void_default_regeneration_and_control_when_supplied(){
 use crate::{world::*,death_rule::{DeathRule,Phase,Menu,Cause}};use sha2::{Sha256,Digest};
 let Ok(path)=std::env::var("XYO_SERVER_PLAYER_FULL_VOID_REFERENCE")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"59E4837932ED2DEC6C4CC27239369454C851A9308EEDAC85759312B32890E0F7");
 let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![AIR]});let mut p=w.spawn_survival();let(mut rows,mut removed,mut deaths,mut accepted)=(0,0,0,0);let mut max_pos=0f64;let mut max_vel=0f64;let mut last=[0.;3];let mut last_vel=[0.;3];
 for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();assert_eq!(v[0],"T");let f=|i:usize|v[i].parse::<f64>().unwrap();let t=v[2].parse::<u32>().unwrap();let regen=v[1]=="regen_default";assert!(regen||v[1]=="regen_disabled");let source_remove=v[25]=="true";let sp:[f64;3]=std::array::from_fn(|i|f(3+i));let sv:[f64;3]=std::array::from_fn(|i|f(6+i));
  if t==0{w.death_rule=Some(DeathRule::fresh(2641));w.death_rule.as_mut().unwrap().keep=true;p=w.spawn_survival();p.x=8.5;p.y=-129.;p.z=8.5;p.motion_position=Some([8.5,-129.,8.5]);p.motion_velocity=Some([0.;3]);p.grounded=false;p.health=20.;p.food=20;p.saturation=5.;p.selected=2;p.set_inventory_stack(27,ItemStack::new(DIRT,3));}
  else if p.health>0.{let old_hp=p.health;if regen{w.travel_tick_controls(&mut p,0.,0.,false,false,false,true);}else{w.travel_tick_controls_with_regen(&mut p,0.,0.,false,false,false,true,false);}if p.health<old_hp{accepted+=1;}if p.health<=0.{assert_eq!(t,if regen{51}else{41});assert_eq!(p.death_cause,Cause::Void);assert!(w.process_player_death(&mut p,Menu::None).unwrap());assert_eq!(w.death_rule.unwrap().phase,Phase::DeadEquipmentProcessed);deaths+=1;}}
  else{w.tick_dead_player(&mut p);assert!(!w.process_player_death(&mut p,Menu::None).unwrap());}
  if !source_remove{for i in 0..3{max_pos=max_pos.max((p.physical_position()[i]-sp[i]).abs());max_vel=max_vel.max((p.motion_velocity.unwrap()[i]-sv[i]).abs());}}
  else{assert_eq!(t,if regen{70}else{60});assert_eq!(sp,last);assert_eq!(sv,last_vel);assert!(p.physical_position()[1]<sp[1],"Local client continues after the source server entity removal");removed+=1;}
  assert_eq!((p.health,p.food,p.saturation),(f(9) as f32,v[10].parse().unwrap(),f(11) as f32),"{line}");
  assert_eq!((p.death_view.death_time,p.death_view.hurt_time,p.death_view.hurt_duration,p.death_view.hurt_dir,p.void_damage.cooldown,p.void_damage.attempts),(v[12].parse().unwrap(),v[13].parse().unwrap(),v[14].parse().unwrap(),f(15) as f32,v[16].parse().unwrap(),v[17].parse().unwrap()),"{line}");assert_eq!(p.void_damage.hurt,p.death_view.hurt_time as u32);
  assert_eq!(p.selected,v[24].parse::<usize>().unwrap());assert_eq!(p.inventory_stack(27).count,v[23].parse::<u8>().unwrap());assert_eq!(v[21].parse::<u8>().unwrap(),u8::from(p.health<=0.));assert_eq!(v[22],"0");assert!(w.drops.is_empty());
  last=sp;last_vel=sv;rows+=1;
 }
 assert_eq!((rows,removed,deaths,accepted),(132,2,2,11));assert!(max_pos<5e-11&&max_vel<5e-11,"Original actual full ServerPlayer void source pos={max_pos} vel={max_vel}");println!("actual_source_full_server_player_void132_rows_default_regen_fatal51_explicit_regen_disabled41_health_food_saturation_cooldown_exact_keep_inventory_once=true 130_motion_rows_server_removal2_client_continues=true max_pos={max_pos} max_vel={max_vel}");
}
