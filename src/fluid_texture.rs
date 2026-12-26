//! Source SpriteContents frame geometry, original MipmapGenerator and union
//! of material alpha modes; CPU pixels shared with actual GL upload.
use crate::{assets::Reference,fluid::{Animation,FluidKind},leaf_mipmap::{Strategy,source_mips}};
#[derive(Copy,Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]pub enum Layer{Solid,Cutout,Translucent}
impl Layer{pub fn label(self)->&'static str{match self{Self::Solid=>"SOLID",Self::Cutout=>"CUTOUT",Self::Translucent=>"TRANSLUCENT"}} pub fn of_alpha(a:u8)->Self{if a==255{Self::Solid}else if a==0{Self::Cutout}else{Self::Translucent}} pub fn cutoff(self)->Option<f32>{match self{Self::Solid=>None,Self::Cutout=>Some(0.5),Self::Translucent=>Some(0.1)}}}
pub fn layers(inputs:[Layer;5])->[Layer;2]{[inputs[0].max(inputs[1]).max(inputs[2]),inputs[3].max(inputs[4])]}
pub fn layer_for(table:[Layer;2],k:FluidKind)->Layer{table[usize::from(k==FluidKind::Lava)]}
pub const NAMES:[&str;5]=["water_still","water_flow","water_overlay","lava_still","lava_flow"];
/// Source SpriteResourceLoader parses the AnimationMetadataSection codec
/// before SpriteContents filters frames outside the source sheet.
/// A malformed codec is a missing sprite, not a vanilla texture fallback.
fn decode_source_animation(data:Vec<u8>,meta:&serde_json::Value)->Result<Animation,String>{
    use serde_json::{Value,json};
    let root=meta.as_object().ok_or("Original sprite metadata root must be an object")?;
    let Some(raw)=root.get("animation")else{return Animation::decode(data,json!({}),false)};
    let a=raw.as_object().ok_or("Original animation metadata must be an object")?;
    let integer=|value:&Value,allow_zero:bool|->Result<u32,String>{
        let n=value.as_u64().ok_or("Original animation metadata integer")?;
        if n>i32::MAX as u64||(!allow_zero&&n==0){return Err("Original animation metadata integer range".into())}Ok(n as u32)
    };
    let width=a.get("width").map(|v|integer(v,false)).transpose()?;
    let height=a.get("height").map(|v|integer(v,false)).transpose()?;
    let duration=a.get("frametime").map(|v|integer(v,false)).transpose()?.unwrap_or(1);
    let interpolate=a.get("interpolate").map(|v|v.as_bool().ok_or("Original animation interpolation bool")).transpose()?.unwrap_or(false);
    let reader=png::Decoder::new(std::io::Cursor::new(&data)).read_info().map_err(|e|e.to_string())?;
    let sw=reader.info().width;let sh=reader.info().height;drop(reader);
    let(w,h)=match(width,height){(Some(w),Some(h))=>(w,h),(Some(w),None)=>(w,sh),(None,Some(h))=>(sw,h),(None,None)=>(sw.min(sh),sw.min(sh))};
    if w==0||h==0||sw%w!=0||sh%h!=0{return Err("Original sprite frame dimensions do not divide image".into())}
    let grid=(sw/w).checked_mul(sh/h).ok_or("Original sprite frame grid overflow")?;
    let mut sequence=Vec::new();
    if let Some(raw)=a.get("frames"){
        let array=raw.as_array().ok_or("Original animation frames must be a list")?;
        for f in array{let(index,time)=if let Some(obj)=f.as_object(){
            let index=integer(obj.get("index").ok_or("Original animation frame index required")?,true)?;
            let time=obj.get("time").map(|v|integer(v,false)).transpose()?.unwrap_or(duration);(index,time)
        }else{(integer(f,true)?,duration)};
        if index<grid{sequence.push((index,time));}
        else{eprintln!("Source sprite frame index {index} outside {grid} frames; omitted");}}
    }else{sequence.extend((0..grid).map(|i|(i,duration)));}
    // Original SpriteContents discards animation altogether when <=1 valid
    // entry remains; the source static atlas reads top-left, even [2].
    let animated=sequence.len()>1;
    if !animated{sequence=vec![(0,1)];}
    let canonical=json!({"animation":{"width":w,"height":h,"frametime":duration,"frames":sequence.iter().map(|&(index,time)|json!({"index":index,"time":time})).collect::<Vec<_>>(),"interpolate":animated&&interpolate}});
    Animation::decode(data,canonical,true)
}
pub struct Sprite{pub animation:Animation,pub frames:Vec<Vec<Vec<u8>>>,pub layer:Layer,pub levels:usize,pub source_name:String}
impl Sprite{
    pub fn load(r:&mut Reference,name:&str,animated:bool)->Result<Self,String>{
        match Self::load_selected(r,name,animated){
            Ok(sprite)=>Ok(sprite),
            Err(error)=>{eprintln!("Missing original fluid material minecraft:block/{name}: {error}; using source atlas missingno");Self::source_missing()}
        }
    }
    fn load_selected(r:&mut Reference,name:&str,animated:bool)->Result<Self,String>{
        let path=format!("assets/minecraft/textures/block/{name}.png");
        let (data,meta)=r.selected_texture_pair(&path)?;let meta=meta.map(|bytes|serde_json::from_slice::<serde_json::Value>(&bytes)).transpose().map_err(|e|e.to_string())?;
        let _original_default=animated;let a=decode_source_animation(data,&meta.clone().unwrap_or_else(||serde_json::json!({})))?;
        let strategy=Strategy::parse(meta.as_ref().and_then(|v|v["texture"]["mipmap_strategy"].as_str())).ok_or("Unsupported source fluid mip strategy")?;
        let bias=meta.as_ref().and_then(|v|v["texture"]["alpha_cutoff_bias"].as_f64()).unwrap_or(0.) as f32;
        Self::from_animation(a,strategy,bias,format!("minecraft:block/{name}"))
    }
    fn source_missing()->Result<Self,String>{
        // Actual original MissingTextureAtlasSprite.create: 16² opaque,
        // black and #f800f8 quadrants. Exact source RGBA/mip oracle verifies.
        let mut rgba=Vec::with_capacity(16*16*4);for y in 0..16{for x in 0..16{let pink=(x<8)!=(y<8);rgba.extend_from_slice(if pink{&[248,0,248,255]}else{&[0,0,0,255]});}}
        let anim=Animation{width:16,height:16,columns:1,rows:1,sequence:vec![(0,1)],interpolate:false,pixels:vec![rgba]};
        Self::from_animation(anim,Strategy::Auto,0.,"minecraft:missingno".into())
    }
    fn from_animation(a:Animation,strategy:Strategy,bias:f32,source_name:String)->Result<Self,String>{
        let (fw,fh,cols,rows)=(a.width as usize,a.height as usize,a.columns as usize,a.rows as usize);let(sw,sh)=(fw*cols,fh*rows);
        let levels=4usize.min(fw.trailing_zeros()as usize).min(fh.trailing_zeros()as usize);
        // Original SpriteContents increases mip of the complete image, then
        // uploads each authored animation frame from the respective level.
        let mut sheet=vec![0u8;sw*sh*4];for (i,pixels)in a.pixels.iter().enumerate(){let(x,y)=(i%cols*fw,i/cols*fh);for row in 0..fh{let offset=((y+row)*sw+x)*4;sheet[offset..offset+fw*4].copy_from_slice(&pixels[row*fw*4..(row+1)*fw*4]);}}
        let layer=sheet.chunks_exact(4).map(|p|Layer::of_alpha(p[3])).max().unwrap();
        let mip=source_mips(&sheet,sw,sh,levels,strategy,bias);let mut frames=vec![Vec::new();cols*rows];
        for (l,level)in mip.into_iter().enumerate(){let(w,h,stride)=(fw>>l,fh>>l,sw>>l);for(i,frame)in frames.iter_mut().enumerate(){let(x,y)=(i%cols*w,i/cols*h);let mut rgba=Vec::with_capacity(w*h*4);for row in 0..h{let s=((y+row)*stride+x)*4;rgba.extend_from_slice(&level[s..s+w*4]);}frame.push(rgba);}}
        Ok(Self{animation:a,frames,layer,levels,source_name})
    }
    pub fn state(&self,tick:u64)->AnimationFrameState{animation_state(&self.animation.sequence,self.animation.interpolate,tick)}
    pub fn key(&self,tick:u64)->u64{if self.animation.interpolate{tick%self.animation.cycle()}else{self.state(tick).frame as u64}}
    pub fn pixels(&self,tick:u64,level:usize)->std::borrow::Cow<'_,[u8]>{
        let st=self.state(tick);if !self.animation.interpolate||st.subframe==0{return std::borrow::Cow::Borrowed(&self.frames[st.frame][level]);}
        let next=self.animation.sequence[(st.sequence+1)%self.animation.sequence.len()].0;let mix=((st.subframe as f32/st.duration as f32)*1000.)as i32 as f32/1000.;std::borrow::Cow::Owned(self.frames[st.frame][level].iter().zip(&self.frames[next][level]).map(|(&a,&b)|((a as f32*(1.-mix)+b as f32*mix).round())as u8).collect())
    }
}
#[test]fn original_fluid_mip_and_material_when_supplied(){
    use sha2::{Sha256,Digest};let Ok(path)=std::env::var("XYO_SOURCE_FLUID_MIP_MATERIAL")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"56EA5B590A5ED3F4037075336AC61CF5052313317CE038DEC6B68BD9EA4BA91C");let mut source=Reference::open(&std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),None,&[]).unwrap();let sprites=NAMES.iter().map(|n|Sprite::load(&mut source,n,*n!="water_overlay").unwrap()).collect::<Vec<_>>();let(mut a,mut m,mut l,mut p)=(0,0,0,0);
    for row in std::str::from_utf8(&raw).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();let n=|i:usize|v[i].parse::<usize>().unwrap();let sprite=||&sprites[NAMES.iter().position(|x|*x==v[1]).unwrap()];match v[0]{"A"=>{let s=sprite();assert_eq!((s.animation.width as usize,s.animation.height as usize,s.animation.columns as usize,s.animation.rows as usize),(n(2),n(3),n(4),n(5)));assert_eq!(s.levels,4);a+=1;},"M"=>{let s=sprite();let level=n(3);let bytes=&s.frames[n(2)][level];assert_eq!((s.animation.width as usize>>level,s.animation.height as usize>>level),(n(4),n(5)));assert_eq!(format!("{:x}",Sha256::digest(bytes)),v[6],"{row}");m+=1;},"L"=>{let inputs=std::array::from_fn(|i|match n(i+1){0=>Layer::Solid,1=>Layer::Cutout,2=>Layer::Translucent,_=>panic!()});let q=layers(inputs);assert_eq!(q[0].label(),v[6]);assert_eq!(q[1].label(),v[7]);l+=1;},"P"=>{let k=match v[1]{"solid"=>Layer::Solid,"cutout"=>Layer::Cutout,"translucent"=>Layer::Translucent,_=>panic!()};assert_eq!(k.cutoff().is_some(),v[2].parse::<bool>().unwrap());assert_eq!(k.cutoff().unwrap_or(0.),v[3].parse::<f32>().unwrap());assert_eq!(k==Layer::Translucent,v[4].parse::<bool>().unwrap());p+=1;},_=>panic!("{row}")}}
    assert_eq!((a,m,l,p),(5,505,243,3));println!("source_fluid_original_5_sprites_505_frame_mip_rgba_243_layer_unions_exact=true");
}

