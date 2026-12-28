//! Original 26.4.1 dry vegetation state, support, model offset, bone meal and drops.
use crate::{world::*,source_catalog::{BLOCK_BASE,ITEM_BASE},ore_feature::OreRandom};
pub const DEAD:NativeId=BLOCK_BASE+2365;
pub const SHORT:NativeId=BLOCK_BASE+2368;
pub const TALL:NativeId=BLOCK_BASE+2369;
pub const DEAD_ITEM:NativeId=ITEM_BASE+256;
pub const SHORT_ITEM:NativeId=ITEM_BASE+258;
pub const TALL_ITEM:NativeId=ITEM_BASE+259;
pub const BLOCKS:[NativeId;3]=[DEAD,SHORT,TALL];
pub const ITEMS:[NativeId;3]=[DEAD_ITEM,SHORT_ITEM,TALL_ITEM];
pub const HORIZONTAL:[Pos;4]=[(0,0,-1),(1,0,0),(0,0,1),(-1,0,0)];
pub fn is(b:NativeId)->bool{BLOCKS.contains(&b)}
pub fn item(b:NativeId)->Option<NativeId>{BLOCKS.iter().position(|&x|x==b).map(|i|ITEMS[i])}
pub fn block(i:NativeId)->Option<NativeId>{ITEMS.iter().position(|&x|x==i).map(|i|BLOCKS[i])}
pub fn selection(b:NativeId)->Option<Box3>{let(a,h)=match b{DEAD=>(0.125,0.8125),SHORT=>(0.125,0.625),TALL=>(0.0625,1.),_=>return None};Some(([a,0.,a],[1.-a,h,1.-a]))}
pub const SUPPORT_SHA:&str="40394f8a772b8fc320d587676c8641657940db8ed9e06fe330cb39d618dd43c1";
pub fn load_support(path:&std::path::Path)->Result<Vec<bool>,String>{
 use sha2::{Sha256,Digest};let b=std::fs::read(path).map_err(|e|e.to_string())?;
 if format!("{:x}",Sha256::digest(&b))!=SUPPORT_SHA{return Err("Original dry vegetation support SHA mismatch".into());}
 let mut out=Vec::new();for l in std::str::from_utf8(&b).map_err(|e|e.to_string())?.lines(){let v=l.split('\t').collect::<Vec<_>>();if v.len()!=3||v[0].parse::<usize>().ok()!=Some(out.len())||!matches!(v[2],"true"|"false"){return Err(format!("bad dry support {l}"))}out.push(v[2]=="true");}
 if out.len()!=37840{return Err("Incomplete original dry support registry".into())}Ok(out)
}
pub fn offset(b:NativeId,(x,_,z):Pos)->[f64;3]{
 if b!=SHORT&&b!=TALL{return [0.;3]}
 let mut h=(x.wrapping_mul(3129871)as i64)^((z as i64).wrapping_mul(116129781));
 h=h.wrapping_mul(h).wrapping_mul(42317861).wrapping_add(h.wrapping_mul(11))>>16;
 let f=|sh:u32|(((h>>sh)&15)as f32/15f32)as f64;
 [((f(0)-0.5)*0.5).clamp(-0.25,0.25),(f(4)-1.)*0.2f32 as f64,((f(8)-0.5)*0.5).clamp(-0.25,0.25)]
}
fn meal_by(b:NativeId,eligible:[bool;4],mut draw:impl FnMut(u32)->u32)->(bool,NativeId,Option<usize>){
 if b==SHORT{return (true,TALL,None)}
 if b!=TALL||!eligible.iter().any(|&x|x){return(false,b,None)}
 let mut order=[0,1,2,3];for n in (2..=4).rev(){let i=draw(n as u32)as usize;order.swap(n-1,i);}
 (true,b,order.into_iter().find(|&i|eligible[i]))
}
pub fn meal(b:NativeId,eligible:[bool;4],rng:&mut impl OreRandom)->(bool,NativeId,Option<usize>){meal_by(b,eligible,|n|rng.next_int(n))}
pub fn loot(b:NativeId,shear:bool,silk:bool,rng:&mut impl OreRandom)->Option<ItemStack>{
 if shear||b!=DEAD&&silk{return item(b).map(|id|ItemStack::new(id,1))}
 if b==DEAD{let count=rng.next_int(3)as u8;return (count>0).then(||ItemStack::new(STICK,count));}
 None
}
#[test]fn source_dry_vegetation_when_supplied(){
 let Ok(dir)=std::env::var("XYO_DRY_VEGETATION_REFERENCE")else{return;};let dir=std::path::PathBuf::from(dir);
 let support=load_support(&dir.join("source-dry-vegetation-support.tsv")).unwrap();let cat=crate::source_catalog::installed().unwrap();let mut count=[0;4];
 for l in std::fs::read_to_string(dir.join("source-dry-vegetation.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();let n=|i:usize|v[i].parse::<u32>().unwrap();let b=BLOCK_BASE+n(1);match v[0]{
 "I"=>{assert!(is(b));assert_eq!(cat.source_block(b).unwrap().name,v[2]);assert_eq!(item(b),Some(ITEM_BASE+n(3)));assert_eq!(v[5].parse::<f32>().unwrap(),0.);assert_eq!(v[6],"false");count[0]+=1;}
 "S"=>{let bounds=if n(2)==0{selection(b)}else{None};assert_eq!(usize::from(bounds.is_some()),n(3)as usize);if let Some((a,b))=bounds{let xyz=v[4].split(',').map(|x|x.parse::<f32>().unwrap()).collect::<Vec<_>>();assert_eq!(a.as_slice(),&xyz[..3]);assert_eq!(b.as_slice(),&xyz[3..]);}count[1]+=1;}
 "P"=>{assert_eq!(support[n(2)as usize],v[3]=="true");count[2]+=1;}
 "G"=>{let mask=n(2);let mut rng=crate::farm::FarmRandom::new(n(3)as u64*10007+17);let(ok,id,which)=meal(b,std::array::from_fn(|i|mask&(1<<i)!=0),&mut rng);assert_eq!(ok,v[4]=="true","{l}");assert_eq!(n(5),if ok{4}else{5});assert_eq!(id-BLOCK_BASE,n(6));assert_eq!(rng.next_long() as i64,v[7].parse::<i64>().unwrap(),"{l}");for i in 0..4{assert_eq!(n(i+8),if which==Some(i){SHORT-BLOCK_BASE}else{0},"{l}");}count[3]+=1;}
 _=>panic!("{l}")}}
 assert_eq!(count,[3,6,54,1536]);
 let mut offsets=0;for l in std::fs::read_to_string(dir.join("source-dry-vegetation-offset.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();let b=BLOCK_BASE+v[0].parse::<u32>().unwrap();let p=(v[1].parse().unwrap(),v[2].parse().unwrap(),v[3].parse().unwrap());let got=offset(b,p);assert_eq!(v[4]=="true",b!=DEAD);for i in 0..3{assert!((got[i]-v[5+i].parse::<f64>().unwrap()).abs()<1e-15,"{l} actual={got:?}");}offsets+=1;}assert_eq!(offsets,384);
 println!("source_dry_vegetation states={} shapes={} support={} bone_meal={} offset_samples={offsets} full_support_registry={} rng_and_offsets_exact=true",count[0],count[1],count[2],count[3],support.len());
}
#[test]fn source_dry_vegetation_loot_when_supplied(){
 let Ok(dir)=std::env::var("XYO_DRY_VEGETATION_LOOT_REFERENCE")else{return;};
 let mut rows=0;
 for l in std::fs::read_to_string(std::path::Path::new(&dir).join("source-dry-vegetation-loot.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();let n=|i:usize|v[i].parse::<u32>().unwrap();let b=BLOCK_BASE+n(1);let mut r=crate::farm::FarmRandom::new(n(3)as u64*10007+17);let got=loot(b,n(2)==1,n(2)==3,&mut r);assert_eq!(r.next_long()as i64,v[4].parse::<i64>().unwrap(),"{l}");let expected=if n(5)==0||v[6]=="0,0"{None}else{let d=v[6].split(',').map(|x|x.parse::<u32>().unwrap()).collect::<Vec<_>>();Some(ItemStack::new(if d[0]==1083{STICK}else{ITEM_BASE+d[0]},d[1]as u8))};assert_eq!(got,expected,"{l}");rows+=1;}
 assert_eq!(rows,1536);println!("source_dry_vegetation_loot exact_rows={rows} source_shears_silk_normal_and_rng_exact=true");
}

pub fn model_key(b:NativeId)->Option<&'static str>{match block(b).unwrap_or(b){DEAD=>Some("cube/dead_bush"),SHORT=>Some("cube/short_dry_grass"),TALL=>Some("cube/tall_dry_grass"),_=>None}}
pub(crate) fn installed()->Result<&'static Vec<bool>,String>{static P:std::sync::OnceLock<Result<Vec<bool>,String>>=std::sync::OnceLock::new();P.get_or_init(||{
 #[cfg(test)]if let Ok(d)=std::env::var("XYO_DRY_VEGETATION_REFERENCE"){return load_support(&std::path::Path::new(&d).join("source-dry-vegetation-support.tsv"));}
 let exe=std::env::current_exe().map_err(|e|e.to_string())?;load_support(&exe.parent().ok_or("Dry vegetation data root")?.join("source-data/dry-vegetation-2641/source-dry-vegetation-support.tsv"))
}).as_ref().map_err(Clone::clone)}
fn survive(w:&World,p:Pos)->bool{let b=w.get(p.0,p.1-1,p.2);let raw=if b>=BLOCK_BASE&&b<ITEM_BASE{b-BLOCK_BASE}else{crate::source_catalog::installed().expect("source registry").source_block_id(crate::palette::game_state(b)).expect("Original dry vegetation support block")-BLOCK_BASE};installed().expect("Original dry vegetation support")[raw as usize]}
pub fn place(w:&mut World,clicked:Pos,face:Pos,held:NativeId)->bool{
 let Some(b)=block(held)else{return false};let current=w.get(clicked.0,clicked.1,clicked.2);
 let replace=|w:&World,p:Pos|{let old=w.get(p.0,p.1,p.2);old!=b && crate::ice_placement::source_replaceable_id(old).unwrap_or(false)};
 let p=if current!=b&&replace(w,clicked){clicked}else{(clicked.0+face.0,clicked.1+face.1,clicked.2+face.2)};
 p.1>w.min_y()&&p.1<w.max_y()&&replace(w,p)&&survive(w,p)&&w.set(p,b)
}
pub fn runtime_loot(w:&mut World,b:NativeId,shear:bool)->ItemStack{
 if shear{return ItemStack::new(item(b).expect("dry item"),1);}w.random_loot(b)
}
pub fn neighbor(w:&mut World,p:Pos,b:NativeId){if is(b)&&!survive(w,p)&&w.set(p,AIR){let drop=runtime_loot(w,b,false);if b==DEAD||drop.id!=AIR{w.spawn_dry_source_drop(p,drop);}}}
pub fn fertilize(w:&mut World,p:Pos)->bool{let b=w.get(p.0,p.1,p.2);let q=HORIZONTAL.map(|d|(p.0+d.0,p.1,p.2+d.2));let eligible=q.map(|v|w.get(v.0,v.1,v.2)==AIR&&survive(w,v));let mut rng=w.weather_rng;let(ok,next,idx)=meal_by(b,eligible,|n|rng.bounded(n));if !ok{return false;}if b==TALL{w.weather_rng=rng;}if next!=b{w.set(p,next)}else if let Some(i)=idx{w.set(q[i],SHORT)}else{false}}
pub fn verify_loot(r:&mut crate::assets::Reference)->bool{
 use serde_json::json;
 for n in ["dead_bush","short_dry_grass","tall_dry_grass"]{
  let id=format!("minecraft:{n}");
  let expected=if n=="dead_bush"{json!({"type":"minecraft:block","pools":[{"entries":[{"type":"minecraft:alternatives","children":[{"type":"minecraft:item","condition":"minecraft:tool/can_shear","name":id},{"type":"minecraft:item","modifier":[{"type":"minecraft:set_count","count":{"type":"minecraft:uniform","max":2,"min":0}},{"type":"minecraft:explosion_decay"}],"name":"minecraft:stick"}]}],"rolls":1}],"random_sequence":format!("minecraft:blocks/{n}")})}
  else{json!({"type":"minecraft:block","pools":[{"condition":{"type":"minecraft:any_of","terms":["minecraft:tool/can_shear","minecraft:tool/can_silk_touch"]},"entries":[{"type":"minecraft:item","name":id}],"rolls":1}],"random_sequence":format!("minecraft:blocks/{n}")})};
  if r.base_json(&format!("data/minecraft/loot_table/blocks/{n}.json")).ok()!=Some(expected){return false;}
 }true
}

