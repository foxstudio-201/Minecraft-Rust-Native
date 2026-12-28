from pathlib import Path
q=Path(__file__).parent;p=q/'native-run/src';old=(p/'spruce_tree.rs').read_text();start=old.index('#[cfg(test)]fn spruce_growth_fixture');end=old.index(' let p=(-6081,111,-1480);',start);tail=old[start:end].replace('spruce','jungle').replace('Spruce','Jungle').replace('XYO_MEGA_SPRUCE_PINE_REFERENCE','XYO_JUNGLE_SAPLING_REFERENCE').replace('let selected=if JungleSaplingSpec::mega_select(&mut rng){"minecraft:mega_jungle"}else{"minecraft:mega_pine"};','JungleSaplingSpec::mega_select(&mut rng);let selected="minecraft:mega_jungle_tree";').replace('assert_eq!(v[3],"minecraft:jungle");','assert_eq!(v[3],"minecraft:jungle_tree_no_vine");').replace('448,45578,0','448,80131,0').replace('576,7215,448','576,9407,448').replace('&["5","-64","319"]','&["4","-64","319"]');b=old.index('#[test]fn source_spruce_sapling_random_light_when_supplied');e=old.index('\nfn finish_spruce_leaf_distance',b);tail+='\n println!("source_jungle_grower_selector_cases={selections} mega_preselection_and_normal_singleton_rng_exact=true");\n}\n'+old[b:e].replace('spruce','jungle').replace('Spruce','Jungle').replace('XYO_MEGA_SPRUCE_PINE_REFERENCE','XYO_JUNGLE_SAPLING_REFERENCE')
head='''use crate::{world::*,ore_feature::OreRandom,jungle_tree::{self as jungle,JungleSpec,SAPLING_0,SAPLING_1}};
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
pub fn installed()->Result<&'static JungleSaplingSpec,String>{static SPEC:std::sync::OnceLock<Result<JungleSaplingSpec,String>>=std::sync::OnceLock::new();SPEC.get_or_init(||{let jar=crate::assets::reference_jar_path()?;let mut r=crate::assets::Reference::open(&jar,None,&[])?;JungleSaplingSpec::load(&mut r)}).as_ref().map_err(Clone::clone)}
'''
# Reuse exact installed resolver used by other source grower, not invent path API.
a=(p/'acacia_sapling.rs').read_text();i=a.index('pub fn installed()');old_fn=a[i:];old_fn=old_fn[:old_fn.index('\n')];head=head[:head.index('pub fn installed()')]+old_fn.replace('AcaciaSaplingSpec','JungleSaplingSpec')+'\n';(p/'jungle_sapling.rs').write_text(head+tail,encoding='utf8');f=p/'main.rs';f.write_text(f.read_text()+'\nmod jungle_sapling;\n',encoding='utf8')
print('Jungle source grower staged with exact single/mega selection and tests')