/// Original Minecraft.runTick: AtlasManager.tick is invoked once if a client
/// frame has >=1 timer tick, tick flag true and level runs normally. It is
/// outside catch-up loop and is not gated by client pause. This counter is
/// client-local and is reset with the texture manager, not world save/reload.
#[derive(Clone,Copy,Debug,Default)]pub struct TextureClock{pub last_ms:u64,pub residual:f32,pub animation_ticks:u64,pause_residual:Option<f32>}
impl TextureClock{
    pub fn advance_frame(&mut self,now_ms:u64,tick:bool,normally:bool)->u32{
        if !tick{return 0} // Original advanceTime(false) skips game timer entirely.
        let elapsed=now_ms.saturating_sub(self.last_ms);self.last_ms=now_ms;self.residual+=elapsed as f32/50.;let steps=self.residual as u32;self.residual-=steps as f32;
        if steps>0&&normally{self.animation_ticks=self.animation_ticks.wrapping_add(1);}steps
    }
    pub fn update_pause_state(&mut self,paused:bool){if paused{if self.pause_residual.is_none(){self.pause_residual=Some(self.residual);}}else if let Some(old)=self.pause_residual.take(){self.residual=old;}}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub struct AnimationFrameState{pub sequence:usize,pub frame:usize,pub subframe:u32,pub duration:u32,pub needs_draw:bool}
pub fn animation_state(sequence:&[(usize,u32)],interpolate:bool,tick:u64)->AnimationFrameState{let cycle=sequence.iter().map(|&(_,d)|d as u64).sum::<u64>();let mut t=tick%cycle;for(i,&(frame,duration))in sequence.iter().enumerate(){if t<duration as u64{return AnimationFrameState{sequence:i,frame,subframe:t as u32,duration,needs_draw:tick==0||interpolate||(t==0&&sequence[(i+sequence.len()-1)%sequence.len()].0!=frame)};}t-=duration as u64;}unreachable!()}
#[test]fn original_fluid_sprite_animation_state_when_supplied(){use sha2::{Digest,Sha256};let Ok(path)=std::env::var("XYO_SOURCE_WATER_CLASSIC_TICK")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"9DFF5125B0E462A765C33871048D09FD7BC1755035BF8D60F4E94276FF0E4A50");let mut source=Reference::open(&std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),None,&[]).unwrap();let sprites=NAMES.iter().map(|n|Sprite::load(&mut source,n,*n!="water_overlay").unwrap()).collect::<Vec<_>>();let custom=[(0,4),(1,2),(1,4),(2,4)];let mut count=0;let mut static_count=0;for row in std::str::from_utf8(&raw).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();match v[0]{"A"=>{let(seq,interp)=if v[1]=="interpolate_control"{(custom.as_slice(),true)}else{let s=&sprites[NAMES.iter().position(|x|*x==v[1]).unwrap()];(s.animation.sequence.as_slice(),s.animation.interpolate)};let actual=animation_state(seq,interp,v[2].parse().unwrap());let expect=AnimationFrameState{sequence:v[3].parse().unwrap(),frame:v[4].parse().unwrap(),subframe:v[5].parse().unwrap(),duration:v[6].parse().unwrap(),needs_draw:v[7].parse().unwrap()};assert_eq!(actual,expect,"{row}");count+=1;},"STATIC"=>{assert_eq!(v[1],"water_overlay");assert_eq!(sprites[2].animation.pixels.len(),1);static_count+=1;},_=>{}}}assert_eq!((count,static_count),(805,1));println!("source_fluid_sprite_animation805_original_ticks_static_overlay_valid_interpolation_control_exact=true");}

#[test]fn original_client_frame_timer_when_supplied(){use sha2::{Digest,Sha256};let Ok(path)=std::env::var("XYO_SOURCE_WATER_FRAME_SCHEDULER")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"1B4710EB65062B9931197F3ED1C20941E2F6467B5055AE041C4E07FE89D93F14");let mut timer=TextureClock::default();let mut n=0;for row in std::str::from_utf8(&raw).unwrap().lines().filter(|l|l.starts_with("T\t")){let v=row.split('\t').collect::<Vec<_>>();let num=|i:usize|v[i].parse::<u64>().unwrap();let flag=|i:usize|num(i)!=0;let before=timer.animation_ticks;let steps=timer.advance_frame(num(2),flag(3),!flag(5));let advanced=timer.animation_ticks!=before;timer.update_pause_state(flag(4));assert_eq!(steps as u64,num(6),"{row}");assert_eq!(advanced,flag(7),"{row}");assert_eq!(timer.animation_ticks,num(8),"{row}");assert_eq!(timer.last_ms,num(9),"{row}");assert_eq!(timer.residual.to_bits(),v[10].parse::<f32>().unwrap().to_bits(),"{row}");n+=1;}assert_eq!(n,18);println!("source_client_frame_timer18_exact_tick_false_pause_restore_frozen_catchup_one_atlas=true");}


#[test]fn original_water_pack_animation_when_supplied(){
 use sha2::{Digest,Sha256};
 let Ok(path)=std::env::var("XYO_SOURCE_WATER_PACK_ANIMATION")else{return};
 let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"794C2F7973C5ED2D1381D55006094F3EF8B6F585C26D8253E634A1DF592A3030");
 let inputs=[
 ("absent",r#"{}"#),
 ("valid_default",r#"{"animation":{}}"#),
 ("explicit_one_nonzero",r#"{"animation":{"frames":[2]}}"#),
 ("explicit_empty",r#"{"animation":{"frames":[]}}"#),
 ("out_of_range_mixed",r#"{"animation":{"frames":[0,9,2]}}"#),
 ("out_of_range_only",r#"{"animation":{"frames":[9]}}"#),
 ("out_of_range_left_one",r#"{"animation":{"frames":[9,2,10]}}"#),
 ("negative_index",r#"{"animation":{"frames":[0,-1,2]}}"#),
 ("zero_duration",r#"{"animation":{"frames":[0,{"index":1,"time":0},2]}}"#),
 ("negative_duration",r#"{"animation":{"frames":[0,{"index":1,"time":-1},2]}}"#),
 ("default_time_zero",r#"{"animation":{"frametime":0}}"#),
 ("bad_frame_dimensions",r#"{"animation":{"width":7,"height":16}}"#),
 ("width_only",r#"{"animation":{"width":16}}"#),
 ("height_only",r#"{"animation":{"height":16}}"#),
 ("bad_json",r#"{"animation":"#),
 ("wrong_type",r#"{"animation":7}"#),
 ("interpolate_custom",r#"{"animation":{"frametime":3,"frames":[0,{"index":2,"time":7},2,1],"interpolate":true}}"#),
 ("repeat_single_index",r#"{"animation":{"frames":[2,2]}}"#)
 ];
 let make_png=|mode:usize|{let mut rgba=vec![];for y in 0..48{for _x in 0..16{let rgb=if y<16{[255,0,0]}else if y<32{[0,255,0]}else{[0,0,255]};let alpha=match mode{0=>255,1=>if (16..32).contains(&y){0}else{255},_=>if y<16{255}else if y<32{0}else{128}};rgba.extend_from_slice(&[rgb[0],rgb[1],rgb[2],alpha]);}}let mut png=Vec::new();{let mut enc=png::Encoder::new(&mut png,16,48);enc.set_color(png::ColorType::Rgba);enc.set_depth(png::BitDepth::Eight);enc.write_header().unwrap().write_image_data(&rgba).unwrap();}png};
 let mut sprites=std::collections::BTreeMap::new();
 for (name,meta) in inputs{for mode in 0..3{let decoded=serde_json::from_str::<serde_json::Value>(meta).map_err(|e|e.to_string()).and_then(|m|decode_source_animation(make_png(mode),&m));sprites.insert((name,mode),decoded);}}
 let(mut cases,mut animated_rows,mut missing,mut direct)=(0,0,0,0);
 for row in std::str::from_utf8(&raw).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();let name=v[1];let mode=v[2].parse::<usize>().unwrap();if name=="direct_invalid"{if v[0]=="C"{direct+=1;}continue}
 let decoded=&sprites[&(name,mode)];match v[0]{
 "C"=>{cases+=1;if v[3]=="MISSING"{assert!(decoded.is_err(),"{row}");missing+=1;continue}let a=decoded.as_ref().unwrap();assert_eq!((a.width,a.height),(v[4].parse().unwrap(),v[5].parse().unwrap()),"{row}");let animated=a.sequence.len()>1;assert_eq!(animated,v[6].parse::<bool>().unwrap(),"{row}");let layer=a.pixels.iter().flat_map(|p|p.chunks_exact(4)).map(|p|Layer::of_alpha(p[3])).max().unwrap();assert_eq!(layer.label(),v[8],"{row}");if animated{let mut unique=vec![];for &(i,_)in &a.sequence{if !unique.contains(&i){unique.push(i);}}assert_eq!(format!("{unique:?}"),v[9],"{row}");}else{assert_eq!(a.sequence,vec![(0,1)]);assert_eq!(a.pixels[0][..4],[255,0,0,255]);}
 for i in 0..3{let frame=if animated{i}else{0};assert_eq!(a.pixels[frame][3]==0,v[10+i].parse::<bool>().unwrap(),"{row}");}}
 "A"=>{let a=decoded.as_ref().unwrap();let tick=v[3].parse().unwrap();let st=animation_state(&a.sequence,a.interpolate,tick);let quant=if a.interpolate{((st.subframe as f32/st.duration as f32)*1000.)as u32}else{0};assert_eq!(st,AnimationFrameState{sequence:v[4].parse().unwrap(),frame:v[5].parse().unwrap(),subframe:v[6].parse().unwrap(),duration:v[7].parse().unwrap(),needs_draw:v[10].parse().unwrap()},"{row}");assert_eq!(a.interpolate,v[8].parse::<bool>().unwrap());assert_eq!(quant,v[9].parse::<u32>().unwrap());animated_rows+=1;},_=>panic!("{row}")}}
 assert_eq!((cases,missing,direct),(54,21,3));assert!(animated_rows>0);println!("original_water_pack_codec54_cases_missing21_direct_constructor3_excluded_animated_rows={animated_rows} source_semantic_exact=true");
}

#[test]fn original_water_missing_sprite_when_supplied(){
 use sha2::{Digest,Sha256};let Ok(path)=std::env::var("XYO_SOURCE_WATER_MISSING_SPRITE")else{return};
 let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"7971E1DD1860C8E59DD063124FB39CECF8CC3E5B58CC274FCFC28AB3D9409174");
 let missing=Sprite::source_missing().unwrap();let mut r=Reference::open(&std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),None,&[]).unwrap();let original=NAMES.iter().map(|name|Sprite::load(&mut r,name,*name!="water_overlay").unwrap()).collect::<Vec<_>>();
 let(mut m,mut p,mut h,mut f)=(0,0,0,0);for row in std::str::from_utf8(&raw).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();let n=|i:usize|v[i].parse::<usize>().unwrap();match v[0]{
 "M"=>{assert_eq!(missing.source_name,v[1]);assert_eq!((missing.animation.width,missing.animation.height),(n(2)as u32,n(3)as u32));assert_eq!(missing.animation.sequence,vec![(0,1)]);assert!(!v[4].parse::<bool>().unwrap());assert_eq!(missing.layer,Layer::Solid);m+=1},
 "P"=>{let i=(n(2)*16+n(1))*4;let b=&missing.animation.pixels[0][i..i+4];assert_eq!(format!("{:02x}{:02x}{:02x}{:02x}",b[3],b[0],b[1],b[2]),v[3],"{row}");p+=1},
 "H"=>{let l=n(1);assert_eq!((16>>l,16>>l),(n(2),n(3)));assert_eq!(format!("{:x}",Sha256::digest(&missing.frames[0][l])),v[4],"{row}");h+=1},
 "F"=>{let mask=n(1);let resolved=std::array::from_fn::<_,5,_>(|i|if mask&(1<<i)!=0{&missing}else{&original[i]});let layer=layers(resolved.map(|s|s.layer));assert_eq!((layer[0].label(),layer[1].label()),(v[2],v[3]),"{row}");for i in 0..5{assert_eq!(resolved[i].source_name,v[4+i],"{row}");}assert_eq!((v[9],v[10]),("true","false"));f+=1},
 _=>panic!("{row}")}}
 assert_eq!((m,p,h,f),(1,256,5,32));println!("original_water_missing_sprite256_rgba5_mips32_material_mask_exact=true");
}

#[test]fn original_water_dark_cutout_bias_when_supplied(){
 use sha2::{Digest,Sha256};let Ok(path)=std::env::var("XYO_SOURCE_WATER_DARK_CUTOUT_BIAS")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"F6AEC5A65539916716826E71B6283F254730CBAC84C75BB1082030593494D789");
 let mut png=vec![vec![0u8;1024];3];let mut hashes=vec![String::new();3];let mut chains=std::collections::BTreeMap::new();let(mut p,mut r,mut c,mut h)=(0,0,0,0);
 for row in std::str::from_utf8(&raw).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();let n=|i:usize|v[i].parse::<usize>().unwrap();match v[0]{
 "P"=>{hashes[n(1)]=v[2].into();p+=1},
 "R"=>{let id=n(1);let i=(n(3)*16+n(2))*4;let argb=u32::from_str_radix(v[4],16).unwrap();png[id][i..i+4].copy_from_slice(&[(argb>>16)as u8,(argb>>8)as u8,argb as u8,(argb>>24)as u8]);r+=1},
 "C"=>{let id=n(1);let pattern=n(2);assert_eq!(format!("{:x}",Sha256::digest(&png[pattern])),hashes[pattern]);assert_eq!(v[5],"OK");let strategy=Strategy::parse(Some(v[3])).unwrap();let bias=v[4].parse::<f32>().unwrap();assert_eq!(v[3].to_ascii_uppercase(),v[6]);assert_eq!(bias.to_bits(),v[7].parse::<f32>().unwrap().to_bits());chains.insert(id,source_mips(&png[pattern],16,16,4,strategy,bias));c+=1;},
 "H"=>{let id=n(1);let l=n(2);assert_eq!((16>>l,16>>l),(n(3),n(4)));assert_eq!(format!("{:x}",Sha256::digest(&chains[&id][l])),v[5],"{row}");h+=1},
 _=>panic!("{row}")}}
 assert_eq!((p,r,c,h),(3,768,33,165));println!("original_valid_water_pack_dark_cutout_bias33_cases165_mips_byte_exact=true");
}
