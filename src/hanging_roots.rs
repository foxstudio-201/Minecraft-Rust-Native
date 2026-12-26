use crate::{world::*,source_catalog::{BLOCK_BASE,ITEM_BASE}};
use std::sync::OnceLock;
pub const WET:NativeId=BLOCK_BASE+35886;
pub const DRY:NativeId=BLOCK_BASE+35887;
pub const DIRT:NativeId=BLOCK_BASE+35888;
pub const ITEM:NativeId=ITEM_BASE+349;
pub fn wet(b:NativeId)->bool{b==WET}
pub fn is_root(b:NativeId)->bool{b==WET||b==DRY}
pub fn state(wet:bool)->NativeId{if wet{WET}else{DRY}}
pub fn selection()->Box3{([0.125,0.625,0.125],[0.875,1.,0.875])}
pub fn state_id(s:&crate::palette::State)->Option<NativeId>{match s.name.as_str(){"minecraft:rooted_dirt" if s.properties.is_empty()=>Some(DIRT),"minecraft:hanging_roots" if s.properties.len()==1=>Some(state(s.properties.get("waterlogged")?.parse().ok()?)),_=>None}}
fn read_table()->Result<String,String>{
 #[cfg(test)]let path=std::env::var_os("XYO_HANGING_ROOTS_REFERENCE").map(|p|std::path::PathBuf::from(p).join("source-hanging-roots.tsv"));
 #[cfg(not(test))]let path:Option<std::path::PathBuf>=None;
 let path=path.unwrap_or(std::env::current_exe().map_err(|e|e.to_string())?.parent().ok_or("Native executable parent missing")?.join("source-data/hanging-roots-2641/source-hanging-roots.tsv"));
 let b=std::fs::read(path).map_err(|e|e.to_string())?;use sha2::{Sha256,Digest};if format!("{:x}",Sha256::digest(&b))!="7ac3eff58377b213bc3aa03a01faa2ad71262f57f69dc9fb7c2fa8029efd8756"{return Err("Original hanging roots support table hash mismatch".into())}String::from_utf8(b).map_err(|e|e.to_string())
}
static SUPPORT:OnceLock<Result<Vec<bool>,String>>=OnceLock::new();
fn table()->Result<&'static Vec<bool>,String>{SUPPORT.get_or_init(||{
 let mut out=Vec::new();for l in read_table()?.lines().filter(|l|l.starts_with("P\t")){let v=l.split('\t').collect::<Vec<_>>();if v.len()!=4||v[1].parse::<usize>().ok()!=Some(out.len()){return Err("Original source support profile row mismatch".into())}out.push(v[3].parse::<bool>().map_err(|e|e.to_string())?)}
 if out.len()!=37840{return Err("Original source support profile count mismatch".into())}Ok(out)
 }).as_ref().map_err(Clone::clone)}
pub fn installed_profile_count()->Result<usize,String>{Ok(table()?.len())}
pub fn support(b:NativeId)->Result<bool,String>{let raw=if b>=BLOCK_BASE{b}else{crate::source_catalog::installed()?.source_block_id(crate::palette::game_state(b)).ok_or("Missing original state id")?};table()?.get((raw-BLOCK_BASE)as usize).copied().ok_or("Hanging roots support out of registry".into())}
pub fn update(b:NativeId,above:NativeId,up:bool)->Result<(NativeId,bool),String>{assert!(is_root(b));if up&&!support(above)?{Ok((AIR,false))}else{Ok((b,wet(b)))}}
pub fn bonemeal_target(y:i32,min:i32,below:NativeId)->bool{y>min&&below==AIR}
pub fn loot(b:NativeId,shears:bool)->ItemStack{if is_root(b)&&shears{ItemStack::new(ITEM,1)}else{ItemStack::EMPTY}}
#[test]fn source_hanging_roots_direct_when_supplied(){let Ok(_)=std::env::var("XYO_HANGING_ROOTS_REFERENCE")else{return};let cat=crate::source_catalog::installed().unwrap();let parse=|s:&str|crate::lightblocks::parse_state(&s.strip_prefix("Block{").unwrap().replace('}',"")).unwrap();let mut count=0;let mut shapes=0;let mut support_count=0;let mut updates=0;let mut meals=0;assert_eq!(cat.source_item_id("minecraft:hanging_roots"),Some(ITEM));assert_eq!(cat.source_block_id(&crate::lightblocks::parse_state("minecraft:rooted_dirt").unwrap()),Some(DIRT));
 for l in read_table().unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();match v[0]{"I"=>{let b=BLOCK_BASE+v[1].parse::<NativeId>().unwrap();assert_eq!(state_id(&parse(v[3])),Some(b));assert_eq!(&v[4..],&["0","false","0.0","false"]);count+=1},"S"=>{assert_eq!(&v[2..],&["1","0"]);},"A"=>{let a=v[1].split(',').map(|x|x.parse::<f32>().unwrap()).collect::<Vec<_>>();let box3=selection();assert_eq!(&a[..3],&box3.0);assert_eq!(&a[3..],&box3.1);shapes+=1},"P"=>{let b=BLOCK_BASE+v[1].parse::<NativeId>().unwrap();assert_eq!(cat.source_block_id(&parse(v[2])),Some(b));assert_eq!(support(b).unwrap(),v[3]=="true");support_count+=1;},"U"=>{let a=BLOCK_BASE+v[1].parse::<NativeId>().unwrap();let b=BLOCK_BASE+v[2].parse::<NativeId>().unwrap();assert_eq!(support(a).unwrap(),v[4]=="true");let (result,tick)=update(b,a,v[3]=="up").unwrap();let raw=if result==AIR{0}else{result-BLOCK_BASE};assert_eq!(raw,v[5].parse::<u32>().unwrap(),"{l}");assert_eq!(usize::from(tick),v[6].parse::<usize>().unwrap(),"{l}");assert_eq!(crate::weather::LegacyWeatherRng::seeded(2641).next_long(),v[7].parse::<i64>().unwrap());updates+=1;}
 "M"=>{let y=v[1].parse::<i32>().unwrap();let below=v[2].parse::<u32>().unwrap();let seed=v[3].parse::<i64>().unwrap();let ok=bonemeal_target(y,-64,if below==0{AIR}else{BLOCK_BASE+below});assert_eq!(ok,v[4]=="true","{l}");assert_eq!(5-usize::from(ok),v[5].parse::<usize>().unwrap());let result=v[6].parse::<u32>().unwrap();if ok{assert_eq!(result,DRY-BLOCK_BASE)}else if y>-64{assert_eq!(result,below)}else{assert!(cat.source_block(BLOCK_BASE+result).unwrap().name.ends_with("air"));}assert_eq!(crate::weather::LegacyWeatherRng::seeded(seed as u64).next_long(),v[7].parse::<i64>().unwrap(),"{l}");meals+=1},_=>panic!("{l}")}}
 assert_eq!((count,shapes,support_count,updates,meals),(2,2,37840,156,117));println!("source_hanging_roots_states={count} full_face_support_states={support_count} update_tick_cases={updates} rooted_dirt_bonemeal_cases={meals} exact_rng=true");
}

