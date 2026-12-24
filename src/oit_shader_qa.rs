// Isolated GPU oracle uses original GLSL from verified local 26.4.1 JAR.
// No original shader source is distributed or baked into the game.
use crate::{
    assets::Reference,
    atmosphere::{AtmosphericFrame, FogRanges},
    fog_gl::CoreProgram,
    oit_gl::{OitGl, Phase},
    oit_math::{self, Fragment},
};
use windows_sys::Win32::Graphics::OpenGL::*;
fn range<'a>(s: &'a str, begin: &str, end: &str) -> Result<&'a str, String> {
    let i = s
        .find(begin)
        .ok_or(format!("Source OIT function missing {begin}"))?;
    let j = s[i..]
        .find(end)
        .ok_or(format!("Source OIT function end missing {end}"))?
        + i;
    Ok(&s[i..j])
}
fn through_last<'a>(s: &'a str, begin: &str, end: &str) -> Result<&'a str, String> {
    let i = s
        .find(begin)
        .ok_or(format!("Source OIT function missing {begin}"))?;
    let j = s
        .rfind(end)
        .ok_or(format!("Source OIT function end missing {end}"))?;
    Ok(&s[i..j])
}
fn original_glsl(r: &mut Reference) -> Result<String, String> {
    let mut read = |n: &str| {
        String::from_utf8(r.read(&format!("assets/minecraft/shaders/{n}"))?)
            .map_err(|e| e.to_string())
    };
    let common = read("include/oit_common.glsl")?;
    let common = through_last(&common, "const float OIT_FULLY_OPAQUE_ALPHA", "#endif")?
        .replace("ProjMat[3][2]", "projectionDepth.y")
        .replace("ProjMat[2][2]", "projectionDepth.x");
    let norm = read("include/oit_depth_sample.glsl")?;
    let norm = range(
        &norm,
        "const float OIT_HIGH_PRECISION_DEPTH_THRESHOLD",
        "#endif\n",
    )?;
    let bounds = read("include/oit_depth_bounds.glsl")?;
    let bounds = range(&bounds, "void calculateDepthBounds", "#endif")?;
    let add = read("include/oit_add_transmittance.glsl")?;
    let add = through_last(&add, "void addTransmittance", "#endif")?;
    let sample = read("include/oit_sample.glsl")?;
    let sample = through_last(&sample, "float sampleAbsorbance", "#endif")?;
    let composite = read("core/oit_composite.fsh")?;
    let composite = composite[composite
        .find("void main()")
        .ok_or("Source OIT composite absent")?..]
        .replace("void main()", "void originalComposite()")
        .replace("gl_FragDepth = closestBoundDeviceDepth;", "");
    Ok(format!(
        r#"#version 330 compatibility
#define OIT_NUMBER_OF_DEPTH_BINS 8
#define OIT_TRANSMITTANCE_TARGET_COUNT 2
#define OIT_ACCUMULATE
#define subpassLoad(X) (X)
uniform vec2 projectionDepth;
uniform int layerCount;
uniform vec4 layerColor[6];
uniform float layerDepth[6];
uniform vec3 background;
vec4 DepthBoundsSampler,Bins0,Bins1,AccumulateSampler,fragColor,bins[2];
out vec4 outColor;
{common}{norm}{bounds}{add}{sample}{composite}
void main(){{
 vec4 raw=vec4(-3.4028235E38,0,0,0);
 for(int i=0;i<layerCount;i++){{if(layerColor[i].a<0.01)continue;calculateDepthBounds(layerDepth[i],layerColor[i].a);raw=max(raw,fragColor);}}
 DepthBoundsSampler=vec4(raw.r,min(raw.g,deviceToLinearDepth(raw.a)),raw.b,raw.a);
 Bins0=vec4(0);Bins1=vec4(0);
 for(int i=0;i<layerCount;i++){{if(layerDepth[i]<raw.a)continue;addTransmittance(1.0-layerColor[i].a,layerDepth[i]);Bins0+=bins[0];Bins1+=bins[1];}}
 AccumulateSampler=vec4(0);
 for(int i=0;i<layerCount;i++){{if(layerDepth[i]<raw.a)continue;AccumulateSampler+=sampleColorForAccumulation(layerColor[i],layerDepth[i]);}}
 originalComposite();outColor=vec4(fragColor.rgb+background*(1.0-fragColor.a),1.0);
}}
"#
    ))
}
fn projection() -> [f32; 16] {
    let n = 0.05f32;
    let f = 2048f32;
    let mut m = [0.; 16];
    m[10] = -(f + n) / (f - n);
    m[14] = -2. * f * n / (f - n);
    m
}
fn depth(linear: f32, p: [f32; 16]) -> f32 {
    (p[14] / linear - p[10] + 1.) * 0.5
}
unsafe fn read_pixel() -> [u8; 4] {
    unsafe {
        glFinish();
        let mut c = [0; 4];
        glReadPixels(
            16,
            16,
            1,
            1,
            GL_RGBA,
            GL_UNSIGNED_BYTE,
            c.as_mut_ptr().cast(),
        );
        c
    }
}
unsafe fn quads(f: &[Fragment], white: u32) {
    unsafe {
        glBindTexture(GL_TEXTURE_2D, white);
        glDisable(GL_CULL_FACE);
        glEnable(GL_TEXTURE_2D);
        for layer in f {
            let z = (1. - layer.source_device) * 2. - 1.;
            glColor4f(
                layer.color[0],
                layer.color[1],
                layer.color[2],
                layer.color[3],
            );
            glBegin(GL_QUADS);
            for (x, y, u, v) in [
                (-1., -1., 0., 0.),
                (1., -1., 1., 0.),
                (1., 1., 1., 1.),
                (-1., 1., 0., 1.),
            ] {
                glTexCoord2f(u, v);
                glVertex3f(x, y, z)
            }
            glEnd();
        }
    }
}
pub unsafe fn verify(reference: &mut Reference, dir: &std::path::Path) -> Result<(), String> {
    unsafe {
        let original = CoreProgram::link(
            "#version 330 compatibility\nvoid main(){gl_Position=gl_Vertex;}",
            &original_glsl(reference)?,
        )?;
        let oit = OitGl::new()?;
        oit.resize(32, 32)?;
        glViewport(0, 0, 32, 32);
        glMatrixMode(GL_PROJECTION);
        glLoadIdentity();
        glMatrixMode(GL_MODELVIEW);
        glLoadIdentity();
        let mut white = 0;
        glGenTextures(1, &mut white);
        glBindTexture(GL_TEXTURE_2D, white);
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
            [255u8; 4].as_ptr().cast(),
        );
        let p = projection();
        let frame = AtmosphericFrame {
            color: [0., 0., 0., 1.],
            ranges: FogRanges {
                environmental_start: 10000.,
                environmental_end: 10001.,
                distance_start: 10000.,
                distance_end: 10001.,
                sky_end: 48.,
                cloud_end: 2048.,
            },
            sky_occluder: [-1., -8.],
        };
        let bg = [0.11f32, 0.23, 0.38];
        let mut n = 0;
        let mut max = 0;
        let mut source_max = 0;
        for count in 1..=6 {
            for spacing in [0.4f32, 3.0, 30.0] {
                for opaque in [false, true] {
                    for reverse in [false, true] {
                        let mut layers = (0..count)
                            .map(|i| {
                                let z = 1.5 + i as f32 * spacing;
                                Fragment {
                                    linear: z,
                                    source_device: 1. - depth(z, p),
                                    color: [
                                        (i % 3 == 0) as u8 as f32 * 0.8 + 0.1,
                                        (i % 3 == 1) as u8 as f32 * 0.7 + 0.15,
                                        (i % 3 == 2) as u8 as f32 * 0.6 + 0.2,
                                        if opaque && i == count / 2 {
                                            1.
                                        } else {
                                            0.15 + (i % 4) as f32 * 0.17
                                        },
                                    ],
                                    additive: false,
                                }
                            })
                            .collect::<Vec<_>>();
                        if reverse {
                            layers.reverse();
                        }
                        glClearColor(bg[0], bg[1], bg[2], 1.);
                        glDepthMask(1);
                        glClearDepth(1.);
                        glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
                        oit.start_bounds();
                        oit.begin_geometry(Phase::Bounds, p, frame, [0.; 3], false, white, false);
                        quads(&layers, white);
                        oit.end_geometry(Phase::Bounds);
                        oit.begin_transmittance(p);
                        oit.begin_geometry(
                            Phase::Transmittance,
                            p,
                            frame,
                            [0.; 3],
                            false,
                            white,
                            false,
                        );
                        quads(&layers, white);
                        oit.end_geometry(Phase::Transmittance);
                        oit.begin_accumulate();
                        oit.begin_geometry(
                            Phase::Accumulate,
                            p,
                            frame,
                            [0.; 3],
                            false,
                            white,
                            false,
                        );
                        quads(&layers, white);
                        oit.end_geometry(Phase::Accumulate);
                        oit.finish(p);
                        let actual = read_pixel();
                        let result = oit_math::pixel(&layers, 0.)
                            .ok_or("No CPU coverage")?
                            .composite
                            .unwrap_or([0.; 4]);
                        let expected = std::array::from_fn::<_, 3, _>(|i| {
                            ((result[i] + bg[i] * (1. - result[3])) * 255.)
                                .round()
                                .clamp(0., 255.) as u8
                        });
                        for i in 0..3 {
                            max = max.max(actual[i].abs_diff(expected[i]));
                            if actual[i].abs_diff(expected[i]) > 3 {
                                return Err(format!(
                                    "Native OIT GPU mismatch {count} {spacing} {opaque} {reverse} actual={actual:?} expected={expected:?}"
                                ));
                            }
                        }
                        original.bind();
                        original.v2("projectionDepth", [-p[10], -p[14]]);
                        original.i("layerCount", count as i32);
                        original.v3("background", bg);
                        for (i, f) in layers.iter().enumerate() {
                            original.v4(&format!("layerColor[{i}]"), f.color);
                            original.f(&format!("layerDepth[{i}]"), f.source_device);
                        }
                        glDisable(GL_DEPTH_TEST);
                        glDisable(GL_BLEND);
                        glDisable(GL_ALPHA_TEST);
                        glBegin(GL_TRIANGLES);
                        for (x, y) in [(-1., -1.), (3., -1.), (-1., 3.)] {
                            glVertex3f(x, y, 0.);
                        }
                        glEnd();
                        let source = read_pixel();
                        original.end();
                        for i in 0..3 {
                            source_max = source_max.max(actual[i].abs_diff(source[i]));
                            if actual[i].abs_diff(source[i]) > 3 {
                                return Err(format!(
                                    "Native original GLSL OIT mismatch {count} {spacing} {opaque} {reverse} native={actual:?} source={source:?}"
                                ));
                            }
                        }
                        n += 1;
                    }
                }
            }
        }
        let e = glGetError();
        glDeleteTextures(1, &white);
        drop(oit);
        drop(original);
        glViewport(0, 0, 1280, 720);
        glEnable(GL_DEPTH_TEST);
        glDepthMask(1);
        glDisable(GL_BLEND);
        glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
        glColor4f(1., 1., 1., 1.);
        if e != 0 {
            return Err(format!("Native OIT GL error {e:#x}"));
        }
        std::fs::write(dir.join("source-oit-gpu-proof.txt"),format!("actual_source_oit_multitarget_cases={n}\nsource_math_vs_actual_gpu_max_8bit_error={max}\nactual_original_source_glsl_vs_native_max_8bit_error={source_max}\nsource_depth_bins=8\nsource_transmittance_targets=2\ngl_error=0\n")).map_err(|e|e.to_string())?;
        Ok(())
    }
}
