from pathlib import Path
import sys
root=Path(sys.argv[1])/'native-run'/'src'
def edit(p,a,b):
 s=p.read_text(encoding='utf-8-sig');assert s.count(a)==1,(p,a[:100],s.count(a));p.write_text(s.replace(a,b),encoding='utf8')
p=root/'assets.rs'
edit(p,'pub tints:Vec<[u8;3]>,pub firstperson:','pub tints:Vec<[u8;3]>,pub animations:Vec<Option<std::sync::Arc<crate::fluid::Animation>>>,pub alpha_types:Vec<(bool,bool)>,pub firstperson:')
edit(p,'/// Audit every catalog item. Static opaque/binary-cutout simple cuboids, source item tint and exact registry identity. Explicitly defer translucent/animated/multilayer/special routes.','''fn source_held_alpha_with_animation(image:&Image,anim:Option<&crate::fluid::Animation>,uv:[[f32;2];4])->(bool,bool){
 if let Some(a)=anim{a.sequence.iter().fold((false,false),|out,(f,_)|{let im=Image{width:a.width as usize,height:a.height as usize,rgba:a.pixels[*f].clone()};let x=source_held_region_alpha(&im,uv);(out.0||x.0,out.1||x.1)})}else{source_held_region_alpha(image,uv)}
}
/// Audit every current catalog simple cuboid: source tint, exact registry identity, source UV-specific cutout/translucent and metadata-driven animation. Complex dispatch remains explicitly unavailable.''')
a='''let mut paths=Vec::new();let mut textures=Vec::new();let mut supported=true;
 for layers in tiles{if layers.len()!=1{supported=false;break}let path=layers[0].path.clone();let im=png(r.read(&path)?)?;if im.width!=im.height||r.json(&format!("{path}.mcmeta")).ok().is_some_and(|m|m.get("animation").is_some()){supported=false;break}paths.push(path);textures.push(im);}
 if !supported||quads.iter().any(|q|source_held_region_alpha(&textures[q.tile],q.uv).1){report.push_str(&format!("{id}\\tdeferred_alpha_or_animation\\t{name}\\n"));continue}'''
b='''let mut paths=Vec::new();let mut textures=Vec::new();let mut animations=Vec::new();let mut supported=true;
 for layers in tiles{if layers.len()!=1{supported=false;break}let path=layers[0].path.clone();
 let animated=match r.read(&format!("{path}.mcmeta")){Ok(bytes)=>serde_json::from_slice::<Value>(&bytes).map_err(|e|e.to_string())?.get("animation").is_some(),Err(e)if e.starts_with("Missing resource:")=>false,Err(e)=>return Err(e)};
 let (im,animation)=if animated{let a=std::sync::Arc::new(crate::fluid::Animation::load_path(r,&path,true)?);let im=Image{width:a.width as usize,height:a.height as usize,rgba:a.interpolated_rgba(0)};(im,Some(a))}else{(png(r.read(&path)?)?,None)};
 paths.push(path);textures.push(im);animations.push(animation);}
 if !supported{report.push_str(&format!("{id}\\tdeferred_multilayer\\t{name}\\n"));continue}
 let alpha_types=quads.iter().map(|q|source_held_alpha_with_animation(&textures[q.tile],animations[q.tile].as_deref(),q.uv)).collect::<Vec<_>>();'''
