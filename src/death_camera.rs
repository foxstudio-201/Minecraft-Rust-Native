// Original 26.4.1 GameRenderer.bobHurt + Camera.modifyFovBasedOnDeathOrFluid.
// CPU math and source matrix oracle; live runtime integrates the scoped death camera.
// Full camera bob, fluid classification, configurable accessibility controls and shared damage
// are distinct source work, never inferred from this numerical proof.
pub const IDENTITY:[f32;16]=[1.,0.,0.,0.,0.,1.,0.,0.,0.,0.,1.,0.,0.,0.,0.,1.];
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct DeathView{pub death_time:u32,pub hurt_time:u8,pub hurt_duration:u8,pub hurt_dir:f32}
impl DeathView{
 pub fn from_persisted(death_time:u32,hurt_time:u8)->Self{Self{death_time,hurt_time,..Self::default()}}
 pub fn mark_lethal_fall(&mut self){*self=Self{death_time:0,hurt_time:10,hurt_duration:10,hurt_dir:0.};}
 pub fn tick_dead(&mut self){self.death_time=self.death_time.saturating_add(1);self.hurt_time=self.hurt_time.saturating_sub(1);}
}
#[inline]pub fn mul(a:[f32;16],b:[f32;16])->[f32;16]{std::array::from_fn(|i|{let c=i/4;let r=i%4;a[r]*b[c*4]+a[4+r]*b[c*4+1]+a[8+r]*b[c*4+2]+a[12+r]*b[c*4+3]})}
#[inline]fn axis_rot(angle:f32,y:bool)->[f32;16]{
 if angle==0.{return IDENTITY}
 let (s,c)=(angle*0.017453292f32*0.5).sin_cos();
 let ss=s*s;let cc=c*c;let k=2.*s*c;let v=cc-ss;let one=cc+ss;
 if y{[v,0.,-k,0.,0.,one,0.,0.,k,0.,v,0.,0.,0.,0.,1.]}
 else{[v,k,0.,0.,-k,v,0.,0.,0.,0.,one,0.,0.,0.,0.,1.]}
}
pub fn inverse_rotation(m:[f32;16])->[[f32;3];3]{[[m[0],m[1],m[2]],[m[4],m[5],m[6]],[m[8],m[9],m[10]]]}
pub fn death_roll(dead:bool,dt:u32,partial:f32)->f32{if !dead{0.}else{40.0f32-8000.0f32/((dt as f32+partial).min(20.)+200.)}}
pub fn effect(dead:bool,dt:u32,ht:u8,duration:u8,dir:f32,partial:f32,strength:f64)->[f32;16]{
 let mut m=axis_rot(death_roll(dead,dt,partial),false);
 let mut h=ht as f32-partial;if h<0.{return m}h/=duration as f32;
 let phase=h*h*h*h*std::f32::consts::PI;
 let amplitude=crate::ore_feature::mth_sin(phase as f64);
 let tilt=(-(amplitude as f64)*14.0f64*strength) as f32;
 m=mul(m,axis_rot(-dir,true));m=mul(m,axis_rot(tilt,false));mul(m,axis_rot(dir,true))
}
pub fn source_fov(mut fov:f32,dead:bool,dt:u32,partial:f32,scale:f32,fluid:bool)->f32{
 if dead{let time=(dt as f32+partial).min(20.);let factor=1.+2.*(1.-500./(time+500.));fov/=1.+scale*(factor-1.);}
 if fluid{fov*=1.+scale*(0.85714287f32-1.);}
 fov
}
#[cfg(test)]fn original_oracle_projection(fov:f32)->[f32;16]{
 let h=1./(fov*0.017453292f32*0.5).tan();let aspect=1280f32/720.;let (n,f)=(128f32,0.05f32);
 let mut p=[0.;16];p[0]=h/aspect;p[5]=h;p[10]=(f+n)/(n-f);p[11]=-1.;p[14]=(2.*f*n)/(n-f);p
}
#[test]fn original_death_camera_fov_hurt_and_projection_when_supplied(){
 use sha2::{Sha256,Digest};let Ok(path)=std::env::var("XYO_DEATH_CAMERA_REFERENCE")else{return};
 let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"2B8E50C6F751B453ADA845897D646AAA9744440D4ADF761A058FAEBFA7E20849");
 let mut matrices=std::collections::BTreeMap::new();let mut counts=[0usize;6];let(mut max_fov,mut max_r,mut max_p,mut max_h)=(0f32,0f32,0f32,0f32);
 for l in std::str::from_utf8(&raw).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();let f=|i:usize|v[i].parse::<f32>().unwrap();let compare=|a:[f32;16],offset:usize|->f32{(0..16).map(|i|(a[i]-f(offset+i)).abs()).fold(0.,f32::max)};match v[0]{
 "F"=>{let id=v[1].parse::<u32>().unwrap();let dead=v[2]=="true";let dt=v[3].parse().unwrap();let partial=f(4);let scale=f(5);let actual=source_fov(f(6),dead,dt,partial,scale,matches!(v[7],"WATER"|"LAVA"));max_fov=max_fov.max((actual-f(8)).abs());let roll=effect(dead,dt,0,0,0.,partial,1.);matrices.insert(id,(roll,mul(original_oracle_projection(actual),roll)));counts[0]+=1;},
 "R"|"P"=>{let id=v[1].parse::<u32>().unwrap();let(r,p)=matrices[&id];if v[0]=="R"{max_r=max_r.max(compare(r,2));counts[1]+=1;}else{max_p=max_p.max(compare(p,2));counts[2]+=1;}},
 "H"=>{let r=effect(v[2]=="true",v[3].parse().unwrap(),v[4].parse().unwrap(),10,f(6),f(5),v[7].parse().unwrap());max_h=max_h.max(compare(r,8));counts[3]+=1;},
 "T"=>{assert_eq!(v[2].parse::<u32>().unwrap(),v[3].parse::<u32>().unwrap());counts[4]+=1;},
 "S"=>{assert_eq!(v[2].parse::<u32>().unwrap(),v[3].parse::<u32>().unwrap());counts[5]+=1;},
 _=>panic!("Unexpected source death camera row {l}")}}
 assert_eq!(counts,[2700,2700,2700,1152,58,4]);assert!(max_fov<0.00002&&max_r<0.000002&&max_p<0.000005&&max_h<0.000002,"Source camera numerical fov={max_fov} roll={max_r} projection={max_p} hurt={max_h}");
 println!("source_death_camera_fov2700_roll2700_projection2700_hurt1152_t58_nbt4_exact_source=true max_fov={max_fov} max_roll={max_r} max_projection={max_p} max_hurt={max_h}");
}

