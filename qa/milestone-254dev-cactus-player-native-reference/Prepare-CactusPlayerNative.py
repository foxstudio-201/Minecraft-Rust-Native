import pathlib,sys,re
s=pathlib.Path(sys.argv[1])
p=s/'main.rs';t=p.read_text();p.write_text(t+'\nmod entity_inside;\nmod cactus_player_damage;\n')
for p in s.glob('*.rs'):
 t=p.read_text()
 n=re.sub(r'(?m)^(\s*)food_timer: 0,',r'\1food_timer: 0,\n\1damage: Default::default(),',t)
 if n!=t:p.write_text(n)
p=s/'world.rs';t=p.read_text()
t=t.replace('    pub food_timer: u8,','    pub food_timer: u8,\n    pub damage: crate::cactus_player_damage::DamageState,',1)
t=t.replace('                food_timer,\n                air,','                food_timer,\n                damage: crate::cactus_player_damage::DamageState{hurt_time,..Default::default()},\n                air,',1)
t=t.replace('        let mut food_timer = 0u8;','        let mut food_timer = 0u8;\n        let mut hurt_time=0u8;',1)
needle='        let mut hotbar = HOTBAR;';assert needle in t;t=t.replace(needle,'''        // Original HurtTime is persisted; LivingEntity damageCooldownTime and
        // lastHurt are transient after NBT reload.
        if it.clone().next().is_some_and(|line|line.starts_with("hurt_time ")) {
            let row=it.next().ok_or_else(invalid)?.split_whitespace().collect::<Vec<_>>();
            if row.len()!=2 {return Err(invalid());}
            hurt_time=row[1].parse().map_err(|_|invalid())?;
            if hurt_time>10{return Err(invalid());}
        }
'''+needle,1)
needle='        s.push_str(&format!(\n            "hotbar {}\\n",';assert needle in t;t=t.replace(needle,'''        if p.damage.hurt_time>0 {s.push_str(&format!("hurt_time {}\\n",p.damage.hurt_time));}
'''+needle,1)
needle='        let sprint = sprint && p.food > 6;';assert needle in t;t=t.replace(needle,'        p.damage.tick();\n'+needle,1)
needle='        let after = crate::travel::immersion_pose(self, state.pos, state.velocity, state.pose);';assert needle in t;t=t.replace(needle,'''        crate::cactus_player_damage::contact(self,p,pos,state.pos,state.move_requested,state.pose,false);
'''+needle,1)
p.write_text(t)
# Preserve actual requested collision axis order for entity-inside traversal.
for f in ['travel.rs','world.rs','powder.rs']:
 p=s/f;t=p.read_text()
 if f=='travel.rs':
  t=t.replace('    pub pos: [f64; 3],','    pub pos: [f64; 3],\n    pub move_requested: Option<[f64;3]>,',1)
  t=t.replace('    let moved = crate::collision::resolve_snow(', '    state.move_requested=Some(d);\n    let moved = crate::collision::resolve_snow(',1)
 # fields in Travel literal, insert after opening only, no impls.
 t=re.sub(r'(?m)(\bTravel \{\n)(\s+)(pos[:,])',r'\1\2move_requested:None,\n\2\3',t)
 p.write_text(t)
