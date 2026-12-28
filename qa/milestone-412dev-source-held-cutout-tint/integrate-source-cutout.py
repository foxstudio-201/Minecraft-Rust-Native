from pathlib import Path
import sys
root=Path(sys.argv[1])/'native-run'/'src'
def edit(p,a,b):
 s=p.read_text(encoding='utf-8-sig');assert s.count(a)==1,(p,a[:100],s.count(a));p.write_text(s.replace(a,b),encoding='utf-8')
p=root/'assets.rs'
edit(p,'pub textures:Vec<Image>,pub firstperson:', 'pub textures:Vec<Image>,pub tints:Vec<[u8;3]>,pub firstperson:')
edit(p,'/// Audit every catalog item: only actual untinted opaque nonemissive simple cuboids enter the tested hand renderer. Explicitly classify unfinished dispatches without borrowing another model.', '''/// Source SpriteContents / FaceBakery rectangle alpha classification, static images only.
fn source_held_region_alpha(image:&Image,uv:[[f32;2];4])->(bool,bool){
 let minx=uv.iter().map(|v|v[0]).fold(f32::INFINITY,f32::min);let maxx=uv.iter().map(|v|v[0]).fold(f32::NEG_INFINITY,f32::max);
 let miny=uv.iter().map(|v|v[1]).fold(f32::INFINITY,f32::min);let maxy=uv.iter().map(|v|v[1]).fold(f32::NEG_INFINITY,f32::max);
 let x0=(minx*image.width as f32).floor().clamp(0.,image.width as f32)as usize;let x1=(maxx*image.width as f32).ceil().clamp(0.,image.width as f32)as usize;
 let y0=(miny*image.height as f32).floor().clamp(0.,image.height as f32)as usize;let y1=(maxy*image.height as f32).ceil().clamp(0.,image.height as f32)as usize;
 let mut out=(false,false);for y in y0..y1{for x in x0..x1{let a=image.rgba[(y*image.width+x)*4+3];out.0|=a==0;out.1|=a>0&&a<255;}}out
}
fn source_held_tint(r:&mut Reference,v:&Value)->Result<Option<[u8;3]>>{
 let Some(ts)=v["tints"].as_array()else{return Ok(Some([255;3]));};if ts.is_empty(){return Ok(Some([255;3]));}if ts.len()!=1{return Ok(None)};
 match ts[0]["type"].as_str(){Some("minecraft:constant")=>{let v=ts[0]["value"].as_i64().ok_or("Source constant tint missing")? as u32;Ok(Some([(v>>16)as u8,(v>>8)as u8,v as u8]))},Some("minecraft:grass")=>{let t=ts[0]["temperature"].as_f64().ok_or("Source grass tint temperature missing")? as f32;let h=ts[0]["downfall"].as_f64().ok_or("Source grass tint downfall missing")? as f32;Ok(Some(tint_map(r,"assets/minecraft/textures/colormap/grass.png",t as f64,h as f64)?))},_=>Ok(None)}
}
/// Audit every catalog item. Static opaque/binary-cutout simple cuboids, source item tint and exact registry identity. Explicitly defer translucent/animated/multilayer/special routes.''')
edit(p,'let mut out=Vec::new();let mut report=String::new();\n for &id in &CATALOG', '''let catalog=crate::source_catalog::installed()?;for &id in &CATALOG{if !names.contains_key(&id){let source=catalog.source_item(id).or_else(||catalog.source_block(id).map(|s|s.name.as_str()));if let Some(name)=source{if catalog.source_item_id(name).is_some(){if let Some(name)=name.strip_prefix("minecraft:"){names.insert(id,vec![name.into()]);}}}}}let mut out=Vec::new();let mut report=String::new();
 for &id in &CATALOG''')
edit(p,'if v["tints"].as_array().is_some_and(|x|!x.is_empty()){report.push_str(&format!("{id}\\tdeferred_source_item_tint\\t{name}\\n"));continue}', 'let Some(tint)=source_held_tint(r,v)? else{report.push_str(&format!("{id}\\tdeferred_source_item_tint\\t{name}\\n"));continue};')
edit(p,'e["light_emission"].as_i64().unwrap_or(0)!=0||e["faces"].as_object().is_some_and(|f|f.values().any(|v|v["tintindex"].as_i64().unwrap_or(-1)>=0))','e["light_emission"].as_i64().unwrap_or(0)!=0||e["faces"].as_object().is_some_and(|f|f.values().any(|v|v["tintindex"].as_i64().unwrap_or(-1)>0))')
edit(p,'bake_definition_variant(m,v,&mut tiles,[255;3],true)', 'bake_definition_variant(m,v,&mut tiles,[255;3],true)') # keep raw image layer; assign source tint per quad separately below
a='let mut paths=Vec::new();let mut textures=Vec::new();let mut opaque=true;for layers in tiles{if layers.len()!=1||layers[0].tint!=[255;3]{opaque=false;break}let path=layers[0].path.clone();let im=png(r.read(&path)?)?;if im.rgba.chunks_exact(4).any(|p|p[3]!=255)||im.width!=im.height{opaque=false;break}paths.push(path);textures.push(im);}if !opaque{report.push_str(&format!("{id}\\tdeferred_alpha_or_animation\\t{name}\\n"));continue}'
b='''let mut paths=Vec::new();let mut textures=Vec::new();let mut supported=true;
 for layers in tiles{if layers.len()!=1{supported=false;break}let path=layers[0].path.clone();let im=png(r.read(&path)?)?;if im.width!=im.height||r.json(&format!("{path}.mcmeta")).ok().is_some_and(|m|m.get("animation").is_some()){supported=false;break}paths.push(path);textures.push(im);}
 if !supported||quads.iter().any(|q|source_held_region_alpha(&textures[q.tile],q.uv).1){report.push_str(&format!("{id}\\tdeferred_alpha_or_animation\\t{name}\\n"));continue}
 let tints=quads.iter().map(|q|if q.tint_index==Some(0){tint}else{[255;3]}).collect::<Vec<_>>();
 let cutout=quads.iter().any(|q|source_held_region_alpha(&textures[q.tile],q.uv).0);'''
