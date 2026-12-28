import pathlib,sys,re
s=pathlib.Path(sys.argv[1])
p=s/'dry_vegetation.rs';t=p.read_text();p.write_text(t.replace("fn installed()->","pub(crate) fn installed()->",1))
p=s/'grass_gen.rs';t=p.read_text();needle='            biomes.insert(name, mask);';t=t.replace(needle,'''            for (i,n) in crate::dry_vegetation_feature::NAMES.iter().enumerate(){
                if v["features"].get(9).and_then(Value::as_array).is_some_and(|l|l.iter().any(|v|v.as_str()==Some(&format!("minecraft:{n}")))){mask|=1u64<<(38+i);}
            }
'''+needle,1);p.write_text(t)
p=s/'worldgen.rs';t=p.read_text()
t=t.replace('    cactus_gen: bool,','    cactus_gen: bool,\n    dry_vegetation_gen:bool,',1).replace('            cactus_gen: false,','            cactus_gen: false,\n            dry_vegetation_gen:false,',1)
t=t.replace('    pub fn enable_latest(self) -> Result<Self> {\n        self.enable_v39()\n    }\n    pub const LATEST_GENERATOR: &\'static str = "overworld_source_cactus_v39";','''    pub fn enable_dry_vegetation(mut self)->Result<Self>{
      if !self.cactus_gen{return Err("Dry vegetation requires v39".into());}
      crate::dry_vegetation_feature::verify(&mut self.reference)?;
      crate::dry_vegetation::installed()?;
      self.dry_vegetation_gen=true;Ok(self)
    }
    pub fn enable_v40(self)->Result<Self>{self.enable_v39()?.enable_dry_vegetation()}
    pub fn enable_latest(self) -> Result<Self> {self.enable_v40()}
    pub const LATEST_GENERATOR: &'static str = "overworld_source_dry_vegetation_v40";''',1)
t=t.replace('if self.cactus_gen {\n            Self::LATEST_GENERATOR','if self.dry_vegetation_gen {Self::LATEST_GENERATOR}\n        else if self.cactus_gen {\n            "overworld_source_cactus_v39"',1)
t=t.replace('& if self.cactus_gen {(1u64<<38)-1}', '& if self.dry_vegetation_gen {(1u64<<43)-1} else if self.cactus_gen {(1u64<<38)-1}',1)
assert 'dry_vegetation_gen:bool' in t and 'enable_v40' in t
# dead bush at original FeatureSorter index 65 (before i=5 stage71)
needle='                    if grass_mask & (1u64 << i) != 0 {\n                        r.feature_seed(d, crate::grass_gen::INDICES[i], 9);'
assert needle in t
# use outer g and freeze profile in grass loop.
call='''let base=|p:crate::ore_feature::Pos| writes.get(&p).copied().or_else(||self.decoration_cells.get(&(p.0.div_euclid(16),p.2.div_euclid(16))).and_then(|c|c.get(&p)).copied()).unwrap_or_else(||base_cell(p));
 let mut biome=|p:crate::ore_feature::Pos|g.biome(38+j,self.biomes.get([p.0,p.1,p.2]));
 let (placed,cells)=crate::dry_vegetation_feature::placed(j,k,&mut r,&base,&|b|freeze_gen.as_ref().unwrap().motion_blocking(b),&mut biome,crate::dry_vegetation::installed()?)?;
 self.spruce_tree_trace.insert((k.0,k.1,38+j),(placed,r.next_long()));writes.extend(cells);'''
t=t.replace(needle,'''                    if i==5 && self.dry_vegetation_gen && grass_mask&(1u64<<38)!=0 {
                       let j=0usize;r.feature_seed(d,crate::dry_vegetation_feature::INDICES[j],9);
'''+call+'\n                    }\n'+needle,1)
needle='            if let (Some(spec), Some(g), Some(profile)) =\n                (&self.sugar_cane_gen, &grass_gen, &freeze_gen)'
assert needle in t
t=t.replace(needle,'''            if self.dry_vegetation_gen {if let Some(g)=&grass_gen{
                for j in [4usize,1,3,2]{if grass_mask&(1u64<<(38+j))==0{continue}r.feature_seed(d,crate::dry_vegetation_feature::INDICES[j],9);
'''+call+'\n                }\n            }}\n'+needle,1)
t=t.replace('|| self.cactus_gen && crate::cactus::is(*b)','|| self.cactus_gen && crate::cactus::is(*b)\n                        || self.dry_vegetation_gen && crate::dry_vegetation::is(*b)',1)
# clone latest combined test, exact new source counts verified from rows at runtime.
a=t.index('#[test]\nfn source_cactus_worldgen_combined_when_supplied()');f=t[a:]
f=f.replace('source_cactus_worldgen_combined_when_supplied','source_dry_vegetation_worldgen_combined_when_supplied').replace('XYO_CACTUS_WORLDGEN_REFERENCE','XYO_DRY_VEGETATION_WORLDGEN_REFERENCE').replace('.enable_v39()','.enable_v40()')
a1=f.index('    let regions=vec![');b1=f.index('    let mut cactus_cells',a1)
f=f[:a1]+'''    let regions=vec![("dry-positive-88-143",88,143),("dry-positive-89-144",89,144),("dry-positive-91-148",91,148),("dry-positive-105-141",105,141),("dry-positive-106-140",106,140),("dry-positive-475--254",475,-254),("dry-positive-886-381",886,381),("dry-positive-108-570",108,570)];
    let mut dry_cells=0;
'''+f[b1:]
f=f.replace('            if label=="-reverse" && (ox,oz)!=(89,144){continue;}\n','')
f=f.replace('32, 91, 79, 78, 81,87,86','32, 91, 79, 78, 81,87,86,65,73,75,74,72',1)
f=f.replace('if p[5].starts_with("Block{minecraft:cactus}")','if matches!(p[5],"dead_bush"|"short_dry_grass"|"tall_dry_grass"){dry_cells+=1;}\n                        if p[5].starts_with("Block{minecraft:cactus}")',1)
f=f.replace('    assert_eq!(cactus_cells,14,"exact original positive cactus forward+reverse");\n    println!("source_cactus_natural_cells={cactus_cells} cane_cells={cane_cells}");','    assert!(dry_cells>0);\n    println!("source_dry_vegetation_natural_cells={dry_cells} cactus_cells={cactus_cells} cane_cells={cane_cells}");',1)
p.write_text(t+'\n'+f)
p=s/'world.rs';t=p.read_text()
# All match arms accepting v39 must also accept v40 (including v37 restore short form).
t=t.replace('| "overworld_source_cactus_v39"','| "overworld_source_cactus_v39" | "overworld_source_dry_vegetation_v40"')
t=t.replace('matches!(g,"overworld_source_sugar_cane_v38"|"overworld_source_cactus_v39")','matches!(g,"overworld_source_sugar_cane_v38"|"overworld_source_cactus_v39"|"overworld_source_dry_vegetation_v40")')
t=t.replace('.and_then(|t|if g=="overworld_source_cactus_v39"{t.enable_cactus()}else{Ok(t)})','.and_then(|t|if matches!(g,"overworld_source_cactus_v39"|"overworld_source_dry_vegetation_v40"){t.enable_cactus()}else{Ok(t)})\n                    .and_then(|t|if g=="overworld_source_dry_vegetation_v40"{t.enable_dry_vegetation()}else{Ok(t)})')
p.write_text(t)
