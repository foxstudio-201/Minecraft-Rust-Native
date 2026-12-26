//! Core vanilla 26.4.1 fog, independently expressed for the native GL compatibility renderer.
//! No third-party shaderpack is loaded here. Original shader text is accessed only by QA.
use crate::atmosphere::{AtmosphericFrame, FogRanges, ImprovedFogMode};
use std::{cell::Cell, ffi::CString};
use windows_sys::Win32::Graphics::OpenGL::*;
macro_rules! gl {
    ($n:literal,$t:ty) => {{
        let n = CString::new($n).unwrap();
        let p = unsafe { wglGetProcAddress(n.as_ptr().cast()) };
        if p.is_none()
            || p.map(|v| v as usize).unwrap_or(0) <= 3
            || p.map(|v| v as usize).unwrap_or(0) == usize::MAX
        {
            return Err(format!("Missing core fog GL {}", $n));
        }
        unsafe { std::mem::transmute::<_, $t>(p) }
    }};
}
pub(crate) struct CoreProgram {
    id: u32,
    use_program: unsafe extern "system" fn(u32),
    delete: unsafe extern "system" fn(u32),
    loc: unsafe extern "system" fn(u32, *const i8) -> i32,
    u1: unsafe extern "system" fn(i32, f32),
    u2: unsafe extern "system" fn(i32, f32, f32),
    u3: unsafe extern "system" fn(i32, f32, f32, f32),
    u4: unsafe extern "system" fn(i32, f32, f32, f32, f32),
    ui: unsafe extern "system" fn(i32, i32),
    pub(crate) active_texture: unsafe extern "system" fn(u32),
}
impl Drop for CoreProgram {
    fn drop(&mut self) {
        unsafe { (self.delete)(self.id) }
    }
}
impl CoreProgram {
    pub unsafe fn link(vs: &str, fs: &str) -> Result<Self, String> {
        let create = gl!("glCreateShader", unsafe extern "system" fn(u32) -> u32);
        let source = gl!(
            "glShaderSource",
            unsafe extern "system" fn(u32, i32, *const *const i8, *const i32)
        );
        let compile = gl!("glCompileShader", unsafe extern "system" fn(u32));
        let shader_iv = gl!(
            "glGetShaderiv",
            unsafe extern "system" fn(u32, u32, *mut i32)
        );
        let shader_log = gl!(
            "glGetShaderInfoLog",
            unsafe extern "system" fn(u32, i32, *mut i32, *mut i8)
        );
        let delete_shader = gl!("glDeleteShader", unsafe extern "system" fn(u32));
        let create_program = gl!("glCreateProgram", unsafe extern "system" fn() -> u32);
        let attach = gl!("glAttachShader", unsafe extern "system" fn(u32, u32));
        let link = gl!("glLinkProgram", unsafe extern "system" fn(u32));
        let program_iv = gl!(
            "glGetProgramiv",
            unsafe extern "system" fn(u32, u32, *mut i32)
        );
        let program_log = gl!(
            "glGetProgramInfoLog",
            unsafe extern "system" fn(u32, i32, *mut i32, *mut i8)
        );
        let delete = gl!("glDeleteProgram", unsafe extern "system" fn(u32));
        let use_program = gl!("glUseProgram", unsafe extern "system" fn(u32));
        let loc = gl!(
            "glGetUniformLocation",
            unsafe extern "system" fn(u32, *const i8) -> i32
        );
        let u1 = gl!("glUniform1f", unsafe extern "system" fn(i32, f32));
        let u2 = gl!("glUniform2f", unsafe extern "system" fn(i32, f32, f32));
        let u3 = gl!("glUniform3f", unsafe extern "system" fn(i32, f32, f32, f32));
        let u4 = gl!(
            "glUniform4f",
            unsafe extern "system" fn(i32, f32, f32, f32, f32)
        );
        let ui = gl!("glUniform1i", unsafe extern "system" fn(i32, i32));
        let active_texture = gl!("glActiveTexture", unsafe extern "system" fn(u32));
        unsafe {
            let build = |kind, src: &str| -> Result<u32, String> {
                let id = create(kind);
                let c = CString::new(src).map_err(|_| "NUL shader source")?;
                let p = c.as_ptr();
                source(id, 1, &p, std::ptr::null());
                compile(id);
                let mut ok = 0;
                shader_iv(id, 0x8b81, &mut ok);
                if ok == 0 {
                    let mut log = [0u8; 4096];
                    let mut n = 0;
                    shader_log(id, 4096, &mut n, log.as_mut_ptr().cast());
                    delete_shader(id);
                    return Err(format!(
                        "Vanilla core GLSL compile: {}",
                        String::from_utf8_lossy(&log[..n.max(0) as usize])
                    ));
                }
                Ok(id)
            };
            let v = build(0x8b31, vs)?;
            let f = match build(0x8b30, fs) {
                Ok(v) => v,
                Err(e) => {
                    delete_shader(v);
                    return Err(e);
                }
            };
            let id = create_program();
            attach(id, v);
            attach(id, f);
            link(id);
            delete_shader(v);
            delete_shader(f);
            let mut ok = 0;
            program_iv(id, 0x8b82, &mut ok);
            if ok == 0 {
                let mut log = [0u8; 4096];
                let mut n = 0;
                program_log(id, 4096, &mut n, log.as_mut_ptr().cast());
                delete(id);
                return Err(format!(
                    "Vanilla core GLSL link: {}",
                    String::from_utf8_lossy(&log[..n.max(0) as usize])
                ));
            }
            Ok(Self {
                id,
                use_program,
                delete,
                loc,
                u1,
                u2,
                u3,
                u4,
                ui,
                active_texture,
            })
        }
    }
    unsafe fn loc(&self, field: &str) -> i32 {
        unsafe { (self.loc)(self.id, CString::new(field).unwrap().as_ptr()) }
    }
    pub unsafe fn bind(&self) {
        unsafe { (self.use_program)(self.id) }
    }
    pub unsafe fn end(&self) {
        unsafe {
            (self.use_program)(0);
            (self.active_texture)(0x84c0)
        }
    }
    pub unsafe fn f(&self, n: &str, v: f32) {
        unsafe { (self.u1)(self.loc(n), v) }
    }
    pub unsafe fn i(&self, n: &str, v: i32) {
        unsafe { (self.ui)(self.loc(n), v) }
    }
    pub unsafe fn v2(&self, n: &str, v: [f32; 2]) {
        unsafe { (self.u2)(self.loc(n), v[0], v[1]) }
    }
    pub unsafe fn v3(&self, n: &str, v: [f32; 3]) {
        unsafe { (self.u3)(self.loc(n), v[0], v[1], v[2]) }
    }
    pub unsafe fn v4(&self, n: &str, v: [f32; 4]) {
        unsafe { (self.u4)(self.loc(n), v[0], v[1], v[2], v[3]) }
    }
}
const TERRAIN_VS: &str = r#"#version 120
uniform vec3 cameraPosition;
varying float sphericalDistance;
varying float cylindricalDistance;
varying vec4 vertexTint;
varying vec2 uv;
void main(){vec3 p=gl_Vertex.xyz-cameraPosition;gl_Position=gl_ModelViewProjectionMatrix*gl_Vertex;sphericalDistance=length(p);cylindricalDistance=max(length(p.xz),abs(p.y));vertexTint=gl_Color;uv=gl_MultiTexCoord0.st;}
"#;
pub(crate) const TERRAIN_FS: &str = r#"#version 120
#extension GL_ARB_shader_texture_lod : require
uniform sampler2D colorTex, skyTex, cloudTex, cloudDepthTex;
uniform vec2 viewportSize;
uniform vec4 fogColor;
uniform vec4 fogRanges;
uniform float chunkVisible;
uniform int mode;
uniform int sourceLeafSampling;uniform vec2 sourcePixelSize;
varying float sphericalDistance;
varying float cylindricalDistance;
varying vec4 vertexTint;
varying vec2 uv;
float ramp(float x,float s,float e){if(x<=s)return 0.0;if(x>=e)return 1.0;return (x-s)/(e-s);}
vec4 leafNearest(sampler2D tex,vec2 coord,vec2 pixelSize){
 vec2 dx=dFdx(coord),dy=dFdy(coord);
 vec2 screenSize=sqrt(dx*dx+dy*dy);
 vec2 texel=coord/pixelSize;
 vec2 center=floor(texel+vec2(0.5))-vec2(0.5);
 vec2 offset=clamp((texel-center-vec2(0.5))*pixelSize/screenSize+vec2(0.5),0.0,1.0);
 return texture2DGradARB(tex,(center+offset)*pixelSize,dx,dy);
}
void main(){vec4 c=(sourceLeafSampling!=0?leafNearest(colorTex,uv,sourcePixelSize):texture2D(colorTex,uv))*vertexTint;float environment=ramp(sphericalDistance,fogRanges.x,fogRanges.y);float distanceFade=ramp(cylindricalDistance,fogRanges.z,fogRanges.w);float bgFade=max(smoothstep(0.9,1.0,environment),distanceFade);float amount=max(environment,distanceFade);vec3 result;
 if(bgFade>0.0||chunkVisible<1.0){vec3 background=fogColor.rgb;if(mode!=0){vec2 pixel=gl_FragCoord.xy/viewportSize;background=texture2D(skyTex,pixel).rgb;if(mode==2){vec4 cloud=texture2D(cloudTex,pixel);float depth=texture2D(cloudDepthTex,pixel).r;float behind=step(gl_FragCoord.z,depth);background=mix(background,cloud.rgb/(cloud.a>0.0?cloud.a:1.0),cloud.a*behind);}}vec3 target=mode==0?fogColor.rgb:mix(fogColor.rgb,background,bgFade);result=mix(background,mix(c.rgb,target,amount),chunkVisible);}else{result=mix(c.rgb,fogColor.rgb,amount);}gl_FragColor=vec4(result,c.a);}
