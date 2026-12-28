from pathlib import Path
import shutil
q=Path('qa/milestone-129dev-oit-reference')
for a,b in [('oit-gl-stage.rs','oit_gl.rs'),('oit-math-stage.rs','oit_math.rs')]:shutil.copyfile(q/a,Path('src')/b)
def edit(path,pairs):
 p=Path(path);s=p.read_text()
 for a,b,count in pairs:
  if s.count(a)!=count:raise Exception((path,a[:100],s.count(a),count))
  s=s.replace(a,b)
 p.write_text(s)
edit('src/main.rs',[
 ('mod fog_shader_qa;','mod fog_shader_qa;\nmod oit_gl;\nmod oit_math;',1),
 ('renderer.load_source_fog()?;','renderer.load_source_fog()?;\n            renderer.load_source_oit()?;',1),
 ('renderer.set_improved_fog(options.improved_fog);','renderer.set_improved_fog(options.improved_fog);renderer.set_improved_transparency(options.improved_transparency);',4)])
edit('src/startup.rs',[
 ('    pub improved_fog: bool,','    pub improved_fog: bool,\n    pub improved_transparency:bool,',1),
 ('            improved_fog: true,','            improved_fog: true,improved_transparency:false,',1),
 ('out.improved_fog = v["improved_fog"].as_bool().unwrap_or(true);','out.improved_fog = v["improved_fog"].as_bool().unwrap_or(true);\n            out.improved_transparency=v["improved_transparency"].as_bool().unwrap_or(false);',1),
 ('"improved_fog":self.improved_fog,','"improved_fog":self.improved_fog,"improved_transparency":self.improved_transparency,',1),
 ('"options.improvedFog" if edge => opt.improved_fog = !opt.improved_fog,','"options.improvedFog" if edge => opt.improved_fog = !opt.improved_fog,\n                            "options.improvedTransparency" if edge=>opt.improved_transparency=!opt.improved_transparency,',1),
 ('"options.improvedFog" | "options.renderClouds" | "options.renderCloudsDistance"','"options.improvedFog" | "options.renderClouds" | "options.renderCloudsDistance" | "options.improvedTransparency"',1),
 ('self.tr("options.off"))','self.tr(if opt.improved_transparency{"options.on"}else{"options.off"}))',1)])
# FogGl actual terrain samples cloud only when live source OIT is enabled.
edit('src/fog_gl.rs',[
 ('    pub unsafe fn terrain_begin(&self, frame: AtmosphericFrame, eye: [f32; 3], improved: bool) {','''    pub fn sky_texture(&self)->u32{self.sky_tex}
    pub unsafe fn terrain_begin(&self, frame: AtmosphericFrame, eye: [f32; 3], improved: bool, cloud:Option<[u32;2]>) {''',1),
 ('let mode = if improved {\n                ImprovedFogMode::Sky','let mode = if improved && cloud.is_some(){ImprovedFogMode::SkyClouds}else if improved {\n                ImprovedFogMode::Sky',1),
 ('            glDisable(GL_FOG);\n        }\n    }\n    pub unsafe fn terrain_end','''            if let Some([color,depth])=cloud.filter(|_|improved){
                (self.terrain.active_texture)(0x84c2);glBindTexture(GL_TEXTURE_2D,color);
                (self.terrain.active_texture)(0x84c3);glBindTexture(GL_TEXTURE_2D,depth);
                (self.terrain.active_texture)(0x84c0);
            }
            glDisable(GL_FOG);
        }
    }
    pub unsafe fn terrain_end''',1)])
