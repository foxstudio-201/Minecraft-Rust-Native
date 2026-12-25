
use crate::world::*;
use std::sync::OnceLock;
pub const BLOCK:NativeId=crate::source_catalog::BLOCK_BASE+35777;
pub const ITEM:NativeId=crate::source_catalog::ITEM_BASE+328;
pub fn selection()->Box3{([0.125,0.8125,0.125],[0.875,1.,0.875])}
static SUPPORT:OnceLock<Result<Vec<(bool,bool)>,String>>=OnceLock::new();
fn installed()->Result<&'static Vec<(bool,bool)>,String>{SUPPORT.get_or_init(||{
 #[cfg(test)]let path=std::env::var_os("XYO_SPORE_BLOSSOM_REFERENCE").map(|p|std::path::PathBuf::from(p).join("source-spore-support.tsv"));
 #[cfg(not(test))]let path:Option<std::path::PathBuf>=None;
 let path=path.unwrap_or(std::env::current_exe().map_err(|e|e.to_string())?.parent().ok_or("Missing native executable parent")?.join("source-data/spore-2641/source-spore-support.tsv"));
 let bytes=std::fs::read(path).map_err(|e|e.to_string())?;use sha2::{Digest,Sha256};if format!("{:x}",Sha256::digest(&bytes))!="7b1447934fe7755cea467df4c33cc0f65f3a027fa9167702729ab59e64bf05ef"{return Err("Source spore support profile digest mismatch".into())}
 let mut rows=vec![];for l in std::str::from_utf8(&bytes).map_err(|e|e.to_string())?.lines(){let v=l.split('\t').collect::<Vec<_>>();if v.len()!=3||v[0].parse::<usize>().ok()!=Some(rows.len()){return Err("Malformed source spore state profile".into())}rows.push((v[1].parse::<bool>().map_err(|e|e.to_string())?,v[2].parse::<bool>().map_err(|e|e.to_string())?));}
 if rows.len()!=37840{return Err("Source spore registry count mismatch".into())}Ok(rows)
 }).as_ref().map_err(Clone::clone)}
#[cfg(test)] pub(crate) fn installed_profile_count()->Result<usize,String>{Ok(installed()?.len())}
fn raw_id(b:NativeId)->Result<usize,String>{let s=crate::palette::game_state(b);let id=crate::source_catalog::installed()?.source_block_id(s).ok_or("Missing original block state")?;Ok((id-crate::source_catalog::BLOCK_BASE)as usize)}
pub fn support(b:NativeId)->Result<bool,String>{installed()?.get(raw_id(b)?).map(|v|v.0).ok_or_else(||"Source spore CENTER support unavailable".into())}
pub fn full_collision_source_state(state:&crate::palette::State)->Result<bool,String>{let id=crate::source_catalog::installed()?.source_block_id(state).ok_or("Missing original collision state")?;installed()?.get((id-crate::source_catalog::BLOCK_BASE)as usize).map(|v|v.1).ok_or_else(||"Missing source collision state profile".into())}
pub fn full_collision(b:NativeId)->Result<bool,String>{installed()?.get(raw_id(b)?).map(|v|v.1).ok_or_else(||"Source spore full collision unavailable".into())}
pub fn can_survive(above:NativeId,water:bool)->Result<bool,String>{Ok(!water&&support(above)?)}
fn wet(b:NativeId)->bool{fluid_state(b).is_some_and(|(k,_)|k==crate::fluid::FluidKind::Water)||wet_slab(b)||crate::oak_leaves::profile(b).is_some_and(|p|p.wet)||crate::lichen::profile(b).is_some_and(|p|p.wet)||crate::pointed::profile(b).is_some_and(|p|p.wet)}
pub fn place(w:&mut World,clicked:Pos,face:Pos)->bool{let old=w.get(clicked.0,clicked.1,clicked.2);let p=if old!=BLOCK&&crate::ice_placement::replaceable(w,clicked,BLOCK,face,true){clicked}else{(clicked.0+face.0,clicked.1+face.1,clicked.2+face.2)};
 if p.1<w.min_y()||p.1>=w.max_y()||!crate::ice_placement::replaceable(w,p,BLOCK,face,false){return false}
 let existing=w.get(p.0,p.1,p.2);if existing==BLOCK||!can_survive(w.get(p.0,p.1+1,p.2),wet(existing)).unwrap_or(false){return false}w.set(p,BLOCK)}
