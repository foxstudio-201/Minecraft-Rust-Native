from pathlib import Path
p=Path("src/worldgen.rs");s=p.read_text()
s=s.replace("    source_biome_masks: std::collections::HashMap<(i32, i32), u16>,","    source_biome_masks: std::collections::HashMap<(i32, i32), u16>,\n    source_post:std::collections::HashMap<(i32,i32),Vec<[i32;3]>>,",1)
s=s.replace("            source_biome_masks: Default::default(),","            source_biome_masks: Default::default(),\n            source_post:Default::default(),",1)
a=s.index("    fn generate(&mut self, cx:")
b=s.index("    fn raw_chunk(",a);t=s[a:b]
t=t.replace("        let mut out = raw.clone();","        let mut out = raw.clone();\n        let mut schedule=vec![false;raw.len()];\n        let mut post:[Vec<[i32;3]>;24]=std::array::from_fn(|_|Vec::new());",1)
t=t.replace("                    let (kind, _) = aq.sample(p, density);\n                    raw[at(x, z, y)] = kind;","                    let (kind,mark)=aq.sample(p,density);\n                    raw[at(x,z,y)]=kind;\n                    schedule[at(x,z,y)]=mark;",1)
t=t.replace("                        2 | 3 => {\n                            surface_carved &= carved;","                        2 | 3 => {\n                            if schedule[idx]{post[iy/16].push(p);}\n                            surface_carved &= carved;",1)
t=t.replace('''                            let carve_kind = if carved && material != "minecraft:bedrock" {
                                aq.sample(p, 0.).0
                            } else {
                                1
                            };''','''                            let (carve_kind,mark)=if carved&&material!="minecraft:bedrock"{aq.sample(p,0.)}else{(1,false)};
                            if (carve_kind==2||carve_kind==3)&&mark{post[iy/16].push(p);}
''',1)
t=t.replace("        Ok(out)\n    }","        self.source_post.insert((cx,cz),post.into_iter().flatten().collect());\n        Ok(out)\n    }",1)
s=s[:a]+t+s[b:]
s=s.replace("                self.source_biome_masks.remove(&c);","                self.source_biome_masks.remove(&c);\n                self.source_post.remove(&c);",1)
a="    // The three vanilla ordinary iron features"
s=s.replace(a,'''    pub fn source_postprocessing(&mut self,k:(i32,i32))->Result<Vec<[i32;3]>>{
        self.raw_chunk(k)?;
        self.source_post.get(&k).cloned().ok_or("Missing source post-processing record".into())
    }
    pub fn verify_source_post(&mut self,dir:&Path)->Result<String>{
        let mut count=0;
        let chunks=if dir.file_name().and_then(|n|n.to_str())==Some("extra-post"){&[(-1,0),(-12,-15),(-13,-15),(-29,27),(-30,27),(0,1),(20,-34),(21,-34),(6,7),(7,7)][..]}else{&[(0,0),(1,0),(64,176),(88,144),(-184,432),(-5,4),(7,-11),(-24,-17),(-24,-10),(-23,-10)][..]};\n        for &(cx,cz) in chunks{
            let state=self.raw_chunk((cx,cz))?;
            let positions=self.source_postprocessing((cx,cz))?;
            let expected=std::fs::read_to_string(dir.join(format!("post_{cx}_{cz}.tsv"))).map_err(|e|e.to_string())?;
            if expected.lines().count()!=positions.len(){return Err(format!("Source post-processing length {cx},{cz}: {}/{}",positions.len(),expected.lines().count()))}
            for (i,(expected,p)) in expected.lines().zip(positions).enumerate(){
                let v=expected.split_whitespace().collect::<Vec<_>>();
                let ep=[v[0].parse::<i32>().unwrap(),v[1].parse::<i32>().unwrap(),v[2].parse::<i32>().unwrap()];
                if p!=ep{return Err(format!("Source post-processing order {cx},{cz} {i}: {p:?}/{ep:?}"))}
                let id=state[((p[0]-cx*16)*16+(p[2]-cz*16))as usize*384+(p[1]+64)as usize];
                let gs=crate::palette::game_state(id);
                if gs.name.strip_prefix("minecraft:").unwrap_or(&gs.name)!=v[3]{return Err(format!("Source post-processing material {expected} {}",gs.name))}
                count+=1;
            }
        }
        Ok(format!("source_generation_postprocessing_rows={count}\\nsource_generation_postprocessing_mismatches=0\\n"))
    }
'''+a,1)
s+='''\n#[test]
fn source_generation_post_if_supplied(){
    let Ok(dir)=std::env::var("XYO_SOURCE_GENERATION_POST") else{return};
    let dir=std::path::PathBuf::from(dir);
    let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());
    let table=dir.parent().unwrap().with_file_name("milestone-39dev-biome-reference");
    let mut full=SourceTerrain::open(&jar,None,&table,2641).unwrap().enable_badlands(true).unwrap().enable_iceberg(true).unwrap().enable_caves(true).unwrap().enable_canyon(true).unwrap();
    println!("{}",full.verify_source_post(&dir).unwrap());\n    println!("{}",full.verify_source_post(&dir.with_file_name("extra-post")).unwrap());
}
'''
p.write_text(s)