pub fn place(w:&mut World,clicked:Pos,face:Pos)->bool{
 let p=if crate::ice_placement::replaceable(w,clicked,DRY,face,true){clicked}else{(clicked.0+face.0,clicked.1+face.1,clicked.2+face.2)};
 if p.1<w.min_y()||p.1>=w.max_y()||!crate::ice_placement::replaceable(w,p,DRY,face,false){return false}
 let existing=w.get(p.0,p.1,p.2);let above=w.get(p.0,p.1+1,p.2);
 if !support(above).unwrap_or(false){return false}
 w.set(p,state(matches!(fluid_state(existing),Some((crate::fluid::FluidKind::Water,0)))))
}
pub fn fertilize(w:&mut World,p:Pos)->bool{let below=(p.0,p.1-1,p.2);if w.get(p.0,p.1,p.2)!=DIRT||!bonemeal_target(p.1,w.min_y(),w.get(below.0,below.1,below.2)){return false}w.set(below,DRY)}
pub fn verify_loot(r:&mut crate::assets::Reference)->bool{
 let root=serde_json::json!({"type":"minecraft:block","pools":[{"condition":"minecraft:tool/can_shear","entries":[{"type":"minecraft:item","name":"minecraft:hanging_roots"}],"rolls":1}],"random_sequence":"minecraft:blocks/hanging_roots"});
 let dirt=serde_json::json!({"type":"minecraft:block","pools":[{"condition":{"type":"minecraft:survives_explosion"},"entries":[{"type":"minecraft:item","name":"minecraft:rooted_dirt"}],"rolls":1}],"random_sequence":"minecraft:blocks/rooted_dirt"});
 r.base_json("data/minecraft/loot_table/blocks/hanging_roots.json").ok()==Some(root)&&r.base_json("data/minecraft/loot_table/blocks/rooted_dirt.json").ok()==Some(dirt)
}
#[test]fn source_hanging_roots_placement_loot_runtime_when_supplied(){let Ok(d)=std::env::var("XYO_HANGING_ROOTS_RUNTIME_REFERENCE")else{return};let cat=crate::source_catalog::installed().unwrap();let(mut placement,mut removals,mut loot_count,mut wears)=(0,0,0,0);let mut reference=crate::assets::Reference::open(&std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),None,&[]).unwrap();assert!(verify_loot(&mut reference));
 for l in std::fs::read_to_string(std::path::Path::new(&d).join("source-hanging-roots-runtime-wear.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();match v[0]{"P"=>{let above=BLOCK_BASE+v[1].parse::<u32>().unwrap();let existing=BLOCK_BASE+v[2].parse::<u32>().unwrap();let name=&cat.source_block(existing).unwrap().name;let ok=support(above).unwrap()&&matches!(name.as_str(),"minecraft:air"|"minecraft:water"|"minecraft:lava");assert_eq!(ok,v[3]=="true","{l}");let water=name=="minecraft:water"&&cat.source_block(existing).unwrap().properties.get("level").is_some_and(|p|p=="0");assert_eq!(if ok{state(water)}else{existing},BLOCK_BASE+v[4].parse::<u32>().unwrap(),"{l}");assert_eq!(5-usize::from(ok),v[5].parse::<usize>().unwrap());placement+=1;},
 "R"=>{let b=BLOCK_BASE+v[1].parse::<u32>().unwrap();let out=BLOCK_BASE+v[2].parse::<u32>().unwrap();assert_eq!(cat.source_block(out).unwrap().name,if wet(b){"minecraft:water"}else{"minecraft:air"});assert_eq!(v[3],"0");removals+=1},
 "W"=>{let b=BLOCK_BASE+v[1].parse::<u32>().unwrap();let name=&cat.source_block(b).unwrap().name;let t=match v[2]{"minecraft:air"=>AIR,"minecraft:shears"=>crate::lichen::SHEARS,"minecraft:iron_pickaxe"=>IRON_PICKAXE,"minecraft:wooden_shovel"=>WOODEN_SHOVEL,_=>panic!("{l}")};let s=ItemStack::new(t,1);let out=crate::tool::after_mining_for_block(s,b,crate::mining::hardness(name).unwrap().0);assert_eq!(out.damage,v[3].parse::<u16>().unwrap(),"{l}");wears+=1;},"D"=>{let b=BLOCK_BASE+v[1].parse::<u32>().unwrap();let name=&cat.source_block(b).unwrap().name;let t=match v[2]{"minecraft:air"=>AIR,"minecraft:shears"=>crate::lichen::SHEARS,"minecraft:iron_pickaxe"=>IRON_PICKAXE,"minecraft:wooden_shovel"=>WOODEN_SHOVEL,_=>panic!("{l}")};let speed=if t==AIR{1.}else{crate::tool::profile_for(t,name).unwrap().0};assert_eq!(speed,v[3].parse::<f32>().unwrap(),"{l}");let got=if b==DIRT{ItemStack::new(DIRT,1)}else{loot(b,t==crate::lichen::SHEARS)};assert_eq!(usize::from(got.id!=AIR),v[4].parse::<usize>().unwrap());if got.id!=AIR{assert_eq!(v[5],if b==DIRT{"minecraft:rooted_dirt,1"}else{"minecraft:hanging_roots,1"});}loot_count+=1},"I"=>{assert_eq!(DIRT,BLOCK_BASE+v[1].parse::<u32>().unwrap());assert_eq!(cat.source_item_id("minecraft:rooted_dirt"),Some(ITEM_BASE+v[2].parse::<u32>().unwrap()));assert_eq!(crate::mining::hardness("rooted_dirt").unwrap().0,v[3].parse::<f32>().unwrap());},_=>panic!("{l}")}}
 assert_eq!((placement,removals,loot_count,wears),(35,2,12,12));
 let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;65]});w.load_chunk((0,0));w.load_chunk((1,0));let a=(15,112,8);let b=(16,112,8);let c=(17,112,8);for q in [a,b,c]{assert!(w.set((q.0,q.1+1,q.2),DIRT));}
 assert!(place(&mut w,(a.0,a.1+1,a.2),(0,-1,0)));assert_eq!(w.get(a.0,a.1,a.2),DRY);
 assert!(w.set(b,WATER_START));assert!(place(&mut w,(b.0,b.1+1,b.2),(0,-1,0)));assert_eq!(w.get(b.0,b.1,b.2),WET);assert_eq!(contained_fluid(WET),Some((crate::fluid::FluidKind::Water,0)));assert_eq!(crate::fluid::bucket_pickup(WET),Some(WATER_BUCKET));assert_eq!(crate::fluid::bucket_empty(WATER_BUCKET,DRY,false),Some(WET));
 assert!(fertilize(&mut w,(c.0,c.1+1,c.2)));assert!(!fertilize(&mut w,(c.0,c.1+1,c.2)));assert_eq!(w.get(c.0,c.1,c.2),DRY);assert_eq!(w.collision_boxes(a),[None;8]);assert_eq!(w.boxes(a)[0],Some(selection()));
 let path=std::env::temp_dir().join(format!("native-roots-{}-isolated.xyo",std::process::id()));let p=w.spawn();w.save(&path,&p).unwrap();let(mut w,_)=World::restore(&path).unwrap();w.load_chunk((0,0));w.load_chunk((1,0));assert_eq!(w.get(b.0,b.1,b.2),WET);assert!(w.set((b.0,b.1+1,b.2),AIR));assert_eq!(w.get(b.0,b.1,b.2),WATER_START);assert!(w.set((a.0,a.1+1,a.2),AIR));assert_eq!(w.get(a.0,a.1,a.2),AIR);assert_eq!(w.get(c.0,c.1,c.2),DRY);std::fs::remove_file(path).unwrap();
 println!("source_hanging_roots_actual_placement={placement} support_removal={removals} source_loot={loot_count} source_tool_wear={wears} source_survival_consumption_exact=true native_cross_chunk_save_reopen=true dry_support_loss_air=true wet_support_loss_water=true rooted_dirt_bonemeal=true");
}