#[derive(Clone,Copy,Debug)]
pub struct ProjectionProof{pub death_time:u32,pub hurt_time:u8,pub partial:f32,pub effective_fov:f32,pub roll:f32,pub base:[f32;16],pub effect:[f32;16],pub actual:[f32;16],pub eye:[f32;3]}
impl ProjectionProof{pub fn max_matrix_error(self)->f32{let expected=mul(self.base,self.effect);(0..16).map(|i|(self.actual[i]-expected[i]).abs()).fold(0.,f32::max)}}
#[test]
fn actual_native_lethal_fall_death_camera_ticks_and_saved_state_when_supplied(){
 use crate::{world::*,death_rule::Cause};use sha2::{Sha256,Digest};
 let(Ok(path),Ok(out))=(std::env::var("XYO_DEATH_TICK_VISUAL_REFERENCE"),std::env::var("XYO_DEATH_CAMERA_SAVE_OUTPUT"))else{return};
 let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"704AFC5B58E7FCFC66883D83F1E9CC7647FB5146D9F385EC7CEE68A8A3CD6944");
 let dir=std::path::PathBuf::from(out);assert!(!dir.exists());std::fs::create_dir_all(&dir).unwrap();
 let w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;175]});let mut p=w.spawn_survival();let(mut rows,mut void_deferred,mut deaths,mut saves)=(0,0,0,0);
 let server_path=std::env::var("XYO_SERVER_PLAYER_DEATH_MOTION_REFERENCE").expect("Actual original ServerPlayer oracle required");
 let server_raw=std::fs::read(server_path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&server_raw)),"EC1F25D9337F0623D2346711CCD3E8A03F829E89B673F01E96596FA69384E29C");
 let server_text=std::str::from_utf8(&server_raw).unwrap();let mut server=std::collections::BTreeMap::new();let mut server_rows=0;
 for line in server_text.lines(){let v=line.split('\t').collect::<Vec<_>>();assert_eq!(v[0],"T");let yaw=v[1].parse::<f32>().unwrap() as i32;let t=v[3].parse::<u32>().unwrap();assert!(server.insert((yaw,v[2],t),v).is_none());server_rows+=1;}
 assert_eq!(server_rows,66);
 let align_raw=std::fs::read(std::env::var("XYO_SERVER_PLAYER_DEATH_CAMERA_ALIGN_REFERENCE").expect("Original actual Camera.alignWithEntity required")).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&align_raw)),"F1BE45557B23187E77C6934945C076E41CD50AFCB524588DE301FABA91A7BE73");let mut align=std::collections::BTreeMap::new();let(mut source_align_t,mut source_align_c)=(0,0);
 for line in std::str::from_utf8(&align_raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();if v[0]=="T"{source_align_t+=1;continue}assert_eq!(v[0],"C");let yaw=v[1].parse::<f32>().unwrap() as i32;let t=v[2].parse::<u32>().unwrap();let partial=v[3].parse::<f32>().unwrap();assert!(align.insert((yaw,t,partial.to_bits()),v).is_none());source_align_c+=1;}assert_eq!((source_align_t,source_align_c),(66,315));let(mut actual_align_c,mut max_eye)=(0,0f64);
 let mut max_motion=0f64;let mut max_server_position=0f64;let mut max_server_velocity=0f64;let(mut exact_server_ticks,mut generic_bounce_rows)=(0,0);let mut generic_bounce_max=0f64;
 for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();assert_eq!(v[0],"T");if v[1]=="void"{void_deferred+=1;continue}assert_eq!(v[1],"fall");let f=|i:usize|v[i].parse::<f64>().unwrap();let tick=v[3].parse::<u32>().unwrap();
  if tick==1{p=w.spawn_survival();p.x=8.5;p.y=142.;p.z=8.5;p.motion_position=Some([8.5,142.,8.5]);p.motion_velocity=Some([0.;3]);p.health=1.;p.food=17;p.saturation=0.;p.grounded=false;p.yaw=f(2) as f32-180.;}
  let before=p.health;if before>0.{w.travel_tick_controls(&mut p,0.,0.,false,false,false,true);max_motion=max_motion.max((p.physical_position()[1]-f(5)).abs());}else{w.tick_dead_player(&mut p);let delta=(p.physical_position()[1]-f(5)).abs();if delta>5e-11{generic_bounce_rows+=1;generic_bounce_max=generic_bounce_max.max(delta);}}
  assert_eq!((p.health,p.death_view.death_time,p.death_view.hurt_time,p.death_view.hurt_duration,p.death_view.hurt_dir),(f(6) as f32,v[13].parse().unwrap(),v[14].parse().unwrap(),v[15].parse().unwrap(),f(16) as f32),"{line}");
  if before>0.&&p.health<=0.{assert_eq!(v[7],"true");assert_eq!(p.death_cause,Cause::FallHigh);deaths+=1;}
  if p.health<=0.{let t=p.death_view.death_time;let source=&server[&(f(2) as i32,if t==0{"landed"}else{"post"},t)];let sf=|i:usize|source[i].parse::<f64>().unwrap();
   for i in 0..3{max_server_position=max_server_position.max((p.physical_position()[i]-sf(4+i)).abs());if t>0{max_server_velocity=max_server_velocity.max((p.motion_velocity.unwrap()[i]-sf(7+i)).abs());}}
   assert_eq!((p.health,p.death_view.death_time,p.death_view.hurt_time,p.death_view.hurt_duration,p.death_view.hurt_dir),(sf(10) as f32,source[11].parse().unwrap(),source[12].parse().unwrap(),source[13].parse().unwrap(),sf(14) as f32));
   assert_eq!(p.pose,PlayerPose::Standing);assert_eq!(source[15],"STANDING");assert_eq!(p.pose.height(),sf(17) as f32);assert_eq!(p.pose.eye(),sf(18) as f32);assert_eq!(p.grounded,source[19]=="true");assert_eq!(source[20]=="true",t==20);exact_server_ticks+=1;
   for partial in [0f32,0.25,0.5,0.75,1.]{let row=&align[&(f(2) as i32,t,partial.to_bits())];let eye=p.death_camera_eye(partial);for k in 0..3{max_eye=max_eye.max((eye[k]-row[4+k].parse::<f64>().unwrap()).abs());}assert_eq!((p.pose.eye(),p.pose.eye()),(row[7].parse().unwrap(),row[8].parse().unwrap()));actual_align_c+=1;}
   // Original Probe uses Player.die rebound; actual ServerPlayer.die and client event do not.
   if [0,5,10,19,20].contains(&t){let file=dir.join(format!("fall-yaw{}-death{}.xyo",v[2],t));w.save(&file,&p).unwrap();let(rw,rp)=World::restore(&file).unwrap();assert_eq!(rw.death_rule,None);assert_eq!(rp.health,0.);assert_eq!(rp.death_cause,Cause::FallHigh);assert_eq!(rp.death_view,DeathView::from_persisted(t,p.death_view.hurt_time));assert_eq!(rp.physical_position(),p.physical_position());assert_eq!(rp.motion_velocity,p.motion_velocity);assert_eq!(rp.death_camera_previous_position,None);assert_eq!(rp.death_camera_eye(0.),rp.death_camera_eye(1.));saves+=1;}
  }
  rows+=1;
 }
 assert_eq!((rows,void_deferred,deaths,saves,exact_server_ticks,generic_bounce_rows),(156,60,3,15,63,9));assert!((generic_bounce_max-0.119600003332).abs()<5e-11,"Unexpected generic Player.die diagnostic bounce {generic_bounce_max}");
 assert_eq!(actual_align_c,315);assert!(max_eye<5e-11,"Original actual source eye interpolation error {max_eye}");println!("source_actual_camera_align315_positions_max={max_eye} old_current_height1_62=true partial0_to1=true");assert!(max_motion<5e-11&&max_server_position<5e-11&&max_server_velocity<5e-11,"Source predeath movement {max_motion}; actual ServerPlayer grounded position {max_server_position}, post-movement velocity {max_server_velocity}");
 println!("actual_native_lethal_fall_source_visual156_ticks_three_yaw_exact_death0_hurt10_dir0_client_dead_ticks20_saved15=true predeath_max={max_motion} actual_server_player_exact_ticks63_source66_positions_max={max_server_position}_post_velocity_max={max_server_velocity} generic_Player_die_bounce_diagnostic9_max={generic_bounce_max} source_void60_deferred=true");
}
#[test]
fn original_death_camera_nbt_transient_duration_and_loaded_matrix_when_supplied(){
 use sha2::{Sha256,Digest};let Ok(path)=std::env::var("XYO_DEATH_CAMERA_REOPEN_REFERENCE")else{return};
 let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"217D111B1A3A062EFC26C4907345BC324B53AD51CA783C81CFFB306746EC6FE5");let mut states=std::collections::BTreeMap::new();let(mut s,mut m,mut n)=(0,0,0);let mut max=0f32;
 for l in std::str::from_utf8(&raw).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();let at=v[1].parse::<u32>().unwrap();match v[0]{
 "S"=>{let view=DeathView{death_time:v[3].parse().unwrap(),hurt_time:v[4].parse().unwrap(),hurt_duration:v[5].parse().unwrap(),hurt_dir:v[6].parse().unwrap()};assert_eq!(view.death_time,at);assert_eq!(v[8].parse::<f32>().unwrap(),0.);if v[2]=="loaded"{let before:DeathView=states[&(at,"before")];assert_eq!(DeathView::from_persisted(before.death_time,before.hurt_time),view);assert_eq!(v[7],"0");}states.insert((at,v[2]),view);s+=1;},
 "M"=>{let view:DeathView=states[&(at,v[2])];let a=effect(true,view.death_time,view.hurt_time,view.hurt_duration,view.hurt_dir,v[3].parse().unwrap(),1.);for i in 0..16{max=max.max((a[i]-v[4+i].parse::<f32>().unwrap()).abs());}m+=1;},
 "N"=>{assert!(v[2].contains(&format!("DeathTime:{at}s")));n+=1;},_=>panic!("Unexpected original camera reopen row {l}")}}
 assert_eq!((s,m,n),(10,20,5));assert!(max<0.000002,"Original loaded camera duration0 matrix mismatch {max}");println!("source_death_camera_nbt10_states20_loaded_matrices5_tags_transient_duration0_exact=true max_matrix={max}");
}