p=s/'cactus_player_damage.rs';p.write_text('''//! Source 26.4.1 LivingEntity same-damage cooldown and cactus contact, unarmored Player scope.
use crate::world::*;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct DamageState{pub cooldown:u8,pub hurt_time:u8,pub last:f32}
impl DamageState{
 pub fn tick(&mut self){self.cooldown=self.cooldown.saturating_sub(1);self.hurt_time=self.hurt_time.saturating_sub(1);}
 pub fn hit(&mut self,amount:f32)->f32{
   if self.cooldown>10 {if amount<=self.last{return 0.;}let d=amount-self.last;self.last=amount;d}
   else {self.last=amount;self.cooldown=20;self.hurt_time=10;amount}
 }
}
pub fn contact(w:&World,p:&mut Player,from:[f64;3],to:[f64;3],requested:Option<[f64;3]>,pose:PlayerPose,creative:bool){
 if creative||p.health<=0.{return;}
 for pos in crate::entity_inside::trace_motion(from,to,requested,0.6f32 as f64,pose.height()as f64){
  if p.health<=0.{break;}
  if crate::cactus::is_cactus(w.get(pos.0,pos.1,pos.2)){
   let d=p.damage.hit(1.);
   if d>0.{p.health=(p.health-d).max(0.);p.exhaustion=(p.exhaustion+0.1f32).min(40.);}
  }
 }
}
#[test]fn source_cactus_player_movement_when_supplied(){
 let Ok(dir)=std::env::var("XYO_CACTUS_PLAYER_MOVEMENT_REFERENCE")else{return;};
 let txt=std::fs::read_to_string(std::path::Path::new(&dir).join("source-cactus-player-movement.tsv")).unwrap();
 let mut scene=None;let(mut moves,mut reload_rows,mut reopen)=(0,0,0);
 for l in txt.lines(){let v=l.split('\\t').collect::<Vec<_>>();let f=|i:usize|v[i].parse::<f64>().unwrap();let moving=v[0]=="M";let tick=v[if moving{4}else{3}].parse::<u32>().unwrap();
 if tick==0{
  let b=crate::source_catalog::BLOCK_BASE+v[1].parse::<u32>().unwrap();
  let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;65]});w.load_chunk((0,0));
  for x in 5..=11{for z in 5..=11{w.set((x,110,z),STONE);for y in 111..=114{w.set((x,y,z),AIR);}}}
  w.set((8,111,8),b);let mut p=w.spawn();let pos=if moving{[f(5),f(6),f(7)]}else{[7.7625,111.,8.5]};p.motion_position=Some(pos);p.motion_velocity=Some([0.;3]);p.x=pos[0]as f32;p.y=pos[1]as f32;p.z=pos[2]as f32;scene=Some((w,p,false));
 }
 let(w,p,collided)=scene.as_mut().unwrap();
 if moving{
   let pos=p.physical_position();for i in 0..3{assert!((pos[i]-f(5+i)).abs()<2e-8,"{l} actual={pos:?}");}
   assert_eq!(*collided,v[12]=="true","{l} collision");assert_eq!(p.health,f(8)as f32,"{l} health");assert_eq!(p.damage.cooldown,v[9].parse::<u8>().unwrap(),"{l} cooldown");assert_eq!(p.damage.hurt_time,v[10].parse::<u8>().unwrap(),"{l} hurt");assert!((p.exhaustion-f(11)as f32).abs()<1e-7,"{l} exhaustion");
   if tick<30{p.damage.tick();let d=[0.12,0.,0.];let pos=p.physical_position();let bounds=crate::collision::Bounds::player(pos[0],pos[1],pos[2]);let moved=crate::collision::resolve(w,bounds,d,false,0.6);let to=std::array::from_fn(|i|pos[i]+moved[i]);*collided=(moved[0]-d[0]).abs()>=0.000009999999747378752;contact(w,p,pos,to,Some(d),PlayerPose::Standing,v[2]=="CREATIVE");p.motion_position=Some(to);}
   moves+=1;
 }else {
   if v[2]=="1"&&tick==5{let path=std::env::temp_dir().join(format!("cactus-player-{}-isolated.xyo",std::process::id()));w.save(&path,p).unwrap();let (mut restored,actor)=World::restore(&path).unwrap();restored.load_chunk((0,0));*w=restored;*p=actor;std::fs::remove_file(path).unwrap();reopen+=1;}
   assert_eq!(p.health,f(4)as f32,"{l} health");assert_eq!(p.damage.cooldown,v[5].parse::<u8>().unwrap(),"{l} cooldown");assert_eq!(p.damage.hurt_time,v[6].parse::<u8>().unwrap(),"{l} hurt");assert!((p.exhaustion-f(7)as f32).abs()<1e-7,"{l} exhaustion");
   if tick<22{p.damage.tick();let pos=p.physical_position();contact(w,p,pos,pos,None,PlayerPose::Standing,false);}
   reload_rows+=1;
 }
 }
 assert_eq!((moves,reload_rows,reopen),(372,92,2));println!("source_cactus_player_movement exact_rows={moves} save_reload_rows={reload_rows} original_cooldown_reset_and_hurt_time_preserve={reopen} survival_creative_negative_and_collision_exact=true");
}
''')