edit(p,a,b)
edit(p,'report.push_str(&format!("{id}\\tloaded_opaque_source_cuboid\\t{name}\\t{}\\n",quads.len()));out.push(HeldBlockAsset{id,name:name.clone(),quads,texture_paths:paths,textures,firstperson,properties});','report.push_str(&format!("{id}\\t{}\\t{name}\\t{}\\n",if cutout{"loaded_cutout_source_cuboid"}else{"loaded_opaque_source_cuboid"},quads.len()));out.push(HeldBlockAsset{id,name:name.clone(),quads,texture_paths:paths,textures,tints,firstperson,properties});')
# directly compare per-quad tint/alpha source Java in same geometry matching
edit(p,'let mut n=0;let mut max=0f32;for a in &assets','''let mdir=std::path::PathBuf::from(std::env::var("XYO_HELD_MATERIALS_REFERENCE").unwrap());let mut materials=std::collections::BTreeMap::new();for l in std::fs::read_to_string(mdir.join("source-held-materials.tsv")).unwrap().lines(){let v=l.split('\\t').collect::<Vec<_>>();materials.insert((v[0].to_string(),v[1].parse::<usize>().unwrap()),(v[3]=="true",v[4]=="true",v[5]=="true",v[6]=="true"));}let mut tints=std::collections::BTreeMap::new();for l in std::fs::read_to_string(mdir.join("source-held-item-tints.tsv")).unwrap().lines(){let v=l.split('\\t').collect::<Vec<_>>();if let Ok(a)=u32::from_str_radix(v[3],16){tints.insert((v[0].to_string(),v[1].parse::<u32>().unwrap()),[(a>>16)as u8,(a>>8)as u8,a as u8]);}}
 let mut actual_material=0;let mut actual_tint=0;let mut n=0;let mut max=0f32;for a in &assets''')
edit(p,'for(direction,texture,cull,verts)in src{','for(source_index,(direction,texture,cull,verts))in src.iter().enumerate(){')
edit(p,'used.insert(matches.0);n+=1;max=max.max(matches.1);','''let q=&a.quads[matches.0];let m=materials[&(a.name.clone(),source_index)];assert_eq!(source_held_region_alpha(&a.textures[q.tile],q.uv),(m.0,m.1),"{} face {source_index}",a.name);assert!(!m.2&&!m.3);let expected=q.tint_index.and_then(|i|tints.get(&(a.name.clone(),i)).copied()).unwrap_or([255;3]);assert_eq!(a.tints[matches.0],expected,"source item tint {}",a.name);actual_material+=1;actual_tint+=usize::from(expected!=[255;3]);used.insert(matches.0);n+=1;max=max.max(matches.1);''')
edit(p,'source_current_catalog_held_opaque_models={} original_FaceBakery_quads={n}', 'source_current_catalog_held_static_models={} original_FaceBakery_quads={n} actual_material_rows={actual_material} tinted_faces={actual_tint}')
# Separate GPU tint multiplier from raw source texture.
p=root/'render.rs'
edit(p,'held_block_models: BTreeMap<NativeId, (Vec<ModelQuad>,Vec<u32>)>', 'held_block_models: BTreeMap<NativeId, (Vec<ModelQuad>,Vec<u32>,Vec<[u8;3]>)>')
edit(p,'self.held_block_models.insert(a.id,(a.quads.clone(), textures));','self.held_block_models.insert(a.id,(a.quads.clone(), textures,a.tints.clone()));')
edit(p,'if let Some((quads,textures))=self.held_block_models.get(&id){','if let Some((quads,textures,tints))=self.held_block_models.get(&id){')
edit(p,'glFrontFace(GL_CW);for q in quads {','glFrontFace(GL_CW);for (qi,q) in quads.iter().enumerate() {')
edit(p,'let f=diffuse(n);glColor4f(rgb[0]*f,rgb[1]*f,rgb[2]*f,1.);\n                            glBindTexture','let f=diffuse(n);let hue=tints[qi].map(|x|x as f32/255.);glColor4f(rgb[0]*f*hue[0],rgb[1]*f*hue[1],rgb[2]*f*hue[2],1.);\n                            glBindTexture')
p=root/'flat.rs'
edit(p,'    id==crate::jungle_tree::SAPLING_ITEM','    id==DANDELION||id==crate::jungle_tree::SAPLING_ITEM')
edit(p,'            (SHORT_GRASS, "short_grass"),','            (DANDELION,"dandelion"),\n            (SHORT_GRASS, "short_grass"),')
p=root/'main.rs'
edit(p,'if models.len()!=112{return Err(format!("Expected 112 source held cuboids, got {}",models.len()).into());}','if models.len()!=128{return Err(format!("Expected 128 source static held cuboids, got {}",models.len()).into());}')
