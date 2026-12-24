use crate::assets::Reference;
use sha1::{Digest, Sha1};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::{CString, c_void},
    path::Path,
};
use windows_sys::Win32::Graphics::OpenGL::*;

type Result<T> = std::result::Result<T, String>;
pub struct Sources {
    pub lightmap: String,
    pub report: String,
}
fn resolve_inner(
    r: &mut Reference,
    path: &str,
    active: &mut BTreeSet<String>,
    files: &mut BTreeMap<String, String>,
) -> Result<String> {
    if !active.insert(path.into()) {
        return Err(format!("Shader include cycle: {path}"));
    }
    if active.len() > 32 {
        return Err("Shader include depth limit".into());
    }
    let bytes = r.read(path)?;
    let hash = format!("{:x}", Sha1::digest(&bytes));
    files.insert(path.into(), hash);
    let source = String::from_utf8(bytes).map_err(|_| format!("Invalid shader UTF-8: {path}"))?;
    let mut expanded = String::new();
    for line in source.lines() {
        let trimmed = line.trim();
        if let Some(include) = trimmed.strip_prefix("#include ") {
            let id = include
                .strip_prefix('<')
                .and_then(|s| s.strip_suffix('>'))
                .ok_or("Unsupported shader include syntax")?;
            let (ns, name) = id
                .split_once(':')
                .ok_or("Shader include missing namespace")?;
            if !crate::registry::legal_id(id) {
                return Err("Invalid shader include path".into());
            }
            let child = format!("assets/{ns}/shaders/include/{name}");
            expanded.push_str(&resolve_inner(r, &child, active, files)?);
        } else {
            expanded.push_str(line);
            expanded.push('\n');
        }
    }
    active.remove(path);
    Ok(expanded)
}
pub fn sources(r: &mut Reference) -> Result<Sources> {
    let mut files = BTreeMap::new();
    let mut report = String::new();
    let mut lightmap = String::new();
    for name in ["lightmap.fsh", "terrain.vsh", "terrain.fsh"] {
        let path = format!("assets/minecraft/shaders/core/{name}");
        let source = resolve_inner(r, &path, &mut BTreeSet::new(), &mut files)?;
        report.push_str(&format!(
            "shader_root={name} expanded_bytes={}\n",
            source.len()
        ));
        if name == "lightmap.fsh" {
            lightmap = source;
        }
    }
    for (path, hash) in &files {
        report.push_str(&format!("resolved_shader={path} sha1={hash}\n"));
    }
    report.push_str(&format!(
        "shader_dependencies={}\nterrain_runtime_shader=not_integrated\n",
        files.len()
    ));
    Ok(Sources { lightmap, report })
}

