from pathlib import Path
import shutil,re
q=Path('qa/milestone-126dev-remaining-underground-reference')
def edit(path,pairs):
 p=Path(path);s=p.read_text()
 for a,b,count in pairs:
  if s.count(a)!=count:raise Exception((path,a[:70],s.count(a),count))
  s=s.replace(a,b)
 p.write_text(s)
s=(q/'remaining-stage.rs').read_text().replace('crate::world::extra_cube_id("sandstone").expect("sandstone state")','33')
Path('src/underground.rs').write_text(s)
edit('src/main.rs',[('mod ore_feature;','mod ore_feature;\nmod underground;',1)])
edit('src/world.rs',[
 ('pub const MAX_STATE: u8 = 156;','''pub const CLAY:u8=157;
pub const MAGMA_BLOCK:u8=158;
pub const EMERALD_ORE:u8=159;
pub const DEEPSLATE_EMERALD_ORE:u8=160;
pub const MAX_STATE:u8=160;
pub fn remaining_name(b:u8)->Option<&'static str>{match b {CLAY=>Some("clay"),MAGMA_BLOCK=>Some("magma_block"),EMERALD_ORE=>Some("emerald_ore"),DEEPSLATE_EMERALD_ORE=>Some("deepslate_emerald_ore"),_=>None}}''',1),
 ('        b if deep_ore_name(b).is_some() => Some(format!("cube/{}", deep_ore_name(b).unwrap())),','        b if deep_ore_name(b).is_some() => Some(format!("cube/{}", deep_ore_name(b).unwrap())),\n        b if remaining_name(b).is_some()=>Some(format!("cube/{}",remaining_name(b).unwrap())),',1),
])
p=Path('src/world.rs');s=p.read_text()
s=s.replace('| "overworld_source_ice_ores_post_v12"','| "overworld_source_ice_ores_post_v12"\n                    | "overworld_source_all_underground_v13"')
s=s.replace('.and_then(|t| t.enable_ice_ores(g == "overworld_source_ice_ores_post_v12"))','.and_then(|t| t.enable_ice_ores(matches!(g,"overworld_source_ice_ores_post_v12"|"overworld_source_all_underground_v13")))\n                    .and_then(|t|t.enable_remaining(g=="overworld_source_all_underground_v13"))')
p.write_text(s)
edit('src/palette.rs',[
 ('                    b if deep_ore_name(b).is_some() => (','                    b if remaining_name(b).is_some()=>(remaining_name(b).unwrap(),props(&[])),\n                    b if deep_ore_name(b).is_some() => (',1)
])
edit('src/assets.rs',[('        .chain(crate::world::GOLD_ORE..=crate::world::DEEPSLATE_LAPIS_ORE)','        .chain(crate::world::GOLD_ORE..=crate::world::DEEPSLATE_LAPIS_ORE)\n        .chain(crate::world::CLAY..=crate::world::DEEPSLATE_EMERALD_ORE)',1)])
edit('src/ore_feature.rs',[('        "lapis_ore" => LAPIS_ORE,','        "clay"=>CLAY,\n        "emerald_ore"=>EMERALD_ORE,\n        "deepslate_emerald_ore"=>DEEPSLATE_EMERALD_ORE,\n        "lapis_ore" => LAPIS_ORE,',1)])
edit('src/worldgen.rs',[
 ('    ice_ores: Option<crate::ore_feature::IceSet>,','    ice_ores: Option<crate::ore_feature::IceSet>,\n    remaining:Option<crate::underground::RemainingSet>,\n    decoration_post:std::collections::BTreeSet<crate::ore_feature::Pos>,',1),
 ('            ice_ores: None,','            ice_ores: None,\n            remaining:None,\n            decoration_post:Default::default(),',1),
 ('''    pub fn enable_latest(self) -> Result<Self> {
        self.enable_v11()?.enable_ice_ores(true)
    }''','''    pub fn enable_latest(self)->Result<Self>{self.enable_v12()?.enable_remaining(true)}
    pub fn enable_v12(self) -> Result<Self> {self.enable_v11()?.enable_ice_ores(true)}
    pub fn enable_remaining(mut self,enabled:bool)->Result<Self>{
      if enabled{
        if self.ice_ores.is_none(){return Err("All underground requires existing v12".into())}
        let names=self.biomes.entries.iter().map(|b|b.name.clone()).collect::<std::collections::BTreeSet<_>>();
        self.remaining=Some(crate::underground::RemainingSet::load(&mut self.reference,names)?);
      } Ok(self)
    }''',1),
 ('''        if self.ice_ores.is_some() {
            "overworld_source_ice_ores_post_v12"''','''        if self.remaining.is_some(){
            "overworld_source_all_underground_v13"
        }else if self.ice_ores.is_some() {
            "overworld_source_ice_ores_post_v12"''',1),
 ('        let ice = self.ice_ores.clone();','        let ice = self.ice_ores.clone();\n        let remaining=self.remaining.clone();',1),
 ('''                                mask |= if let Some(i) = &ice {''','''                                if let Some(r)=&remaining {mask|=r.mask(name).ok_or("Unknown source remaining biome")?;}
                                mask |= if let Some(i) = &ice {''',1),
 ('''            let count = if ice.is_some() {
                47''','''            let count = if remaining.is_some(){55}else if ice.is_some() {
                47''',1),
 ('''                r.feature_seed(d, index, 6);
                let IceSpec {''','''                r.feature_seed(d,index,6);
                if i>=47{
                    let set=remaining.as_ref().expect("Remaining feature index");
                    let base=|p:crate::ore_feature::Pos|self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied().unwrap_or_else(||base_cell(p));
                    let biome=|p:crate::ore_feature::Pos|set.mask(self.biomes.get([p.0,p.1,p.2])).is_some_and(|m|m&(1u64<<i)!=0);
                    set.place(i,k,&mut r,&heights,base,biome,&mut writes,&mut self.decoration_post);
                    self.iron_trace.insert((k.0,k.1,i),r.next_long());
                    continue
                }
                let IceSpec {''',1),
 ('''        self.source_post
            .get(&k)
            .cloned()
            .ok_or("Missing source post-processing record".into())''','''        let mut result=self.source_post.get(&k).cloned().ok_or("Missing source post-processing record".to_string())?;
        if self.remaining.is_some(){for &(x,y,z)in &self.decoration_post{if (x.div_euclid(16),z.div_euclid(16))==k&&!result.contains(&[x,y,z]){result.push([x,y,z]);}}}
        Ok(result)''',1),
 ('''        if self.post_enabled {
            s += &format!("source_postprocessed''','''        if self.remaining.is_some(){s+=&format!("source_decoration_post {}\\n",self.decoration_post.len());for &(x,y,z)in &self.decoration_post{s+=&format!("source_disk_post {x} {y} {z}\\n");}}
        if self.post_enabled {
            s += &format!("source_postprocessed''',1),
 ('''                        || self.ice_ores.is_some() && matches!(*b, STONE | DEEPSLATE)''','''                        || self.ice_ores.is_some() && matches!(*b, STONE | DEEPSLATE)
                        ||self.remaining.is_some()&&matches!(*b,CLAY|MAGMA_BLOCK|EMERALD_ORE|DEEPSLATE_EMERALD_ORE|GRASS|SAND|33)''',1),
 ('''        if self.post_enabled {
            let n = parse_count(it.next(), "source_postprocessed''','''        if self.remaining.is_some(){
            let n=parse_count(it.next(),"source_decoration_post ",5_000_000)?;
            for _ in 0..n{let v=it.next().ok_or("Missing disk post")?.split_whitespace().collect::<Vec<_>>();if v.len()!=4||v[0]!="source_disk_post"{return Err("Invalid disk post".into())}
             let p=(coord(v[1]).ok_or("disk post x")?,v[2].parse::<i32>().ok().filter(|y|(-64..320).contains(y)).ok_or("disk post y")?,coord(v[3]).ok_or("disk post z")?);
             if !self.decoration_post.insert(p){return Err("Duplicate disk post".into())}
            }
        }
        if self.post_enabled {
            let n = parse_count(it.next(), "source_postprocessed''',1),
])
# Preserve previous isolated v12 benchmark; latest is the new world path.
p=Path('src/worldgen.rs');s=p.read_text();i=s.index('fn source_ice_cave_ore_when_supplied()');s=s[:i]+s[i:].replace('.enable_latest()','.enable_v12()');p.write_text(s)
p=Path('src/main.rs');s=p.read_text().replace('generator overworld_source_ice_ores_post_v12','generator overworld_source_all_underground_v13')
s=s.replace('let mut new_ice = new_normal_world(&cfg, 2641)?;', 'let mut new_ice=World::new_source(open_source_terrain(&cfg,2641)?.enable_v12()?);')
i=s.index('let file = dir.join("native-ice-cave-ore.xyo")');s=s[:i]+s[i:].replace('generator overworld_source_all_underground_v13','generator overworld_source_ice_ores_post_v12',1);p.write_text(s)
edit('src/lightblocks.rs',[
 ('c7109b5d334491e9a9f3161a7ae969154c89550331d6c736595142a11a079feb','16a42c5ae03ce2a53a06d4727973a8300095aacb3e3f1a7cdc998d66dc5f14a1',1),
 ('2a44391b33b25cd9e4f54ab2ee3b0f8847ad555eeb8421855f44ff8ddcc3e233','9defd7d945a9d70dc8bad1aa5fea50da9f44ab88d96ef645d77a091ea7cf42e',1)
])
edit('src/weather.rs',[
 ('fe2bc6dc07facaa283103affd8c4842e5695a4b3c7d9d9c7dc9a66dfd1f14f75','3b1be73762d82e02c4d0080e4ef2fbb733bfffee9f5494b2b923c3c053368d0b9',1),
 ('if profiles.len() != 297','if profiles.len() != 301',1)
])
