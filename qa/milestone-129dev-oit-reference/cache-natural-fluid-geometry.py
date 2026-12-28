from pathlib import Path
p=Path('src/render.rs');s=p.read_text()
a='    tint: [f32; 3],\n}\nimpl FluidVisuals';assert s.count(a)==1
s=s.replace(a,'    tint: [f32; 3],\n    texture_cache:std::cell::RefCell<Option<([u32;5],[usize;5])>>,\n}\nimpl FluidVisuals')
a='Ok(Self { animations, tint })';assert s.count(a)==1
s=s.replace(a,'Ok(Self { animations,tint,texture_cache:std::cell::RefCell::new(None) })')
a='}\nstruct PreparedFluid {';assert s.count(a)==1
s=s.replace(a,'''    unsafe fn textures_at(&self,tick:u64)->([u32;5],[usize;5]){
        let mut cache=self.texture_cache.borrow_mut();
        let (mut textures,mut frames)=cache.unwrap_or(([0;5],[usize::MAX;5]));
        for(i,a)in self.animations.iter().enumerate(){
            let frame=a.frame(tick);
            if frames[i]!=frame{
                if textures[i]!=0{unsafe{glDeleteTextures(1,&textures[i]);}}
                textures[i]=unsafe{upload(&Image{width:a.width as usize,height:a.height as usize,rgba:a.pixels[frame].clone()})};frames[i]=frame;
            }
        }
        *cache=Some((textures,frames));(textures,frames)
    }
}
impl Drop for FluidVisuals{fn drop(&mut self){if let Some((textures,_))=self.texture_cache.get_mut().take(){unsafe{glDeleteTextures(5,textures.as_ptr());}}}}
type FluidFace=(crate::fluid::FluidKind,Pos,crate::fluid::SurfaceFace,usize,[[f32;2];4]);
struct PreparedFluid {''')
a=s.index('    faces: Vec<(\n',s.index('struct PreparedFluid'));b=s.index('impl PreparedFluid {',a)
s=s[:a]+'''    faces:std::rc::Rc<Vec<FluidFace>>,
    order:Vec<usize>,
}
'''+s[b:]
a='            for (kind, _, (x, y, z), f, tex, uv) in &self.faces {';assert s.count(a)==1
s=s.replace(a,'            for &index in &self.order {let (kind,(x,y,z),f,tex,uv)=&self.faces[index];')
a='std::cell::RefCell<Option<((u64, u64, Key, i32, i32), BTreeMap<Pos, crate::fluid::Cell>)>>,';assert s.count(a)==1
s=s.replace(a,'std::cell::RefCell<Option<((u64,u64,Key,i32,i32),std::rc::Rc<Vec<FluidFace>>)>>,')
a=s.index('    fn live_fluid_cells(');b=s.index('    pub unsafe fn load_proof_celestials(',a)
s=s[:a]+'''    fn live_fluid_geometry(&self,w:&World,p:&Player)->std::rc::Rc<Vec<FluidFace>>{
        let key=(w.seed,w.revision,World::key(p.x.floor()as i32,p.z.floor()as i32),w.min_y(),w.max_y());
        if self.fluid_cells_cache.borrow().as_ref().is_none_or(|(k,_)|*k!=key){
            let cells=Self::world_fluid_cells(w,p);
            let mesh=std::rc::Rc::new(Self::build_fluid_faces(&cells,Some(w)));
            *self.fluid_cells_cache.borrow_mut()=Some((key,mesh));
        }
        self.fluid_cells_cache.borrow().as_ref().unwrap().1.clone()
    }
'''+s[b:]
s=s.replace('let cells = self.live_fluid_cells(w, p);','let faces=self.live_fluid_geometry(w,p);').replace('if !cells.is_empty() {\n                        let tick','if !faces.is_empty() {\n                        let tick').replace('fluid = Some(Self::prepare_fluid(visuals, &cells, p, tick, Some(w)));','fluid=Some(Self::prepare_fluid_draw(visuals,faces,p,tick,false));')
a='''                    if !cells.is_empty() {
                        if let (Some(f), Some(gl)) = (frame, &self.fog_gl) {
                            gl.terrain_begin(f, eye, self.improved_fog, cloud_oit);
                        }
                        let _ = Self::render_fluid_cells(
                            visuals,
                            &cells,
                            p,
                            self.qa_fluid_frame.unwrap_or_else(|| {
                                (self.fluid_clock.elapsed().as_millis() / 50) as u64
                            }),
                            Some(w),
                        );'''
assert s.count(a)==1
s=s.replace(a,'''                    if !faces.is_empty() {
                        if let (Some(f),Some(gl))=(frame,&self.fog_gl){gl.terrain_begin(f,eye,self.improved_fog,cloud_oit);}
                        let tick=self.qa_fluid_frame.unwrap_or_else(||(self.fluid_clock.elapsed().as_millis()/50)as u64);
                        let f=Self::prepare_fluid_draw(visuals,faces,p,tick,true);f.draw(None,true);''')
a='let f = unsafe { Self::prepare_fluid(visual, cells, p, tick, world) };';assert s.count(a)==1
s=s.replace(a,'let faces=std::rc::Rc::new(Self::build_fluid_faces(cells,world));let f=unsafe{Self::prepare_fluid_draw(visual,faces,p,tick,true)};')
a=s.index('    unsafe fn prepare_fluid(');b=s.index('    pub unsafe fn draw_hud(',a)
part=s[a:b];start=part.index('        let mut faces = Vec::new();');end=part.index('                let distance = face')
head=part[start:end];new='''    fn build_fluid_faces(cells:&BTreeMap<Pos,crate::fluid::Cell>,world:Option<&World>)->Vec<FluidFace>{
        use crate::fluid::{Cell,FluidKind,face_texture,flow_vector_shaped,surface_faces_shaped};
'''+head+'''                faces.push((kind,(x,y,z),face,tex,uv));
            }
        }
        faces
    }
    unsafe fn prepare_fluid_draw(visual:&FluidVisuals,faces:std::rc::Rc<Vec<FluidFace>>,p:&Player,tick:u64,sorted:bool)->PreparedFluid{
        use crate::fluid::FluidKind;
        let(textures,frames)=unsafe{visual.textures_at(tick)};let mut order=(0..faces.len()).collect::<Vec<_>>();
        if sorted{
            let eye=p.eye();let dist=|i:usize|{let (_,pos,f,_,_)=&faces[i];f.vertices.iter().map(|v|{let a=pos.0 as f32+v[0]-p.x;let b=pos.1 as f32+v[1]-eye[1];let c=pos.2 as f32+v[2]-p.z;a*a+b*b+c*c}).sum::<f32>()};
            order.sort_by(|&a,&b|(faces[a].0==FluidKind::Water).cmp(&(faces[b].0==FluidKind::Water)).then_with(||dist(b).total_cmp(&dist(a))));
        }
        PreparedFluid{textures,frames,tint:visual.tint,faces,order}
    }
'''
s=s[:a]+new+s[b:]
p.write_text(s)