#[test]
fn source_dry_vegetation_actual_tools_and_meal_when_supplied(){
 let Ok(dir)=std::env::var("XYO_DRY_VEGETATION_RUNTIME_REFERENCE")else{return;};
 let mut r=crate::assets::Reference::open(&std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),None,&[]).unwrap();assert!(verify_loot(&mut r));
 let tables=crate::mining::Loot::load(&mut r);let mut count=0;
 for l in std::fs::read_to_string(std::path::Path::new(&dir).join("source-dry-vegetation-runtime.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();if v[0]!="W"{continue}let b=BLOCK_BASE+v[1].parse::<u32>().unwrap();let held=item(b).unwrap();let tool=match v[2]{"minecraft:air"=>AIR,"minecraft:wooden_pickaxe"=>WOODEN_PICKAXE,"minecraft:stone_pickaxe"=>STONE_PICKAXE,"minecraft:iron_pickaxe"=>IRON_PICKAXE,"minecraft:wooden_shovel"=>WOODEN_SHOVEL,"minecraft:shears"=>crate::lichen::SHEARS,"minecraft:wooden_hoe"=>WOODEN_HOE,_=>panic!("{l}")};
 let name=&crate::palette::game_state(b).name;assert_eq!(crate::tool::profile_for(tool,&name),Some((v[3].parse().unwrap(),v[4]=="true")),"{l}");
 let mut w=World::new_flat(0,FlatSpec{min:-64,height:384,layers:vec![STONE;65]});w.load_chunk((0,0));w.load_chunk((1,0));w.set((15,110,8),SAND);
 let mut p=w.spawn();p.x=15.5;p.y=113.;p.z=8.5;p.yaw=0.;p.pitch=-89.;p.motion_position=None;p.motion_velocity=None;p.selected=0;p.set_inventory_stack(27,ItemStack::new(held,5));
 assert!(w.interact_item(&mut p,true),"{l} place");assert_eq!(w.get(15,111,8),b);assert_eq!(p.inventory_stack(27).count,4);
 p.set_inventory_stack(27,ItemStack::new(tool,1));let mut mine=crate::mining::Controller::default();let mut broke=false;
 for _ in 0..100{if mine.tick(&mut w,&mut p,true,&tables){broke=true;break}}
 assert!(broke,"{l} break");assert_eq!(w.get(15,111,8),AIR);assert_eq!(p.inventory_stack(27).damage,v[5].parse::<u16>().unwrap(),"{l} tool wear");
 let expected=if tool==crate::lichen::SHEARS{1}else{0};assert_eq!(w.drops.iter().filter(|d|d.stack.id==held).map(|d|d.stack.count as u32).sum::<u32>(),expected,"{l} item drop");count+=1;
 }
 assert_eq!(count,21);
 let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;65]});w.load_chunk((0,0));w.load_chunk((1,0));let target=(15,111,8);w.set((15,110,8),SAND);w.set(target,SHORT);
 for d in HORIZONTAL{w.set((target.0+d.0,110,target.2+d.2),SAND);}
 let mut p=w.spawn();p.x=15.5;p.y=113.;p.z=8.5;p.pitch=-89.;p.motion_position=None;p.motion_velocity=None;p.selected=0;p.set_inventory_stack(27,ItemStack::new(crate::lichen_interactions::BONE_MEAL,5));
 w.weather_rng=crate::weather::LegacyWeatherRng::seeded(17);
 assert!(w.interact_item(&mut p,true));assert_eq!(w.get(15,111,8),TALL);assert_eq!(p.inventory_stack(27).count,4);
 assert!(w.interact_item(&mut p,true));assert_eq!(w.get(14,111,8),SHORT);assert_eq!(p.inventory_stack(27).count,3);
 let mut rng=w.weather_rng;assert_eq!(rng.next_long()as i64,-7564520873529664360);
 for d in HORIZONTAL{w.set((target.0+d.0,111,target.2+d.2),STONE);}assert!(!w.interact_item(&mut p,true));assert_eq!(p.inventory_stack(27).count,3);
 println!("source_dry_vegetation actual_right_click_and_tools={count} real_bone_meal_short_to_tall_then_spread_exact_rng_and_no_consume_when_blocked=true");
}

pub fn state_id(s:&crate::palette::State)->Option<NativeId>{if !s.properties.is_empty(){return None}match s.name.as_str(){"minecraft:dead_bush"=>Some(DEAD),"minecraft:short_dry_grass"=>Some(SHORT),"minecraft:tall_dry_grass"=>Some(TALL),_=>None}}
