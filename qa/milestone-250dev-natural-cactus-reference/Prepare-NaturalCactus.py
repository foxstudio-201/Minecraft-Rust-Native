import pathlib,sys,re
s=pathlib.Path(sys.argv[1])
p=s/'main.rs';t=p.read_text();p.write_text(t+'\nmod cactus_feature;\n')
p=s/'cactus.rs';t=p.read_text();p.write_text(t.replace('fn installed()->','pub(crate) fn installed()->',1))
p=s/'grass_gen.rs';t=p.read_text();needle='            biomes.insert(name, mask);';assert needle in t
t=t.replace(needle,'''            for (i,n) in crate::cactus_feature::NAMES[1..].iter().enumerate(){
                if v["features"].get(9).and_then(Value::as_array).is_some_and(|l|l.iter().any(|v|v.as_str()==Some(&format!("minecraft:{n}")))) {
                    mask |= 1u64 << (36+i);
                }
            }
'''+needle,1);p.write_text(t)
p=s/'worldgen.rs';t=p.read_text()
t=t.replace('    sugar_cane_gen: Option<std::sync::Arc<crate::sugar_cane::Spec>>,','    sugar_cane_gen: Option<std::sync::Arc<crate::sugar_cane::Spec>>,\n    cactus_gen: bool,',1).replace('            sugar_cane_gen: None,','            sugar_cane_gen: None,\n            cactus_gen: false,',1)
t=t.replace('    pub fn enable_latest(self) -> Result<Self> {\n        self.enable_v38()\n    }\n    pub const LATEST_GENERATOR: &\'static str = "overworld_source_sugar_cane_v38";','''    pub fn enable_cactus(mut self)->Result<Self>{
        if self.sugar_cane_gen.is_none(){return Err("Cactus generation requires v38".into());}
        crate::cactus_feature::verify(&mut self.reference)?;
        crate::cactus::installed()?;
        self.cactus_gen=true;
        Ok(self)
    }
    pub fn enable_v39(self)->Result<Self>{self.enable_v38()?.enable_cactus()}
    pub fn enable_latest(self) -> Result<Self> {
        self.enable_v39()
    }
    pub const LATEST_GENERATOR: &'static str = "overworld_source_cactus_v39";''',1)
t=t.replace('if self.sugar_cane_gen.is_some() {\n            Self::LATEST_GENERATOR','if self.cactus_gen {\n            Self::LATEST_GENERATOR\n        } else if self.sugar_cane_gen.is_some() {\n            "overworld_source_sugar_cane_v38"',1)
t=t.replace('& if self.sugar_cane_gen.is_some() {\n                                        (1u64 << 36) - 1','& if self.cactus_gen {(1u64<<38)-1} else if self.sugar_cane_gen.is_some() {\n                                        (1u64 << 36) - 1',1)
# Source interleaving 78,79,81,86,87,91. Indices 36=decorated,37=desert.
t=t.replace('for i in [2usize, 1, 3, 0] {\n                    if grass_mask','for i in [2usize, 1, 3, 5, 4, 0] {\n                    if i>=4 && !self.cactus_gen {continue;}\n                    if grass_mask',1)
t=t.replace('r.feature_seed(d, crate::sugar_cane_feature::PLACED_INDEX[i], 9);','r.feature_seed(d, if i<4 {crate::sugar_cane_feature::PLACED_INDEX[i]} else {crate::cactus_feature::STAGE9[i-3] as u32}, 9);',1)
# feature_seed type inspect below.
t=t.replace('let (placed, cells) = crate::sugar_cane_feature::placed(\n                        i,','let (placed, cells) = if i>=4 {crate::cactus_feature::placed(i-3,k,&mut r,&base,&|b|profile.motion_blocking(b),&mut biome,crate::cactus::installed()?)?} else {crate::sugar_cane_feature::placed(\n                        i,',1).replace('                        spec,\n                    )?;\n                    self.spruce_tree_trace','                        spec,\n                    )?};\n                    self.spruce_tree_trace',1)
t=t.replace('|| self.sugar_cane_gen.is_some() && crate::sugar_cane::is(*b)','|| self.sugar_cane_gen.is_some() && crate::sugar_cane::is(*b)\n                        || self.cactus_gen && crate::cactus::is(*b)',1)
assert 'enable_v39' in t and 'cactus_feature::placed' in t and 'cactus_gen: bool' in t
# independent combined source test, preserve previous v38 test.
a=t.index('#[test]\nfn source_sugar_cane_worldgen_combined_when_supplied()')
f=t[a:]
# function is final in v38 source
f=f.replace('source_sugar_cane_worldgen_combined_when_supplied','source_cactus_worldgen_combined_when_supplied').replace('XYO_SUGAR_CANE_WORLDGEN_REFERENCE','XYO_CACTUS_WORLDGEN_REFERENCE').replace('.enable_v38()','.enable_v39()')
a1=f.index('    let regions = vec![');b1=f.index('    let mut cane_cells',a1)
f=f[:a1]+'''    let regions=vec![("cactus-positive-88-143",88,143),("cactus-positive-89-144",89,144),("cactus-positive-91-148",91,148),("cactus-positive-105-141",105,141),("cactus-positive-106-140",106,140),("cactus-positive-475--254",475,-254)];
    let mut cactus_cells=0;
'''+f[b1:]
f=f.replace('            let mut t = SourceTerrain::open','            if label=="-reverse" && (ox,oz)!=(89,144){continue;}\n            let mut t = SourceTerrain::open',1)
f=f.replace('32, 91, 79, 78, 81','32, 91, 79, 78, 81,87,86',1)
f=f.replace('                        if p[5].starts_with("Block{minecraft:sugar_cane}")','                        if p[5].starts_with("Block{minecraft:cactus}") || p[5]=="cactus_flower"{cactus_cells+=1;}\n                        if p[5].starts_with("Block{minecraft:sugar_cane}")',1)
f=f.replace('|| crate::sugar_cane::is(b)','|| crate::sugar_cane::is(b)\n                    || crate::cactus::is_cactus(b)',1)
a2=f.index('    assert!(all_count > 0 && flower_count');b2=f.index('    assert!(queue_exact',a2)
f=f[:a2]+'''    assert!(all_count>0);
    assert_eq!(cactus_cells,14,"exact original positive cactus forward+reverse");
    println!("source_cactus_natural_cells={cactus_cells} cane_cells={cane_cells}");
'''+f[b2:]
p.write_text(t+'\n'+f)
p=s/'world.rs';t=p.read_text()
# Add v39 anywhere the prior latest v38 was the terminal arm of a match, not exact equality.
t=re.sub(r'(?m)^(\s*\| "overworld_source_sugar_cane_v38")$',r'\1\n                        | "overworld_source_cactus_v39"',t)
t=t.replace('if g == "overworld_source_sugar_cane_v38" {\n                            t.enable_sugar_cane()','if matches!(g,"overworld_source_sugar_cane_v38"|"overworld_source_cactus_v39") {\n                            t.enable_sugar_cane()',1)
pos=t.index('if matches!(g,"overworld_source_sugar_cane_v38"'); a=t.index('                    })',pos)+len('                    })')
t=t[:a]+'''\n                    .and_then(|t|if g=="overworld_source_cactus_v39"{t.enable_cactus()}else{Ok(t)})'''+t[a:]
p.write_text(t)
