from pathlib import Path
import shutil
def edit(p,pairs):
 p=Path(p);s=p.read_text()
 for a,b,n in pairs:
  assert s.count(a)==n,(p,a[:120],s.count(a),n);s=s.replace(a,b)
 p.write_text(s)
q=Path(__file__).resolve().parent
shutil.copyfile(q/'spring-stage.rs',Path('src/springs.rs'))
edit('src/main.rs',[('mod underground;', 'mod underground;\nmod springs;',1)])
edit('src/worldgen.rs',[
 ('    remaining: Option<crate::underground::RemainingSet>,','    remaining: Option<crate::underground::RemainingSet>,\n    springs:Option<crate::springs::Springs>,\n    spring_ticks:Vec<(crate::ore_feature::Pos,u8,u32)>,\n    spring_trace:std::collections::BTreeMap<(i32,i32,usize),(bool,u64)>,',1),
 ('            remaining: None,','            remaining: None,\n            springs:None,\n            spring_ticks:Default::default(),\n            spring_trace:Default::default(),',1),
 ('    pub fn enable_latest(self) -> Result<Self> {\n        self.enable_v12()?.enable_remaining(true)\n    }','''    pub fn enable_latest(self)->Result<Self>{self.enable_v13()?.enable_springs(true)}
    pub fn enable_v13(self)->Result<Self>{self.enable_v12()?.enable_remaining(true)}
    pub fn enable_springs(mut self, enabled:bool)->Result<Self>{
       if enabled {
          if self.remaining.is_none(){return Err("Springs require stage6 v13".into())}
          let names=self.biomes.entries.iter().map(|b|b.name.clone()).collect::<std::collections::BTreeSet<_>>();
          self.springs=Some(crate::springs::Springs::load(&mut self.reference,names)?);
       }
       Ok(self)
    }''',1),
 ('        if self.remaining.is_some() {\n            "overworld_source_all_underground_v13"','        if self.springs.is_some(){"overworld_source_springs_v14"}else if self.remaining.is_some() {\n            "overworld_source_all_underground_v13"',1),
 ('                            full_feature_biomes.insert(biome.to_owned());','                            if let Some(s)=&self.springs{full_feature_mask|=s.mask(biome).ok_or("Source spring biome")?;}\n                            full_feature_biomes.insert(biome.to_owned());',1),
 ('        let remaining = self.remaining.clone();','        let remaining = self.remaining.clone();\n        let springs=self.springs.clone();',1),
 ('.rposition(|&b| b != AIR && fluid_state(b).is_none())','.rposition(|&b| springs.as_ref().map_or_else(||b != AIR && fluid_state(b).is_none(),|s|s.ocean_floor(b)))',1),
 ('            let v = std::sync::Arc::new(writes.into_iter().collect::<Vec<_>>());','''            if let Some(s)=&springs{
                for i in 0..3 {
                    if mask&(1u64<<(55+i))==0 {continue}
                    r.feature_seed(d,i as i32,8);
                    let base=|p:crate::ore_feature::Pos|self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied().unwrap_or_else(||base_cell(p));
                    let biome=|p:crate::ore_feature::Pos|s.mask(self.biomes.get([p.0,p.1,p.2])).is_some_and(|m|m&(1u64<<(55+i))!=0);
                    let placed=s.place(i,k,&mut r,base,biome,&mut writes,&mut self.spring_ticks);
                    self.spring_trace.insert((k.0,k.1,i),(placed,r.next_long()));
                }
            }
            let v = std::sync::Arc::new(writes.into_iter().collect::<Vec<_>>());''',1),
 ('    pub fn encode_decoration(&self) -> String {','''    pub fn source_spring_ticks(&self,k:(i32,i32))->Vec<(crate::ore_feature::Pos,u8,u32)>{
      self.spring_ticks.iter().copied().filter(|(p,_,_)|(p.0.div_euclid(16),p.2.div_euclid(16))==k).collect()
    }
    pub fn encode_decoration(&self) -> String {''',1),
 ('        if self.post_enabled {\n            s += &format!("source_postprocessed', '''        if self.springs.is_some(){
            s+=&format!("source_spring_ticks {}\\n",self.spring_ticks.len());
            for &(p,b,d)in &self.spring_ticks{s+=&format!("source_spring {} {} {} {} {}\\n",p.0,p.1,p.2,b,d);}
        }
        if self.post_enabled {
            s += &format!("source_postprocessed''',1),
 ('                })\n                .ok_or("Source ore state")?;','                    || self.springs.is_some() && matches!(*b,WATER_START|LAVA_START)\n                })\n                .ok_or("Source ore state")?;',1),
 ('        if self.post_enabled {\n            let n = parse_count(it.next(), "source_postprocessed ','''        if self.springs.is_some(){
            let n=parse_count(it.next(),"source_spring_ticks ",5_000_000)?;
            for _ in 0..n{
              let v=it.next().ok_or("Missing spring tick")?.split_whitespace().collect::<Vec<_>>();
              if v.len()!=6||v[0]!="source_spring"{return Err("Invalid spring tick".into())}
              let p=(coord(v[1]).ok_or("Spring x")?,v[2].parse::<i32>().ok().filter(|y|(-64..320).contains(y)).ok_or("Spring y")?,coord(v[3]).ok_or("Spring z")?);
              let b=v[4].parse::<u8>().ok().filter(|b|matches!(*b,WATER_START|LAVA_START)).ok_or("Spring fluid")?;
              let d=v[5].parse::<u32>().ok().filter(|d|*d==0).ok_or("Spring delay")?;
              if !self.decorated_origins.contains(&(p.0.div_euclid(16),p.2.div_euclid(16))){return Err("Unowned spring tick".into())}
              // A later decoration can replace a block; retain its original schedule call.
              self.spring_ticks.push((p,b,d));
            }
        }
        if self.post_enabled {
            let n = parse_count(it.next(), "source_postprocessed ''',1),
 ('                .enable_latest()\n                .unwrap();','                .enable_v13()\n                .unwrap();',2)
 ])
p=Path('src/world.rs');s=p.read_text()
# Every existing load feature enabled on v13 remains enabled in v14.
needle='| "overworld_source_all_underground_v13"'
assert s.count(needle)==11,s.count(needle)
s=s.replace(needle,needle+'\n                                | "overworld_source_springs_v14"')
s=s.replace('.and_then(|t| t.enable_remaining(g == "overworld_source_all_underground_v13"))','.and_then(|t|t.enable_remaining(matches!(g,"overworld_source_all_underground_v13"|"overworld_source_springs_v14")))\n                    .and_then(|t|t.enable_springs(g=="overworld_source_springs_v14"))')
# Frozen v13 regression remains the same named generator, not "latest".
s=s.replace('let mut fresh = World::new_source(open(2641).unwrap().enable_latest().unwrap());','let mut fresh = World::new_source(open(2641).unwrap().enable_v13().unwrap());')
# Source chunk-scheduled tick calls predate postProcessGeneration.
# Install zero-delay queue entries before raw immediate fluid postprocessing.
needle='                // The official LevelChunk.postProcessGeneration calls fluid.tick immediately,'
assert s.count(needle)==1
s=s.replace(needle, """                let ticks=self.source.as_ref().unwrap().borrow().source_spring_ticks(k);
                if !ticks.is_empty(){self.begin_water_clock();}
                for(p,b,d)in ticks {
                  let due=self.water_tick+d as u64;
                  if b==WATER_START{self.water_queue.schedule(p,due);}
                  else if b==LAVA_START{self.lava_queue.schedule(p,due);}
                }
"""+needle)
p.write_text(s)


