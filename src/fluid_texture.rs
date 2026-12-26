//! Source SpriteContents frame geometry, original MipmapGenerator and union
//! of material alpha modes; CPU pixels shared with actual GL upload.
use crate::{assets::Reference,fluid::{Animation,FluidKind},leaf_mipmap::{Strategy,source_mips}};
#[derive(Copy,Clone,Debug,Eq,PartialEq,Ord,PartialOrd)]pub enum Layer{Solid,Cutout,Translucent}
impl Layer{pub fn label(self)->&'static str{match self{Self::Solid=>"SOLID",Self::Cutout=>"CUTOUT",Self::Translucent=>"TRANSLUCENT"}} pub fn of_alpha(a:u8)->Self{if a==255{Self::Solid}else if a==0{Self::Cutout}else{Self::Translucent}} pub fn cutoff(self)->Option<f32>{match self{Self::Solid=>None,Self::Cutout=>Some(0.5),Self::Translucent=>Some(0.1)}}}
pub fn layers(inputs:[Layer;5])->[Layer;2]{[inputs[0].max(inputs[1]).max(inputs[2]),inputs[3].max(inputs[4])]}
pub fn layer_for(table:[Layer;2],k:FluidKind)->Layer{table[usize::from(k==FluidKind::Lava)]}
pub const NAMES:[&str;5]=["water_still","water_flow","water_overlay","lava_still","lava_flow"];
pub struct Sprite{pub animation:Animation,pub frames:Vec<Vec<Vec<u8>>>,pub layer:Layer,pub levels:usize}
impl Sprite{
    pub fn load(r:&mut Reference,name:&str,animated:bool)->Result<Self,String>{
        let path=format!("assets/minecraft/textures/block/{name}.png");
        let (data,meta)=r.selected_texture_pair(&path)?;let meta=meta.map(|bytes|serde_json::from_slice::<serde_json::Value>(&bytes)).transpose().map_err(|e|e.to_string())?;
        let authored=meta.as_ref().is_some_and(|v|v.get("animation").is_some());let _original_default=animated;let a=Animation::decode(data,meta.clone().unwrap_or_else(||serde_json::json!({})),authored)?;
        let strategy=Strategy::parse(meta.as_ref().and_then(|v|v["texture"]["mipmap_strategy"].as_str())).ok_or("Unsupported source fluid mip strategy")?;
        let bias=meta.as_ref().and_then(|v|v["texture"]["alpha_cutoff_bias"].as_f64()).unwrap_or(0.) as f32;
        if strategy==Strategy::DarkCutout&&bias!=0.{return Err("Unsupported original nonzero dark_cutout bias".into())}
        let (fw,fh,cols,rows)=(a.width as usize,a.height as usize,a.columns as usize,a.rows as usize);let(sw,sh)=(fw*cols,fh*rows);
        let levels=4usize.min(fw.trailing_zeros()as usize).min(fh.trailing_zeros()as usize);
        // Original SpriteContents increases mip of the complete image, then
        // uploads each authored animation frame from the respective level.
        let mut sheet=vec![0u8;sw*sh*4];for (i,pixels)in a.pixels.iter().enumerate(){let(x,y)=(i%cols*fw,i/cols*fh);for row in 0..fh{let offset=((y+row)*sw+x)*4;sheet[offset..offset+fw*4].copy_from_slice(&pixels[row*fw*4..(row+1)*fw*4]);}}
        let layer=sheet.chunks_exact(4).map(|p|Layer::of_alpha(p[3])).max().unwrap();
        let mip=source_mips(&sheet,sw,sh,levels,strategy,bias);let mut frames=vec![Vec::new();cols*rows];
        for (l,level)in mip.into_iter().enumerate(){let(w,h,stride)=(fw>>l,fh>>l,sw>>l);for(i,frame)in frames.iter_mut().enumerate(){let(x,y)=(i%cols*w,i/cols*h);let mut rgba=Vec::with_capacity(w*h*4);for row in 0..h{let s=((y+row)*stride+x)*4;rgba.extend_from_slice(&level[s..s+w*4]);}frame.push(rgba);}}
        Ok(Self{animation:a,frames,layer,levels})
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
pub fn animation_state(sequence:&[(usize,u32)],interpolate:bool,tick:u64)->AnimationFrameState{let cycle=sequence.iter().map(|&(_,d)|d as u64).sum::<u64>();let mut t=tick%cycle;for(i,&(frame,duration))in sequence.iter().enumerate(){if t<duration as u64{return AnimationFrameState{sequence:i,frame,subframe:t as u32,duration,needs_draw:t==0||interpolate};}t-=duration as u64;}unreachable!()}
#[test]fn original_fluid_sprite_animation_state_when_supplied(){use sha2::{Digest,Sha256};let Ok(path)=std::env::var("XYO_SOURCE_WATER_CLASSIC_TICK")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"9DFF5125B0E462A765C33871048D09FD7BC1755035BF8D60F4E94276FF0E4A50");let mut source=Reference::open(&std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap()),None,&[]).unwrap();let sprites=NAMES.iter().map(|n|Sprite::load(&mut source,n,*n!="water_overlay").unwrap()).collect::<Vec<_>>();let custom=[(0,4),(1,2),(1,4),(2,4)];let mut count=0;let mut static_count=0;for row in std::str::from_utf8(&raw).unwrap().lines(){let v=row.split('\t').collect::<Vec<_>>();match v[0]{"A"=>{let(seq,interp)=if v[1]=="interpolate_control"{(custom.as_slice(),true)}else{let s=&sprites[NAMES.iter().position(|x|*x==v[1]).unwrap()];(s.animation.sequence.as_slice(),s.animation.interpolate)};let actual=animation_state(seq,interp,v[2].parse().unwrap());let expect=AnimationFrameState{sequence:v[3].parse().unwrap(),frame:v[4].parse().unwrap(),subframe:v[5].parse().unwrap(),duration:v[6].parse().unwrap(),needs_draw:v[7].parse().unwrap()};assert_eq!(actual,expect,"{row}");count+=1;},"STATIC"=>{assert_eq!(v[1],"water_overlay");assert_eq!(sprites[2].animation.pixels.len(),1);static_count+=1;},_=>{}}}assert_eq!((count,static_count),(805,1));println!("source_fluid_sprite_animation805_original_ticks_static_overlay_valid_interpolation_control_exact=true");}

#[test]fn original_client_frame_timer_when_supplied(){use sha2::{Digest,Sha256};let Ok(path)=std::env::var("XYO_SOURCE_WATER_FRAME_SCHEDULER")else{return};let raw=std::fs::read(path).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"1B4710EB65062B9931197F3ED1C20941E2F6467B5055AE041C4E07FE89D93F14");let mut timer=TextureClock::default();let mut n=0;for row in std::str::from_utf8(&raw).unwrap().lines().filter(|l|l.starts_with("T\t")){let v=row.split('\t').collect::<Vec<_>>();let num=|i:usize|v[i].parse::<u64>().unwrap();let flag=|i:usize|num(i)!=0;let before=timer.animation_ticks;let steps=timer.advance_frame(num(2),flag(3),!flag(5));let advanced=timer.animation_ticks!=before;timer.update_pause_state(flag(4));assert_eq!(steps as u64,num(6),"{row}");assert_eq!(advanced,flag(7),"{row}");assert_eq!(timer.animation_ticks,num(8),"{row}");assert_eq!(timer.last_ms,num(9),"{row}");assert_eq!(timer.residual.to_bits(),v[10].parse::<f32>().unwrap().to_bits(),"{row}");n+=1;}assert_eq!(n,18);println!("source_client_frame_timer18_exact_tick_false_pause_restore_frozen_catchup_one_atlas=true");}
