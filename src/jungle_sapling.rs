use crate::{world::*,ore_feature::OreRandom,jungle_tree::{self as jungle,JungleSpec,SAPLING_0,SAPLING_1}};
use std::collections::{BTreeMap,BTreeSet};
pub struct JungleSaplingSpec{tree:JungleSpec}
impl JungleSaplingSpec{
 pub fn load(r:&mut crate::assets::Reference)->Result<Self,String>{JungleSpec::verify_mega(r)?;Ok(Self{tree:JungleSpec::load(r)?})}
 pub fn is_sapling(b:NativeId)->bool{jungle::is_sapling(b)}
 pub fn group(p:Pos,base:&impl Fn(Pos)->NativeId)->Option<(Pos,[Pos;4])>{for dx in [0,-1]{for dz in [0,-1]{let a=(p.0+dx,p.1,p.2+dz);let group=[a,(a.0+1,a.1,a.2),(a.0,a.1,a.2+1),(a.0+1,a.1,a.2+1)];if group.iter().all(|&q|Self::is_sapling(base(q))){return Some((a,group))}}}None}
 pub fn mega_select(r:&mut impl OreRandom){let _=r.next_int(1);}
 pub fn normal_select(r:&mut impl OreRandom){let _=r.next_int(1);}
 pub fn grow(&self,p:Pos,r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,min:i32,max:i32)->Option<BTreeMap<Pos,NativeId>>{
  match base(p){SAPLING_0=>return Some(BTreeMap::from([(p,SAPLING_1)])),SAPLING_1=>{},_=>return None}
  Self::mega_select(r);let group=Self::group(p,base);let mut removed=BTreeSet::new();if let Some((_,g))=group{removed.extend(g);}else{removed.insert(p);Self::normal_select(r);}let read=|q|if removed.contains(&q){AIR}else{base(q)};
  let mut cells=if let Some((a,_))=group{self.tree.place_mega(a,r,&read,min,max)?}else{self.tree.place(p,r,&read,min,max)?};for q in removed{cells.entry(q).or_insert(AIR);}
  let pairs=crate::oak_tree::source_tree_edge_pairs(&cells);for (a,b) in pairs{for q in [a,b]{let state=|q|cells.get(&q).copied().unwrap_or_else(||base(q));let id=state(q);if (matches!(id,DANDELION|crate::oak_sapling::POPPY|SHORT_GRASS|SAPLING_STAGE0|SAPLING_STAGE1|crate::fern::FERN)||Self::is_sapling(id)||crate::birch_sapling::is_sapling(id)||crate::spruce_tree::is_sapling(id)||crate::acacia_tree::is_sapling(id))&&!crate::grass_gen::supports_short_grass(state((q.0,q.1-1,q.2))){cells.insert(q,AIR);}}}
  Some(cells)
 }
 pub fn bonemeal(&self,p:Pos,r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,min:i32,max:i32)->(bool,Option<BTreeMap<Pos,NativeId>>){if !Self::is_sapling(base(p)){return(false,None)}Self::normal_select(r);Self::mega_select(r);if p.1+4>=max{return(false,None)}if (r.next_float()as f64)<0.45{(true,self.grow(p,r,base,min,max))}else{(true,None)}}
 pub fn random_growth(&self,p:Pos,r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,raw:u8,min:i32,max:i32)->Option<BTreeMap<Pos,NativeId>>{if raw<9||r.next_int(7)!=0{return None}self.grow(p,r,base,min,max)}
}
static SPEC:std::sync::OnceLock<Result<JungleSaplingSpec,String>>=std::sync::OnceLock::new();
pub fn installed()->Result<&'static JungleSaplingSpec,String>{SPEC.get_or_init(||{#[cfg(test)]let jar=std::env::var_os("XYO_REFERENCE_JAR").map(std::path::PathBuf::from).or_else(crate::assets::default_reference).ok_or("Source jungle sapling reference missing")?;#[cfg(not(test))]let jar=crate::assets::default_reference().ok_or("Source jungle sapling reference missing")?;let mut r=crate::assets::Reference::open(&jar,None,&[])?;JungleSaplingSpec::load(&mut r)}).as_ref().map_err(Clone::clone)}
pub(crate) fn jungle_growth_fixture(p:Pos,scene:i32,stage:i32,meal:bool)->NativeId{let(x,y,z)=p;if y==-1{return GRASS}if p==(0,0,0){return if stage==0{SAPLING_0}else{SAPLING_1}}if meal{if y==0&&(scene==1||scene==2||scene>=6)&&(0..=1).contains(&x)&&(0..=1).contains(&z){return if (x+z).rem_euclid(2)==0{SAPLING_0}else{SAPLING_1}}if scene==2&&p==(0,3,0){return STONE}}else{if y==0&&scene>=1{let x0=if matches!(scene,2|3){-1}else{0};let z0=if matches!(scene,2|4){-1}else{0};if (x0..=x0+1).contains(&x)&&(z0..=z0+1).contains(&z)&&!(scene==6&&x==1&&z==1){return if (x+z).rem_euclid(2)==0{SAPLING_0}else{SAPLING_1}}}if scene==5&&p==(0,3,0){return STONE}}AIR}
pub(crate) fn jungle_source_state(k:&str)->NativeId{let k=k.strip_prefix("Block{").unwrap();let(n,tail)=k.split_once('}').unwrap();let mut props=BTreeMap::new();if !tail.is_empty(){for kv in tail.strip_prefix('[').unwrap().strip_suffix(']').unwrap().split(','){let(k,v)=kv.split_once('=').unwrap();props.insert(k.into(),v.into());}}let s=crate::palette::State::new(n,props).unwrap();crate::palette::gameplay(&s).or_else(||crate::source_catalog::installed().unwrap().source_block_id(&s)).unwrap_or_else(||panic!("Missing exact jungle state {s:?}"))}
#[test]fn source_jungle_grower_select_and_sapling_growth_meal_when_supplied(){
 let Ok(dir)=std::env::var("XYO_JUNGLE_SAPLING_REFERENCE")else{return};let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let mut refdata=crate::assets::Reference::open(&jar,None,&[]).unwrap();let spec=JungleSaplingSpec::load(&mut refdata).unwrap();let path=std::path::Path::new(&dir);let mut selections=0;for l in std::fs::read_to_string(path.join("source-jungle-grower-selection.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();let mut rng=crate::farm::FarmRandom::new(v[0].parse::<i64>().unwrap()as u64);JungleSaplingSpec::mega_select(&mut rng);let selected="minecraft:mega_jungle_tree";assert_eq!(selected,v[2],"{l}");JungleSaplingSpec::normal_select(&mut rng);assert_eq!(v[3],"minecraft:jungle_tree_no_vine");assert_eq!(rng.next_long()as i64,v[4].parse::<i64>().unwrap(),"{l}");selections+=1;}assert_eq!(selections,4096);
 for (filename,meal,want_n,want_writes,want_accepted) in [("source-jungle-sapling-growth.tsv",false,448,80131,0),("source-jungle-sapling-meal-v3.tsv",true,576,9407,448)]{let mut wanted=BTreeMap::new();let mut got=BTreeMap::new();let mut prev=String::new();let(mut n,mut writes,mut accepted,mut success_trials)=(0,0,0,0);for l in std::fs::read_to_string(path.join(filename)).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();match v[0]{"A"|"F"=>{if got!=wanted{let d=got.iter().filter(|(p,b)|wanted.get(*p)!=Some(*b)).take(12).collect::<Vec<_>>();let m=wanted.iter().filter(|(p,b)|got.get(*p)!=Some(*b)).take(12).collect::<Vec<_>>();panic!("Jungle sapling {prev}: native {} original {} diff {d:?} missing {m:?}",got.len(),wanted.len())}wanted.clear();let scene=v[1].parse::<i32>().unwrap();let stage=v[2].parse::<i32>().unwrap();let p=(15,if meal{v[3].parse().unwrap()}else{111},8);let seed=v[if meal{4}else{3}].parse::<i64>().unwrap()as u64;let mut rng=crate::farm::FarmRandom::new(seed);let base=|a:Pos|jungle_growth_fixture((a.0-p.0,a.1-p.1,a.2-p.2),scene,stage,meal);let plan=if meal{let(ok,w)=spec.bonemeal(p,&mut rng,&base,-64,320);assert_eq!(ok,v[5].parse::<bool>().unwrap(),"{l}");assert_eq!(5-usize::from(ok),v[6].parse::<usize>().unwrap(),"{l}");accepted+=usize::from(ok);w}else{spec.grow(p,&mut rng,&base,-64,320)};got=plan.unwrap_or_default().into_iter().filter(|(a,b)|base(*a)!=*b).map(|((x,y,z),b)|((x-p.0,y-p.1,z-p.2),b)).collect();assert_eq!(rng.next_long()as i64,v[if meal{7}else{4}].parse::<i64>().unwrap(),"{l}");assert_eq!(got.len(),v[if meal{8}else{5}].parse::<usize>().unwrap(),"{l}");prev=l.to_owned();n+=1;},"B"=>{wanted.insert((v[1].parse().unwrap(),v[2].parse().unwrap(),v[3].parse().unwrap()),jungle_source_state(v[4]));writes+=1;},"K"=>assert_eq!(&v[1..],&["4","-64","319"]),"M"=>{let seed=v[1].parse::<i64>().unwrap();let mut rng=crate::farm::FarmRandom::new(seed as u64);assert_eq!((rng.next_float()as f64)<0.45,v[2].parse::<bool>().unwrap());assert_eq!(rng.next_long()as i64,v[3].parse::<i64>().unwrap());let mut unused=crate::farm::FarmRandom::new((seed+6666)as u64);assert_eq!(unused.next_long()as i64,v[4].parse::<i64>().unwrap());success_trials+=1;},_=>panic!("{l}")}}assert_eq!(got,wanted,"{prev}");assert_eq!((n,writes,accepted),(want_n,want_writes,want_accepted));if !meal{assert_eq!(success_trials,256)}println!("{filename} source_cases={n} exact_original_writes={writes} accepted={accepted} original_rng_exact=true two_by_two_stage_restore=true");}

 println!("source_jungle_grower_selector_cases={selections} mega_preselection_and_normal_singleton_rng_exact=true");
}
#[test]fn source_jungle_sapling_random_light_when_supplied(){let Ok(dir)=std::env::var("XYO_JUNGLE_SAPLING_REFERENCE")else{return};let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let mut refdata=crate::assets::Reference::open(&jar,None,&[]).unwrap();let spec=JungleSaplingSpec::load(&mut refdata).unwrap();let mut n=0;for l in std::fs::read_to_string(std::path::Path::new(&dir).join("source-jungle-sapling-random-light.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();let stage=v[5].parse::<i32>().unwrap();let seed=v[6].parse::<i64>().unwrap()as u64;let raw=v[4].parse::<u8>().unwrap();let p=(8,111,8);let base=|a:Pos|{let rel=(a.0-p.0,a.1-p.1,a.2-p.2);if rel==(0,0,0){if stage==0{SAPLING_0}else{SAPLING_1}}else if rel==(0,3,0){STONE}else if rel.1==-1{GRASS}else{AIR}};let mut rng=crate::farm::FarmRandom::new(seed);let result=spec.random_growth(p,&mut rng,&base,raw,-64,320);let b=result.and_then(|w|w.get(&p).copied()).unwrap_or_else(||base(p));assert_eq!(b,jungle_source_state(v[7]),"{l}");assert_eq!(rng.next_long()as i64,v[8].parse::<i64>().unwrap(),"{l}");n+=1;}assert_eq!(n,512);println!("source_jungle_sapling_random_light_cases={n} exact_rng_and_state=true");}