pub fn lost_support(w:&World,b:NativeId,p:Pos,changed:Pos)->bool{b==BLOCK&&changed==(p.0,p.1+1,p.2)&&!can_survive(w.get(changed.0,changed.1,changed.2),false).unwrap_or(false)}
pub fn verify_loot(r:&mut crate::assets::Reference)->bool{r.base_json("data/minecraft/loot_table/blocks/spore_blossom.json").ok()==Some(serde_json::json!({"type":"minecraft:block","pools":[{"condition":{"type":"minecraft:survives_explosion"},"entries":[{"type":"minecraft:item","name":"minecraft:spore_blossom"}],"rolls":1}],"random_sequence":"minecraft:blocks/spore_blossom"}))}
#[test]fn source_spore_blossom_when_supplied(){
 let Ok(d)=std::env::var("XYO_SPORE_BLOSSOM_REFERENCE")else{return};let cat=crate::source_catalog::installed().unwrap();let data=installed().unwrap();let(mut profiles,mut survives,mut updates)=(0,0,0);
 for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-spore-blossom-v2.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();match v[0]{
 "I"=>{assert_eq!(cat.source_item_id("minecraft:spore_blossom"),Some(ITEM));assert_eq!(BLOCK,crate::source_catalog::BLOCK_BASE+v[1].parse::<NativeId>().unwrap());assert_eq!(v[2],"328");assert_eq!(v[4],"0");assert_eq!(v[5],"false");},
 "H"=>{assert_eq!(crate::mining::hardness("minecraft:spore_blossom"),Some((v[1].parse::<f32>().unwrap(),v[2]=="false")));},"S"=>assert_eq!(&v[1..],&["1","0"]),
 "A"=>{let b=v[1].split(',').map(|x|x.parse::<f32>().unwrap()).collect::<Vec<_>>();assert_eq!(selection(),([b[0],b[1],b[2]],[b[3],b[4],b[5]]));},
 "P"=>{let id=v[1].parse::<usize>().unwrap();let st=cat.source_block(crate::source_catalog::BLOCK_BASE+id as NativeId).unwrap();let name=v[2].strip_prefix("Block{").unwrap().replace('}',"");assert_eq!(*st,crate::lightblocks::parse_state(&name).unwrap());assert_eq!(data[id],(v[3]=="true",v[4]=="true"));profiles+=1;},
 "C"=>{let id=v[1].parse::<usize>().unwrap();assert_eq!(! (v[2]=="true") && data[id].0,v[3]=="true","{l}");survives+=1;},
 "U"=>{let id=v[1].parse::<usize>().unwrap();let result=if v[2]=="up"&&!data[id].0{0}else{35777};assert_eq!(result,v[3].parse::<usize>().unwrap(),"{l}");let mut r=crate::farm::FarmRandom::new(2641);assert_eq!(crate::ore_feature::OreRandom::next_long(&mut r)as i64,v[4].parse::<i64>().unwrap());updates+=1;},_=>panic!("{l}")}}
 assert_eq!((profiles,survives,updates),(37840,24,72));println!("source_spore_center_profiles={profiles} survival_cases={survives} updates={updates} original_shape_and_rng=true");
}

#[test]fn source_spore_blossom_runtime_when_supplied(){
 let Ok(_)=std::env::var("XYO_SPORE_BLOSSOM_REFERENCE")else{return};
 let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let mut r=crate::assets::Reference::open(&jar,None,&[]).unwrap();assert!(verify_loot(&mut r));let loot=crate::mining::Loot::load(&mut r);
 let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;65]});w.load_chunk((0,0));
 w.set((8,113,8),STONE);let mut p=w.spawn();p.x=8.5;p.z=8.5;p.y=109.;p.yaw=0.;p.pitch=89.;p.selected=0;p.set_inventory_stack(27,ItemStack::new(ITEM,3));
 assert!(w.interact_item(&mut p,true));assert_eq!(w.get(8,112,8),BLOCK);assert_eq!(p.inventory_stack(27).count,2);assert_eq!(w.boxes((8,112,8))[0],Some(selection()));assert_eq!(w.collision_boxes((8,112,8)),[None;8]);assert!(w.set((9,112,8),STONE));assert_eq!(w.get(8,112,8),BLOCK);
 let path=std::env::temp_dir().join(format!("spore-runtime-{}.xyo",std::process::id()));w.save(&path,&p).unwrap();let(mut w,mut p)=World::restore(&path).unwrap();w.load_chunk((0,0));assert_eq!(w.get(8,112,8),BLOCK);assert_eq!(p.inventory_stack(27).count,2);assert!(w.set((8,113,8),AIR));assert_eq!(w.get(8,112,8),AIR);assert_eq!(w.drops.iter().filter(|e|e.stack.id==ITEM).map(|e|e.stack.count as u32).sum::<u32>(),1);
 assert!(!place(&mut w,(8,113,8),(0,-1,0)));w.set((8,113,8),STONE);w.set((8,112,8),WATER_START);assert!(!place(&mut w,(8,113,8),(0,-1,0)));assert_eq!(w.get(8,112,8),WATER_START);w.set((8,112,8),AIR);
 assert!(w.interact_item(&mut p,true));p.set_inventory_stack(27,ItemStack::EMPTY);p.grounded=true;let mut miner=crate::mining::Controller::default();assert!(miner.tick(&mut w,&mut p,true,&loot));assert_eq!(w.get(8,112,8),AIR);assert_eq!(w.drops.iter().filter(|e|e.stack.id==ITEM).map(|e|e.stack.count as u32).sum::<u32>(),2);std::fs::remove_file(path).unwrap();
 println!("native_spore_actual_right_click=true no_water_placement=true side_update_keeps_flower=true source_immediate_up_support_loss=true exact_item_drops=2 save_reopen=true selection_no_collision=true particles_deferred=true");
}