edit(p,a,b)
edit(p,'let cutout=quads.iter().any(|q|source_held_region_alpha(&textures[q.tile],q.uv).0);','let cutout=alpha_types.iter().any(|a|a.0);let translucent=alpha_types.iter().any(|a|a.1);let animated=animations.iter().any(Option::is_some);')
edit(p,'if cutout{"loaded_cutout_source_cuboid"}else{"loaded_opaque_source_cuboid"}','if translucent{"loaded_translucent_source_cuboid"}else if animated{"loaded_animated_source_cuboid"}else if cutout{"loaded_cutout_source_cuboid"}else{"loaded_opaque_source_cuboid"}')
edit(p,'texture_paths:paths,textures,tints,firstperson,properties','texture_paths:paths,textures,tints,animations,alpha_types,firstperson,properties')
edit(p,'assert_eq!(source_held_region_alpha(&a.textures[q.tile],q.uv),(m.0,m.1),"{} face {source_index}",a.name);assert!(!m.2&&!m.3);','assert_eq!(a.alpha_types[matches.0],(m.0,m.1),"{} face {source_index}",a.name);assert_eq!(a.animations[q.tile].is_some(),m.2);assert!(!m.3);')
edit(p,'source_current_catalog_held_static_models={} original_FaceBakery_quads={n}','source_current_catalog_held_all_cuboid_models={} original_FaceBakery_quads={n}')
p=root/'render.rs'
edit(p,'(Vec<ModelQuad>,Vec<u32>,Vec<[u8;3]>)>', '(Vec<ModelQuad>,Vec<u32>,Vec<[u8;3]>,Vec<Option<std::sync::Arc<crate::fluid::Animation>>>,Vec<(bool,bool)>)>')
edit(p,'self.held_block_models.insert(a.id,(a.quads.clone(), textures,a.tints.clone()));','self.held_block_models.insert(a.id,(a.quads.clone(), textures,a.tints.clone(),a.animations.clone(),a.alpha_types.clone()));')
edit(p,'        let inverse=Pose::camera_inverse(p.yaw,p.pitch);','''        let blend_separate={let name=std::ffi::CString::new("glBlendFuncSeparate").unwrap();let p=unsafe{wglGetProcAddress(name.as_ptr().cast())};if p.is_none()||p.map(|v|v as usize).unwrap_or(0)<=3||p.map(|v|v as usize).unwrap_or(0)==usize::MAX{return Err("Source item blend unavailable".into());}unsafe{std::mem::transmute::<_,unsafe extern "system" fn(u32,u32,u32,u32)>(p)}};
        let inverse=Pose::camera_inverse(p.yaw,p.pitch);''')
edit(p,'if let Some((quads,textures,tints))=self.held_block_models.get(&id){','''if let Some((quads,textures,tints,animations,alpha_types))=self.held_block_models.get(&id){
                        let tick=self.qa_atlas_tick.get().unwrap_or(w.clock.game_time as u64);
                        for (i,anim) in animations.iter().enumerate(){if let Some(anim)=anim{let px=anim.interpolated_rgba(tick);glBindTexture(GL_TEXTURE_2D,textures[i]);glTexSubImage2D(GL_TEXTURE_2D,0,0,0,anim.width as i32,anim.height as i32,GL_RGBA,GL_UNSIGNED_BYTE,px.as_ptr().cast());}}
                        // Source 26.4.1 item_translucent: backface cull, GEQUAL inverse depth + depth writes, separate SRC_ALPHA/ONE_MINUS_SRC_ALPHA; alpha ONE/ONE_MINUS_SRC_ALPHA.
                        // Current source catalog only presents the closed ice cube with translucent faces, no arbitrary translucent overlapping model claim.
''')
edit(p,'glFrontFace(GL_CW);for (qi,q) in quads.iter().enumerate() {','glFrontFace(GL_CW);for (qi,q) in quads.iter().enumerate() {if alpha_types[qi].1{glEnable(GL_BLEND);blend_separate(GL_SRC_ALPHA,GL_ONE_MINUS_SRC_ALPHA,GL_ONE,GL_ONE_MINUS_SRC_ALPHA);}else{glDisable(GL_BLEND);}')
edit(p,'}glFrontFace(GL_CCW);continue;','}glFrontFace(GL_CCW);glDisable(GL_BLEND);continue;')
p=root/'main.rs'
edit(p,'if models.len()!=128{return Err(format!("Expected 128 source static held cuboids, got {}",models.len()).into());}','if models.len()!=130{return Err(format!("Expected 130 source held cuboids, got {}",models.len()).into());}')