#[test]
fn actual_native_dead_local_player_residual_travel_when_supplied(){
 use crate::world::*;use sha2::{Sha256,Digest};
 let Ok(path)=std::env::var("XYO_LOCAL_PLAYER_DEATH_TRAVEL_REFERENCE")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"BF6295C91E80D0F32B64633D3C888E93E477A4497A3263F065B41C45E3A6F163");
  let combined_raw=std::fs::read(std::env::var("XYO_LOCAL_PLAYER_DEATH_TRAVEL_CAMERA_REFERENCE").expect("Actual source LocalPlayer Camera align required")).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&combined_raw)),"72667953F72C23F75B0D5EC44F54A4BFE52DCC9611B7D43196ED14F5CC17F860");let combined_text=std::str::from_utf8(&combined_raw).unwrap();let mut local_camera=std::collections::BTreeMap::new();let mut source_t=Vec::new();
 for row in combined_text.lines(){let v=row.split('\t').collect::<Vec<_>>();if v[0]=="T"{source_t.push(row);continue;}assert_eq!(v[0],"C");let t=v[2].parse::<u32>().unwrap();let k=v[3].parse::<f32>().unwrap().to_bits();assert!(local_camera.insert((v[1],t,k),v).is_none());}assert_eq!(source_t,std::str::from_utf8(&raw).unwrap().lines().collect::<Vec<_>>());assert_eq!(local_camera.len(),81);let mut actual_camera=0;
