//! Actual GPU comparison: original installed 26.4.1 texture_sampling.glsl
//! sampleNearest against the independent native core compatibility implementation.
//! This tests the vanilla default filter only, not Iris, RGSS or full frame parity.
use crate::fog_gl::{CoreProgram,TERRAIN_FS};
use windows_sys::Win32::Graphics::OpenGL::*;
const NATIVE_VS:&str="#version 120\nvarying vec2 uv;void main(){gl_Position=gl_Vertex;uv=gl_MultiTexCoord0.st;}";
const SOURCE_VS:&str="#version 330 compatibility\nout vec2 uv;void main(){gl_Position=gl_Vertex;uv=gl_MultiTexCoord0.st;}";
unsafe fn draw(p:&CoreProgram,size:f32,angle:f32,alpha:bool)->Vec<u8>{unsafe{
    glViewport(0,0,128,128);glDisable(GL_DEPTH_TEST);glDisable(GL_BLEND);glDisable(GL_ALPHA_TEST);glDisable(GL_CULL_FACE);glDisable(GL_FOG);glDisable(GL_DITHER);
    glClearColor(0.,0.,0.,0.);glClear(GL_COLOR_BUFFER_BIT);p.bind();p.i("colorTex",0);p.v2("pixelSize",[1./16.,1./16.]);p.i("qaAlpha",i32::from(alpha));
    let k=size/128.;let(c,s)=(angle.cos(),angle.sin());
    glBegin(GL_TRIANGLES);
    for (x,y) in [(-1.,-1.),(1.,-1.),(1.,1.),(-1.,-1.),(1.,1.),(-1.,1.)]{
        let u=0.5+0.5*(x*c-y*s);let v=0.5+0.5*(x*s+y*c);
        glTexCoord2f(u,v);glVertex2f(x*k,y*k);
    }
    glEnd();glFinish();let mut pixels=vec![0u8;128*128*4];glReadPixels(0,0,128,128,GL_RGBA,GL_UNSIGNED_BYTE,pixels.as_mut_ptr().cast());p.end();pixels
}}
pub unsafe fn verify(reference:&mut crate::assets::Reference,dir:&std::path::Path)->Result<(),String>{unsafe{
    let source=String::from_utf8(reference.read("assets/minecraft/shaders/include/texture_sampling.glsl")?).map_err(|e|e.to_string())?;
    let original=format!("#version 330 compatibility\nuniform sampler2D colorTex;uniform vec2 pixelSize;uniform int qaAlpha;in vec2 uv;out vec4 result;\n{source}\nvoid main(){{vec4 c=sampleNearest(colorTex,uv,pixelSize);result=qaAlpha!=0?vec4(c.a,c.a,c.a,1.):c;}}");
    let start=TERRAIN_FS.find("vec4 leafNearest(").ok_or("Native leaf source sampler missing")?;
    let end=TERRAIN_FS[start..].find("void main()").map(|n|start+n).ok_or("Native leaf source sampler end missing")?;
    let native=format!("#version 120\n#extension GL_ARB_shader_texture_lod : require\nuniform sampler2D colorTex;uniform vec2 pixelSize;uniform int qaAlpha;varying vec2 uv;\n{}\nvoid main(){{vec4 c=leafNearest(colorTex,uv,pixelSize);gl_FragColor=qaAlpha!=0?vec4(c.a,c.a,c.a,1.):c;}}",&TERRAIN_FS[start..end]);
    let native=CoreProgram::link(NATIVE_VS,&native)?;let original=CoreProgram::link(SOURCE_VS,&original)?;
    let mut viewport=[0i32;4];glGetIntegerv(GL_VIEWPORT,viewport.as_mut_ptr());
    for (group,names) in [("leaf",&["oak_leaves","birch_leaves","spruce_leaves"][..]),("leaf-expanded",&["azalea_leaves","flowering_azalea_leaves","acacia_leaves"][..]),("leaf-jungle",&["jungle_leaves"][..]),("decorator",&["vine","red_mushroom","brown_mushroom"][..]),("cocoa",&["cocoa_stage0","cocoa_stage1","cocoa_stage2"][..])]{
    let mut report=String::new();let(mut cases,mut total,mut changed,mut max_error)=(0usize,0usize,0usize,0u8);
    for &species in names{
        let img=crate::assets::png(reference.read(&format!("assets/minecraft/textures/block/{species}.png"))?)?;
        let strategy=if group.starts_with("leaf"){crate::leaf_mipmap::Strategy::DarkCutout}else if species=="vine"||group=="cocoa"{crate::leaf_mipmap::Strategy::Auto}else{crate::leaf_mipmap::Strategy::StrictCutout};
        let chain=crate::leaf_mipmap::source_mips(&img.rgba,img.width,img.height,4,strategy,0.);
        let mut tex=0;glGenTextures(1,&mut tex);glBindTexture(GL_TEXTURE_2D,tex);
        glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,GL_LINEAR_MIPMAP_LINEAR as i32);
        glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,GL_LINEAR as i32);
        glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,0x812f);glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,0x812f);glTexParameteri(GL_TEXTURE_2D,0x813d,4);
        for(i,data)in chain.iter().enumerate(){glTexImage2D(GL_TEXTURE_2D,i as i32,0x8058,16>>i,16>>i,0,GL_RGBA,GL_UNSIGNED_BYTE,data.as_ptr().cast());}
        for size in [2.,4.,8.,16.,24.,32.,64.,120.]{
            for angle in [0.,0.29670596]{
                for alpha in [false,true]{
                    let a=draw(&original,size,angle,alpha);let b=draw(&native,size,angle,alpha);
                    let mut local=0;let mut max=0;
                    for(p,q)in a.chunks_exact(4).zip(b.chunks_exact(4)){for i in 0..3{let d=p[i].abs_diff(q[i]);max=max.max(d);local+=usize::from(d>0);}}
                    max_error=max_error.max(max);changed+=local;total+=128*128*3;cases+=1;
                    report.push_str(&format!("species={species} extent_px={size} uv_rotation={angle} alpha_as_rgb={alpha} changed_channels={local} max_error={max}\n"));
                }
            }
        }
        glDeleteTextures(1,&tex);
    }
    report.push_str(&format!("source=actual_runtime_26.4.1_sampleNearest cases={cases} compared_rgb_channels={total} changed_channels={changed} max_channel_error={max_error}\n"));
    std::fs::write(dir.join(format!("source-{group}-sampler-gpu-proof.txt")),&report).map_err(|e|e.to_string())?;
    if max_error>1{return Err(format!("Source {group} sampler GPU mismatch max={max_error} changed={changed}"));}
    }
    glViewport(viewport[0],viewport[1],viewport[2],viewport[3]);glEnable(GL_DITHER);glEnable(GL_DEPTH_TEST);
    Ok(())
}}
