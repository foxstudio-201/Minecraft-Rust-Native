from pathlib import Path
import shutil
q=Path('qa/milestone-129dev-oit-reference');shutil.copyfile(q/'oit-shader-qa-stage.rs','src/oit_shader_qa.rs')
def edit(p, pairs):
 p=Path(p);s=p.read_text()
 for a,b,n in pairs:
  if s.count(a)!=n:raise Exception((str(p),a[:100],s.count(a),n))
  s=s.replace(a,b)
 p.write_text(s)
edit('src/oit_gl.rs',[
 ('pub struct OitGl {','''#[derive(Debug,Clone,Copy)]pub struct OitDiagnostics{pub cloud_pixels:usize,pub clouds_behind_opaque:usize,pub clouds_in_front_opaque:usize,pub accumulated_pixels:usize,pub bins_pixels:usize}
pub struct OitGl {''',1),
 ('    pub unsafe fn start_bounds(&self) {','''    pub unsafe fn diagnostics(&self)->Result<OitDiagnostics,String>{
        unsafe{let b=self.targets.borrow();let t=b.as_ref().ok_or("OIT targets absent")?;let n=(t.size[0]*t.size[1])as usize;let mut prior=0;glGetIntegerv(GL_TEXTURE_BINDING_2D,&mut prior);
        let read=|tex:u32,format:u32,k:usize|{let mut v=vec![0f32;n*k];glBindTexture(GL_TEXTURE_2D,tex);glGetTexImage(GL_TEXTURE_2D,0,format,GL_FLOAT,v.as_mut_ptr().cast());v};
        let cloud=read(t.tex[0],GL_RGBA,4);let cd=read(t.tex[1],GL_DEPTH_COMPONENT,1);let md=read(t.tex[2],GL_DEPTH_COMPONENT,1);let bins=read(t.tex[6],GL_RGBA,4);let acc=read(t.tex[7],GL_RGBA,4);glBindTexture(GL_TEXTURE_2D,prior as u32);
        let mut d=OitDiagnostics{cloud_pixels:0,clouds_behind_opaque:0,clouds_in_front_opaque:0,accumulated_pixels:0,bins_pixels:0};
        for i in 0..n{if cloud[4*i+3]>0.{d.cloud_pixels+=1;if md[i]<1.{if cd[i]>=md[i]{d.clouds_behind_opaque+=1}else{d.clouds_in_front_opaque+=1}}}if acc[4*i..4*i+4].iter().any(|v|*v>0.){d.accumulated_pixels+=1}if bins[4*i+3]>0.{d.bins_pixels+=1}}
        let err=glGetError();if err!=0{return Err(format!("OIT diagnostic GL error {err:#x}"))}Ok(d)}
    }
    pub unsafe fn start_bounds(&self) {''',1)])
edit('src/render.rs',[
 ('    oit_gl:Option<crate::oit_gl::OitGl>,','    oit_gl:Option<crate::oit_gl::OitGl>,\n    oit_last:std::cell::Cell<bool>,\n    oit_error:std::cell::RefCell<Option<String>>,',1),
 ('                improved_fog:true,improved_transparency:false,oit_gl:None,','                improved_fog:true,improved_transparency:false,oit_gl:None,oit_last:std::cell::Cell::new(false),oit_error:std::cell::RefCell::new(None),',1),
 ('    pub fn set_improved_transparency(&mut self,on:bool){self.improved_transparency=on}','''    pub fn set_improved_transparency(&mut self,on:bool){self.improved_transparency=on}
    pub fn source_oit_active(&self)->bool{self.oit_last.get()}
    pub fn source_oit_error(&self)->Option<String>{self.oit_error.borrow().clone()}
    pub unsafe fn source_oit_diagnostics(&self)->Result<crate::oit_gl::OitDiagnostics,String>{if !self.oit_last.get(){return Err("Live source OIT not active".into())}unsafe{self.oit_gl.as_ref().ok_or("Native OIT missing")?.diagnostics()}}
''',1),
 ('            let oit=self.oit_gl.as_ref().filter(|_|self.improved_transparency&&frame.is_some());','            self.oit_last.set(false);*self.oit_error.borrow_mut()=None;\n            let oit=self.oit_gl.as_ref().filter(|_|self.improved_transparency&&frame.is_some());',1),
 ('Err(e)=>{eprintln!("Native source OIT framebuffer unavailable: {e}");oit.cloud_end();}','Err(e)=>{*self.oit_error.borrow_mut()=Some(format!("Native source OIT framebuffer unavailable: {e}"));oit.cloud_end();}',1),
 ('oit.finish(projection);glDisable(GL_TEXTURE_2D);','oit.finish(projection);self.oit_last.set(true);glDisable(GL_TEXTURE_2D);',1)])
edit('src/main.rs',[
 ('mod oit_math;','mod oit_math;\nmod oit_shader_qa;',1),
 ('fog_shader_qa::verify(&mut reference, dir)?;','fog_shader_qa::verify(&mut reference, dir)?;\n                oit_shader_qa::verify(&mut reference,dir)?;',1),
 ('renderer.draw(&w, &render_player, width, height);','renderer.draw(&w, &render_player, width, height);\n                    if let Some(e)=renderer.source_oit_error(){return Err(e)}',1)])
