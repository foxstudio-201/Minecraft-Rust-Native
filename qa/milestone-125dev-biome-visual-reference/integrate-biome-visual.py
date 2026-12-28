from pathlib import Path
import sys
q=Path('qa/milestone-125dev-biome-visual-reference')
dry='--dry-run' in sys.argv
out={}
def read(p):return Path(p).read_text(encoding='utf-8-sig')
def write(p,s):
 out[p]=s
 if not dry:Path(p).write_text(s,encoding='utf-8')
def rep(s,a,b,n=1):
 assert s.count(a)>=n,(a,s.count(a))
 return s.replace(a,b,n)
s=read(q/'biome-visual-stage.rs')+'\n'+read(q/'biome-visual-runtime-stage.rs')+'\n'+read(q/'combined-layer-test.rs')+'\n'+read(q/'biome-visual-probe-stage.rs')
s=rep(s,'pub struct BiomeVisualCache{center:Option<[i32;3]>,samples:Vec<(String,BiomeVisual)>}','pub struct BiomeVisualCache{center:Option<[i32;3]>,samples:Vec<(String,BiomeVisual)>,pub rebuilds:usize}')
s=rep(s,'Self{center:None,samples:Vec::new()}','Self{center:None,samples:Vec::new(),rebuilds:0}')
s=rep(s,'self.center=Some(center);','self.center=Some(center);self.rebuilds+=1;')
write('src/biome_visual.rs',s)
s=read('src/environment.rs')
s=rep(s,'fn color_value(v: &Value) -> Result<[f32; 3]> {','pub(crate) fn source_rgb(v:&Value)->Result<[f32;3]>{color_value(v)}\nfn color_value(v: &Value) -> Result<[f32; 3]> {')
s=rep(s,'pub struct SkyEnvironment {\n    base: [SkyAttributes; 3],','pub struct SkyEnvironment {\n    base: [SkyAttributes; 3],\n    biome_profiles:crate::biome_visual::BiomeVisualProfiles,')
s=rep(s,'            base: base.try_into().map_err(|_| "Sky dimension count")?,','            base: base.try_into().map_err(|_| "Sky dimension count")?,\n            biome_profiles:crate::biome_visual::BiomeVisualProfiles::load(r)?,')
s=rep(s,'''        let mut a = *self.base.get(dim).ok_or("Unknown sky dimension")?;
        if dim != 0 {
            return Ok(a);
        }
        let sky = self.sky.at(tick);''','''        let a = *self.base.get(dim).ok_or("Unknown sky dimension")?;
        self.sample_base(dim,a,tick,rain,thunder)
    }
    /// Original static dimension+biome spatial layer before day/timeline and weather.
    pub fn sample_world(&self,w:&crate::world::World,cache:&mut crate::biome_visual::BiomeVisualCache,camera:[f64;3],tick:i64,rain:f32,thunder:f32)->Result<SkyAttributes>{
        let b=cache.sample(w,camera,&self.biome_profiles)?;
        let mut a=self.base[0];a.sky=b.sky;a.fog=b.fog;
        self.sample_base(0,a,tick,rain,thunder)
    }
    fn sample_base(&self,dim:usize,mut a:SkyAttributes,tick:i64,rain:f32,thunder:f32)->Result<SkyAttributes>{
        if dim!=0{return Ok(a)}
        let sky = self.sky.at(tick);''')
