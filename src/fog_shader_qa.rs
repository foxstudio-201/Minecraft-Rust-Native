//! QA only: compile the original terrain final-color function from the verified
//! local 26.4.1 JAR and compare actual GPU output with the independent native
//! shader for all three settings branches. This is not a live OIT claim.
use crate::atmosphere::{FogRanges, ImprovedFogMode, native_terrain_fog_color};
use crate::fog_gl::{CoreProgram, TERRAIN_FS, fog_uniforms};
use windows_sys::Win32::Graphics::OpenGL::*;
const ORIGINAL_VS: &str = "#version 330 compatibility\nvoid main(){gl_Position=gl_Vertex;}";
const NATIVE_QA_VS: &str = r#"#version 120
uniform vec2 qaDistances;
varying float sphericalDistance,cylindricalDistance;
varying vec4 vertexTint;
varying vec2 uv;
void main(){gl_Position=gl_Vertex;sphericalDistance=qaDistances.x;cylindricalDistance=qaDistances.y;vertexTint=vec4(1.0);uv=vec2(0.5);}
"#;
fn original_fragment(
    reference: &mut crate::assets::Reference,
    mode: ImprovedFogMode,
) -> Result<String, String> {
    let source = String::from_utf8(reference.read("assets/minecraft/shaders/core/terrain.fsh")?)
        .map_err(|e| e.to_string())?;
    let fog = String::from_utf8(reference.read("assets/minecraft/shaders/include/fog.glsl")?)
        .map_err(|e| e.to_string())?;
    let linear_from = fog
        .find("float linear_fog_value(")
        .ok_or("Original fog linear function absent")?;
    let linear_to = fog
        .find("float total_fog_value(")
        .ok_or("Original fog total function absent")?;
    let sample_from = source
        .find("#ifdef IMPROVED_FOG\nvec3 sampleBackgroundColor")
        .ok_or("Original sky sampler branch absent")?;
    let final_from = source
        .find("#ifndef OIT_ALPHA_ONLY\nvec4 calculateFinalColor")
        .ok_or("Original terrain fog function absent")?;
    let final_body = final_from + "#ifndef OIT_ALPHA_ONLY\n".len();
    let final_end = source[final_body..]
        .find("\n#endif\n\nvoid main()")
        .map(|p| p + final_body)
        .ok_or("Original terrain fog function end absent")?;
    let mut s = String::from("#version 330 compatibility\n");
    if mode != ImprovedFogMode::Off {
        s.push_str("#define IMPROVED_FOG\n");
    }
    if mode == ImprovedFogMode::SkyClouds {
        s.push_str("#define CLOUDS_IN_FOG\n");
    }
    s.push_str("uniform sampler2D SkySampler,CloudsSampler,CloudsDepthSampler;\nuniform vec4 FogColor,inputColor;\nuniform float FogEnvironmentalStart,FogEnvironmentalEnd,FogRenderDistanceStart,FogRenderDistanceEnd,sphericalVertexDistance,cylindricalVertexDistance,chunkVisibility;\nout vec4 fragColor;\n");
    s.push_str(&fog[linear_from..linear_to]);
    let c = source
        .find("const float ENVIRONMENTAL_BACKGROUND_BLEND_START")
        .ok_or("Original background fade constant absent")?;
    let e = source[c..]
        .find(';')
        .ok_or("Original background fade constant end absent")?
        + c
        + 1;
    s.push_str(&source[c..e]);
    s.push('\n');
    s.push_str(&source[sample_from..final_from]);
    s.push_str(&source[final_body..final_end]);
    s.push_str("\nvoid main(){fragColor=calculateFinalColor(inputColor);}\n");
    Ok(s)
}
unsafe fn pixel_texture(value: [u8; 4]) -> u32 {
    unsafe {
        let mut t = 0;
        glGenTextures(1, &mut t);
        glBindTexture(GL_TEXTURE_2D, t);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST as i32);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST as i32);
        glTexImage2D(
            GL_TEXTURE_2D,
            0,
            0x8058,
            1,
            1,
            0,
            GL_RGBA,
            GL_UNSIGNED_BYTE,
            value.as_ptr().cast(),
        );
        t
    }
}
unsafe fn render(p: &CoreProgram, device_depth: f32) -> [u8; 3] {
    unsafe {
        glViewport(0, 0, 1, 1);
        glDisable(GL_DEPTH_TEST);
        glDisable(GL_BLEND);
        glDisable(GL_ALPHA_TEST);
        glDisable(GL_CULL_FACE);
        glDisable(GL_FOG);
        glDisable(GL_DITHER);
        glClearColor(0., 0., 0., 0.);
        glClear(GL_COLOR_BUFFER_BIT);
        let z = device_depth * 2. - 1.;
        glBegin(GL_TRIANGLES);
        for (x, y) in [(-1., -1.), (3., -1.), (-1., 3.)] {
            glVertex3f(x, y, z)
        }
        glEnd();
        glFinish();
        let mut c = [0u8; 4];
        glReadPixels(0, 0, 1, 1, GL_RGBA, GL_UNSIGNED_BYTE, c.as_mut_ptr().cast());
        p.end();
        [c[0], c[1], c[2]]
    }
}
pub unsafe fn verify(
    reference: &mut crate::assets::Reference,
    dir: &std::path::Path,
) -> Result<String, String> {
    unsafe {
        let native = CoreProgram::link(NATIVE_QA_VS, TERRAIN_FS)?;
        let originals = [
            ImprovedFogMode::Off,
            ImprovedFogMode::Sky,
            ImprovedFogMode::SkyClouds,
        ]
        .map(|m| original_fragment(reference, m).and_then(|f| CoreProgram::link(ORIGINAL_VS, &f)))
        .into_iter()
        .collect::<Result<Vec<_>, String>>()?;
        let a = [102u8, 150, 200, 180];
        let background = [80u8, 165, 230, 255];
        let cloud = [90u8, 100, 115, 128];
        let source_depth = 96u8;
        let native_depth = 255 - source_depth;
        let tex = [
            pixel_texture(a),
            pixel_texture(background),
            pixel_texture(cloud),
            pixel_texture([source_depth, 0, 0, 255]),
            pixel_texture([native_depth, 0, 0, 255]),
        ];
        let f = [0.65, 0.75, 0.9, 1.];
        let c = a.map(|v| v as f32 / 255.);
        let sky = background[..3]
            .iter()
            .map(|&v| v as f32 / 255.)
            .collect::<Vec<_>>();
        let sky: [f32; 3] = sky.try_into().unwrap();
        let cp = cloud.map(|v| v as f32 / 255.);
        let ranges = FogRanges {
            environmental_start: -64.,
            environmental_end: 256.,
            distance_start: 43.2,
            distance_end: 48.,
            sky_end: 48.,
            cloud_end: 2048.,
        };
        let mut n = 0;
        let mut max = 0u8;
        let mut cpu_max = 0u8;
        for (i, mode) in [
            ImprovedFogMode::Off,
            ImprovedFogMode::Sky,
            ImprovedFogMode::SkyClouds,
        ]
        .into_iter()
        .enumerate()
        {
            let o = &originals[i];
            for distances in [
                [0., 1.],
                [25., 30.],
                [47., 45.],
                [48., 48.],
                [200., 42.],
                [230., 43.],
                [280., 48.],
            ] {
                for vis in [0., 0.37, 1.] {
                    for source_fragment_depth in [0.2, 0.7] {
                        o.bind();
                        for (unit, t) in [(1, tex[1]), (2, tex[2]), (3, tex[3])] {
                            (o.active_texture)(0x84c0 + unit);
                            glBindTexture(GL_TEXTURE_2D, t)
                        }
                        o.i("SkySampler", 1);
                        o.i("CloudsSampler", 2);
                        o.i("CloudsDepthSampler", 3);
                        o.v4("FogColor", f);
                        o.v4("inputColor", c);
                        o.f("FogEnvironmentalStart", ranges.environmental_start);
                        o.f("FogEnvironmentalEnd", ranges.environmental_end);
                        o.f("FogRenderDistanceStart", ranges.distance_start);
                        o.f("FogRenderDistanceEnd", ranges.distance_end);
                        o.f("sphericalVertexDistance", distances[0]);
                        o.f("cylindricalVertexDistance", distances[1]);
                        o.f("chunkVisibility", vis);
                        let expected = render(o, source_fragment_depth);
                        native.bind();
                        for (unit, t) in [(0, tex[0]), (1, tex[1]), (2, tex[2]), (3, tex[4])] {
                            (native.active_texture)(0x84c0 + unit);
                            glBindTexture(GL_TEXTURE_2D, t)
                        }
                        fog_uniforms(&native, f, ranges, mode, [1., 1.], vis);
                        native.v2("qaDistances", distances);
                        let actual = render(&native, 1. - source_fragment_depth);
                        let cpuc = native_terrain_fog_color(
                            c,
                            f,
                            distances,
                            ranges,
                            vis,
                            mode,
                            sky,
                            cp,
                            1. - source_fragment_depth,
                            native_depth as f32 / 255.,
                        );
                        let cpu = std::array::from_fn::<_, 3, _>(|i| {
                            (cpuc[i] * 255.).round().clamp(0., 255.) as u8
                        });
                        for i in 0..3 {
                            max = max.max(actual[i].abs_diff(expected[i]));
                            cpu_max = cpu_max.max(cpu[i].abs_diff(expected[i]));
                            if actual[i].abs_diff(expected[i]) > 1
                                || cpu[i].abs_diff(expected[i]) > 1
                            {
                                return Err(format!(
                                    "Source terrain fog RGB mismatch mode {mode:?} distance {distances:?} visible {vis} reverseDepth {source_fragment_depth} expected {expected:?}, native {actual:?}, CPU {cpu:?}"
                                ));
                            }
                        }
                        n += 1;
                    }
                }
            }
        }
        glDeleteTextures(tex.len() as i32, tex.as_ptr());
        glEnable(GL_DITHER);
        glEnable(GL_DEPTH_TEST);
        glViewport(0, 0, 1280, 720);
        let report = format!(
            "actual_original_glsl_terrain_fog_cases={n}\nnative_original_rgb_max_8bit_error={max}\ncpu_original_rgb_max_8bit_error={cpu_max}\nall_three_source_math_branches=true\ncloud_depth_complement_test=true\nsource_glsl_local_jar_only=true\nsynthetic_pixel_fixture_not_live_oit=true\n"
        );
        std::fs::write(dir.join("source-fog-shader-math-proof.txt"), &report)
            .map_err(|e| e.to_string())?;
        Ok(report)
    }
}
