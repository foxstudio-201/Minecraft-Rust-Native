from pathlib import Path
def edit(path,pairs):
 p=Path(path);s=p.read_text()
 for a,b,count in pairs:
  if s.count(a)!=count:raise Exception((str(p),a[:100],s.count(a),count))
  s=s.replace(a,b)
 p.write_text(s)
edit('src/lightblocks.rs',[
 ('    pub fn sample_color(&self, packed: u32, num: f32, den: f32) -> [f32; 3] {','''    // Source FluidRenderer.getLightCoords: component-wise max of original
    // LightCoordsUtil packed light at the given position and the block above.
    pub fn fluid_packed(&self,p:world::Pos,bottom:bool)->u32{
        let q=if bottom{(p.0,p.1-1,p.2)}else{p};
        let packed=|pos:world::Pos|{
            if let Some(v)=self.v.at(pos.0,pos.1,pos.2).and_then(|i|self.ao_cells.as_ref().map(|c|c[i].packed)){return v;}
            let(b,s)=self.levels(pos);
            let emit=self.v.at(pos.0,pos.1,pos.2).map(|i|self.emission[i]).unwrap_or(0);
            crate::lightdata::pack(b.max(emit)as u32,s as u32)
        };
        let a=packed(q);let b=packed((q.0,q.1+1,q.2));
        crate::lightdata::pack(crate::lightdata::block(a).max(crate::lightdata::block(b)),crate::lightdata::sky(a).max(crate::lightdata::sky(b)))
    }
    pub fn sample_color(&self, packed: u32, num: f32, den: f32) -> [f32; 3] {''',1)])
p=Path('src/render.rs');s=p.read_text()
a=s.index('pub struct FluidVisuals {');b=s.index('        let animations = [',a)
s=s[:a]+'''pub struct FluidVisuals{
    animations:Vec<crate::fluid::Animation>,
    profiles:crate::fluid_visual::WaterTintProfiles,
    texture_cache:std::cell::RefCell<Option<([u32;5],[usize;5])>>,
}
impl FluidVisuals{
    pub fn load(src:&mut assets::Reference)->Result<Self,String>{
        let profiles=crate::fluid_visual::WaterTintProfiles::load(src)?;
'''+s[b:]
a='''            animations,
            tint,
            texture_cache:''';assert s.count(a)==1
s=s.replace(a,'''            animations,profiles,
            texture_cache:''')
a='''    [[f32; 2]; 4],
);
struct PreparedFluid''';assert s.count(a)==1
s=s.replace(a,'''    [[f32;2];4],
    u32, // source per-cell integer water tint
);
struct PreparedFluid''')
a='    tint: [f32; 3],\n    faces: std::rc::Rc<Vec<FluidFace>>,';assert s.count(a)==1
s=s.replace(a,'    colors:Vec<[f32;3]>,\n    faces: std::rc::Rc<Vec<FluidFace>>,')
a='let (kind, (x, y, z), f, tex, uv) = &self.faces[index];';assert s.count(a)==1
s=s.replace(a,'let (kind,(x,y,z),f,tex,uv,_tint)=&self.faces[index];')
s=s.replace('''                let shade = f.shade as f32 / 255.;
                if *kind == FluidKind::Water {''','''                if *kind == FluidKind::Water {''')
a='''                    glColor4f(
                        self.tint[0] * shade,
                        self.tint[1] * shade,
                        self.tint[2] * shade,
                        1.,
                    );''';assert s.count(a)==1
