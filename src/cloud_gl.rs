// Core vanilla 26.4.1 clouds, not a third-party shaderpack.
// Own GLSL re-expression of source CPU face positions, vertex distance and color math.
use std::ffi::CString;
use windows_sys::Win32::Graphics::OpenGL::*;
macro_rules! gl {
    ($n:literal,$t:ty) => {{
        let n = CString::new($n).unwrap();
        let p = unsafe { wglGetProcAddress(n.as_ptr().cast()) };
        if p.is_none()
            || p.map(|v| v as usize).unwrap_or(0) <= 3
            || p.map(|v| v as usize).unwrap_or(0) == usize::MAX
        {
            return Err(format!("Core cloud OpenGL unavailable: {}", $n));
        }
        unsafe { std::mem::transmute::<_, $t>(p) }
    }};
}
const VS: &str = r#"#version 120
uniform vec3 cellOffset;
uniform vec4 cloudTint;
varying float eyeDistance;
varying vec4 tint;
void main(){vec3 p=gl_Vertex.xyz+cellOffset;gl_Position=gl_ModelViewProjectionMatrix*vec4(p,1.0);eyeDistance=length(p);tint=vec4(cloudTint.rgb*gl_Color.r,cloudTint.a);}
"#;
const FS: &str = r#"#version 120
uniform float cloudFogEnd;
varying float eyeDistance;
varying vec4 tint;
void main(){float falloff=clamp(eyeDistance/cloudFogEnd,0.0,1.0);gl_FragColor=vec4(tint.rgb,tint.a*(1.0-falloff));}
"#;
pub struct CloudGl {
    id: u32,
    offset: i32,
    tint: i32,
    fog: i32,
    use_program: unsafe extern "system" fn(u32),
    delete: unsafe extern "system" fn(u32),
    u3: unsafe extern "system" fn(i32, f32, f32, f32),
    u4: unsafe extern "system" fn(i32, f32, f32, f32, f32),
    u1: unsafe extern "system" fn(i32, f32),
    blend: unsafe extern "system" fn(u32, u32, u32, u32),
}
impl Drop for CloudGl {
    fn drop(&mut self) {
        unsafe { (self.delete)(self.id) }
    }
}
impl CloudGl {
    pub unsafe fn new() -> Result<Self, String> {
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
        let u3 = gl!("glUniform3f", unsafe extern "system" fn(i32, f32, f32, f32));
        let u4 = gl!(
            "glUniform4f",
            unsafe extern "system" fn(i32, f32, f32, f32, f32)
        );
        let u1 = gl!("glUniform1f", unsafe extern "system" fn(i32, f32));
        let blend = gl!(
            "glBlendFuncSeparate",
            unsafe extern "system" fn(u32, u32, u32, u32)
        );
        unsafe {
            let build = |kind, src: &str| -> Result<u32, String> {
                let s = create(kind);
                let c = CString::new(src).unwrap();
                let p = c.as_ptr();
                source(s, 1, &p, std::ptr::null());
                compile(s);
                let mut ok = 0;
                shader_iv(s, 0x8b81, &mut ok);
                if ok == 0 {
                    let mut log = [0u8; 2048];
                    let mut n = 0;
                    shader_log(s, 2048, &mut n, log.as_mut_ptr().cast());
                    delete_shader(s);
                    return Err(format!(
                        "Vanilla cloud core shader: {}",
                        String::from_utf8_lossy(&log[..n.max(0) as usize])
                    ));
                }
                Ok(s)
            };
            let v = build(0x8b31, VS)?;
            let f = match build(0x8b30, FS) {
                Ok(x) => x,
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
                let mut log = [0u8; 2048];
                let mut n = 0;
                program_log(id, 2048, &mut n, log.as_mut_ptr().cast());
                delete(id);
                return Err(format!(
                    "Vanilla cloud core link: {}",
                    String::from_utf8_lossy(&log[..n.max(0) as usize])
                ));
            }
            let uniform = |s: &str| loc(id, CString::new(s).unwrap().as_ptr());
            let (offset, tint, fog) = (
                uniform("cellOffset"),
                uniform("cloudTint"),
                uniform("cloudFogEnd"),
            );
            if [offset, tint, fog].iter().any(|&x| x < 0) {
                delete(id);
                return Err("Missing original cloud core uniform".into());
            }
            Ok(Self {
                id,
                offset,
                tint,
                fog,
                use_program,
                delete,
                u3,
                u4,
                u1,
                blend,
            })
        }
    }
    pub unsafe fn render(&self, frame: &crate::cloud::CloudRuntime, pitch: f32, yaw: f32) {
        let Some(p) = frame.position else { return };
        if frame.vertices.is_empty() || frame.color[3] <= 0. || frame.fog_end <= 0. {
            return;
        }
        unsafe {
            glPushMatrix();
            glLoadIdentity();
            glRotatef(-pitch, 1., 0., 0.);
            glRotatef(yaw, 0., 1., 0.);
            glEnable(GL_DEPTH_TEST);
            glDepthFunc(GL_LEQUAL);
            glDepthMask(1);
            glDisable(GL_TEXTURE_2D);
            glDisable(GL_ALPHA_TEST);
            glDisable(GL_FOG);
            glEnable(GL_BLEND);
            (self.blend)(
                GL_SRC_ALPHA,
                GL_ONE_MINUS_SRC_ALPHA,
                GL_ONE,
                GL_ONE_MINUS_SRC_ALPHA,
            );
            if frame.fancy {
                glEnable(GL_CULL_FACE);
                glCullFace(GL_BACK);
                glFrontFace(GL_CCW)
            } else {
                glDisable(GL_CULL_FACE)
            }
            (self.use_program)(self.id);
            (self.u3)(self.offset, p.offset[0], p.offset[1], p.offset[2]);
            (self.u4)(
                self.tint,
                frame.color[0],
                frame.color[1],
                frame.color[2],
                frame.color[3],
            );
            (self.u1)(self.fog, frame.fog_end);
            glEnableClientState(GL_VERTEX_ARRAY);
            glEnableClientState(GL_COLOR_ARRAY);
            let first = frame.vertices.as_ptr();
            let stride = std::mem::size_of::<crate::cloud::CloudVertex>() as i32;
            glVertexPointer(3, GL_FLOAT, stride, (&(*first).position).as_ptr().cast());
            glColorPointer(4, GL_FLOAT, stride, (&(*first).shade).as_ptr().cast());
            glDrawArrays(GL_TRIANGLES, 0, frame.vertices.len() as i32);
            glDisableClientState(GL_COLOR_ARRAY);
            glDisableClientState(GL_VERTEX_ARRAY);
            (self.use_program)(0);
            glDisable(GL_CULL_FACE);
            glDisable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
            glPopMatrix();
        }
    }
}