#[derive(Clone, Copy)]
pub struct Uniforms {
    pub sky: f32,
    pub block: f32,
    pub night: f32,
    pub darkness: f32,
    pub boss: f32,
    pub brightness: f32,
    pub block_tint: [f32; 3],
    pub sky_color: [f32; 3],
    pub ambient: [f32; 3],
    pub night_color: [f32; 3],
}
impl Uniforms {
    pub(crate) fn packed(self) -> [f32; 24] {
        let mut p = [0.; 24];
        p[..6].copy_from_slice(&[
            self.sky,
            self.block,
            self.night,
            self.darkness,
            self.boss,
            self.brightness,
        ]);
        p[8..11].copy_from_slice(&self.block_tint);
        p[12..15].copy_from_slice(&self.sky_color);
        p[16..19].copy_from_slice(&self.ambient);
        p[20..23].copy_from_slice(&self.night_color);
        p
    }
}
fn brightness(level: f32) -> f32 {
    level / (4. - 3. * level)
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn sample(u: Uniforms, block: u8, sky: u8) -> [f32; 3] {
    let b = block as f32 / 15.;
    let s = sky as f32 / 15.;
    let mut rgb = [0.; 3];
    let tint_mix = 0.9 * (2. * b - 1.).powi(2);
    for i in 0..3 {
        let ambient = u.ambient[i].max(u.night_color[i] * u.night);
        let block_color = mix(u.block_tint[i], 1., tint_mix);
        let raw = ambient
            + u.sky_color[i] * brightness(s) * u.sky
            + block_color * brightness(b) * u.block;
        rgb[i] = (mix(raw, raw * [0.7, 0.6, 0.6][i], u.boss) - u.darkness).clamp(0., 1.);
    }
    let peak = rgb.iter().copied().fold(0., f32::max);
    if peak > 0. {
        let gain = (1. - (1. - peak).powi(4)) / peak;
        for v in &mut rgb {
            *v = mix(*v, *v * gain, u.brightness);
        }
    }
    rgb
}
const GL_VERTEX_SHADER: u32 = 0x8B31;
const GL_FRAGMENT_SHADER: u32 = 0x8B30;
const GL_COMPILE_STATUS: u32 = 0x8B81;
const GL_LINK_STATUS: u32 = 0x8B82;
const GL_UNIFORM_BUFFER: u32 = 0x8A11;
const GL_STATIC_DRAW: u32 = 0x88E4;
macro_rules! load {
    ($name:literal,$ty:ty) => {{
        let name = CString::new($name).unwrap();
        let raw = unsafe { wglGetProcAddress(name.as_ptr().cast()) };
        if raw.is_none()
            || raw.map(|f| f as usize).unwrap_or(0) <= 3
            || raw.map(|f| f as usize).unwrap_or(0) == usize::MAX
        {
            return Err(format!("Missing GPU function {}", $name));
        }
        unsafe { std::mem::transmute::<_, $ty>(raw) }
    }};
}
const TEST_VERTEX: &str = "#version 330\n#extension GL_ARB_separate_shader_objects : require\nlayout(location=0) out vec2 texCoord;\nvoid main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);texCoord=p;gl_Position=vec4(p*2.0-1.0,0.0,1.0);}";
fn cases() -> [Uniforms; 3] {
    let base = Uniforms {
        sky: 0.7,
        block: 0.8,
        night: 0.,
        darkness: 0.,
        boss: 0.,
        brightness: 0.,
        block_tint: [1., 0.64, 0.4],
        sky_color: [0.8, 0.9, 1.],
        ambient: [0.03, 0.04, 0.05],
        night_color: [0.2, 0.8, 0.4],
    };
    [
        base,
        Uniforms {
            brightness: 0.65,
            boss: 0.3,
            darkness: 0.02,
            ..base
        },
        Uniforms {
            sky: 0.15,
            block: 0.6,
            night: 0.8,
            brightness: 0.25,
            ..base
        },
    ]
}

pub unsafe fn gpu_proof(source: &str, dir: &Path) -> Result<String> {
    let (report, _) = unsafe {
        gpu_cases(
            source,
            dir,
            &cases(),
            "source-lightmap",
            "explicit_synthetic_not_vanilla_world_parameters",
        )?
    };
    Ok(report)
}
pub unsafe fn gpu_cases(
    source: &str,
    dir: &Path,
    inputs: &[Uniforms],
    prefix: &str,
    label: &str,
) -> Result<(String, Vec<[[u8; 3]; 256]>)> {
    let create = load!("glCreateShader", unsafe extern "system" fn(u32) -> u32);
    let shader_source = load!(
        "glShaderSource",
        unsafe extern "system" fn(u32, i32, *const *const i8, *const i32)
    );
    let compile = load!("glCompileShader", unsafe extern "system" fn(u32));
    let shader_iv = load!(
        "glGetShaderiv",
        unsafe extern "system" fn(u32, u32, *mut i32)
    );
    let shader_log = load!(
        "glGetShaderInfoLog",
        unsafe extern "system" fn(u32, i32, *mut i32, *mut i8)
    );
    let delete_shader = load!("glDeleteShader", unsafe extern "system" fn(u32));
    let create_program = load!("glCreateProgram", unsafe extern "system" fn() -> u32);
    let attach = load!("glAttachShader", unsafe extern "system" fn(u32, u32));
    let link = load!("glLinkProgram", unsafe extern "system" fn(u32));
    let program_iv = load!(
        "glGetProgramiv",
        unsafe extern "system" fn(u32, u32, *mut i32)
    );
    let program_log = load!(
        "glGetProgramInfoLog",
        unsafe extern "system" fn(u32, i32, *mut i32, *mut i8)
    );
    let use_program = load!("glUseProgram", unsafe extern "system" fn(u32));
    let delete_program = load!("glDeleteProgram", unsafe extern "system" fn(u32));
    let get_block = load!(
        "glGetUniformBlockIndex",
        unsafe extern "system" fn(u32, *const i8) -> u32
    );
    let block_binding = load!(
        "glUniformBlockBinding",
        unsafe extern "system" fn(u32, u32, u32)
    );
    let gen_buffers = load!("glGenBuffers", unsafe extern "system" fn(i32, *mut u32));
    let bind_buffer = load!("glBindBuffer", unsafe extern "system" fn(u32, u32));
    let buffer_data = load!(
        "glBufferData",
        unsafe extern "system" fn(u32, isize, *const c_void, u32)
    );
    let bind_base = load!("glBindBufferBase", unsafe extern "system" fn(u32, u32, u32));
    let delete_buffers = load!(
        "glDeleteBuffers",
        unsafe extern "system" fn(i32, *const u32)
    );
    unsafe {
        let shader = |kind, src: &str| -> Result<u32> {
            let id = create(kind);
            let c = CString::new(src).map_err(|_| "NUL in shader")?;
            let ptr = c.as_ptr();
            shader_source(id, 1, &ptr, std::ptr::null());
            compile(id);
            let mut ok = 0;
            shader_iv(id, GL_COMPILE_STATUS, &mut ok);
            if ok == 0 {
                let mut log = vec![0u8; 8192];
                let mut size = 0;
                shader_log(id, 8192, &mut size, log.as_mut_ptr().cast());
                delete_shader(id);
                return Err(format!(
                    "Source shader compile failed: {}",
                    String::from_utf8_lossy(&log[..size.max(0) as usize])
                ));
            }
            Ok(id)
        };
        let vs = shader(GL_VERTEX_SHADER, TEST_VERTEX)?;
        let fs = shader(GL_FRAGMENT_SHADER, source)?;
        let program = create_program();
        attach(program, vs);
        attach(program, fs);
        link(program);
        delete_shader(vs);
        delete_shader(fs);
        let mut ok = 0;
        program_iv(program, GL_LINK_STATUS, &mut ok);
        if ok == 0 {
            let mut log = vec![0u8; 8192];
            let mut size = 0;
            program_log(program, 8192, &mut size, log.as_mut_ptr().cast());
            delete_program(program);
            return Err(format!(
                "Source program link failed: {}",
                String::from_utf8_lossy(&log[..size.max(0) as usize])
            ));
        }
        let name = CString::new("LightmapInfo").unwrap();
        let idx = get_block(program, name.as_ptr());
        if idx == u32::MAX {
            return Err("Source LightmapInfo uniform missing".into());
        }
        block_binding(program, idx, 0);
        let mut buffer = 0;
        gen_buffers(1, &mut buffer);
        bind_buffer(GL_UNIFORM_BUFFER, buffer);
        bind_base(GL_UNIFORM_BUFFER, 0, buffer);
        use_program(program);
        glDisable(GL_DEPTH_TEST);
        glDisable(GL_BLEND);
        glDisable(GL_ALPHA_TEST);
        glDisable(GL_FOG);
        glDisable(GL_TEXTURE_2D);
        glDisable(GL_DITHER);
        let mut report = String::new();
        let mut tables = Vec::new();
        for (i, &u) in inputs.iter().enumerate() {
            let mut table = [[0u8; 3]; 256];
            let packed = u.packed();
            buffer_data(
                GL_UNIFORM_BUFFER,
                96,
                packed.as_ptr().cast(),
                GL_STATIC_DRAW,
            );
            glViewport(0, 0, 256, 256);
            glDrawArrays(GL_TRIANGLES, 0, 3);
            glFinish();
            let mut rgba = vec![0u8; 256 * 256 * 4];
            glReadPixels(
                0,
                0,
                256,
                256,
                GL_RGBA,
                GL_UNSIGNED_BYTE,
                rgba.as_mut_ptr().cast(),
            );
            let mut max_error = 0i32;
            for y in 0..16 {
                for x in 0..16 {
                    let pos = ((y * 16 + 8) * 256 + x * 16 + 8) * 4;
                    let expected = sample(u, x as u8, y as u8);
                    table[y * 16 + x].copy_from_slice(&rgba[pos..pos + 3]);
                    for c in 0..3 {
                        max_error = max_error.max(
                            (rgba[pos + c] as i32 - (expected[c] * 255.).round() as i32).abs(),
                        );
                    }
                }
            }
            if max_error > 1 {
                return Err(format!(
                    "GPU source lightmap comparison failed case {i}, max channel error {max_error}"
                ));
            }
            crate::render::Renderer::capture(&dir.join(format!("{prefix}-case-{i}.bmp")), 256, 256)
                .map_err(|e| e.to_string())?;
            tables.push(table);
            report.push_str(&format!("case={i} 256_texels=PASS max_channel_error_u8={max_error} fixture_uniforms={packed:?}\n"));
        }
        use_program(0);
        bind_base(GL_UNIFORM_BUFFER, 0, 0);
        bind_buffer(GL_UNIFORM_BUFFER, 0);
        delete_buffers(1, &buffer);
        delete_program(program);
        glEnable(GL_DITHER);
        glEnable(GL_DEPTH_TEST);
        Ok((
            format!(
                "official_fragment_shader_compiled_unchanged=PASS\nfixture_vertex_shader=local_fullscreen_triangle\nfixture_uniforms={label}\n{report}"
            ),
            tables,
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_lightmap_equation_bounds() {
        let u = cases()[0];
        for s in 0..16 {
            for b in 0..16 {
                assert!(
                    sample(u, b, s)
                        .iter()
                        .all(|v| v.is_finite() && *v >= 0. && *v <= 1.)
                );
            }
        }
        assert_eq!(brightness(0.), 0.);
        assert_eq!(brightness(1.), 1.);
        assert_eq!(sample(u, 0, 0), u.ambient);
        assert!(sample(u, 15, 15)[0] > sample(u, 0, 0)[0]);
    }
}
