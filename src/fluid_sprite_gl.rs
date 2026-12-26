//! Source animation interpolation rendered into the actual RGBA8 sprite mip.
//! Original fragment shader is loaded only in the independent QA path.
use crate::fog_gl::CoreProgram;
use windows_sys::Win32::Graphics::OpenGL::*;
const FB:u32=0x8d40;const DRAW_FB:u32=0x8ca9;const READ_FB:u32=0x8ca8;const CA:u32=0x8ce0;
const VS:&str="#version 330 compatibility\n#extension GL_ARB_separate_shader_objects : require\nuniform int progress1000;layout(location=0) out float fAnimationProgress;layout(location=1) out vec2 texCoord0;void main(){gl_Position=gl_Vertex;texCoord0=gl_MultiTexCoord0.st;fAnimationProgress=float(progress1000)/1000.;}";
const NATIVE_FS:&str="#version 330 compatibility\n#extension GL_ARB_separate_shader_objects : require\nuniform sampler2D CurrentSprite,NextSprite;uniform int MipMapLevel;layout(location=0) in float fAnimationProgress;layout(location=1) in vec2 texCoord0;layout(location=0) out vec4 fragColor;void main(){fragColor=mix(textureLod(CurrentSprite,texCoord0,MipMapLevel),textureLod(NextSprite,texCoord0,MipMapLevel),fAnimationProgress);}";
macro_rules! gl {($name:literal,$t:ty)=>{{let ptr=wglGetProcAddress(concat!($name,"\0").as_ptr().cast());if ptr.is_none()||ptr.map(|v|v as usize).unwrap_or(0)<=3||ptr.map(|v|v as usize)==Some(usize::MAX){return Err(format!("Missing fluid sprite GL {}",$name))}std::mem::transmute::<_, $t>(ptr)}}}
pub struct Mixer{
 program:CoreProgram,framebuffer:u32,scratch:[u32;2],
 bind:unsafe extern "system" fn(u32,u32),
 attach:unsafe extern "system" fn(u32,u32,u32,u32,i32),
 check:unsafe extern "system" fn(u32)->u32,
 delete:unsafe extern "system" fn(i32,*const u32),
 use_program:unsafe extern "system" fn(u32)
}
impl Drop for Mixer{fn drop(&mut self){unsafe{(self.delete)(1,&self.framebuffer);glDeleteTextures(2,self.scratch.as_ptr());}}}
impl Mixer{
 pub unsafe fn native()->Result<Self,String>{unsafe{Self::new(NATIVE_FS)}}
 pub unsafe fn original(reference:&mut crate::assets::Reference)->Result<Self,String>{unsafe{
  use sha2::{Digest,Sha256};let raw=reference.read("assets/minecraft/shaders/core/animate_sprite_interpolate.fsh")?;
  if format!("{:X}",Sha256::digest(&raw))!="307561A222112DFB7046CB4F8191DC812F3982B6A5E61676DBB9032E2E2D0AF8"{return Err("Original animation interpolation shader changed".into())}
  let source=String::from_utf8(raw).map_err(|e|e.to_string())?;
  let source=source.replace("#include <minecraft:animation_sprite.glsl>","uniform int MipMapLevel;");
  Self::new(&source)
 }}
 unsafe fn new(fragment:&str)->Result<Self,String>{unsafe{
  let generate=gl!("glGenFramebuffers",unsafe extern "system" fn(i32,*mut u32));
  let delete=gl!("glDeleteFramebuffers",unsafe extern "system" fn(i32,*const u32));
  let bind=gl!("glBindFramebuffer",unsafe extern "system" fn(u32,u32));
  let attach=gl!("glFramebufferTexture2D",unsafe extern "system" fn(u32,u32,u32,u32,i32));
  let check=gl!("glCheckFramebufferStatus",unsafe extern "system" fn(u32)->u32);
  let use_program=gl!("glUseProgram",unsafe extern "system" fn(u32));
  let program=CoreProgram::link(VS,fragment)?;let(mut framebuffer,mut scratch)=(0,[0;2]);
  generate(1,&mut framebuffer);glGenTextures(2,scratch.as_mut_ptr());if framebuffer==0||scratch.contains(&0){return Err("Fluid sprite GPU allocation failed".into())}
  Ok(Self{program,framebuffer,scratch,bind,attach,check,delete,use_program})
 }}
 /// Source inputs are the two actual frame mip images. Native standalone
 /// sprite interior uses the same nearest/clamp source texel centers as
 /// original atlas animation; the original atlas border is not sampled here.
 pub unsafe fn draw(&self,target:u32,level:i32,w:i32,h:i32,a:&[u8],b:&[u8],mix:u32)->Result<(),String>{unsafe{
  assert_eq!(a.len(),w as usize*h as usize*4);assert_eq!(b.len(),a.len());assert!(mix<1000);
  let(mut draw,mut read,mut program,mut active)=(0,0,0,0);
  glGetIntegerv(0x8ca6,&mut draw);glGetIntegerv(0x8caa,&mut read);glGetIntegerv(0x8b8d,&mut program);glGetIntegerv(0x84e0,&mut active);
  let mut old=[0i32;2];for i in 0..2{(self.program.active_texture)(0x84c0+i as u32);glGetIntegerv(GL_TEXTURE_BINDING_2D,&mut old[i]);}
  (self.program.active_texture)(active as u32);glPushAttrib(GL_ALL_ATTRIB_BITS);glPushClientAttrib(GL_CLIENT_PIXEL_STORE_BIT);
  let result=(||{
   (self.program.active_texture)(0x84c0);glBindTexture(GL_TEXTURE_2D,target);
   glTexImage2D(GL_TEXTURE_2D,level,0x8058,w,h,0,GL_RGBA,GL_UNSIGNED_BYTE,std::ptr::null());
   let(mut tw,mut th,mut tf)=(0,0,0);glGetTexLevelParameteriv(GL_TEXTURE_2D,level,GL_TEXTURE_WIDTH,&mut tw);glGetTexLevelParameteriv(GL_TEXTURE_2D,level,GL_TEXTURE_HEIGHT,&mut th);glGetTexLevelParameteriv(GL_TEXTURE_2D,level,GL_TEXTURE_INTERNAL_FORMAT,&mut tf);let tex_error=glGetError();

   for(i,data)in [a,b].into_iter().enumerate(){(self.program.active_texture)(0x84c0+i as u32);glBindTexture(GL_TEXTURE_2D,self.scratch[i]);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,GL_NEAREST as i32);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,GL_NEAREST as i32);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,0x812f);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,0x812f);glTexParameteri(GL_TEXTURE_2D,0x813d,0);glPixelStorei(GL_UNPACK_ALIGNMENT,1);glTexImage2D(GL_TEXTURE_2D,0,0x8058,w,h,0,GL_RGBA,GL_UNSIGNED_BYTE,data.as_ptr().cast());}
   (self.bind)(FB,self.framebuffer);(self.attach)(FB,CA,GL_TEXTURE_2D,target,level);
   let status=(self.check)(FB);let attach_error=glGetError();if status!=0x8cd5||tex_error!=GL_NO_ERROR||attach_error!=GL_NO_ERROR{return Err(format!("Fluid sprite RGBA8 FBO status=0x{status:X} target={target} level={level} requested={w}x{h} actual={tw}x{th} format=0x{tf:X} texError=0x{tex_error:X} attachError=0x{attach_error:X}"))}
   glDrawBuffer(CA);glReadBuffer(CA);glViewport(0,0,w,h);for cap in [GL_DEPTH_TEST,GL_BLEND,GL_ALPHA_TEST,GL_CULL_FACE,GL_FOG,GL_DITHER,GL_SCISSOR_TEST,0x8db9,0x809d]{glDisable(cap);}
   glColorMask(1,1,1,1);self.program.bind();self.program.i("CurrentSprite",0);self.program.i("NextSprite",1);self.program.i("MipMapLevel",0);self.program.i("progress1000",mix as i32);
   glBegin(GL_QUADS);for(x,y,u,v)in[(-1.,-1.,0.,0.),(1.,-1.,1.,0.),(1.,1.,1.,1.),(-1.,1.,0.,1.)]{glTexCoord2f(u,v);glVertex2f(x,y);}glEnd();
   let error=glGetError();if error!=GL_NO_ERROR{return Err(format!("Fluid sprite interpolation GPU error {error}"))}Ok(())
  })();
  (self.attach)(FB,CA,GL_TEXTURE_2D,0,0);(self.bind)(DRAW_FB,draw as u32);(self.bind)(READ_FB,read as u32);
  glPopClientAttrib();glPopAttrib();(self.use_program)(program as u32);for i in 0..2{(self.program.active_texture)(0x84c0+i as u32);glBindTexture(GL_TEXTURE_2D,old[i]as u32);}
  (self.program.active_texture)(active as u32);result
 }}
 pub unsafe fn original_pixels(&self,w:i32,h:i32,a:&[u8],b:&[u8],mix:u32)->Result<Vec<u8>,String>{unsafe{
  let mut target=0;glGenTextures(1,&mut target);let mut prior=0;glGetIntegerv(GL_TEXTURE_BINDING_2D,&mut prior);glBindTexture(GL_TEXTURE_2D,target);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,GL_NEAREST as i32);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,GL_NEAREST as i32);glTexParameteri(GL_TEXTURE_2D,0x813d,0);glBindTexture(GL_TEXTURE_2D,prior as u32);let result=self.draw(target,0,w,h,a,b,mix);
  let mut out=vec![0u8;a.len()];
  if result.is_ok(){let mut old=0;glGetIntegerv(GL_TEXTURE_BINDING_2D,&mut old);glBindTexture(GL_TEXTURE_2D,target);glGetTexImage(GL_TEXTURE_2D,0,GL_RGBA,GL_UNSIGNED_BYTE,out.as_mut_ptr().cast());glBindTexture(GL_TEXTURE_2D,old as u32);}
  glDeleteTextures(1,&target);result?;Ok(out)
 }}
}


