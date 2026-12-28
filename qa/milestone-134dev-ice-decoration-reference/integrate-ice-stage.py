from pathlib import Path
def edit(p,pairs):
 p=Path(p);s=p.read_text()
 for a,b,n in pairs:
  assert s.count(a)==n,(p,a[:100],s.count(a),n);s=s.replace(a,b)
 p.write_text(s)
edit('src/worldgen.rs',[
 ('    springs: Option<crate::springs::Springs>,','    springs: Option<crate::springs::Springs>,\n    ice_decor:Option<crate::ice_decor::IceDecor>,\n    ice_decor_trace:std::collections::BTreeMap<(i32,i32,usize),(bool,u64)>,',1),
 ('            springs: None,','            springs: None,\n            ice_decor:None,\n            ice_decor_trace:Default::default(),',1),
 ('    pub fn enable_latest(self) -> Result<Self> {\n        self.enable_v13()?.enable_springs(true)\n    }','''    pub fn enable_latest(self)->Result<Self>{self.enable_v14()?.enable_ice_decor(true)}
    pub fn enable_v14(self)->Result<Self>{self.enable_v13()?.enable_springs(true)}
    pub fn enable_ice_decor(mut self,enabled:bool)->Result<Self>{
       if enabled{
          if self.springs.is_none(){return Err("Ice decor requires v14".into())}
          let names=self.biomes.entries.iter().map(|b|b.name.clone()).collect::<std::collections::BTreeSet<_>>();
          self.ice_decor=Some(crate::ice_decor::IceDecor::load(&mut self.reference,names)?);
       }
       Ok(self)
    }''',1),
 ('pub const LATEST_GENERATOR: &\'static str = "overworld_source_springs_v14";','pub const LATEST_GENERATOR: &\'static str = "overworld_source_ice_decor_v15";',1),
 ('        if self.springs.is_some() {\n            Self::LATEST_GENERATOR','        if self.ice_decor.is_some(){Self::LATEST_GENERATOR}else if self.springs.is_some() {\n            "overworld_source_springs_v14"',1),
 ('                            full_feature_biomes.insert(biome.to_owned());','                            if let Some(s)=&self.ice_decor{full_feature_mask|=s.mask(biome).ok_or("Source ice decor biome")?;}\n                            full_feature_biomes.insert(biome.to_owned());',1),
 ('        let springs = self.springs.clone();','        let springs = self.springs.clone();\n        let ice_decor=self.ice_decor.clone();',1),
 ('            if let Some(s) = &springs {\n                for i in 0..3 {','''            if let Some(s)=&ice_decor{
                for i in 0..2{
                    if mask&(1u64<<(58+i))==0{continue}
                    r.feature_seed(d,i as i32,7);
                    let base=|p:crate::ore_feature::Pos|self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied().unwrap_or_else(||base_cell(p));
                    let biome=|p:crate::ore_feature::Pos|s.mask(self.biomes.get([p.0,p.1,p.2])).is_some_and(|m|m&(1u64<<(58+i))!=0);
                    let placed=s.place(i,k,&mut r,base,biome,&mut writes);
                    self.ice_decor_trace.insert((k.0,k.1,i),(placed,r.next_long()));
                }
            }
            if let Some(s) = &springs {
                for i in 0..3 {''',1),
 ('                        || self.springs.is_some() && matches!(*b, WATER_START | LAVA_START)','                        || self.springs.is_some() && matches!(*b, WATER_START | LAVA_START)\n                        || self.ice_decor.is_some()&&ice_decor_state(*b)',1),
 ('                .enable_latest()\n                .unwrap();','                .enable_v14()\n                .unwrap();',2)
 ])
p=Path('src/world.rs');s=p.read_text()
needle='| "overworld_source_springs_v14"'
# Don't add v15 to marker or test literals; match restore feature-chain region only.
a=s.index('            ) {\n                let mut terrain = open_source(seed)')
b=s.index('                terrain\n                    .decode_decoration',a)
start=s.rfind('            if matches!(',0,a)
if start<0:start=s.rfind('            matches!(',0,a)
assert start>=0
part=s[start:b]
part=part.replace(needle,needle+'\n                                | "overworld_source_ice_decor_v15"')
# last equality needs both
old='.and_then(|t| t.enable_springs(g == "overworld_source_springs_v14"))'
assert old in part
part=part.replace(old,'.and_then(|t| t.enable_springs(matches!(g,"overworld_source_springs_v14"|"overworld_source_ice_decor_v15")))\n                    .and_then(|t|t.enable_ice_decor(g=="overworld_source_ice_decor_v15"))')
s=s[:start]+part+s[b:]
s=s.replace('let mut fresh = World::new_source(open(2641).unwrap().enable_latest().unwrap());','let mut fresh = World::new_source(open(2641).unwrap().enable_v14().unwrap());')
p.write_text(s)