edit('src/render.rs',[
 ('    improved_fog: bool,','    improved_fog: bool,\n    improved_transparency:bool,\n    oit_gl:Option<crate::oit_gl::OitGl>,',1),
 ('                improved_fog: true,','                improved_fog:true,improved_transparency:false,oit_gl:None,',1),
 ('    pub fn set_improved_fog(&mut self, on: bool) {','''    pub unsafe fn load_source_oit(&mut self)->Result<(),String>{self.oit_gl=Some(unsafe{crate::oit_gl::OitGl::new()?});Ok(())}
    pub fn set_improved_transparency(&mut self,on:bool){self.improved_transparency=on}
    pub fn set_improved_fog(&mut self, on: bool) {''',1),
 ('    unsafe fn draw_weather(&self, eye: [f32; 3]) {','    unsafe fn draw_weather(&self, eye: [f32; 3], classic:bool) {',1),
 ('            glEnable(GL_DEPTH_TEST);\n            glDepthMask(0);\n            glEnable(GL_BLEND);\n            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);\n            glDisable(GL_CULL_FACE);\n            glDisable(GL_ALPHA_TEST);\n            glEnable(GL_TEXTURE_2D);\n            glEnable(GL_FOG);','''            glEnable(GL_DEPTH_TEST);
            if classic {glDepthMask(0);glEnable(GL_BLEND);glBlendFunc(GL_SRC_ALPHA,GL_ONE_MINUS_SRC_ALPHA);}
            glDisable(GL_CULL_FACE);glDisable(GL_ALPHA_TEST);glEnable(GL_TEXTURE_2D);
            if classic{glEnable(GL_FOG);}else{glDisable(GL_FOG);}''',1),
 ('            glDisable(GL_TEXTURE_2D);\n            glDisable(GL_BLEND);\n            glDisable(GL_FOG);\n            glDepthMask(1);\n            glColor4f(1., 1., 1., 1.);\n            glPopMatrix();','''            glDisable(GL_TEXTURE_2D);
            if classic{glDisable(GL_BLEND);glDepthMask(1);}
            glDisable(GL_FOG);
            glColor4f(1.,1.,1.,1.);glPopMatrix();''',1),
 ('            let frame = self.atmospheric;','            let frame = self.atmospheric;\n            let oit=self.oit_gl.as_ref().filter(|_|self.improved_transparency&&frame.is_some());',1),
 ('            let eye = p.eye();\n            glTranslatef(-eye[0], -eye[1], -eye[2]);','''            let mut cloud_oit=None;
            let mut active_oit=None;
            if let Some(oit)=oit {
                // Original LevelRenderer draws cloud color and depth separately before terrain
                // when improved transparency is enabled.
                match oit.cloud_begin(width,height){
                   Ok(())=>{if !self.cloud_qa_hidden{if let(Some(c),Some(gl))=(&self.clouds,&self.cloud_gl){gl.render(c,p.pitch,p.yaw);}}
                     oit.cloud_end();cloud_oit=oit.cloud_textures();active_oit=Some(oit);
                   },
                   Err(e)=>{eprintln!("Native source OIT framebuffer unavailable: {e}");oit.cloud_end();}
                }
            }
            let eye = p.eye();
            glTranslatef(-eye[0], -eye[1], -eye[2]);''',1),
 ('gl.terrain_begin(f, eye, self.improved_fog);','gl.terrain_begin(f,eye,self.improved_fog,cloud_oit);',2),
 ('            if let Some(visuals) = self.fluid_visuals.as_ref() {\n                let cells = Self::world_fluid_cells(w, p);','''            if let (Some(oit),Some(frame),Some(fog))=(active_oit,frame,&self.fog_gl){
                // Prepare fluid geometry once for all stages; lava goes through opaque terrain
                // before copying its final opaque depth for the order-independent water passes.
                let mut fluid=None;
                if let Some(visuals)=self.fluid_visuals.as_ref(){
                   let cells=Self::world_fluid_cells(w,p);
                   if !cells.is_empty(){let tick=self.qa_fluid_frame.unwrap_or_else(||(self.fluid_clock.elapsed().as_millis()/50)as u64);fluid=Some(Self::prepare_fluid(visuals,&cells,p,tick,Some(w)));}
                }
                if let Some(f)=fluid.as_ref(){fog.terrain_begin(frame,eye,self.improved_fog,cloud_oit);f.draw(Some(crate::fluid::FluidKind::Lava),true);fog.terrain_end();}
                use crate::oit_gl::Phase;
                oit.start_bounds();
                for phase in [Phase::Bounds,Phase::Transmittance,Phase::Accumulate]{
                  match phase{Phase::Bounds=>{},Phase::Transmittance=>oit.begin_transmittance(projection),Phase::Accumulate=>oit.begin_accumulate()}
                  if let Some(f)=fluid.as_ref(){oit.begin_geometry(phase,projection,frame,eye,false,fog.sky_texture(),self.improved_fog);f.draw(Some(crate::fluid::FluidKind::Water),false);oit.end_geometry(phase);}
                  oit.begin_geometry(phase,projection,frame,[0.;3],true,fog.sky_texture(),false);self.draw_weather(eye,false);oit.end_geometry(phase);
                  oit.draw_cloud_layer(phase,projection);
                }
                oit.finish(projection);glDisable(GL_TEXTURE_2D);glDisable(GL_FOG);glColor4f(1.,1.,1.,1.);
            }else{
            if let Some(visuals) = self.fluid_visuals.as_ref() {
                let cells = Self::world_fluid_cells(w, p);''',1),
 ('            self.draw_weather(eye);\n            if let Some((pos, _))','            self.draw_weather(eye,true);\n            }\n            if let Some((pos, _))',1)])