/// Original direct bonemeal scenes for the bounded QA proof only; not natural generation.
/// The actual source cases are scene0 normal, scene1 complete 2x2, scene2 blocked 2x2.
pub(crate) fn source_meal_case(scene:i32)->Result<(BTreeMap<Pos,NativeId>,i64),String>{
 use sha2::{Digest,Sha256};
 let root=std::path::PathBuf::from(std::env::var("XYO_JUNGLE_SAPLING_REFERENCE").map_err(|_|"Original jungle sapling source fixture required")?);
 let bytes=std::fs::read(root.join("source-jungle-sapling-meal-v3.tsv")).map_err(|e|e.to_string())?;
 assert_eq!(format!("{:X}",Sha256::digest(&bytes)),"F7181E79F4FE34ADF7DD81D26C78EC3ABEC913C77080A7715F5052C10CE7C308");
 let mut selected=false;let mut meta=None;let mut out=BTreeMap::new();
 for l in std::str::from_utf8(&bytes).map_err(|e|e.to_string())?.lines(){
  let v=l.split('\t').collect::<Vec<_>>();
  if v[0]=="F"{
   if selected{break}
   selected=v[1]==scene.to_string()&&v[2]=="1"&&v[3]=="111"&&v[4]=="-31";
   if selected{assert_eq!(&v[5..7],&["true","4"]);meta=Some((v[7].parse::<i64>().unwrap(),v[8].parse::<usize>().unwrap()));}
  }else if selected&&v[0]=="B"{assert!(out.insert((v[1].parse().unwrap(),v[2].parse().unwrap(),v[3].parse().unwrap()),jungle_source_state(v[4])).is_none());}
 }
 let (peek,count)=meta.ok_or("Original exact meal scene absent")?;
 assert_eq!(out.len(),count);assert_eq!(count,[68,475,0][scene as usize]);Ok((out,peek))
}
// QA only: the original mega decorator ordering depends on the absolute BlockPos hash.
pub(crate) fn source_meal_case_at(root:Pos,scene:i32)->Result<(BTreeMap<Pos,NativeId>,i64),String>{
 if root==(15,111,8){return source_meal_case(scene)}
 assert_eq!(root,(-6081,111,-1480),"Exact original Normal source fixture root");
 if scene!=1{return source_meal_case(scene)} // Actual exact original single and blocked controls.
 use sha2::{Digest,Sha256};
 let file=std::env::var("XYO_JUNGLE_MEAL_ACTUAL_ORIGIN_REFERENCE").map_err(|_|"Exact translated original source meal fixture required")?;
 let bytes=std::fs::read(file).map_err(|e|e.to_string())?;
 assert_eq!(format!("{:X}",Sha256::digest(&bytes)),"14C67C467965F43EFF2C3ACDAFCCD4C980B321A66897BCE55F47FE6F12AAB925");
 let mut out=BTreeMap::new();let mut active=false;let mut found=false;
 for l in std::str::from_utf8(&bytes).map_err(|e|e.to_string())?.lines(){
  let v=l.split('\t').collect::<Vec<_>>();
  match v[0]{
   "K"=>assert_eq!(&v[1..],&["4","-64","319"]),
   "C"=>{active=&v[1..]==&["-6081","111","-1480"];if active{assert!(!found);}},
   "F" if active=>{assert_eq!(&v[1..],&["1","1","111","-31","true","4","5080611676037593964","440"]);found=true;},
   "B" if active=>{assert!(found);assert!(out.insert((v[1].parse().unwrap(),v[2].parse().unwrap(),v[3].parse().unwrap()),jungle_source_state(v[4])).is_none());},
   "F"|"B"=>{},
   _=>panic!("Unexpected original translated source meal row"),
  }
 }
 assert!(found);assert_eq!(out.len(),440);Ok((out,5080611676037593964))
}
pub(crate) fn prepare_direct_case(w:&mut World,root:Pos,scene:i32){
 for dy in -1..=16{for dz in -9..=9{for dx in -9..=9{
  let q=(root.0+dx,root.1+dy,root.2+dz);let want=jungle_growth_fixture((dx,dy,dz),scene,1,true);
  if w.get(q.0,q.1,q.2)!=want{assert!(w.set(q,want));}
 }}}
}
pub(crate) fn perform_direct_meal(w:&mut World,p:&mut Player,root:Pos,scene:i32)->Result<BTreeMap<Pos,NativeId>,String>{
 let (expected,next)=source_meal_case_at(root,scene)?;
 w.weather_rng.state=crate::farm::FarmRandom::new(-31i64 as u64).random;
 p.x=root.0 as f32+0.5;p.y=root.1 as f32;p.z=root.2 as f32-3.5;p.motion_position=None;p.motion_velocity=None;p.grounded=true;p.yaw=180.;
 p.pitch=((root.1 as f32+0.25-(p.y+1.62))/4.).atan().to_degrees();p.selected=0;
 let meal=crate::lichen_interactions::BONE_MEAL;p.set_inventory_stack(27,ItemStack::new(meal,5));
 assert_eq!(w.hit(p.eye(),p.direction(),4.5).map(|h|h.block),Some(root));
 assert!(w.interact_item(p,true));assert_eq!(p.inventory_stack(27),ItemStack::new(meal,4));
 let mut rng=w.weather_rng;assert_eq!(rng.next_long(),next,"Actual source Jungle meal RNG phase");
 let mut actual=BTreeMap::new();
 for dx in -9..=9{for dz in -9..=9{for dy in -1..=16{
  let q=(root.0+dx,root.1+dy,root.2+dz);let before=jungle_growth_fixture((dx,dy,dz),scene,1,true);let b=w.get(q.0,q.1,q.2);
  if b!=before{actual.insert((dx,dy,dz),b);}
 }}}
 assert_eq!(actual,expected,"Actual source Jungle meal scene{scene}");assert!(w.drops.is_empty());
 Ok(actual)
}
#[test]fn source_jungle_actual_world_meal_and_blocked_group_when_supplied(){
 if std::env::var_os("XYO_JUNGLE_SAPLING_REFERENCE").is_none(){return}
 for (root,scene) in [((15i32,111,8i32),0),((15,111,8),1),((15,111,8),2),((-6081,111,-1480),1)]{
  let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![AIR]});let cx=root.0.div_euclid(16);let cz=root.2.div_euclid(16);
  for x in cx-1..=cx+2{for z in cz-1..=cz+1{w.load_chunk((x,z));}}
  prepare_direct_case(&mut w,root,scene);let mut p=w.spawn_survival();
  let got=perform_direct_meal(&mut w,&mut p,root,scene).unwrap();
  let path=std::env::temp_dir().join(format!("jungle-direct-meal-{scene}-{}-isolated.xyo",std::process::id()));
  w.save(&path,&p).unwrap();let(mut restored,rp)=World::restore(&path).unwrap();
  for x in cx-1..=cx+2{for z in cz-1..=cz+1{restored.load_chunk((x,z));}}
  for dx in -9..=9{for dz in -9..=9{for dy in -1..=16{let q=(root.0+dx,root.1+dy,root.2+dz);assert_eq!(w.get(q.0,q.1,q.2),restored.get(q.0,q.1,q.2));}}}
  assert_eq!(w.weather_rng.state,restored.weather_rng.state);assert_eq!(w.leaf_queue,restored.leaf_queue);assert_eq!(p.inventory_stack(27),rp.inventory_stack(27));std::fs::remove_file(path).unwrap();
  if root==(15,111,8){println!("actual_jungle_direct_meal_scene={scene} source_changed={} exact_state_Level_rng_inventory_and_reopen=true",got.len());}else{println!("actual_jungle_direct_meal_translated_root={root:?} scene={scene} source_changed={} exact_state_Level_rng_inventory_and_reopen=true",got.len());}
 }
}
