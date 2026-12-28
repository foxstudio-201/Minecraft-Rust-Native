//! Original 26.4.1 EntityRenderer shadow support metadata from actual source state queries.
//! Only this renderer uses these authoritative support decisions. Native collision/selection
//! mismatches are audited separately, never silently hidden by a guessed visual full cube.
use crate::{registry::StateId,world::{World,Pos}};
use std::{collections::BTreeMap,path::Path};use sha2::{Digest,Sha256};
const HASH:&str="7f36eacbf1226c4a570314105d172b8129794fecc39b7d2b2fc12b93d3c6ba11";
pub struct ShadowProfiles{eligible:BTreeMap<StateId,bool>}
impl ShadowProfiles{
 pub fn load(path:&Path)->Result<Self,String>{let b=std::fs::read(path).map_err(|e|e.to_string())?;if format!("{:x}",Sha256::digest(&b))!=HASH{return Err("Original shadow support profile identity mismatch".into())}let mut eligible=BTreeMap::new();for l in std::str::from_utf8(&b).map_err(|e|e.to_string())?.lines(){let f=l.split('\t').collect::<Vec<_>>();if f.len()!=8||f[0]!="B"{return Err("Original shadow support profile row schema".into())}let state=crate::lightblocks::parse_state(f[2])?;let render=f[4]!="INVISIBLE";let full=f[5].parse::<bool>().map_err(|e|e.to_string())?;let nonempty=!f[6].parse::<bool>().map_err(|e|e.to_string())?;let yes=render&&full&&nonempty;if yes&&f[7]!="AABB[0.0, 0.0, 0.0] -> [1.0, 1.0, 1.0]"{return Err("Original eligible shadow has unexpected selection bounds".into())}if eligible.insert(state.id,yes).is_some(){return Err("Duplicate original shadow support state".into())}}if eligible.len()!=1022||eligible.values().filter(|&&x|x).count()!=309{return Err("Original shadow support profile count changed".into())}Ok(Self{eligible})}
 pub fn installed()->Result<Self,String>{let exe=std::env::current_exe().map_err(|e|e.to_string())?;Self::load(&exe.parent().ok_or("Game path")?.join("source-data/shadow-2641/source-ground-shadow-support.tsv"))}
 pub fn supports(&self,w:&World,pos:Pos)->Option<bool>{let s=crate::palette::client_effective_state(w,pos,w.client_render_get(pos.0,pos.1,pos.2));self.eligible.get(&s.id).copied()}
 #[cfg(test)] pub fn len(&self)->usize{self.eligible.len()}
}#[test]fn source_shadow_support_original_1022_and_native_eligibility_audit_when_supplied(){
 use crate::world::*;let Ok(file)=std::env::var("XYO_GROUND_SHADOW_SUPPORT_REFERENCE")else{return};let path=Path::new(&file);let source=ShadowProfiles::load(path).unwrap();assert_eq!(source.len(),1022);
 // Every implemented static native state has an exact source support profile. Dynamic
 // effective states are exercised by source row matching below (different fence/stair
 // neighbors are not falsely claimed reproduced from an isolated cell).
 let ids=playable_block_ids().collect::<std::collections::BTreeSet<_>>();let mut no=Vec::new();for id in &ids{let state=crate::palette::game_state(*id);if !source.eligible.contains_key(&state.id){no.push((*id,state.name.clone(),state.properties.clone()))}}assert!(no.is_empty(),"Missing original source support profiles for actual native IDs {no:?}");
 let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;65]});let q=(8,1,8);w.load_chunk(World::key(q.0,q.2));let mut mapped=0;let mut not_mapped=0;let mut different_effective=0;let mut mismatches=Vec::new();
 for l in std::fs::read_to_string(path).unwrap().lines(){let f=l.split('\t').collect::<Vec<_>>();let s=crate::lightblocks::parse_state(f[2]).unwrap();let Some(id)=crate::palette::gameplay(&s)else{not_mapped+=1;continue};w.set(q,AIR);if id!=AIR{assert!(w.set(q,id),"Mapped original state could not be set {}",f[2]);}let actual=crate::palette::effective_state(&w,q,w.get(q.0,q.1,q.2));if actual.id!=s.id{different_effective+=1;continue}let want=source.eligible[&s.id];assert_eq!(source.supports(&w,q),Some(want));mapped+=1;
 let visible=id!=AIR&&fluid_state(id).is_none();let full=crate::shadow_geometry::collision_unit_full(&w.collision_boxes(q));let bounds=crate::shadow_geometry::selection_bounds(&w.boxes(q));let native=visible&&full&&bounds.is_some();if native!=want||want&&bounds!=Some(([0.;3],[1.;3])){mismatches.push(format!("{}\t{id}\tsource={want}\tnative={native}\tbounds={bounds:?}",f[2]));}}
 assert_eq!(mapped+not_mapped+different_effective,1022);let report=std::env::var("XYO_GROUND_SHADOW_SUPPORT_AUDIT_OUTPUT").unwrap();std::fs::write(report,mismatches.join("\n")).unwrap();println!("original_shadow_support_rows=1022 eligible309 native_static_ids={} all_source_covered=true actual_effective_mapped={mapped} not_mapped={not_mapped} dynamic_other_effective={different_effective} native_collision_selection_mismatch={} source_shadow_eligibility_authoritative=true",ids.len(),mismatches.len());assert!(mismatches.is_empty(),"Runtime collision/selection must match source shadow support eligibility: {mismatches:?}");
}