let w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;175]});let mut p=w.spawn_survival();let mut rows=0;let mut source_control=0;let mut travel=0;let mut max_pos=0f64;let mut max_vel=0f64;let mut max_eye=0f64;let mut expected_zero=[0.;6];let mut last=[0.;3];
 for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();assert_eq!(v[0],"T");let f=|i:usize|v[i].parse::<f64>().unwrap();let sp:[f64;3]=std::array::from_fn(|i|f(4+i));let sv:[f64;3]=std::array::from_fn(|i|f(7+i));let t=v[3].parse::<u32>().unwrap();
  match v[2]{
   "before"=>{expected_zero=[sp[0],sp[1],sp[2],sv[0],sv[1],sv[2]];assert_eq!(f(10),1.);source_control+=1;},
   "damage_event"|"hp_zero"=>{assert_eq!([sp[0],sp[1],sp[2],sv[0],sv[1],sv[2]],expected_zero);assert_eq!((v[12],v[13]),("10","10"));source_control+=1;},
   "event3"=>{assert_eq!([sp[0],sp[1],sp[2],sv[0],sv[1],sv[2]],expected_zero);assert_eq!(f(10),0.);p=w.spawn_survival();p.health=0.;p.death_view.mark_lethal_fall();p.x=sp[0] as f32;p.y=sp[1] as f32;p.z=sp[2] as f32;p.motion_position=Some(sp);p.motion_velocity=Some(sv);p.grounded=v[19]=="true";last=sp;},
   "travel"=>{w.tick_dead_player(&mut p);assert_eq!(p.death_view.death_time,t);assert_eq!(p.death_view.hurt_time,10-t as u8);travel+=1;},
   _=>panic!("unrecognized source LocalPlayer phase"),
  }
  if matches!(v[2],"event3"|"travel"){assert_eq!(p.health,0.);// Actual isolated source LocalPlayer uses ServerLevel, hence source move authority=false. Original authoritative client recalculates ground on exactly zero Y. Native true clears first ground once, then re-clips.
assert_eq!(p.grounded,if v[1]=="ground"&&v[2]=="travel"&&t==1{false}else{v[19]=="true"});assert_eq!(p.pose,PlayerPose::Standing);assert_eq!(p.pose.eye(),f(18) as f32);for i in 0..3{max_pos=max_pos.max((p.physical_position()[i]-sp[i]).abs());max_vel=max_vel.max((p.motion_velocity.unwrap()[i]-sv[i]).abs());let old=last[i];let expect=old+0.5*(sp[i]-old)+if i==1{p.pose.eye() as f64}else{0.};max_eye=max_eye.max((p.death_camera_eye(0.5)[i]-expect).abs());}for partial in [0f32,0.5,1.]{let row=&local_camera[&(v[1],t,partial.to_bits())];let eye=p.death_camera_eye(partial);for i in 0..3{max_eye=max_eye.max((eye[i]-row[4+i].parse::<f64>().unwrap()).abs());}actual_camera+=1;}last=sp;}
  rows+=1;
 }
 assert_eq!((rows,source_control,travel,actual_camera),(36,9,24,81));assert!(max_pos<5e-11&&max_vel<5e-11&&max_eye<5e-11,"Original actual LocalPlayer direct residual travel source mismatch pos={max_pos} vel={max_vel} eye={max_eye}");println!("source_actual_LocalPlayer_death_event3_3_ground_air_horizontal_cases24_direct_travel_ticks_exact_positions_velocities_max={max_pos}_{max_vel} camera_midpoint_max={max_eye} no_full_client_network_tick_claim=true");
}