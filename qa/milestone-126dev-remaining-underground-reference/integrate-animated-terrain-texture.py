from pathlib import Path
def edit(path,pairs):
 p=Path(path);s=p.read_text()
 for a,b,c in pairs:
  if s.count(a)!=c:raise Exception((path,a[:80],s.count(a),c))
  s=s.replace(a,b)
 p.write_text(s)
edit('src/weather.rs',[('3b1be73762d82e02c4d0080e4ef2fbb733bfffee9f5494b2b923c3c053368d0b9','3b1be73762d82e02c4d0080e4e2fbb733bfffee9f5494b2b923c3c053368d0b9',1)])
edit('src/fluid.rs',[
 ('''        let path = format!("assets/minecraft/textures/block/{name}.png");
        let data = r.read(&path)?;''','''        let path=format!("assets/minecraft/textures/block/{name}.png");
        Self::load_path(r,&path,animated)
    }
    pub fn load_path(r:&mut crate::assets::Reference,path:&str,animated:bool)->Result<Self>{
        let data=r.read(path)?;''',1),
 ('''    pub fn cycle(&self) -> u64 {''','''    // Original SpriteContents animation state chooses a frame at each 20 Hz
    // texture tick; original interpolation uses source subframe/time fraction,
    // quantized to thousandths. CPU upload preserves the exact base-level pixels.
    pub fn interpolated_rgba(&self,tick:u64)->Vec<u8>{
      let mut t=tick%self.cycle();
      for (i,&(frame,duration))in self.sequence.iter().enumerate(){
       if t<duration as u64{
        if !self.interpolate||t==0{return self.pixels[frame].clone()}
        let next=self.sequence[(i+1)%self.sequence.len()].0;
        let mix=((t as f32/duration as f32)*1000.)as i32 as f32/1000.;
        return self.pixels[frame].iter().zip(&self.pixels[next]).map(|(&a,&b)|((a as f32*(1.-mix)+b as f32*mix).round())as u8).collect()
       }
       t-=duration as u64;
      }
      unreachable!()
    }
    pub fn cycle(&self) -> u64 {''',1)])
edit('src/assets.rs',[
 ('''pub(crate) struct Atlas {
    pub(crate) image: Vec<u8>,''','''pub(crate) struct AnimationTile{
    pub tile:usize,
    pub size:usize,
    pub source:std::sync::Arc<crate::fluid::Animation>,
    pub tint:[u8;3],
}
impl AnimationTile{
    pub fn rgba(&self,tick:u64)->Vec<u8>{
      let img=Image{width:self.source.width as usize,height:self.source.height as usize,rgba:self.source.interpolated_rgba(tick)};
      let mut out=Vec::with_capacity(self.size*self.size*4);
      for y in 0..self.size{for x in 0..self.size{
       let mut s=sample(&img,x,y,self.size);for i in 0..3{s[i]=((s[i]as f32*self.tint[i]as f32/255.).round())as u8}out.extend_from_slice(&s);
      }}
      out
    }
}
pub(crate) struct Atlas {
    pub(crate) animated:Vec<AnimationTile>,
    pub(crate) image: Vec<u8>,''',1),
 ('''    let mut images = BTreeMap::new();
    let mut size = 16;
    for layers in &tile_keys {''','''    let mut images=BTreeMap::new();
    let mut animated= BTreeMap::<String,std::sync::Arc<crate::fluid::Animation>>::new();
    let mut size=16;
    for layers in &tile_keys {''',1),
 ('''                let p = png(r.read(&l.path)?)?;
                if p.width != p.height || p.width > 256 {
                    return Err(format!(
                        "Animated or >256px texture unsupported in this cube milestone: {}",
                        l.path
                    ));
                }
                size = size.max(p.width);
                images.insert(l.path.clone(), p);''','''                let mut p=png(r.read(&l.path)?)?;
                // Resourcepack precedence is handled by Reference for both PNG
                // and optional metadata; source image must have square atlas frames.
                let has_animation=r.read(&format!("{}.mcmeta",l.path)).ok().and_then(|b|serde_json::from_slice::<Value>(&b).ok()).is_some_and(|m|m["animation"].is_object());
                if has_animation{
                    let animation=std::sync::Arc::new(crate::fluid::Animation::load_path(r,&l.path,true)?);
                    p=Image{width:animation.width as usize,height:animation.height as usize,rgba:animation.interpolated_rgba(0)};
                    animated.insert(l.path.clone(),animation);
                }
                if p.width!=p.height||p.width>256{return Err(format!("Non-square or >256px atlas frame unsupported: {}",l.path))}
                size=size.max(p.width);images.insert(l.path.clone(),p);''',1),
 ('''    let width = tile_keys.len() * size;
    let mut rgba = vec![0; width * size * 4];''','''    let mut animated_tiles=Vec::new();
    for(tile,layers)in tile_keys.iter().enumerate(){
      if layers.iter().any(|l|animated.contains_key(&l.path)){
        if layers.len()!=1{return Err("Animated layered atlas tile pending source composite".into())}
        let l=&layers[0];
        let source=animated.get(&l.path).unwrap().clone();
        animated_tiles.push(AnimationTile{tile,size,source,tint:l.tint});
      }
    }
    report.push_str(&format!("source_animated_atlas_tiles={}\\n",animated_tiles.len()));
    let width=tile_keys.len()*size;
    let mut rgba=vec![0;width*size*4];''',1),
 ('''    Ok(Atlas {
        image: rgba,''','''    Ok(Atlas {
        animated:animated_tiles,
        image: rgba,''',1)])
