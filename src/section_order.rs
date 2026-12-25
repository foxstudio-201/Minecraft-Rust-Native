// Original Minecraft 26.4.1 Octree constructor, Branch.getNodeIndex and AxisSorting.
// Native still renders its existing radius-2 subset; this is original section encounter
// ordering within the source default (Options.renderDistance=12) tree, not frustum/occlusion parity.
fn weights(x:i32,y:i32,z:i32)->[u8;3]{if x>y&&x>z{if y>z{[4,2,1]}else{[4,1,2]}}else if y>x&&y>z{if x>z{[2,4,1]}else{[1,4,2]}}else if x>y{[2,1,4]}else{[1,2,4]}}
pub fn octree_key(camera:[i32;3],section:[i32;3],radius:i32,world_sections:i32,min_y:i32)->Vec<u8>{
 let width=((2*radius+1)as u32).next_power_of_two()as i32;let size=width*16;let cam=camera.map(|v|v*16+8);let block=section.map(|v|v*16);let mut origin=[(camera[0]-radius)*16,if width>=world_sections{min_y}else{(camera[1]-radius)*16},(camera[2]-radius)*16];
 // Present native bounds are inside original default root. Do not drop custom/out-of-tree
 // geometry; deterministic fallback only for unsupported view-height configurations.
 if (0..3).any(|i|block[i]<origin[i]||block[i]>=origin[i]+size){let mut k=vec![8];for i in section{k.extend((i as u32^0x8000_0000).to_be_bytes());}return k;}
 let mut result=Vec::new();let mut span=size;while span>16{let half=span/2;let center=origin.map(|v|v+half);let diff=std::array::from_fn::<_,3,_>(|i|cam[i]-center[i]);let w=weights(diff[0].abs(),diff[1].abs(),diff[2].abs());let mut index=0;for i in 0..3{let negative=block[i]<center[i];if negative!=(diff[i]<0){index+=w[i];}if !negative{origin[i]+=half;}}result.push(index);span=half;}result
}


#[test]
fn source_actual_octree_section_order_when_supplied(){
 use sha2::{Digest,Sha256};use std::collections::{BTreeMap,BTreeSet};
 let Ok(file)=std::env::var("XYO_SOURCE_SECTION_ORDER_REFERENCE")else{return};let data=std::fs::read(file).unwrap();let sha=format!("{:x}",Sha256::digest(&data));assert_eq!(sha,std::env::var("XYO_SOURCE_SECTION_ORDER_SHA256").expect("source fixture hash receipt").to_ascii_lowercase());
 let mut cases=BTreeMap::<String,([i32;3],i32,i32,i32,Vec<[i32;3]>)>::new();let mut blocks=0usize;
 for row in std::str::from_utf8(&data).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();let n=|i:usize|v[i].parse::<i32>().unwrap();match v[0]{
  "C"=>{assert_eq!(v.len(),8);assert!(cases.insert(v[1].to_owned(),([n(2),n(3),n(4)],n(5),n(6),n(7),Vec::new())).is_none());},
  "L"=>{assert_eq!(v.len(),6);let e=cases.get_mut(v[1]).expect("Source leaf case missing");assert_eq!(n(2)as usize,e.4.len());e.4.push([n(3),n(4),n(5)]);},
  "B"=>{assert_eq!(v.len(),5);assert_eq!(n(1)as usize,blocks);assert_eq!([n(2),n(3),n(4)],[blocks as i32%16,(blocks as i32/16)%16,blocks as i32/256]);blocks+=1;},
  "#"=>{},_=>panic!("Unknown original section oracle row {row}")}}
 let mut leaves=0;for (name,(camera,radius,height,min_y,expected)) in &cases{assert!(!expected.is_empty());let unique=expected.iter().copied().collect::<BTreeSet<_>>();assert_eq!(unique.len(),expected.len());let mut actual=expected.iter().rev().copied().collect::<Vec<_>>();actual.sort_by_key(|&s|octree_key(*camera,s,*radius,*height,*min_y));assert_eq!(&actual,expected,"Original source Octree traversal {name}");leaves+=actual.len();}
 assert!(cases.len()>=3&&leaves>=600);assert!(blocks==0||blocks==4096);println!("source_actual_octree_cases={} source_actual_octree_leaves={leaves} source_between_closed_blocks={blocks} exact_order=true source_sha256={sha}",cases.len());
}