write('src/environment.rs',s)
s=read('src/main.rs')
s=rep(s,'mod anvil;','mod anvil;\nmod biome_visual;')
s=rep(s,'    last_weather: Option<(u32, u32)>,','    last_weather: Option<(u32, u32)>,\n    biome_visual:biome_visual::BiomeVisualCache,\n    visual_probe:biome_visual::BiomeVisualProbe,\n    visual_clock_key:Option<(i64,i64)>,')
s=rep(s,'            last_weather: None,','            last_weather: None,\n            biome_visual:biome_visual::BiomeVisualCache::new(),\n            visual_probe:biome_visual::BiomeVisualProbe::new(),\n            visual_clock_key:None,')
s=rep(s,'            renderer.set_proof_sky(Some(sky.sample(0, t, rain, thunder)?), moon.phase(t), rain);\n','')
s=rep(s,'''        if self.revision != w.revision {
            renderer.update_proof_lighting(w, false)?;
            self.revision = w.revision;
        }
        Ok(())''','''        if self.revision != w.revision {
            renderer.update_proof_lighting(w, false)?;
            self.revision = w.revision;
        }
        // Original EnvironmentAttributeProbe caches the first value in a game tick,
        // then interpolates last->current at render partial. The source WeatherAccess
        // uses full-tick precipitation for its environment layer. A manual native QA
        // time jump in the same game tick resets just this color probe.
        let gt=w.clock.game_time;
        if self.visual_clock_key.is_some_and(|(old_game,old_day)|old_game==gt&&old_day!=t){self.visual_probe=biome_visual::BiomeVisualProbe::new();}
        self.visual_clock_key=Some((gt,t));
        let (r,t_h)=w.weather.sample(1.);
        let colors=self.visual_probe.sample(gt,partial,||{let a=sky.sample_world(w,&mut self.biome_visual,p.eye().map(f64::from),t,r,t_h)?;Ok(biome_visual::BiomeVisual{sky:a.sky,fog:a.fog})})?;
        let mut visual=sky.sample(0,t,rain,thunder)?;visual.sky=colors.sky;visual.fog=colors.fog;
        renderer.set_proof_sky(Some(visual),moon.phase(t),rain);
        Ok(())''')
s=rep(s,'let state = source_sky.sample(0, rain_scene.clock.total, rain_level, thunder_level)?;', '''let state=source_sky.sample_world(&rain_scene,&mut biome_visual::BiomeVisualCache::new(),rain_camera.eye().map(f64::from),rain_scene.clock.total,rain_level,thunder_level)?;''')
s=rep(s,'''                        let count = renderer.stats();
                        source_scene.clock.total = 18000;''','''                        let count = renderer.stats();
                        let current=source_sky.sample_world(&source_scene,&mut biome_visual::BiomeVisualCache::new(),source_camera.eye().map(f64::from),6000,0.,0.)?;
                        let old=source_sky.sample(0,6000,0.,0.)?;
                        assert_ne!(current.sky,old.sky,"Source Badlands color must differ from fallback plains");
                        renderer.set_proof_sky(Some(old),moon.phase(6000),0.);
                        renderer.draw(&source_scene,&source_camera,1280,720);
                        Renderer::capture(&dir.join("native-biome-old-plains-sky.bmp"),1280,720).map_err(|e|e.to_string())?;
                        live.refresh(&mut renderer,&mut source_scene,&source_camera,env,source_sky,moon)?;
                        renderer.draw(&source_scene,&source_camera,1280,720);
                        Renderer::capture(&dir.join("native-biome-source-badlands-sky.bmp"),1280,720).map_err(|e|e.to_string())?;
                        assert_ne!(fs::read(dir.join("native-biome-old-plains-sky.bmp")).map_err(|e|e.to_string())?,fs::read(dir.join("native-biome-source-badlands-sky.bmp")).map_err(|e|e.to_string())?);
                        assert_eq!(renderer.stats(),count);
                        fs::write(dir.join("native-biome-visual-proof.txt"),format!("source_actual_normal_biome=true\\noriginal_source_sky={:?}\\nold_plains_sky={:?}\\nsource_actual_fog={:?}\\nsame_tick_same_geometry=true\\nsource_visual_pixels_changed=true\\nprobe_rebuilds={}\\n",current.sky,old.sky,current.fog,live.biome_visual.rebuilds)).map_err(|e|e.to_string())?;
                        source_scene.clock.total = 18000;''')
write('src/main.rs',s)
print('Dry run matched' if dry else 'Integrated',list(out))
