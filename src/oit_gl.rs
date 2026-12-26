// Native core vanilla 26.4.1 OIT pass infrastructure; staged until GPU verification.
// Source RenderPipelines: 8 bins, 2 transmittance render targets.
// Source LevelRenderer: bounds RGBA32F, 2×RGBA16F bins and RGBA16F accumulation.
use crate::atmosphere::AtmosphericFrame;
use crate::fog_gl::CoreProgram;
use std::{cell::RefCell, ffi::CString};
use windows_sys::Win32::Graphics::OpenGL::*;
const FB: u32 = 0x8d40;
const CA: u32 = 0x8ce0;
const DA: u32 = 0x8d00;
const RGBA32F: i32 = 0x8814;
const RGBA16F: i32 = 0x881a;
const DEPTH32F: i32 = 0x8cac;
const FB_COMPLETE: u32 = 0x8cd5;
macro_rules! gl {
    ($n:literal,$t:ty) => {{
        let n = CString::new($n).unwrap();
        let p = unsafe { wglGetProcAddress(n.as_ptr().cast()) };
        if p.is_none()
            || p.map(|v| v as usize).unwrap_or(0) <= 3
            || p.map(|v| v as usize).unwrap_or(0) == usize::MAX
        {
            return Err(format!("Missing native OIT GL {}", $n));
        }
        unsafe { std::mem::transmute::<_, $t>(p) }
    }};
}
type Bind = unsafe extern "system" fn(u32, u32);
struct FboApi {
    generate: unsafe extern "system" fn(i32, *mut u32),
    delete: unsafe extern "system" fn(i32, *const u32),
    bind: Bind,
    attach: unsafe extern "system" fn(u32, u32, u32, u32, i32),
    check: unsafe extern "system" fn(u32) -> u32,
    buffers: unsafe extern "system" fn(i32, *const u32),
    clear: unsafe extern "system" fn(u32, i32, *const f32),
    equation: unsafe extern "system" fn(u32),
    blend: unsafe extern "system" fn(u32, u32, u32, u32),
}
impl FboApi {
    fn new() -> Result<Self, String> {
        Ok(Self {
            generate: gl!(
                "glGenFramebuffers",
                unsafe extern "system" fn(i32, *mut u32)
            ),
            delete: gl!(
                "glDeleteFramebuffers",
                unsafe extern "system" fn(i32, *const u32)
            ),
            bind: gl!("glBindFramebuffer", Bind),
            attach: gl!(
                "glFramebufferTexture2D",
                unsafe extern "system" fn(u32, u32, u32, u32, i32)
            ),
            check: gl!(
                "glCheckFramebufferStatus",
                unsafe extern "system" fn(u32) -> u32
            ),
            buffers: gl!("glDrawBuffers", unsafe extern "system" fn(i32, *const u32)),
            clear: gl!(
                "glClearBufferfv",
                unsafe extern "system" fn(u32, i32, *const f32)
            ),
            equation: gl!("glBlendEquation", unsafe extern "system" fn(u32)),
            blend: gl!(
                "glBlendFuncSeparate",
                unsafe extern "system" fn(u32, u32, u32, u32)
            ),
        })
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Bounds,
    Transmittance,
    Accumulate,
}
const FULL_VS: &str = "#version 120\nvoid main(){gl_Position=gl_Vertex;}";
const GEOM_VS: &str = r#"#version 120
uniform vec3 cameraPosition;varying vec2 uv;varying vec4 tint;varying vec2 distancePair;
void main(){vec3 p=gl_Vertex.xyz-cameraPosition;gl_Position=gl_ModelViewProjectionMatrix*gl_Vertex;uv=gl_MultiTexCoord0.st;tint=gl_Color;distancePair=vec2(length(p),max(length(p.xz),abs(p.y)));}
"#;
const COMMON: &str = r#"
uniform vec2 viewportSize;
uniform vec2 projectionDepth;
uniform sampler2D rawBounds,depthBounds,bins0,bins1,accumulationTex;
float linearDepth(float d){return projectionDepth.y/((d*2.0-1.0)+projectionDepth.x);}
vec2 pixel(){return gl_FragCoord.xy/viewportSize;}
float absorbance(float t){return clamp(-log(max(t,0.0001)),0.0,4.0);}
float transmittance(float a){return clamp(exp(-a),0.0001,1.0);}
float normDepth(float d){vec4 b=texture2D(depthBounds,pixel());float nearest=-b.r;float range=max(b.g-nearest,0.0001);float depth=clamp(linearDepth(d)-nearest,0.0,range);float high=0.75;if(high*range<=10.0)return depth/range;else if(depth<=10.0)return depth/10.0*high;else return high+(depth-10.0)/(range-10.0)*(1.0-high);}
float sampled(float depth,float current){vec4 a=texture2D(bins0,pixel());vec4 b=texture2D(bins1,pixel());float bins[8];bins[0]=a.x;bins[1]=a.y;bins[2]=a.z;bins[3]=a.w;bins[4]=b.x;bins[5]=b.y;bins[6]=b.z;bins[7]=b.w;if(bins[7]==0.0)return 1.0;float d=depth*7.0;float f=fract(d);int ib=int(clamp(floor(d),0.0,7.0));float v=0.0;if(ib>=1)v=bins[ib-1];float sb=bins[ib]-absorbance(current)*(1.0-f);return transmittance(mix(v,sb,d>=8.0?1.0:f));}
"#;
const COLOR_INPUT: &str = r#"
uniform sampler2D colorTex,skyTex,cloudTex,cloudDepthTex;
uniform vec4 fogColor,fogRanges;
uniform int mode,materialKind;
uniform int sourceFluidSampling;uniform vec2 sourceFluidPixelSize;
varying vec2 uv;varying vec4 tint;varying vec2 distancePair;
float ramp(float x,float s,float e){if(x<=s)return 0.0;if(x>=e)return 1.0;return (x-s)/(e-s);}
vec4 fluidNearest(sampler2D tex,vec2 coord,vec2 pixelSize){
 vec2 dx=dFdx(coord),dy=dFdy(coord);vec2 screenSize=sqrt(dx*dx+dy*dy);vec2 texel=coord/pixelSize;
 vec2 center=floor(texel+vec2(0.5))-vec2(0.5);vec2 offset=clamp((texel-center-vec2(0.5))*pixelSize/screenSize+vec2(0.5),0.0,1.0);
 return texture2DGradARB(tex,(center+offset)*pixelSize,dx,dy);
}
vec4 colorInput(out float d){
 vec4 c;
 if(materialKind==2){c=texture2D(cloudTex,pixel());if(c.a<=0.0)discard;c.rgb/=c.a;d=texture2D(cloudDepthTex,pixel()).r;gl_FragDepth=d;return c;}
 c=(sourceFluidSampling!=0?fluidNearest(colorTex,uv,sourceFluidPixelSize):texture2D(colorTex,uv))*tint;d=gl_FragCoord.z;gl_FragDepth=d;
 if((materialKind==1||sourceFluidSampling!=0)&&c.a<0.1)discard;
 float env=ramp(distancePair.x,fogRanges.x,fogRanges.y);float rd=ramp(distancePair.y,fogRanges.z,fogRanges.w);float amount=max(env,rd);
 if(materialKind==1){c.rgb=mix(c.rgb,fogColor.rgb,amount*fogColor.a);return c;}
 float bgFade=max(smoothstep(0.9,1.0,env),rd);vec3 target=fogColor.rgb;
 if(bgFade>0.0 && mode!=0){vec3 bg=texture2D(skyTex,pixel()).rgb;if(mode==2){vec4 cloud=texture2D(cloudTex,pixel());float cd=texture2D(cloudDepthTex,pixel()).r;bg=mix(bg,cloud.rgb/(cloud.a>0.0?cloud.a:1.0),cloud.a*step(d,cd));}target=mix(target,bg,bgFade);}
 c.rgb=mix(c.rgb,target,amount);return c;
}
"#;
const BOUNDS_BODY: &str = r#"
void main(){float d;vec4 c=colorInput(d);if(c.a<0.01)discard;float z=linearDepth(d);gl_FragColor=vec4(-z,z,1.0-d,c.a>0.99?1.0-d:0.0);}
"#;
const TRANS_BODY: &str = r#"
void main(){float d;vec4 c=colorInput(d);float a=absorbance(1.0-c.a);float f=normDepth(d)*7.0;int ix=int(floor(f));float p=a*(1.0-fract(f));vec4 a0=vec4(0.0),a1=vec4(0.0);for(int i=0;i<4;i++){a0[i]=i>ix?a:(i==ix?p:0.0);a1[i]=i+4>ix?a:(i+4==ix?p:0.0);}gl_FragData[0]=a0;gl_FragData[1]=a1;}
"#;
const ACC_BODY: &str = r#"
void main(){float d;vec4 c=colorInput(d);float s=sampled(normDepth(d),1.0-c.a);gl_FragColor=vec4(c.rgb*c.a,c.a)*s;}
"#;
const COPY_BOUNDS_BODY: &str = r#"void main(){gl_FragColor=texture2D(rawBounds,pixel());}"#;
const CULL_BODY: &str = r#"
void main(){vec4 b=texture2D(rawBounds,pixel());float d=1.0-b.a;gl_FragColor=vec4(b.r,min(b.g,linearDepth(d)),b.b,b.a);gl_FragDepth=d;}
"#;
const COMPOSITE_BODY: &str = r#"
void main(){vec4 c=texture2D(accumulationTex,pixel());float s=sampled(100000.0,1.0);float coverage=1.0-(s<0.02?0.0:s);if(coverage<0.00001&&dot(c.rgb,vec3(1.0))<0.00001)discard;float n=c.a>0.00001?coverage/c.a:1.0;gl_FragColor=vec4(c.rgb*n,coverage);gl_FragDepth=1.0-texture2D(depthBounds,pixel()).b;}
"#;
struct Targets {
    size: [i32; 2],
    fbo: [u32; 5],
    tex: [u32; 8],
}
// textures: cloud color, cloud depth, opaque-main depth, original bounds, culled bounds, bins0,bins1,accumulation
#[derive(Debug, Clone, Copy)]
pub struct OitDiagnostics {
    pub cloud_pixels: usize,
    pub clouds_behind_opaque: usize,
    pub clouds_in_front_opaque: usize,
    pub accumulated_pixels: usize,
    pub bins_pixels: usize,
}
pub struct OitGl {
    api: FboApi,
    targets: RefCell<Option<Targets>>,
    passes: [[CoreProgram; 2]; 3],
    copy_bounds: CoreProgram,
    cull: CoreProgram,
    composite: CoreProgram,
}
impl OitGl {
    pub unsafe fn new() -> Result<Self, String> {
        unsafe {
            let make = |body: &str, full: bool| {
                CoreProgram::link(
                    if full { FULL_VS } else { GEOM_VS },
                    &if full {
                        format!(
                            "#version 120\n{COMMON}\nuniform sampler2D cloudTex,cloudDepthTex;\nvec4 colorInput(out float d){{vec4 c=texture2D(cloudTex,pixel());if(c.a<=0.0)discard;c.rgb/=c.a;d=texture2D(cloudDepthTex,pixel()).r;gl_FragDepth=d;return c;}}\n{body}"
                        )
                    } else {
                        format!("#version 120\n#extension GL_ARB_shader_texture_lod : require\n{COMMON}\n{COLOR_INPUT}\n{body}")
                    },
                )
            };
            Ok(Self {
                api: FboApi::new()?,
                targets: RefCell::new(None),
                passes: [
                    [make(BOUNDS_BODY, false)?, make(BOUNDS_BODY, true)?],
                    [make(TRANS_BODY, false)?, make(TRANS_BODY, true)?],
                    [make(ACC_BODY, false)?, make(ACC_BODY, true)?],
                ],
                copy_bounds: CoreProgram::link(
                    FULL_VS,
                    &format!("#version 120\n{COMMON}\n{COPY_BOUNDS_BODY}"),
                )?,
                cull: CoreProgram::link(FULL_VS, &format!("#version 120\n{COMMON}\n{CULL_BODY}"))?,
                composite: CoreProgram::link(
                    FULL_VS,
                    &format!("#version 120\n{COMMON}\n{COMPOSITE_BODY}"),
                )?,
            })
        }
    }
    unsafe fn target(&self, id: u32, depth: u32, colors: &[u32]) -> Result<(), String> {
        unsafe {
            (self.api.bind)(FB, id);
            for (i, &t) in colors.iter().enumerate() {
                (self.api.attach)(FB, CA + i as u32, GL_TEXTURE_2D, t, 0);
            }
            (self.api.attach)(FB, DA, GL_TEXTURE_2D, depth, 0);
            let buffers = [CA, CA + 1];
            (self.api.buffers)(colors.len() as i32, buffers.as_ptr());
            let status = (self.api.check)(FB);
            if status != FB_COMPLETE {
                return Err(format!("Native OIT framebuffer incomplete {status:#x}"));
            }
            Ok(())
        }
    }
    pub unsafe fn resize(&self, width: i32, height: i32) -> Result<(), String> {
        if self
            .targets
            .borrow()
            .as_ref()
            .is_some_and(|t| t.size == [width, height])
        {
            return Ok(());
        }
        unsafe {
            if let Some(t) = self.targets.borrow_mut().take() {
                glDeleteTextures(8, t.tex.as_ptr());
                (self.api.delete)(5, t.fbo.as_ptr());
            }
            let mut t = Targets {
                size: [width, height],
                fbo: [0; 5],
                tex: [0; 8],
            };
            (self.api.generate)(5, t.fbo.as_mut_ptr());
            glGenTextures(8, t.tex.as_mut_ptr());
            for (i, &id) in t.tex.iter().enumerate() {
                let internal = match i {
                    0 => 0x8058,
                    1 | 2 => DEPTH32F,
                    3 | 4 => RGBA32F,
                    _ => RGBA16F,
                };
                let depth = i == 1 || i == 2;
                glBindTexture(GL_TEXTURE_2D, id);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST as i32);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST as i32);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, 0x812f);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, 0x812f);
                glTexImage2D(
                    GL_TEXTURE_2D,
                    0,
                    internal,
                    width,
                    height,
                    0,
                    if depth { GL_DEPTH_COMPONENT } else { GL_RGBA },
                    GL_FLOAT,
                    std::ptr::null(),
                );
            }
            let setup = (|| {
                self.target(t.fbo[0], t.tex[1], &[t.tex[0]])?;
                self.target(t.fbo[1], t.tex[2], &[t.tex[3]])?;
                self.target(t.fbo[2], t.tex[2], &[t.tex[4]])?;
                self.target(t.fbo[3], t.tex[2], &[t.tex[5], t.tex[6]])?;
                self.target(t.fbo[4], t.tex[2], &[t.tex[7]])?;
                Ok(())
            })();
            (self.api.bind)(FB, 0);
            if let Err(e) = setup {
                glDeleteTextures(8, t.tex.as_ptr());
                (self.api.delete)(5, t.fbo.as_ptr());
                return Err(e);
            }
            *self.targets.borrow_mut() = Some(t);
            Ok(())
        }
    }
    pub unsafe fn cloud_begin(&self, w: i32, h: i32) -> Result<(), String> {
        unsafe {
            self.resize(w, h)?;
            let b = self.targets.borrow();
            let t = b.as_ref().unwrap();
            (self.api.bind)(FB, t.fbo[0]);
            glViewport(0, 0, w, h);
            glClearColor(0., 0., 0., 0.);
            glClearDepth(1.);
            glDepthMask(1);
            glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
            Ok(())
        }
    }
    pub unsafe fn cloud_end(&self) {
        unsafe {
            (self.api.bind)(FB, 0);
        }
    }
    pub fn cloud_textures(&self) -> Option<[u32; 2]> {
        let b = self.targets.borrow();
        let t = b.as_ref()?;
        Some([t.tex[0], t.tex[1]])
    }
    pub unsafe fn diagnostics(&self) -> Result<OitDiagnostics, String> {
        unsafe {
            let b = self.targets.borrow();
            let t = b.as_ref().ok_or("OIT targets absent")?;
            let n = (t.size[0] * t.size[1]) as usize;
            let mut prior = 0;
            glGetIntegerv(GL_TEXTURE_BINDING_2D, &mut prior);
            let read = |tex: u32, format: u32, k: usize| {
                let mut v = vec![0f32; n * k];
                glBindTexture(GL_TEXTURE_2D, tex);
                glGetTexImage(GL_TEXTURE_2D, 0, format, GL_FLOAT, v.as_mut_ptr().cast());
                v
            };
            let cloud = read(t.tex[0], GL_RGBA, 4);
            let cd = read(t.tex[1], GL_DEPTH_COMPONENT, 1);
            let md = read(t.tex[2], GL_DEPTH_COMPONENT, 1);
            let bins = read(t.tex[6], GL_RGBA, 4);
            let acc = read(t.tex[7], GL_RGBA, 4);
            glBindTexture(GL_TEXTURE_2D, prior as u32);
            let mut d = OitDiagnostics {
                cloud_pixels: 0,
                clouds_behind_opaque: 0,
                clouds_in_front_opaque: 0,
                accumulated_pixels: 0,
                bins_pixels: 0,
            };
            for i in 0..n {
                if cloud[4 * i + 3] > 0. {
                    d.cloud_pixels += 1;
                    if md[i] < 1. {
                        if cd[i] >= md[i] {
                            d.clouds_behind_opaque += 1
                        } else {
                            d.clouds_in_front_opaque += 1
                        }
                    }
                }
                if acc[4 * i..4 * i + 4].iter().any(|v| *v > 0.) {
                    d.accumulated_pixels += 1
                }
                if bins[4 * i + 3] > 0. {
                    d.bins_pixels += 1
                }
            }
            let err = glGetError();
            if err != 0 {
                return Err(format!("OIT diagnostic GL error {err:#x}"));
            }
            Ok(d)
        }
    }
    pub unsafe fn start_bounds(&self) {
        unsafe {
            let b = self.targets.borrow();
            let t = b.as_ref().unwrap();
            (self.api.bind)(FB, 0);
            glBindTexture(GL_TEXTURE_2D, t.tex[2]);
            glCopyTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, 0, 0, t.size[0], t.size[1]);
            (self.api.bind)(FB, t.fbo[1]);
            (self.api.clear)(0x1800, 0, [-f32::MAX, 0., 0., 0.].as_ptr());
            glEnable(GL_DEPTH_TEST);
            glDepthFunc(GL_LEQUAL);
            glDepthMask(0);
            glEnable(GL_BLEND);
            (self.api.equation)(0x8008);
            glBlendFunc(GL_ONE, GL_ONE);
        }
    }
    fn phase_index(phase: Phase) -> usize {
        match phase {
            Phase::Bounds => 0,
            Phase::Transmittance => 1,
            Phase::Accumulate => 2,
        }
    }
    unsafe fn bind_common(&self, p: &CoreProgram, projection: [f32; 16]) {
        unsafe {
            let b = self.targets.borrow();
            let t = b.as_ref().unwrap();
            p.bind();
            p.v2("viewportSize", t.size.map(|i| i as f32));
            p.v2("projectionDepth", [projection[10], projection[14]]);
            for (unit, tex, name) in [
                (2, t.tex[0], "cloudTex"),
                (3, t.tex[1], "cloudDepthTex"),
                (4, t.tex[3], "rawBounds"),
                (5, t.tex[4], "depthBounds"),
                (6, t.tex[5], "bins0"),
                (7, t.tex[6], "bins1"),
                (8, t.tex[7], "accumulationTex"),
            ] {
                (p.active_texture)(0x84c0 + unit);
                glBindTexture(GL_TEXTURE_2D, tex);
                p.i(name, unit as i32)
            }
            (p.active_texture)(0x84c0);
        }
    }
    pub unsafe fn begin_geometry(
        &self,
        phase: Phase,
        projection: [f32; 16],
        frame: AtmosphericFrame,
        eye: [f32; 3],
        weather: bool,
        sky_tex: u32,
        improved: bool,
    ) {
        unsafe {
            let p = &self.passes[Self::phase_index(phase)][0];
            self.bind_common(p, projection);
            p.i("colorTex", 0);
            p.i("skyTex", 1);
            p.i("mode", if improved { 2 } else { 0 });
            p.i("materialKind", if weather { 1 } else { 0 });p.i("sourceFluidSampling",0);
            p.v3("cameraPosition", eye);
            p.v4("fogColor", frame.color);
            p.v4(
                "fogRanges",
                [
                    frame.ranges.environmental_start,
                    frame.ranges.environmental_end,
                    frame.ranges.distance_start,
                    frame.ranges.distance_end,
                ],
            );
            (p.active_texture)(0x84c1);
            glBindTexture(GL_TEXTURE_2D, sky_tex);
            (p.active_texture)(0x84c0);
            glDisable(GL_ALPHA_TEST);
            glDisable(GL_FOG);
        }
    }
    pub unsafe fn source_fluid_sampling(&self,phase:Phase,size:Option<[f32;2]>){unsafe{let p=&self.passes[Self::phase_index(phase)][0];p.i("sourceFluidSampling",i32::from(size.is_some()));if let Some(v)=size{p.v2("sourceFluidPixelSize",v);}}}
    pub unsafe fn end_geometry(&self, phase: Phase) {
        unsafe {
            self.passes[Self::phase_index(phase)][0].end();
        }
    }
    pub unsafe fn draw_cloud_layer(&self, phase: Phase, projection: [f32; 16]) {
        unsafe {
            let p = &self.passes[Self::phase_index(phase)][1];
            self.bind_common(p, projection);
            glDisable(GL_CULL_FACE);
            fullscreen();
            p.end();
        }
    }
    pub unsafe fn begin_transmittance(&self, projection: [f32; 16]) {
        unsafe {
            let b = self.targets.borrow();
            let t = b.as_ref().unwrap();
            (self.api.bind)(FB, t.fbo[2]);
            (self.api.clear)(0x1800, 0, [-f32::MAX, 0., 0., 0.].as_ptr());
            glDisable(GL_BLEND);
            glDepthMask(0);
            glDisable(GL_DEPTH_TEST);
            drop(b);
            self.bind_common(&self.copy_bounds, projection);
            fullscreen();
            self.copy_bounds.end();
            glEnable(GL_DEPTH_TEST);
            glDepthMask(1);
            self.bind_common(&self.cull, projection);
            // Source cull writes nearest opaque translucent depth only if it is nearer than main opaque depth.
            glDepthFunc(GL_LEQUAL);
            fullscreen();
            self.cull.end();
            let b = self.targets.borrow();
            let t = b.as_ref().unwrap();
            (self.api.bind)(FB, t.fbo[3]);
            (self.api.clear)(0x1800, 0, [0., 0., 0., 0.].as_ptr());
            (self.api.clear)(0x1800, 1, [0., 0., 0., 0.].as_ptr());
            glDepthMask(0);
            glDepthFunc(GL_LEQUAL);
            glEnable(GL_BLEND);
            (self.api.equation)(0x8006);
            glBlendFunc(GL_ONE, GL_ONE);
        }
    }
    pub unsafe fn begin_accumulate(&self) {
        unsafe {
            let b = self.targets.borrow();
            let t = b.as_ref().unwrap();
            (self.api.bind)(FB, t.fbo[4]);
            (self.api.clear)(0x1800, 0, [0., 0., 0., 0.].as_ptr());
            glDepthMask(0);
            glDepthFunc(GL_LEQUAL);
            glEnable(GL_BLEND);
            (self.api.equation)(0x8006);
            glBlendFunc(GL_ONE, GL_ONE);
        }
    }
    pub unsafe fn finish(&self, projection: [f32; 16]) {
        unsafe {
            (self.api.bind)(FB, 0);
            self.bind_common(&self.composite, projection);
            glEnable(GL_DEPTH_TEST);
            glDepthFunc(GL_LEQUAL);
            glDepthMask(1);
            glEnable(GL_BLEND);
            (self.api.equation)(0x8006);
            (self.api.blend)(
                GL_ONE,
                GL_ONE_MINUS_SRC_ALPHA,
                GL_ONE,
                GL_ONE_MINUS_SRC_ALPHA,
            );
            glDisable(GL_CULL_FACE);
            fullscreen();
            self.composite.end();
            glDisable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
        }
    }
}
unsafe fn fullscreen() {
    unsafe {
        glBegin(GL_TRIANGLES);
        for (x, y) in [(-1., -1.), (3., -1.), (-1., 3.)] {
            glVertex3f(x, y, 0.)
        }
        glEnd()
    }
}
impl Drop for OitGl {
    fn drop(&mut self) {
        if let Some(t) = self.targets.get_mut().take() {
            unsafe {
                glDeleteTextures(8, t.tex.as_ptr());
                (self.api.delete)(5, t.fbo.as_ptr());
            }
        }
    }
}
