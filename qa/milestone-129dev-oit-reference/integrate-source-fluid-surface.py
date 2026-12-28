from pathlib import Path
p=Path('src/world.rs');s=p.read_text()
a='    pub fn palette_stats(&self) -> (usize, usize) {';assert s.count(a)==1
s=s.replace(a,'''    // Iterates actual stored fluid states, including unedited source-generated terrain.
    // Whole nonfluid palette sections are skipped; no synthetic ocean data.
    pub fn fluid_positions(&self,key:Key)->Vec<(Pos,crate::fluid::FluidKind,u8)>{
        let mut out=Vec::new();
        for (sy,section) in self.sections.iter().enumerate(){
            if !section.palette.iter().any(|s| crate::palette::native_projection(s).and_then(contained_fluid).is_some()){continue;}
            for i in 0..4096 {
                if let Some((kind,level))=section.projected(i).and_then(contained_fluid){
                    let x=(i%16)as i32+key.0*16;let z=((i/16)%16)as i32+key.1*16;let y=self.min_y+sy as i32*16+(i/256)as i32;
                    out.push(((x,y,z),kind,level));
                }
            }
        }
        out
    }
'''+a);p.write_text(s)
p=Path('src/render.rs');s=p.read_text()
a='    fluid_visuals: Option<FluidVisuals>,';assert s.count(a)==1
s=s.replace(a,a+'''
    fluid_cells_cache:std::cell::RefCell<Option<((u64,u64,Key,i32,i32),BTreeMap<Pos,crate::fluid::Cell>)>>,
''')
a='                fluid_visuals: None,';assert s.count(a)==1
s=s.replace(a,a+'\n                fluid_cells_cache:std::cell::RefCell::new(None),')
a='        self.proof_lighting = lights;';assert s.count(a)==1
s=s.replace(a,a+'\n        *self.fluid_cells_cache.borrow_mut()=None;')
a=s.index('    pub fn world_fluid_cells(');b=s.index('    pub unsafe fn load_proof_celestials(',a)
s=s[:a]+'''    pub fn world_fluid_cells(w:&World,p:&Player)->BTreeMap<Pos,crate::fluid::Cell>{
        use crate::fluid::Cell;
        let key=World::key(p.x.floor()as i32,p.z.floor()as i32);
        let mut out=BTreeMap::new();
        for (&k,chunk) in &w.chunks{
            if (k.0-key.0).abs()>3||(k.1-key.1).abs()>3{continue;}
            for (q,kind,level) in chunk.fluid_positions(k){
                // Six fully internal same-fluid faces cannot be visible. Surface geometry
                // samples all 27 real neighboring cells later, not guessed air at map edges.
                let visible=NORMALS.iter().any(|d|contained_fluid(w.get(q.0+d[0],q.1+d[1],q.2+d[2])).is_none_or(|(k,_)|k!=kind));
                if visible{out.insert(q,Cell::Fluid(kind,level));}
            }
        }
        // Legacy isolated/editor states before the loaded chunk has been constructed.
        for (&q,&b) in &w.edits{
            let k=World::key(q.0,q.2);
            if w.chunks.contains_key(&k)||(k.0-key.0).abs()>3||(k.1-key.1).abs()>3{continue;}
            if let Some((kind,level))=contained_fluid(b){out.insert(q,Cell::Fluid(kind,level));}
        }
        out
    }
    fn live_fluid_cells(&self,w:&World,p:&Player)->std::cell::Ref<'_,BTreeMap<Pos,crate::fluid::Cell>>{
        let key=(w.seed,w.revision,World::key(p.x.floor()as i32,p.z.floor()as i32),w.min_y(),w.max_y());
        if self.fluid_cells_cache.borrow().as_ref().is_none_or(|(k,_)|*k!=key){
            *self.fluid_cells_cache.borrow_mut()=Some((key,Self::world_fluid_cells(w,p)));
        }
        std::cell::Ref::map(self.fluid_cells_cache.borrow(),|v|&v.as_ref().unwrap().1)
    }
'''+s[b:]
a='let cells = Self::world_fluid_cells(w, p);';assert s.count(a)==2
s=s.replace(a,'let cells=self.live_fluid_cells(w,p);')
a='sample[i] = *cells.get(&(x + dx, y + dy, z + dz)).unwrap_or(&Cell::Air);\n                        if let Some(w) = world {\n                            shapes[i] = slab_shape(w.get(x + dx, y + dy, z + dz));\n                        }';assert s.count(a)==1
s=s.replace(a,'''if let Some(w)=world{
                            let b=w.get(x+dx,y+dy,z+dz);shapes[i]=slab_shape(b);
                            sample[i]=if let Some((k,l))=contained_fluid(b){Cell::Fluid(k,l)}else if b==AIR||plant(b){Cell::Air}else{Cell::Solid};
                        }else{sample[i]=*cells.get(&(x+dx,y+dy,z+dz)).unwrap_or(&Cell::Air);}
''')
p.write_text(s)
p=Path('src/main.rs');s=p.read_text()
a='return Err("Source ocean wet OIT fixture missing actual water/precipitation".into());';assert s.count(a)==1
s=s.replace(a,'return Err(format!("Source ocean wet OIT fixture missing actual water/precipitation: water={fluid} weather={weather:?}"));')
a='let weather = renderer.weather_counts();\n        let fluid = Renderer::world_fluid_cells(&wet, &p)';assert s.count(a)==1
s=s.replace(a,'''let weather = renderer.weather_counts();
        let natural_water = Renderer::world_fluid_cells(&wet,&p).iter().filter(|(q,c)|matches!(c,crate::fluid::Cell::Fluid(crate::fluid::FluidKind::Water,_))&&!wet.edits.contains_key(q)).count();
        if natural_water==0{return Err("No unedited generated source ocean fluid surfaces in loaded palettes".into())}
        let fluid = Renderer::world_fluid_cells(&wet, &p)''')
a='actual_normal_ocean=true\\nwater_cells={fluid}';assert s.count(a)==1
s=s.replace(a,'actual_normal_ocean=true\\nsource_generated_unedited_water_surface_cells={natural_water}\\nwater_cells={fluid}')
p.write_text(s)
