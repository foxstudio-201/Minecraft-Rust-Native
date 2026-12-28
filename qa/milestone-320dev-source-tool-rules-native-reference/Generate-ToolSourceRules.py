from pathlib import Path
from collections import defaultdict
p=Path(__file__).parent/'native-run/src';root=p.parent.parent.parent;src=root/'milestone-319dev-original-tool-components-reference/source-original-tool-components.tsv'
meta={};rules=defaultdict(list);attrs=defaultdict(dict)
for l in src.read_text().splitlines():
 v=l.split('\t')
 if v[0]=='T':meta[v[1]]=v[2:]
 elif v[0]=='R':rules[v[1]].append(v[2:])
 elif v[0]=='A':attrs[v[1]][v[2]]=v[4]
assert len(meta)==31 and sum(map(len,rules.values()))==70 and sum(map(len,attrs.values()))==60
lit=lambda x: 'f32::MAX' if float(x)>3.4e38 else repr(float(x))+'f32'
a=['//! Source-derived original Java tool components, local resource tag resolution, no live runtime change.','use crate::assets::Reference;use std::collections::{BTreeMap,BTreeSet};','pub struct Rule{pub tag:String,pub blocks:BTreeSet<String>,pub speed:Option<f32>,pub correct:Option<bool>}','pub struct Tool{pub id:u32,pub durability:u16,pub stack:u8,pub default_speed:f32,pub wear:u8,pub creative_destroy:bool,pub attack_damage:Option<f32>,pub attack_speed:Option<f32>,pub rules:Vec<Rule>}','pub struct Tools{pub tools:BTreeMap<String,Tool>,fire:BTreeSet<String>}','type RuleDef=(&\'static str,&\'static [&\'static str],Option<f32>,Option<bool>);','type Def=(&\'static str,u32,u16,u8,f32,u8,bool,Option<f32>,Option<f32>,&\'static [RuleDef]);','const DEFS:&[Def]=&[']
for name,v in meta.items():
 id,dur,stack,default,wear,creative,n=v
 damage=attrs[name].get('minecraft:attack_damage');speed=attrs[name].get('minecraft:attack_speed');damage='None' if damage is None else 'Some('+lit(damage)+')';speed='None' if speed is None else 'Some('+lit(speed)+')'
 a.append(f'(\"{name}\",{id},{dur},{stack},{lit(default)},{wear},{creative},{damage},{speed},&[')
 for idx,tag,sp,corr,cnt,members in rules[name]:
  direct='&['+','.join(f'\"{n}\"' for n in members.split(','))+']' if tag=='direct' else '&[]'
  sp='None' if sp=='none' else 'Some('+lit(sp)+')';corr='None' if corr=='none' else f'Some({corr})'
  a.append(f'(\"{tag}\",{direct},{sp},{corr}),')
 a.append(']),')
a+= ['];','impl Tools{pub fn load(r:&mut Reference)->Result<Self,String>{let mut tools=BTreeMap::new();let cat=crate::source_catalog::installed()?;for &(name,id,durability,stack,default_speed,wear,creative_destroy,attack_damage,attack_speed,defs)in DEFS{if cat.source_item_id(name)!=Some(crate::source_catalog::ITEM_BASE+id){return Err(format!("Original tool item id differs {name}"))}let mut rules=Vec::new();for &(tag,direct,speed,correct)in defs{let mut blocks=BTreeSet::new();if tag=="direct"{blocks.extend(direct.iter().map(|s|(*s).to_owned()));}else{crate::oak_tree::tag(r,tag.strip_prefix("#minecraft:").ok_or("Original tag namespace")?,&mut blocks,&mut BTreeSet::new())?;}rules.push(Rule{tag:tag.into(),blocks,speed,correct});}tools.insert(name.into(),Tool{id,durability,stack,default_speed,wear,creative_destroy,attack_damage,attack_speed,rules});}let mut fire=BTreeSet::new();crate::oak_tree::tag(r,"fire",&mut fire,&mut BTreeSet::new())?;Ok(Self{tools,fire})}', 'pub fn component(&self,item:&str,block:&str)->(f32,bool){let Some(t)=self.tools.get(item)else{return (1.,false)};let speed=t.rules.iter().find_map(|r|if r.blocks.contains(block){r.speed}else{None}).unwrap_or(t.default_speed);let correct=t.rules.iter().find_map(|r|if r.blocks.contains(block){r.correct}else{None}).unwrap_or(false);(speed,correct)}','pub fn wear(&self,item:&str,block:&str,hardness:f32)->u8{let Some(t)=self.tools.get(item)else{return 0};if item=="minecraft:shears"{if self.fire.contains(block){0}else{t.wear}}else if hardness==0.{0}else{t.wear}}','pub fn player_correct(&self,item:&str,block:&str,required:bool)->bool{!required||self.component(item,block).1}','}']
(p/'source_tools.rs').write_text('\n'.join(a)+'\n')
f=p/'main.rs';s=f.read_text(encoding='utf-8-sig');assert 'mod tool;' in s;f.write_text(s.replace('mod tool;','mod tool;\nmod source_tools;'))
