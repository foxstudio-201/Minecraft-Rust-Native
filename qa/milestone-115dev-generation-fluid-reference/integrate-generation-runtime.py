from pathlib import Path
p=Path("src/worldgen.rs");s=p.read_text()
s=s.replace("    canyon_enabled: bool,","    canyon_enabled: bool,\n    post_enabled:bool,\n    processed_post:std::collections::BTreeSet<(i32,i32)>,",1)
s=s.replace("            canyon_enabled: false,","            canyon_enabled:false,\n            post_enabled:false,\n            processed_post:Default::default(),",1)
s=s.replace("    pub fn enable_latest(self) -> Result<Self> {","""    pub fn enable_postprocessing(mut self,enabled:bool)->Result<Self>{
        if enabled&&!self.canyon_enabled{return Err("Source post-processing requires all source carvers".into())}
        self.post_enabled=enabled;Ok(self)
    }
    pub fn postprocessing_enabled(&self)->bool{self.post_enabled}
    pub fn post_processed(&self,k:(i32,i32))->bool{self.processed_post.contains(&k)}
    pub fn mark_post_processed(&mut self,k:(i32,i32)){self.processed_post.insert(k);}
    pub fn post_processed_count(&self)->usize{self.processed_post.len()}
    pub fn enable_latest(self) -> Result<Self> {""",1)
s=s.replace("            .enable_canyon(true)\n    }","            .enable_canyon(true)?\n            .enable_postprocessing(true)\n    }",1)
s=s.replace('''        if self.canyon_enabled && self.ordered_enabled {''','''        if self.post_enabled&&self.ordered_enabled{
            "overworld_source_all_carvers_ore_post_v9"
        }else if self.canyon_enabled && self.ordered_enabled {''',1)
a=s.index("    pub fn encode_decoration");b=s.index("    pub fn decode_decoration",a)
t=s[a:b].replace("        s\n    }","""        if self.post_enabled{
            s+=&format!("source_postprocessed {}\\n",self.processed_post.len());
            for &(x,z) in &self.processed_post{s+=&format!("source_postchunk {x} {z}\\n");}
        }
        s
    }""",1);s=s[:a]+t+s[b:]
a=s.index("    pub fn decode_decoration");b=s.index("        Ok(())\n    }",a)
s=s[:b]+'''        if self.post_enabled{
            let n=parse_count(it.next(),"source_postprocessed ",1_000_000)?;
            for _ in 0..n{
                let v=it.next().ok_or("Missing source processed chunk")?.split_whitespace().collect::<Vec<_>>();
                if v.len()!=3||v[0]!="source_postchunk"{return Err("Invalid source post-processed chunk".into())}
                let k=(coord(v[1]).ok_or("Source post x")?,coord(v[2]).ok_or("Source post z")?);
                if k.0.unsigned_abs()>1_875_001||k.1.unsigned_abs()>1_875_001||!self.processed_post.insert(k){return Err("Invalid source post chunk coordinate or duplicate".into())}
            }
        }
'''+s[b:]
p.write_text(s)
p=Path("src/world.rs");s=p.read_text()
a=s.index('            if matches!(\n                g,\n                "overworld_source_pre_extensions_v1"')
b=s.index("                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;",a)
t=s[a:b].replace('| "overworld_source_all_carvers_ore_v8"','| "overworld_source_all_carvers_ore_v8"\n                                    | "overworld_source_all_carvers_ore_post_v9"')
t=t.replace('.and_then(|t| t.enable_canyon(g == "overworld_source_all_carvers_ore_v8"))','.and_then(|t|t.enable_canyon(matches!(g,"overworld_source_all_carvers_ore_v8"|"overworld_source_all_carvers_ore_post_v9"))).and_then(|t|t.enable_postprocessing(g=="overworld_source_all_carvers_ore_post_v9"))')
s=s[:a]+t+s[b:]
a='''        self.chunks
            .retain(|&(a, b), _| (a - k.0).abs() <= radius + 1 && (b - k.1).abs() <= radius + 1);'''
assert a in s
s=s.replace(a,'''        self.process_ready_source_postprocessing(k,radius);
        self.chunks
            .retain(|&(a, b), _| (a - k.0).abs() <= radius + 1 && (b - k.1).abs() <= radius + 1);''',1)
a='    pub fn get(&self, x: i32, y: i32, z: i32) -> u8 {'
assert a in s
s=s.replace(a,'''    fn process_ready_source_postprocessing(&mut self,center:Key,radius:i32){
        let enabled=self.source.as_ref().is_some_and(|s|s.borrow().postprocessing_enabled());
        if !enabled{return}
        for x in center.0-radius..=center.0+radius{for z in center.1-radius..=center.1+radius{
            let k=(x,z);
            if !(-1..=1).all(|dx|(-1..=1).all(|dz|self.chunks.contains_key(&(x+dx,z+dz)))){continue}
            let positions={
                let mut source=self.source.as_ref().unwrap().borrow_mut();
                if source.post_processed(k){continue}
                match source.source_postprocessing(k){Ok(v)=>v,Err(e)=>{source.error=Some(e);return}}
            };
            // The official LevelChunk.postProcessGeneration calls fluid.tick immediately,
            // rather than scheduling its first event at +5/+30 ticks.
            self.begin_water_clock();
            for pos in positions{
                let p=(pos[0],pos[1],pos[2]);
                if let Some((kind,_))=contained_fluid(self.get(p.0,p.1,p.2)){
                    self.process_fluid_event(kind,p);
                    if kind==crate::fluid::FluidKind::Lava{self.react_lava_at(p);}
                }else{
                    // Source BlockColumn may mark blocks replaced by later decoration.
                    // Preserve nonfluid source state until equivalent neighbour-shape function exists.
                    self.water_deferred+=1;
                }
            }
            if self.source_error().is_some(){return}
            self.source.as_ref().unwrap().borrow_mut().mark_post_processed(k);
        }}
    }
    pub fn source_post_processed_count(&self)->usize{
        self.source.as_ref().map_or(0,|s|s.borrow().post_processed_count())
    }
'''+a,1)
p.write_text(s)