s=s.replace(a,'                    let c=self.colors[index];glColor4f(c[0],c[1],c[2],1.);')
a='glColor4f(shade, shade, shade, 1.);';# only fluid draw within PreparedFluid
i=s.index('impl PreparedFluid');j=s.index('pub struct Renderer',i)
part=s[i:j];assert part.count(a)==1;part=part.replace(a,'let c=self.colors[index];glColor4f(c[0],c[1],c[2],1.);');s=s[:i]+part+s[j:]
a='Self::build_fluid_faces(&cells, Some(w))';assert s.count(a)==1
s=s.replace(a,'Self::build_fluid_faces(&cells,Some(w),self.fluid_visuals.as_ref().map(|v|&v.profiles))')
a='Self::build_fluid_faces(cells, world)';assert s.count(a)==1
s=s.replace(a,'Self::build_fluid_faces(cells,world,Some(&visual.profiles))')
a='Self::prepare_fluid_draw(visual, faces, p, tick, true)';assert s.count(a)==1
s=s.replace(a,'Self::prepare_fluid_draw(visual,faces,p,tick,true,None)')
a='Self::prepare_fluid_draw(visuals, faces, p, tick, false)';assert s.count(a)==1
s=s.replace(a,'Self::prepare_fluid_draw(visuals,faces,p,tick,false,self.proof_lighting.as_ref())')
a='Self::prepare_fluid_draw(visuals, faces, p, tick, true)';assert s.count(a)==1
s=s.replace(a,'Self::prepare_fluid_draw(visuals,faces,p,tick,true,self.proof_lighting.as_ref())')
a='''        world: Option<&World>,
    ) -> Vec<FluidFace>''';assert s.count(a)==1
s=s.replace(a,'''        world:Option<&World>,
        profiles:Option<&crate::fluid_visual::WaterTintProfiles>,
    ) -> Vec<FluidFace>''')
a='''        let mut faces = Vec::new();
        for (&(x, y, z), &c) in cells''';assert s.count(a)==1
s=s.replace(a,'''        let mut faces=Vec::new();let mut tint_samples=std::collections::HashMap::new();
        for (&(x,y,z),&c) in cells''')
a='''            for face in surface_faces_shaped(sample, shapes) {
                let (tex, uv) = face_texture(&face, kind, flow);
                faces.push((kind, (x, y, z), face, tex, uv));
            }''';assert s.count(a)==1
s=s.replace(a,'''            let surface=surface_faces_shaped(sample,shapes);
            if surface.is_empty(){continue}
            let tint=if kind==FluidKind::Water{if let(Some(p),Some(w))=(profiles,world){p.tint(w,(x,y,z),&mut tint_samples)}else{profiles.map(|p|p.plains()).unwrap_or(4159204)}}else{0xffffff};
            for face in surface{let(tex,uv)=face_texture(&face,kind,flow);faces.push((kind,(x,y,z),face,tex,uv,tint));}
''')
a='''        sorted: bool,
    ) -> PreparedFluid''';assert s.count(a)==1
s=s.replace(a,'''        sorted:bool,
        light:Option<&crate::lightblocks::ProofLighting>,
    )->PreparedFluid''')
a='let (_, pos, f, _, _) = &faces[i];';assert s.count(a)==1
s=s.replace(a,'let (_,pos,f,_,_,_)=&faces[i];')
a='''        PreparedFluid {
            textures,
            frames,
            tint: visual.tint,
            faces,
            order,
        }''';assert s.count(a)==1
s=s.replace(a,'''        let colors=faces.iter().map(|(_,p,f,_,_,tint)|{
            let shade=f.shade as f32/255.;
            let light=if let Some(l)=light{l.sample_color(l.fluid_packed(*p,f.normal=="DOWN"),shade,1.)}else{[shade;3]};
            let tint=[((tint>>16)&255)as f32/255.,((tint>>8)&255)as f32/255.,(tint&255)as f32/255.];
            std::array::from_fn(|i|light[i]*tint[i])
        }).collect();
        PreparedFluid{textures,frames,colors,faces,order}
''')
s=s.replace('Renderer::build_fluid_faces(&surface, Some(&world))','Renderer::build_fluid_faces(&surface,Some(&world),None)')
s=s.replace('|(kind, pos, f, _, _)|','|(kind,pos,f,_,_,_)|').replace('|(_, pos, f, _, _)|','|(_,pos,f,_,_,_)|')
p.write_text(s)
