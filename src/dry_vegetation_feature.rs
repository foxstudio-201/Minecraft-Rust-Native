//! Exact 26.4.1 configured simple-block and five original placed dry vegetation chains.
use crate::{world::*,dry_vegetation as d,ore_feature::OreRandom};
use std::collections::BTreeMap;
pub const NAMES:[&str;5]=["patch_dead_bush","patch_dead_bush_2","patch_dead_bush_badlands","patch_dry_grass_badlands","patch_dry_grass_desert"];
pub const INDICES:[i32;5]=[65,73,75,74,72];
fn raw(b:NativeId)->u32{if b>=crate::source_catalog::BLOCK_BASE&&b<crate::source_catalog::ITEM_BASE{b-crate::source_catalog::BLOCK_BASE}else{crate::source_catalog::installed().unwrap().source_block_id(crate::palette::game_state(b)).unwrap()-crate::source_catalog::BLOCK_BASE}}
pub fn direct(dry:bool,p:Pos,r:&mut impl OreRandom,read:&impl Fn(Pos)->NativeId,support:&[bool])->(bool,Option<(Pos,NativeId)>){
 let b=if dry{if r.next_int(2)==0{d::SHORT}else{d::TALL}}else{d::DEAD};
 let ok=support[raw(read((p.0,p.1-1,p.2)))as usize];(ok,ok.then_some((p,b)))
}
pub fn placed(i:usize,k:Key,r:&mut impl OreRandom,base:&impl Fn(Pos)->NativeId,motion:&impl Fn(NativeId)->Result<bool,String>,biome:&mut impl FnMut(Pos)->bool,support:&[bool])->Result<(bool,BTreeMap<Pos,NativeId>),String>{
 let mut out=BTreeMap::new();let dry=i>=3;
 if dry&&r.next_float()>=1./if i==3{6.}else{3.}{return Ok((false,out))}
 let outer=[1,2,20,1,1][i];let count=if dry{64}else{4};let mut placed=false;
 fn tri(r:&mut impl OreRandom,n:u32)->i32{r.next_int(n+1)as i32-r.next_int(n+1)as i32}
 for _ in 0..outer{
  let x=k.0*16+r.next_int(16)as i32;let z=k.1*16+r.next_int(16)as i32;
  let mut y=-64;for yy in (-64..320).rev(){let p=(x,yy,z);let b=out.get(&p).copied().unwrap_or_else(||base(p));if if dry{motion(b)?}else{b!=AIR}{y=yy+1;break;}}
  if !biome((x,y,z)){continue;}
  for _ in 0..count{
   let p=(x+tri(r,7),y+tri(r,3),z+tri(r,7));let read=|p|out.get(&p).copied().unwrap_or_else(||base(p));if read(p)!=AIR{continue;}
   let(ok,cell)=direct(dry,p,r,&read,support);placed|=ok;if let Some((pos,block))=cell{out.insert(pos,block);}
  }
 }
 Ok((placed,out))
}
pub fn verify(r:&mut crate::assets::Reference)->Result<(),String>{
 use serde_json::json;
 for i in 0..2{let name=["dead_bush","dry_grass"][i];let provider=if i==0{json!({"id":"minecraft:dead_bush"})}else{json!({"type":"minecraft:weighted","entries":[{"data":"minecraft:short_dry_grass","weight":1},{"data":"minecraft:tall_dry_grass","weight":1}]})};if r.base_json(&format!("data/minecraft/worldgen/feature/{name}.json"))?!=json!({"type":"minecraft:simple_block","to_place":provider}){return Err(format!("Original configured {name} changed"))}}
 for(i,n)in NAMES.iter().enumerate(){let dry=i>=3;let mut a=vec![];
 if dry{a.push(json!({"type":"minecraft:rarity_filter","chance":if i==3{6}else{3}}));}else if i>0{a.push(json!({"type":"minecraft:count","count":if i==1{2}else{20}}));}
 a.extend([json!({"type":"minecraft:in_square"}),json!({"type":"minecraft:heightmap","heightmap":if dry{"MOTION_BLOCKING"}else{"WORLD_SURFACE_WG"}}),json!({"type":"minecraft:biome"}),json!({"type":"minecraft:count","count":if dry{64}else{4}}),json!({"type":"minecraft:offset","x":{"type":"minecraft:trapezoid","max":7,"min":-7,"plateau":0},"y":{"type":"minecraft:trapezoid","max":3,"min":-3,"plateau":0},"z":{"type":"minecraft:trapezoid","max":7,"min":-7,"plateau":0}}),json!({"type":"minecraft:block_predicate_filter","predicate":{"type":"minecraft:matching_block_tag","tag":"minecraft:air"}})]);
 if r.base_json(&format!("data/minecraft/worldgen/placed_feature/{n}.json"))?!=json!({"feature":if dry{"minecraft:dry_grass"}else{"minecraft:dead_bush"},"placement":a}){return Err(format!("Original dry placed {n} changed"))}
 }
 Ok(())
}
fn decode(s:&str)->NativeId{match s{"Block{minecraft:dead_bush}"=>d::DEAD,"Block{minecraft:short_dry_grass}"=>d::SHORT,"Block{minecraft:tall_dry_grass}"=>d::TALL,_=>panic!("{s}")}}
#[test]fn source_dry_vegetation_feature_when_supplied(){
 let Ok(dir)=std::env::var("XYO_DRY_VEGETATION_FEATURE_REFERENCE")else{return;};let dir=std::path::PathBuf::from(dir);
 let support=d::load_support(&dir.with_file_name("milestone-255dev-dry-vegetation-reference").join("source-dry-vegetation-support.tsv")).unwrap();
 let mut r=crate::assets::Reference::open(&std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),None,&[]).unwrap();verify(&mut r).unwrap();
 let(mut current,mut expected)=(Vec::new(),Vec::new());let(mut cases,mut cells)=(0,0);let mut prev=String::new();
 for l in std::fs::read_to_string(dir.join("source-dry-vegetation-feature.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();if v[0]=="F"{assert_eq!(current,expected,"{prev}");expected.clear();let scene=v[2].parse::<i32>().unwrap();let p=(v[4].parse().unwrap(),64,v[5].parse().unwrap());let mut rng=crate::farm::FarmRandom::new(v[3].parse().unwrap());let read=|q:Pos|{if q.1<63{return STONE}if q.1==63{return if scene==6{STONE}else if scene==7{DIRT}else{SAND}}if q.0==p.0&&q.2==p.2{if scene==1&&q.1==64||scene==2&&q.1<=66||scene==7&&q.1==64{return WATER_START}if scene==3&&q.1==65||scene==4&&q.1==64||scene==5&&q.1==67{return STONE}}AIR};let(ok,cell)=direct(v[1]=="dry_grass",p,&mut rng,&read,&support);current=cell.into_iter().collect();assert_eq!(ok,v[6]=="true");assert_eq!(rng.next_long()as i64,v[7].parse::<i64>().unwrap(),"{l} rng");assert_eq!(current.len(),v[9].parse::<usize>().unwrap());prev=l.to_owned();cases+=1;}else{expected.push(((v[1].parse().unwrap(),v[2].parse().unwrap(),v[3].parse().unwrap()),decode(v[4])));cells+=1;}}
 assert_eq!(current,expected,"{prev}");assert_eq!((cases,cells),(4096,3584));println!("source_dry_configured cases={cases} exact_writes={cells} original_rng=true");
}
#[test]fn source_dry_vegetation_placed_when_supplied(){
 let Ok(dir)=std::env::var("XYO_DRY_VEGETATION_PLACED_REFERENCE")else{return;};let dir=std::path::PathBuf::from(dir);let root=dir.parent().unwrap();
 let support=d::load_support(&root.join("milestone-255dev-dry-vegetation-reference/source-dry-vegetation-support.tsv")).unwrap();let cat=crate::source_catalog::installed().unwrap();let mut motion=BTreeMap::new();
 for l in std::fs::read_to_string(root.join("milestone-236dev-placed-sugar-cane-reference/source-sugar-cane-motion-blocking.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();let key=v[0].strip_prefix("Block{").unwrap().replace('}',"");if let Ok(st)=crate::lightblocks::parse_state(&key){if let Some(b)=crate::palette::gameplay(&st).or_else(||cat.source_block_id(&st)){let val=v[2]=="true";if let Some(old)=motion.insert(b,val){assert_eq!(old,val);}}}}
 let frost=crate::source_catalog::BLOCK_BASE+17647;let(mut got,mut expected)=(BTreeMap::new(),BTreeMap::new());let mut prev=String::new();let(mut cases,mut cells)=(0,0);
 for l in std::fs::read_to_string(dir.join("source-placed-dry-vegetation.tsv")).unwrap().lines(){let v=l.split('\t').collect::<Vec<_>>();if v[0]=="F"{assert_eq!(got,expected,"{prev}");expected.clear();let i=NAMES.iter().position(|n|*n==v[1]).unwrap();let scene=v[3].parse::<i32>().unwrap();let mut rng=crate::ore_feature::DecorationRandom::new(v[4].parse().unwrap());let base=|(x,y,z):Pos|{let h=if scene==1{63+z.rem_euclid(2)}else{63};if y<h{return STONE}if y==h{return if x.rem_euclid(6)==0{if scene==3{frost}else if scene==4{SLAB_WET_BOTTOM}else{WATER_START}}else if scene==2{RED_SAND}else{SAND}}if scene==2&&y==h+2&&(x+z).rem_euclid(5)==0{return STONE}AIR};let(ok,rows)=placed(i,(v[5].parse::<i32>().unwrap().div_euclid(16),v[6].parse::<i32>().unwrap().div_euclid(16)),&mut rng,&base,&|b|motion.get(&b).copied().ok_or_else(||format!("Missing source motion {b}")),&mut |_|true,&support).unwrap();assert_eq!(ok,v[7]=="true");assert_eq!(rng.next_long()as i64,v[8].parse::<i64>().unwrap(),"{l} rng");assert_eq!(rows.len(),v[9].parse::<usize>().unwrap(),"{l}");got=rows;prev=l.to_owned();cases+=1;}else{expected.insert((v[1].parse().unwrap(),v[2].parse().unwrap(),v[3].parse().unwrap()),decode(v[4]));cells+=1;}}
 assert_eq!(got,expected,"{prev}");assert_eq!((cases,cells),(1600,7197));println!("source_dry_placed cases={cases} exact_writes={cells} source_stage9={INDICES:?} original_rng=true");
}
