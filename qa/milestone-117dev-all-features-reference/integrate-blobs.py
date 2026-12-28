from pathlib import Path
p=Path("src/worldgen.rs")
s=p.read_text(encoding="utf-8")
def rep(old,new,n=1):
 global s
 assert s.count(old)>=n,(old,s.count(old))
 s=s.replace(old,new,n)
rep('    source_biome_masks:', '    blobs: Option<crate::ore_feature::BlobSet>,\n    source_biome_masks:')
rep('            source_biome_masks: Default::default(),','            blobs: None,\n            source_biome_masks: Default::default(),')
rep('    pub fn enable_latest(self) -> Result<Self> {','''    pub fn enable_blobs(mut self, enabled: bool) -> Result<Self> {
        if enabled {
            if !self.post_enabled || !self.ordered_enabled {return Err("Source blobs require latest prior generator".into());}
            let names=self.biomes.entries.iter().map(|b|b.name.clone()).collect::<std::collections::BTreeSet<_>>();
            self.blobs=Some(crate::ore_feature::BlobSet::load(&mut self.reference,names)?);
        }
        Ok(self)
    }
    pub fn enable_latest(self) -> Result<Self> { self.enable_v9()?.enable_blobs(true) }
    pub fn enable_v9(self) -> Result<Self> {''')
rep('        if self.post_enabled && self.ordered_enabled {','        if self.blobs.is_some() {\n            "overworld_source_blobs_ore_post_v10"\n        } else if self.post_enabled && self.ordered_enabled {')
rep('        let mut mask = 0u16;\n        if !self.ordered_enabled {','        let blobs=self.blobs.clone();\n        let mut mask = 0u16;\n        if !self.ordered_enabled {')
rep('                if self.ordered_enabled {\n                    mask |= *self','''                if let Some(b)=&blobs {
                    // Original FeatureSorter collects all biome IDs stored in nearby chunk sections.
                    for x in cx*4..cx*4+4 {for z in cz*4..cz*4+4 {for y in -16..80 {
                        let q=self.biomes.quart([x,y,z]);
                        mask |= b.mask(&self.biomes.entries[q].name).ok_or("Unknown native blob biome")?;
                    }}}
                } else if self.ordered_enabled {
                    mask |= *self''')
rep('        let host = |p: crate::ore_feature::Pos| -> u8 {','        let base_cell = |p: crate::ore_feature::Pos| -> u8 {')
rep('''            let b = c[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384 + p.1 + 64) as usize];
            match b {''','''            c[((p.0.rem_euclid(16) * 16 + p.2.rem_euclid(16)) * 384 + p.1 + 64) as usize]
        };
        let host=|p| {
            match base_cell(p) {''')
# outside raw chunk should be nonhost not stone id 3! base_cell return sentinel MAX+1 (not AIR)
rep('''            let Some(c) = raw.get(&(p.0.div_euclid(16), p.2.div_euclid(16))) else {
                return 3;
            };''','''            let Some(c) = raw.get(&(p.0.div_euclid(16), p.2.div_euclid(16))) else {
                return 255;
            };''')
rep('        for (trace, &i) in order.iter().enumerate() {','''        if let Some(blobs)=&blobs {
            let mut writes=std::collections::BTreeMap::<Pos,u8>::new();
            for i in 0..16 {
                if mask & (1<<i)==0 {continue}
                r.feature_seed(d,FULL_ORE_INDICES[i],6);
                let (ore,placement,chance)=blobs.spec(i);
                if chance==1 || r.next_float()<1./chance as f32 {
                    placed_ore_attempts(placement,k.0*16,k.1*16,-64,384,&mut r,|p,r|{
                        if blobs.mask(self.biomes.get([p.0,p.1,p.2])).is_none_or(|m|m&(1<<i)==0) {return}
                        for (pos,name) in ore_spans(ore,p,r,(-64,319),
                            |a,b,c,d,y|(a..=c).any(|x|(b..=d).any(|z|heights.get(&(x,z)).is_some_and(|&h|h>=y))),
                            |p| {
                                let b=writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
                                match b {
                                    AIR=>0,
                                    STONE|27|29|31=>1,
                                    DEEPSLATE=>2,
                                    127 if i<9 || p.1>=4=>1,
                                    127=>2,
                                    _=>3,
                                }
                            },
                            |p|(p.0.div_euclid(16)-k.0).abs()<=1 && (p.2.div_euclid(16)-k.1).abs()<=1,
                        ) {
                            let id=blob_output(name).expect("Validated source ore output");
                            writes.insert(pos,id);
                        }
                    });
                }
                self.iron_trace.insert((k.0,k.1,i),r.next_long());
            }
            let v=std::sync::Arc::new(writes.into_iter().collect::<Vec<_>>());
            for &(p,b) in v.iter(){
                self.decoration_cells.entry((p.0.div_euclid(16),p.2.div_euclid(16))).or_default().insert(p,b);
            }
            self.decorated_origins.insert(k);
            return Ok(v)
        }
        for (trace, &i) in order.iter().enumerate() {''')
rep('''                            | DEEPSLATE_COAL_ORE
                    )
                })
                .ok_or("Source ore state")''','''                            | DEEPSLATE_COAL_ORE
                    ) || self.blobs.is_some() && matches!(*b,DIRT|GRAVEL|27|29|31|127)
                })
                .ok_or("Source ore state")''')
rep('            .enable_latest()\n            .unwrap(),','            .enable_v9()\n            .unwrap(),')
p.write_text(s,encoding="utf-8")
p=Path("src/world.rs");s=p.read_text(encoding="utf-8")
s=s.replace('| "overworld_source_all_carvers_ore_post_v9"','| "overworld_source_all_carvers_ore_post_v9"\n                                | "overworld_source_blobs_ore_post_v10"')
s=s.replace('t.enable_postprocessing(g == "overworld_source_all_carvers_ore_post_v9")','t.enable_postprocessing(matches!(g,"overworld_source_all_carvers_ore_post_v9"|"overworld_source_blobs_ore_post_v10"))')
s=s.replace('                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;\n                terrain','                    .and_then(|t|t.enable_blobs(g=="overworld_source_blobs_ore_post_v10"))\n                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;\n                terrain',1)
p.write_text(s,encoding="utf-8")
p=Path("src/main.rs");s=p.read_text(encoding="utf-8")
s=s.replace('text.contains("generator overworld_source_all_carvers_ore_post_v9")','text.contains("generator overworld_source_blobs_ore_post_v10")')
p.write_text(s,encoding="utf-8")
p=Path("src/ore_feature.rs");s=p.read_text(encoding="utf-8")+Path("qa/milestone-117dev-all-features-reference/blob-stage.rs").read_text(encoding="utf-8-sig")+'''
pub fn blob_output(name:&str)->Option<u8>{
    use crate::world::*;
    Some(match name{
        "dirt"=>DIRT,"gravel"=>GRAVEL,"granite"=>27,"diorite"=>29,"andesite"=>31,"tuff"=>127,
        "iron_ore"=>IRON_ORE,"deepslate_iron_ore"=>DEEPSLATE_IRON_ORE,"copper_ore"=>COPPER_ORE,
        "deepslate_copper_ore"=>DEEPSLATE_COPPER_ORE,"coal_ore"=>COAL_ORE,"deepslate_coal_ore"=>DEEPSLATE_COAL_ORE,
        _=>return None,
    })
}
'''
p.write_text(s,encoding="utf-8")