"#;
const SKY_VS: &str = r#"#version 120
varying float sphericalDistance;
varying float cylindricalDistance;
void main(){vec3 p=gl_Vertex.xyz;gl_Position=gl_ModelViewProjectionMatrix*gl_Vertex;sphericalDistance=length(p);cylindricalDistance=max(length(p.xz),abs(p.y));}
"#;
const SKY_FS: &str = r#"#version 120
uniform vec4 skyTint,fogColor;
uniform float skyEnd;
varying float sphericalDistance,cylindricalDistance;
float ramp(float x,float s,float e){if(x<=s)return 0.0;if(x>=e)return 1.0;return (x-s)/(e-s);}
void main(){float f=max(ramp(sphericalDistance,0.0,skyEnd),ramp(cylindricalDistance,skyEnd,skyEnd));gl_FragColor=vec4(mix(skyTint.rgb,fogColor.rgb,f*fogColor.a),skyTint.a);}
"#;
const OCCLUDER_VS: &str = r#"#version 120
uniform vec2 projectionScale;
uniform float cameraEffectActive;
uniform vec3 cameraEffectInvRow0,cameraEffectInvRow1,cameraEffectInvRow2;
varying vec3 viewDirection;
void main(){gl_Position=gl_Vertex;vec3 v=vec3(gl_Vertex.x/projectionScale.x,gl_Vertex.y/projectionScale.y,-1.0);if(cameraEffectActive>0.5){v=vec3(dot(cameraEffectInvRow0,v),dot(cameraEffectInvRow1,v),dot(cameraEffectInvRow2,v));}viewDirection=v;}
"#;
const OCCLUDER_FS: &str = r#"#version 120
uniform vec4 fogColor;
uniform vec2 occluderAngles;
uniform vec2 pitchCS,yawCS;
varying vec3 viewDirection;
void main(){vec3 a=viewDirection;vec3 b=vec3(a.x,a.y*pitchCS.x-a.z*pitchCS.y,a.y*pitchCS.y+a.z*pitchCS.x);vec3 d=normalize(vec3(b.x*yawCS.x-b.z*yawCS.y,b.y,b.x*yawCS.y+b.z*yawCS.x));float angle=degrees(asin(clamp(d.y,-1.0,1.0)));float t=clamp((angle-occluderAngles.x)/(occluderAngles.y-occluderAngles.x),0.0,1.0);gl_FragColor=vec4(fogColor.rgb,t*t*(3.0-2.0*t));}
"#;
pub(crate) fn mode_index(mode: ImprovedFogMode) -> i32 {
    match mode {
        ImprovedFogMode::Off => 0,
        ImprovedFogMode::Sky => 1,
        ImprovedFogMode::SkyClouds => 2,
    }
}
pub(crate) unsafe fn fog_uniforms(
    p: &CoreProgram,
    color: [f32; 4],
    ranges: FogRanges,
    mode: ImprovedFogMode,
    size: [f32; 2],
    visibility: f32,
) {
    unsafe {
        p.i("colorTex", 0);
        p.i("skyTex", 1);
        p.i("cloudTex", 2);
        p.i("cloudDepthTex", 3);
        p.i("mode", mode_index(mode));
        p.v2("viewportSize", size);
        p.v4("fogColor", color);
        p.v4(
            "fogRanges",
            [
                ranges.environmental_start,
                ranges.environmental_end,
                ranges.distance_start,
                ranges.distance_end,
            ],
        );
        p.f("chunkVisible", visibility)
    }
}
pub struct FogGl {
    terrain: CoreProgram,
    sky: CoreProgram,
    occluder: CoreProgram,
    sky_tex: u32,
    size: Cell<(i32, i32)>,
}
impl Drop for FogGl {
    fn drop(&mut self) {
        unsafe { glDeleteTextures(1, &self.sky_tex) }
    }
}
impl FogGl {
    pub unsafe fn new() -> Result<Self, String> {
        unsafe {
            let terrain = CoreProgram::link(TERRAIN_VS, TERRAIN_FS)?;
            let sky = CoreProgram::link(SKY_VS, SKY_FS)?;
            let occluder = CoreProgram::link(OCCLUDER_VS, OCCLUDER_FS)?;
            let mut sky_tex = 0;
            glGenTextures(1, &mut sky_tex);
            Ok(Self {
                terrain,
                sky,
                occluder,
                sky_tex,
                size: Cell::new((0, 0)),
            })
        }
    }
    pub unsafe fn capture_sky(&self, w: i32, h: i32) {
        unsafe {
            (self.terrain.active_texture)(0x84c1);
            glBindTexture(GL_TEXTURE_2D, self.sky_tex);
            if self.size.get() != (w, h) {
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST as i32);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST as i32);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, 0x812f);
                glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, 0x812f);
                glTexImage2D(
                    GL_TEXTURE_2D,
                    0,
                    0x8058,
                    w,
                    h,
                    0,
                    GL_RGBA,
                    GL_UNSIGNED_BYTE,
                    std::ptr::null(),
                );
                self.size.set((w, h));
            }
            glCopyTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, 0, 0, w, h);
            (self.terrain.active_texture)(0x84c0);
        }
    }
    pub fn sky_texture(&self) -> u32 {
        self.sky_tex
    }
    pub unsafe fn terrain_begin(
        &self,
        frame: AtmosphericFrame,
        eye: [f32; 3],
        improved: bool,
        cloud: Option<[u32; 2]>,
    ) {
        unsafe {
            self.terrain.bind();self.terrain.i("sourceLeafSampling",0);
            let mode = if improved && cloud.is_some() {
                ImprovedFogMode::SkyClouds
            } else if improved {
                ImprovedFogMode::Sky
            } else {
                ImprovedFogMode::Off
            };
            let (w, h) = self.size.get();
            fog_uniforms(
                &self.terrain,
                frame.color,
                frame.ranges,
                mode,
                [w.max(1) as f32, h.max(1) as f32],
                1.,
            );
            self.terrain.v3("cameraPosition", eye);
            if improved {
                (self.terrain.active_texture)(0x84c1);
                glBindTexture(GL_TEXTURE_2D, self.sky_tex);
                (self.terrain.active_texture)(0x84c0)
            }
            if let Some([color, depth]) = cloud.filter(|_| improved) {
                (self.terrain.active_texture)(0x84c2);
                glBindTexture(GL_TEXTURE_2D, color);
                (self.terrain.active_texture)(0x84c3);
                glBindTexture(GL_TEXTURE_2D, depth);
                (self.terrain.active_texture)(0x84c0);
            }
            glDisable(GL_FOG);
        }
    }
    pub unsafe fn source_leaf_sampling(&self,pixel_size:Option<[f32;2]>){
        unsafe{self.terrain.i("sourceLeafSampling",i32::from(pixel_size.is_some()));if let Some(size)=pixel_size{self.terrain.v2("sourcePixelSize",size);}}
    }
    pub unsafe fn terrain_end(&self) {
        unsafe { self.terrain.end() }
    }
    pub unsafe fn sky_disc(&self, frame: AtmosphericFrame, sky: [f32; 3]) {
        unsafe {
            glDisable(GL_DEPTH_TEST);
            glDepthMask(0);
            glDisable(GL_BLEND);
            glDisable(GL_TEXTURE_2D);
            glDisable(GL_ALPHA_TEST);
            glDisable(GL_FOG);
            self.sky.bind();
            self.sky.v4("skyTint", [sky[0], sky[1], sky[2], 1.]);
            self.sky.v4("fogColor", frame.color);
            self.sky.f("skyEnd", frame.ranges.sky_end);
            glBegin(GL_TRIANGLE_FAN);
            for v in crate::atmosphere::sky_disc_vertices(16.) {
                glVertex3f(v[0], v[1], v[2])
            }
            glEnd();
            self.sky.end();
            glDepthMask(1);
            glEnable(GL_DEPTH_TEST);
        }
    }
    pub unsafe fn sky_occluder(
        &self,
        frame: AtmosphericFrame,
        projection: [f32; 16],
        pitch: f32,
        yaw: f32,
        camera_effect:[f32;16],
    ) {
        unsafe {
            glDisable(GL_DEPTH_TEST);
            glDepthMask(0);
            glDisable(GL_TEXTURE_2D);
            glDisable(GL_FOG);
            glDisable(GL_ALPHA_TEST);
            glEnable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
            self.occluder.bind();
            self.occluder.v4("fogColor", frame.color);
            self.occluder.v2("occluderAngles", frame.sky_occluder);
            self.occluder
                .v2("projectionScale", [projection[0], projection[5]]);
            let inv=crate::death_camera::inverse_rotation(camera_effect);
            self.occluder.f("cameraEffectActive",if camera_effect==crate::death_camera::IDENTITY{0.}else{1.});
            self.occluder.v3("cameraEffectInvRow0",inv[0]);self.occluder.v3("cameraEffectInvRow1",inv[1]);self.occluder.v3("cameraEffectInvRow2",inv[2]);
            let p = pitch.to_radians();
            let y = yaw.to_radians();
            self.occluder.v2("pitchCS", [p.cos(), p.sin()]);
            self.occluder.v2("yawCS", [y.cos(), y.sin()]);
            glBegin(GL_TRIANGLES);
            for (x, y) in [(-1., -1.), (3., -1.), (-1., 3.)] {
                glVertex3f(x, y, 0.)
            }
            glEnd();
            self.occluder.end();
            glDisable(GL_BLEND);
            glDepthMask(1);
            glEnable(GL_DEPTH_TEST)
        }
    }
}