edit('src/render.rs',[
 ('''    tex: u32,
    hud: Option<HudTextures>,''','''    tex:u32,
    animated_atlas:Vec<assets::AnimationTile>,
    atlas_tick:std::cell::Cell<Option<u64>>,
    qa_atlas_tick:std::cell::Cell<Option<u64>>,
    hud: Option<HudTextures>,''',1),
 ('''                tex,
                hud,''','''                tex,
                animated_atlas:atlas.animated,
                atlas_tick:std::cell::Cell::new(Some(0)),
                qa_atlas_tick:std::cell::Cell::new(None),
                hud,''',1),
 ('''    pub unsafe fn draw_without_hud(&self, w: &World, p: &Player, width: i32, height: i32) {
        unsafe {''','''    pub fn set_qa_atlas_tick(&self,tick:Option<u64>){self.qa_atlas_tick.set(tick);}
    pub fn source_animated_atlas_tiles(&self)->usize{self.animated_atlas.len()}
    unsafe fn update_atlas_tick(&self,tick:u64){
      if self.atlas_tick.get()==Some(tick){return}
      self.atlas_tick.set(Some(tick));
      unsafe{
        glBindTexture(GL_TEXTURE_2D,self.tex);
        glPixelStorei(GL_UNPACK_ALIGNMENT,1);
        for tile in &self.animated_atlas{
          let rgba=tile.rgba(tick);
          glTexSubImage2D(GL_TEXTURE_2D,0,(tile.tile*tile.size)as i32,0,tile.size as i32,tile.size as i32,GL_RGBA,GL_UNSIGNED_BYTE,rgba.as_ptr().cast());
        }
      }
    }
    pub unsafe fn draw_without_hud(&self, w: &World, p: &Player, width: i32, height: i32) {
        unsafe {
            self.update_atlas_tick(self.qa_atlas_tick.get().unwrap_or(w.clock.game_time as u64));''',1)])
# Check all individual source frames and source tick interpolation without using a shader.
p=Path('src/assets.rs');s=p.read_text();s+='''
#[test]
fn original_magma_atlas_animation_when_supplied(){
 let Ok(jar)=std::env::var("XYO_REFERENCE_JAR")else{return};
 let mut r=Reference::open(std::path::Path::new(&jar),None,&[]).unwrap();
 let a=crate::fluid::Animation::load_path(&mut r,"assets/minecraft/textures/block/magma.png",true).unwrap();
 assert_eq!((a.width,a.height,a.cycle(),a.pixels.len(),a.interpolate),(16,16,24,3,true));
 assert_eq!(a.sequence,vec![(0,8),(1,8),(2,8)]);
 let raw=png(r.read("assets/minecraft/textures/block/magma.png").unwrap()).unwrap();
 assert_eq!((raw.width,raw.height),(16,48));
 for frame in 0..3{assert_eq!(a.interpolated_rgba((frame*8)as u64),raw.rgba[frame*1024..(frame+1)*1024]);}
 for frame in 0..3{for sub in 0..8{let native=a.interpolated_rgba((frame*8+sub)as u64);let t=sub as f32/8.;for i in 0..1024{let aa=raw.rgba[frame*1024+i];let bb=raw.rgba[((frame+1)%3)*1024+i];assert_eq!(native[i],(aa as f32*(1.-t)+bb as f32*t).round()as u8);}}}
 assert_eq!(a.interpolated_rgba(24),a.interpolated_rgba(0));
 println!("source_magma_texture_frames=3 duration=8 tick_cycle=24 rgba_component_samples=24576 source_interpolation=true");
}
''';p.write_text(s)
# Actual source magma visible screenshot and frame interpolation sample.
p=Path('src/main.rs');s=p.read_text()
needle='''            renderer.draw(&w, &cam, 1280, 720);
            Renderer::capture(&dir.join(format!("native-underground-{label}.bmp")), 1280, 720)'''
assert s.count(needle)==1
s=s.replace(needle,'''            renderer.set_qa_atlas_tick(Some(0));
            renderer.draw(&w,&cam,1280,720);
            Renderer::capture(&dir.join(format!("native-underground-{label}.bmp")),1280,720)''')
needle='''            let file = dir.join(format!("native-underground-{label}.xyo"));'''
assert s.count(needle)==1
s=s.replace(needle,'''            if label=="magma"{
                assert!(renderer.source_animated_atlas_tiles()>0);
                renderer.set_qa_atlas_tick(Some(4));renderer.draw(&w,&cam,1280,720);
                Renderer::capture(&dir.join("native-underground-magma-interpolated.bmp"),1280,720).map_err(|e|e.to_string())?;
                renderer.set_qa_atlas_tick(Some(8));renderer.draw(&w,&cam,1280,720);
                Renderer::capture(&dir.join("native-underground-magma-frame1.bmp"),1280,720).map_err(|e|e.to_string())?;
                let a=fs::read(dir.join("native-underground-magma.bmp")).map_err(|e|e.to_string())?;
                let b=fs::read(dir.join("native-underground-magma-interpolated.bmp")).map_err(|e|e.to_string())?;
                let c=fs::read(dir.join("native-underground-magma-frame1.bmp")).map_err(|e|e.to_string())?;
                let diff=|a:&[u8],b:&[u8]|a.iter().zip(b).filter(|(x,y)|x!=y).count();
                assert!(diff(&a,&b)>0&&diff(&b,&c)>0);
                report+=&format!("actual_source_magma_animated_tiles={} changed_bytes_0_4={} changed_bytes_4_8={}\\n",renderer.source_animated_atlas_tiles(),diff(&a,&b),diff(&b,&c));
            }
            renderer.set_qa_atlas_tick(None);
            let file = dir.join(format!("native-underground-{label}.xyo"));''')
p.write_text(s)