# Refactor fluid preparation away from draw passes without changing classic path.
p=Path('src/render.rs');s=p.read_text()
a=s.index('    unsafe fn render_fluid_cells(');b=s.index('    pub unsafe fn draw_hud(',a)
part=s[a:b]
start=part.index('        use crate::fluid::');draw=part.index('        unsafe {\n            glEnable(GL_TEXTURE_2D);',start)
prep=part[start:draw];body=part[draw:]
signature=part[:start]
body=body.replace('for (kind, _, (x, y, z), f, tex, uv) in &faces {','for (kind, _, (x, y, z), f, tex, uv) in &self.faces {if filter.is_some_and(|k|k!=*kind){continue;}')
body=body.replace('glEnable(GL_FOG);\n            for','if classic{glEnable(GL_FOG);}else{glDisable(GL_FOG);}\n            for')
body=body.replace('glEnable(GL_BLEND);\n                    glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);\n                    glDepthMask(0);','if classic{glEnable(GL_BLEND);glBlendFunc(GL_SRC_ALPHA,GL_ONE_MINUS_SRC_ALPHA);glDepthMask(0);}')
body=body.replace('glDisable(GL_BLEND);\n                    glDepthMask(1);','if classic{glDisable(GL_BLEND);glDepthMask(1);}')
body=body.replace('glColor4f(tint[0] * shade, tint[1] * shade, tint[2] * shade, 1.);','glColor4f(self.tint[0]*shade,self.tint[1]*shade,self.tint[2]*shade,1.);')
body=body.replace('textures[*tex]','self.textures[*tex]')
body=body.replace('            glDisable(GL_BLEND);\n            glDisable(GL_CULL_FACE);','            if classic{glDisable(GL_BLEND);glDepthMask(1);}\n            glDisable(GL_CULL_FACE);')
body=body.replace('            glDepthMask(1);\n            glDeleteTextures(5, textures.as_ptr());','')
body=body[:body.index('        Ok((faces.len(), frames))')]+'    }\n'
new=signature+'''        let f=unsafe{Self::prepare_fluid(visual,cells,p,tick,world)};let answer=(f.faces.len(),f.frames);unsafe{f.draw(None,true);}Ok(answer)
    }
    unsafe fn prepare_fluid(visual:&FluidVisuals,cells:&BTreeMap<Pos,crate::fluid::Cell>,p:&Player,tick:u64,world:Option<&World>)->PreparedFluid {
'''+prep+'        PreparedFluid{textures,faces,frames,tint}\n    }\n'
s=s[:a]+new+s[b:]
a=s.index('pub struct Renderer {')
# Keep any derive applied to correct struct, current Renderer not derived.
decl='''struct PreparedFluid{textures:[u32;5],frames:[usize;5],tint:[f32;3],faces:Vec<(crate::fluid::FluidKind,f32,Pos,crate::fluid::SurfaceFace,usize,[[f32;2];4])>}
impl Drop for PreparedFluid{fn drop(&mut self){unsafe{glDeleteTextures(5,self.textures.as_ptr());}}}
impl PreparedFluid{unsafe fn draw(&self,filter:Option<crate::fluid::FluidKind>,classic:bool){use crate::fluid::FluidKind;
'''+body+'}\n'
s=s[:a]+decl+s[a:];p.write_text(s)
