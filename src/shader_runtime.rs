//! Restricted first real shaderpack post-processing stage. Original GLSL 120 profile, source-selected sampler.
use std::{
    ffi::{CString, c_void},
    path::Path,
};
use windows_sys::Win32::Graphics::OpenGL::*;
type Result<T> = std::result::Result<T, String>;
const GL_VERTEX_SHADER: u32 = 0x8b31;
const GL_FRAGMENT_SHADER: u32 = 0x8b30;
const GL_COMPILE_STATUS: u32 = 0x8b81;
const GL_LINK_STATUS: u32 = 0x8b82;
const GL_ACTIVE_UNIFORMS: u32 = 0x8b86;
const GL_SAMPLER_2D: u32 = 0x8b5e;
const GL_RGBA8: u32 = 0x8058;
const GL_CLAMP_TO_EDGE: u32 = 0x812f;
macro_rules! glfn {
    ($name:literal,$ty:ty) => {{
        let n = CString::new($name).unwrap();
        let f = unsafe { wglGetProcAddress(n.as_ptr().cast()) };
        if f.is_none()
            || f.map(|x| x as usize).unwrap_or(0) <= 3
            || f.map(|x| x as usize).unwrap_or(0) == usize::MAX
        {
            return Err(format!("Missing OpenGL {}", $name));
        }
        unsafe { std::mem::transmute::<_, $ty>(f) }
    }};
}
struct Program {
    id: u32,
    sampler: i32,
    use_program: unsafe extern "system" fn(u32),
    delete_program: unsafe extern "system" fn(u32),
    uniform: unsafe extern "system" fn(i32, i32),
    active_tex: unsafe extern "system" fn(u32),
}
impl Drop for Program {
    fn drop(&mut self) {
        unsafe { (self.delete_program)(self.id) }
    }
}
unsafe fn compile_program(vs: &str, fs: &str) -> Result<Program> {
    let create = glfn!("glCreateShader", unsafe extern "system" fn(u32) -> u32);
    let source = glfn!(
        "glShaderSource",
        unsafe extern "system" fn(u32, i32, *const *const i8, *const i32)
    );
    let compile = glfn!("glCompileShader", unsafe extern "system" fn(u32));
    let shader_iv = glfn!(
        "glGetShaderiv",
        unsafe extern "system" fn(u32, u32, *mut i32)
    );
    let shader_log = glfn!(
        "glGetShaderInfoLog",
        unsafe extern "system" fn(u32, i32, *mut i32, *mut i8)
    );
    let delete_shader = glfn!("glDeleteShader", unsafe extern "system" fn(u32));
    let create_program = glfn!("glCreateProgram", unsafe extern "system" fn() -> u32);
    let attach = glfn!("glAttachShader", unsafe extern "system" fn(u32, u32));
    let link = glfn!("glLinkProgram", unsafe extern "system" fn(u32));
    let program_iv = glfn!(
        "glGetProgramiv",
        unsafe extern "system" fn(u32, u32, *mut i32)
    );
    let program_log = glfn!(
        "glGetProgramInfoLog",
        unsafe extern "system" fn(u32, i32, *mut i32, *mut i8)
    );
    let use_program = glfn!("glUseProgram", unsafe extern "system" fn(u32));
    let delete_program = glfn!("glDeleteProgram", unsafe extern "system" fn(u32));
    let active = glfn!(
        "glGetActiveUniform",
        unsafe extern "system" fn(u32, u32, i32, *mut i32, *mut i32, *mut u32, *mut i8)
    );
    let loc = glfn!(
        "glGetUniformLocation",
        unsafe extern "system" fn(u32, *const i8) -> i32
    );
    let uniform = glfn!("glUniform1i", unsafe extern "system" fn(i32, i32));
    let active_tex = glfn!("glActiveTexture", unsafe extern "system" fn(u32));
    unsafe {
        let build = |kind, text: &str| -> Result<u32> {
            let id = create(kind);
            let s = CString::new(text).map_err(|_| "NUL shader source")?;
            let p = s.as_ptr();
            source(id, 1, &p, std::ptr::null());
            compile(id);
            let mut ok = 0;
            shader_iv(id, GL_COMPILE_STATUS, &mut ok);
            if ok == 0 {
                let mut log = vec![0; 16384];
                let mut len = 0;
                shader_log(id, log.len() as i32, &mut len, log.as_mut_ptr().cast());
                delete_shader(id);
                return Err(format!(
                    "Shaderpack GLSL compile error {}",
                    String::from_utf8_lossy(&log[..len.max(0) as usize])
                ));
            }
            Ok(id)
        };
        let v = build(GL_VERTEX_SHADER, vs)?;
        let f = build(GL_FRAGMENT_SHADER, fs)?;
        let program = create_program();
        attach(program, v);
        attach(program, f);
        link(program);
        delete_shader(v);
        delete_shader(f);
        let mut ok = 0;
        program_iv(program, GL_LINK_STATUS, &mut ok);
        if ok == 0 {
            let mut log = vec![0; 16384];
            let mut len = 0;
            program_log(program, log.len() as i32, &mut len, log.as_mut_ptr().cast());
            delete_program(program);
            return Err(format!(
                "Shaderpack GLSL link error {}",
                String::from_utf8_lossy(&log[..len.max(0) as usize])
            ));
        }
        let mut count = 0;
        program_iv(program, GL_ACTIVE_UNIFORMS, &mut count);
        let mut sampler = None;
        for i in 0..count {
            let mut name = vec![0u8; 512];
            let (mut n, mut size, mut kind) = (0, 0, 0);
            active(
                program,
                i as u32,
                512,
                &mut n,
                &mut size,
                &mut kind,
                name.as_mut_ptr().cast(),
            );
            let name = String::from_utf8_lossy(&name[..n as usize]);
            if name == "colortex3" && kind == GL_SAMPLER_2D && size == 1 {
                sampler = Some(loc(program, CString::new(name.as_ref()).unwrap().as_ptr()));
            } else {
                // Compatibility profile may expose automatically supplied built-in transforms (not user uniform).
                if !name.starts_with("gl_") {
                    delete_program(program);
                    return Err(format!(
                        "Unsupported active final shader uniform {name} type={kind:x} size={size}"
                    ));
                }
            }
        }
        let sampler = match sampler {
            Some(v) if v >= 0 => v,
            _ => {
                delete_program(program);
                return Err("Final stage does not use expected colortex3 sampler".into());
            }
        };
        Ok(Program {
            id: program,
            sampler,
            use_program,
            delete_program,
            uniform,
            active_tex,
        })
    }
}
impl Program {
    unsafe fn draw(&self, width: i32, height: i32, input: u32) -> Result<()> {
        unsafe {
            (self.use_program)(self.id);
            (self.active_tex)(0x84c0);
            glBindTexture(GL_TEXTURE_2D, input);
            (self.uniform)(self.sampler, 0);
            glViewport(0, 0, width, height);
            glDisable(GL_DEPTH_TEST);
            glDisable(GL_FOG);
            glDisable(GL_ALPHA_TEST);
            glDisable(GL_BLEND);
            glDisable(GL_DITHER);
            glMatrixMode(GL_PROJECTION);
            glLoadIdentity();
            glMatrixMode(GL_MODELVIEW);
            glLoadIdentity();
            glColor4f(1., 1., 1., 1.);
            glBegin(GL_QUADS);
            for (x, y, u, v) in [
                (-1., -1., 0., 0.),
                (1., -1., 1., 0.),
                (1., 1., 1., 1.),
                (-1., 1., 0., 1.),
            ] {
                glTexCoord2f(u, v);
                glVertex3f(x, y, 0.);
            }
            glEnd();
            (self.use_program)(0);
            glEnable(GL_DITHER);
            glEnable(GL_DEPTH_TEST);
            Ok(())
        }
    }
}
fn tone(x: f32) -> f32 {
    let (a, b, c, d, e, f) = (0.28f32, 0.29, 0.08, 0.2, 0.025, 0.35);
    (((x * (a * x + c * b) + d * e) / (x * (a * x + b) + d * f)) - e / f) * 2.2
}
unsafe fn read_rgb(w: i32, h: i32) -> Vec<u8> {
    let mut v = vec![0u8; (w * h * 4) as usize];
    unsafe {
        glReadPixels(
            0,
            0,
            w,
            h,
            GL_RGBA,
            GL_UNSIGNED_BYTE,
            v.as_mut_ptr().cast::<c_void>(),
        );
    }
    v
}
pub unsafe fn proof(path: &Path, dir: &Path, width: i32, height: i32) -> Result<String> {
    let (v, f) = crate::shaderpack::final_sources(path, "", None)?;
    let (v2, f2) = crate::shaderpack::final_sources(path, "", Some("Tonemap"))?;
    unsafe {
        let before = read_rgb(width, height);
        let mut tex = 0;
        glGenTextures(1, &mut tex);
        glBindTexture(GL_TEXTURE_2D, tex);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST as i32);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST as i32);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE as i32);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE as i32);
        glCopyTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, 0, 0, width, height, 0);
        let identity_program = compile_program(&v, &f)?;
        identity_program.draw(width, height, tex)?;
        let identity = read_rgb(width, height);
        let mut err0 = 0i32;
        for (a, b) in before.chunks_exact(4).zip(identity.chunks_exact(4)) {
            for i in 0..3 {
                err0 = err0.max((a[i] as i32 - b[i] as i32).abs());
            }
        }
        if err0 > 1 {
            glDeleteTextures(1, &tex);
            return Err(format!(
                "Source default final stage not identity, max byte error {err0}"
            ));
        }
        crate::render::Renderer::capture(
            &dir.join("native-shader-final-default.bmp"),
            width,
            height,
        )
        .map_err(|e| e.to_string())?;
        let tone_program = compile_program(&v2, &f2)?;
        tone_program.draw(width, height, tex)?;
        let after = read_rgb(width, height);
        let mut err = 0i32;
        let mut changed = 0usize;
        for (a, b) in before.chunks_exact(4).zip(after.chunks_exact(4)) {
            if a[..3] != b[..3] {
                changed += 1;
            }
            for i in 0..3 {
                let expected = (tone(a[i] as f32 / 255.).clamp(0., 1.) * 255.).round() as i32;
                err = err.max((expected - b[i] as i32).abs());
            }
        }
        glDeleteTextures(1, &tex);
        if err > 1 || changed == 0 {
            return Err(format!(
                "Source Tonemap proof failed, max byte error={err} changed={changed}"
            ));
        }
        crate::render::Renderer::capture(
            &dir.join("native-shader-final-tonemap.bmp"),
            width,
            height,
        )
        .map_err(|e| e.to_string())?;
        Ok(format!(
            "actual_local_pack_final_vertex_fragment_compiled=PASS\nactual_active_uniform=colortex3 sampler2D\nnative_scene_framebuffer_as_explicit_fixture_input=PASS\nsource_default_final_identity_max_u8={err0}\nsource_Tonemap_option_only_enabled_in_memory=true\nsource_Tonemap_max_cpu_gpu_u8_error={err}\nchanged_scene_pixels={changed}\nfull_shaderpack_rendering=false\nprior_gbuffer_shadow_composite_stages=not_integrated\n"
        ))
    }
}
