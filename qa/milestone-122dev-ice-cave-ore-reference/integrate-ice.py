from pathlib import Path
def read(f):return Path(f).read_text(encoding="utf-8")
def write(f,s):Path(f).write_text(s,encoding="utf-8")
def rep(a,b,n=1):
 global s
 assert s.count(a)>=n,(a,s.count(a))
 s=s.replace(a,b,n)
f="src/ore_feature.rs";s=read(f)+ "\n"+read("qa/milestone-122dev-ice-cave-ore-reference/ice-stage.rs").lstrip("\ufeff")
rep('        "dirt" => DIRT,','        "stone" => STONE,\n        "deepslate" => DEEPSLATE,\n        "dirt" => DIRT,')
write(f,s)
f="src/worldgen.rs";s=read(f)
rep("    deep_ores: Option<crate::ore_feature::DeepSet>,","    deep_ores: Option<crate::ore_feature::DeepSet>,\n    ice_ores:Option<crate::ore_feature::IceSet>,")
rep("            deep_ores: None,","            deep_ores: None,\n            ice_ores:None,")
rep('''    pub fn enable_latest(self) -> Result<Self> {
        self.enable_v10()?.enable_deep_ores(true)
    }''','''    pub fn enable_latest(self)->Result<Self>{self.enable_v11()?.enable_ice_ores(true)}
    pub fn enable_v11(self)->Result<Self>{self.enable_v10()?.enable_deep_ores(true)}
    pub fn enable_ice_ores(mut self,enabled:bool)->Result<Self>{
        if enabled{
            if self.deep_ores.is_none(){return Err("Ice cave stage requires complete ordinary ore stage".into())}
            let names=self.biomes.entries.iter().map(|b|b.name.clone()).collect::<std::collections::BTreeSet<_>>();
            self.ice_ores=Some(crate::ore_feature::IceSet::load(&mut self.reference,names)?);
        }
        Ok(self)
    }''')
rep('''        if self.deep_ores.is_some() {
            "overworld_source_deep_ores_post_v11"''','''        if self.ice_ores.is_some(){"overworld_source_ice_ores_post_v12"}
        else if self.deep_ores.is_some() {
            "overworld_source_deep_ores_post_v11"''')
a=s.index("    fn iron_origin(");b=s.index("        if let Some(blobs)",a);mid=s[a:b]
mid=mid.replace("let mut mask = 0u32;","let ice=self.ice_ores.clone();\n        let mut mask=0u64;")
mid=mid.replace("as u32;", "as u64;")
mid=mid.replace("mask |= if let Some(d) = &deep {","mask |= if let Some(i)=&ice{i.mask(name).ok_or(\"Unknown native ice ore biome\")?}else if let Some(d) = &deep {")
mid=mid.replace('d.mask(name).ok_or("Unknown native deep ore biome")?','d.mask(name).ok_or("Unknown native deep ore biome")? as u64')
s=s[:a]+mid+s[b:]
# Replace all native ordered blob/ore work, preserving non-ice behavior indices and RNG.
a=s.index("            let indices: &[i32] = if deep.is_some()",a)
b=s.index("            let v = std::sync::Arc::new(writes",a)
s=s[:a]+'''            let count=if ice.is_some(){47}else if deep.is_some(){DEEP_FULL_INDICES.len()}else{FULL_ORE_INDICES.len()};
            for i in 0..count {
                if mask & (1u64 <<i)==0{continue}
                let index=if ice.is_some(){i as i32}else if deep.is_some(){DEEP_FULL_INDICES[i]}else{FULL_ORE_INDICES[i]};
                r.feature_seed(d,index,6);
                let IceSpec{ore,normalizer,mut placement,chance,range}=if let Some(ice)=&ice{
                    ice.spec(blobs,deep.as_ref().expect("ice requires deep"),i)
                }else{
                    let (o,p,c,range)=if let Some(deep)=&deep{deep.spec(blobs,i)}else{let(o,p,c)=blobs.spec(i);(o,p,c,None)};
                    IceSpec{ore:o,normalizer:None,placement:p,chance:c,range}
                };
                if let Some((lo,hi))=range{placement.count=lo+r.next_int(hi-lo+1);}
                if chance==1||r.next_float()<1./chance as f32{
                    placed_ore_attempts(placement,k.0*16,k.1*16,-64,384,&mut r,|p,r|{
                        let biome=self.biomes.get([p.0,p.1,p.2]);
                        let mask=if let Some(ice)=&ice{ice.mask(biome)}else if let Some(d)=&deep{d.mask(biome).map(u64::from)}else{blobs.mask(biome).map(u64::from)};
                        if mask.is_none_or(|m|m&(1u64<<i)==0){return}
                        let stages=[normalizer,Some(ore)];
                        for (j,kind) in stages.into_iter().enumerate(){
                            let Some(kind)=kind else{continue};
                            let normalize=j==0;
                            let ice_blob=ice.is_some()&&(25..30).contains(&i);
                            for (pos,name) in ore_spans(kind,p,r,(-64,319),
                                |a,b,c,d,y|(a..=c).any(|x|(b..=d).any(|z|heights.get(&(x,z)).is_some_and(|&h|h>=y))),
                                |p|{
                                    let b=writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
                                    match b{
                                        AIR=>0,
                                        STONE|27|29|31=>1,
                                        DEEPSLATE=>2,
                                        127 if i<9||p.1>=4||ice_blob=>1,
                                        127=>2,
                                        128|PACKED_ICE if normalize=>if p.1>=4{1}else{2},
                                        128|PACKED_ICE if ice_blob=>1,
                                        _=>3,
                                    }
                                },
                                |p|(p.0.div_euclid(16)-k.0).abs()<=1&&(p.2.div_euclid(16)-k.1).abs()<=1){
                                    let id=blob_output(name).expect("Validated source ore output");writes.insert(pos,id);
                            }
                        }
                    });
                }
                self.iron_trace.insert((k.0,k.1,i),r.next_long());
            }
'''+s[b:]
rep('''|| self.deep_ores.is_some() && (GOLD_ORE..=DEEPSLATE_LAPIS_ORE).contains(b)''','''|| self.deep_ores.is_some() && (GOLD_ORE..=DEEPSLATE_LAPIS_ORE).contains(b)
                        || self.ice_ores.is_some() && matches!(*b,STONE|DEEPSLATE)''')
# Keep exact older feature oracle at v11; new oracle uses v12.
a=s.index("fn source_deep_ore_if_supplied()")
s=s[:a]+s[a:].replace(".enable_latest()",".enable_v11()")
write(f,s)
f="src/world.rs";s=read(f)
s=s.replace('| "overworld_source_deep_ores_post_v11"','| "overworld_source_deep_ores_post_v11"\n                                | "overworld_source_ice_ores_post_v12"')
rep('''.and_then(|t| t.enable_deep_ores(g == "overworld_source_deep_ores_post_v11"))''','''.and_then(|t|t.enable_deep_ores(matches!(g,"overworld_source_deep_ores_post_v11"|"overworld_source_ice_ores_post_v12")))
                    .and_then(|t|t.enable_ice_ores(g=="overworld_source_ice_ores_post_v12"))''')
# Existing v8/v9 new-v11 baseline proof must stay the exact documented result
rep("World::new_source(open(2641).unwrap().enable_latest().unwrap())","World::new_source(open(2641).unwrap().enable_v11().unwrap())")
write(f,s)
f="src/main.rs";s=read(f)
s=s.replace("generator overworld_source_deep_ores_post_v11","generator overworld_source_ice_ores_post_v12")
write(f,s)
