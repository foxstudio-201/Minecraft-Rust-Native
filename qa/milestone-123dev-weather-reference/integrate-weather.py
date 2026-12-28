from pathlib import Path
def read(f):return Path(f).read_text(encoding="utf-8")
def write(f,s):Path(f).write_text(s,encoding="utf-8")
def rep(a,b,n=1):
 global s
 assert s.count(a)>=n,(a,s.count(a))
 s=s.replace(a,b,n)
q="qa/milestone-123dev-weather-reference/"
write("src/weather.rs",read(q+"weather-stage.rs").lstrip("\ufeff")+"\n"+read(q+"weather-runtime-stage.rs").lstrip("\ufeff"))
f="src/worldgen.rs";s=read(f)+"\n"+read(q+"precipitation-runtime-stage.rs").lstrip("\ufeff")
# use the existing verified simplex/frozen noise, not a duplicate implementation.
s=s.replace("pub struct PrecipitationProfiles{profiles:BTreeMap<","pub struct PrecipitationProfiles{profiles:std::collections::BTreeMap<").replace("    let mut profiles=BTreeMap::new();\n    for path in r.base_biome_paths()","    let mut profiles=std::collections::BTreeMap::new();\n    for path in r.base_biome_paths()")
write(f,s)
f="src/assets.rs";s=read(f)
rep("    pub(crate) fn base_recipe_paths(&self)",'''    pub(crate) fn base_biome_paths(&self)->Vec<String>{
        self.names.iter().filter(|n|n.starts_with("data/minecraft/worldgen/biome/")&&n.ends_with(".json")).cloned().collect()
    }
    pub(crate) fn base_recipe_paths(&self)''')
write(f,s)
f="src/lightblocks.rs";s=read(f);rep("fn parse_state(key: &str)","pub(crate) fn parse_state(key: &str)");write(f,s)
f="src/world.rs";s=read(f)
rep("    pub clock: crate::clock::Clock,","    pub clock: crate::clock::Clock,\n    pub weather:crate::weather::Weather,\n    pub weather_rng:crate::weather::LegacyWeatherRng,")
rep("            clock: Default::default(),","            clock: Default::default(),\n            weather:Default::default(),\n            weather_rng:crate::weather::LegacyWeatherRng::seeded(seed),")
rep("    pub fn min_y(&self)",'''    pub fn tick_environment(&mut self){
        self.clock.tick();
        self.weather.tick(true,true,&mut self.weather_rng);
    }
    pub fn min_y(&self)''')
rep('''        let with_clock = self.clock != crate::clock::Clock::default();''','''        let with_weather=self.weather!=crate::weather::Weather::default();
        let with_clock = self.clock != crate::clock::Clock::default()||with_weather;''')
rep('''            if with_clock {
                if self.flat.is_some() { 73 } else { 72 }''','''            if with_weather {if self.flat.is_some(){75}else{74}}
            else if with_clock {
                if self.flat.is_some() { 73 } else { 72 }''')
rep('''        if with_clock {
            s.push_str(&self.clock.encode());
        }''','''        if with_clock {
            s.push_str(&self.clock.encode());
        }
        if with_weather{s.push_str(&self.weather.encode(self.weather_rng));}''')
rep('''        let with_clock = matches!(
            raw_header,
            Some("XYO_VOXEL_WORLD 72") | Some("XYO_VOXEL_WORLD 73")
        );''','''        let with_weather=matches!(raw_header,Some("XYO_VOXEL_WORLD 74")|Some("XYO_VOXEL_WORLD 75"));
        let with_clock = with_weather||matches!(
            raw_header,
            Some("XYO_VOXEL_WORLD 72") | Some("XYO_VOXEL_WORLD 73")
        );''')
# mapping header lines are formatted across separate pipes.
s=s.replace('| Some("XYO_VOXEL_WORLD 72")','| Some("XYO_VOXEL_WORLD 72") | Some("XYO_VOXEL_WORLD 74")').replace('| Some("XYO_VOXEL_WORLD 73") =>','| Some("XYO_VOXEL_WORLD 73") | Some("XYO_VOXEL_WORLD 75") =>')
rep('''        if with_clock {
            w.clock =
                crate::clock::Clock::decode(it.next().ok_or_else(invalid)?).ok_or_else(invalid)?;
        }''','''        if with_clock {
            w.clock =
                crate::clock::Clock::decode(it.next().ok_or_else(invalid)?).ok_or_else(invalid)?;
        }
        if with_weather{(w.weather,w.weather_rng)=crate::weather::Weather::decode(it.next().ok_or_else(invalid)?).ok_or_else(invalid)?;}''')
s+='''

#[test]
fn source_weather_save_and_prepare(){
 let mut w=World::new(2641);
 w.weather.raining=true;w.weather.thundering=true;
 for _ in 0..47{w.tick_environment();}
 assert!(w.weather.rain>0.&&w.weather.rain<1.);
 let f=std::env::temp_dir().join(format!("xyocraft-weather-save-{}.xyo",std::process::id()));
 w.save(&f,&w.spawn()).unwrap();
 let (mut restored,_)=World::restore(&f).unwrap();
 assert_eq!(restored.clock,w.clock);
 assert_eq!(restored.weather_rng,w.weather_rng);
 let mut expected=w.weather;expected.prepare();
 assert_eq!(restored.weather,expected);
 let mut rng=w.weather_rng;
 for _ in 0..300{expected.tick(true,true,&mut rng);restored.tick_environment();assert_eq!(expected,restored.weather);assert_eq!(rng,restored.weather_rng);}
 std::fs::remove_file(f).unwrap();
}
'''
write(f,s)
f="src/render.rs";s=read(f)
rep("    celestial_textures: Option<[u32; 9]>,","    celestial_textures: Option<[u32; 9]>,\n    weather_assets:Option<crate::weather::WeatherAssets>,\n    weather_textures:Option<[u32;2]>,\n    weather_frame:Option<crate::weather::WeatherFrame>,")
rep("                celestial_textures: None,","                celestial_textures: None,\n                weather_assets:None,\n                weather_textures:None,\n                weather_frame:None,")
rep("    pub fn set_fluid_visuals(&mut self",'''    pub unsafe fn load_weather(&mut self,assets:crate::weather::WeatherAssets){
        unsafe{
            self.weather_textures=Some(assets.images.each_ref().map(|image|{
                let t=upload(image);glBindTexture(GL_TEXTURE_2D,t);
                glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,GL_REPEAT as i32);
                glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,GL_REPEAT as i32);
                t
            }));
        }
        self.weather_assets=Some(assets);
    }
    pub fn prepare_weather(&mut self,w:&World,p:&Player,partial:f32)->Result<(),String>{
        self.weather_frame=None;
        if w.weather.sample(partial).0<=0.{return Ok(())}
        let Some(assets)=self.weather_assets.as_ref()else{return Ok(())};
        let light=self.proof_lighting.as_ref().ok_or("Source weather requires source light volume")?;
        self.weather_frame=Some(crate::weather::world_frame(w,p.eye(),partial,10,&assets.profiles,&assets.motion_blocking,light)?);
        Ok(())
    }
    pub fn weather_counts(&self)->([usize;2],usize,usize){
        self.weather_frame.as_ref().map(|f|(f.counts,f.skipped_none,f.roof_skipped)).unwrap_or(([0,0],0,0))
    }
    unsafe fn draw_weather(&self,eye:[f32;3]){
        let (Some(textures),Some(frame),Some(light))=(self.weather_textures,self.weather_frame.as_ref(),self.proof_lighting.as_ref())else{return};
        unsafe{
            // Exact original column geometry/color/light, composited by the current native
            // transparent path until the original order-independent transparency is ported.
            glPushMatrix();glTranslatef(eye[0],eye[1],eye[2]);
            glEnable(GL_DEPTH_TEST);glDepthMask(0);glEnable(GL_BLEND);
            glBlendFunc(GL_SRC_ALPHA,GL_ONE_MINUS_SRC_ALPHA);glDisable(GL_CULL_FACE);
            glDisable(GL_ALPHA_TEST);glEnable(GL_TEXTURE_2D);glEnable(GL_FOG);
            for (i,vertices) in frame.meshes.iter().enumerate(){
                glBindTexture(GL_TEXTURE_2D,textures[i]);
                glBegin(GL_QUADS);
                for v in vertices{
                    let rgb=light.sample_color(v.light,1.,1.);
                    glColor4f(rgb[0],rgb[1],rgb[2],(v.color>>24) as f32/255.);
                    glTexCoord2f(v.uv[0],v.uv[1]);glVertex3f(v.p[0],v.p[1],v.p[2]);
                }
                glEnd();
            }
            glDisable(GL_TEXTURE_2D);glDisable(GL_BLEND);glDisable(GL_FOG);
            glDepthMask(1);glColor4f(1.,1.,1.,1.);glPopMatrix();
        }
    }
    pub fn set_fluid_visuals(&mut self''')
# draw weather in world scene before block selection line, after transparency.
rep('''            if let Some((pos, _)) = w.ray(eye, p.direction(), 5.0) {''','''            self.draw_weather(eye);
            if let Some((pos, _)) = w.ray(eye, p.direction(), 5.0) {''')
# clear weather frame when changing source world/lighting (but not every table update).
rep('''        self.proof_lighting = lights;
        self.mesh.clear();''','''        self.proof_lighting = lights;
        self.weather_frame=None;
        self.mesh.clear();''')
write(f,s)
f="src/main.rs";s=read(f)
rep("mod world;","mod world;\nmod weather;")
rep("        let mut celestial_images = None;","        let mut celestial_images = None;\n        let mut weather_assets=None;")
rep("            fluid_visuals = Some(render::FluidVisuals::load(&mut reference)?);","            fluid_visuals = Some(render::FluidVisuals::load(&mut reference)?);\n            if runtime_profiles.is_some()||is_proof{weather_assets=Some(weather::WeatherAssets::load(&mut reference,&weather::WeatherAssets::source_file()?)?);}")
rep("        renderer.set_fluid_visuals(fluid_visuals);","        renderer.set_fluid_visuals(fluid_visuals);\n        if let Some(assets)=weather_assets{renderer.load_weather(assets);}")
# Two actual gameplay tick loops, not QA's exact clock source fixture.
s=s.replace("                            w.clock.tick();","                            w.tick_environment();")
# In death path, update weather frame at the actual interpolation fraction before rendering.
rep('''                        renderer.sync(&mut w, &p);
                        renderer.draw(&w, &p, width, height);''','''                        renderer.sync(&mut w, &p);
                        renderer.prepare_weather(&w,&p,(death_clock/0.05).clamp(0.,1.) as f32)?;
                        renderer.draw(&w, &p, width, height);''')
rep('''                    renderer.draw(&w, &render_player, width, height);''','''                    renderer.prepare_weather(&w,&render_player,t as f32)?;
                    renderer.draw(&w, &render_player, width, height);''')
# Extend source runtime helper to weather interpolation; keep original clear-weather QA signature.
a=s.index("struct LiveEnvironment");tail=s[a:]
tail=tail.replace("    clock_tick: Option<i64>,","    clock_tick: Option<i64>,\n    last_weather:Option<(u32,u32)>,").replace("            clock_tick: None,","            clock_tick: None,\n            last_weather:None,")
old='''    fn refresh(
        &mut self,
        renderer: &mut Renderer,
        w: &mut World,
        p: &Player,
        env: &environment::Environment,
        sky: &environment::SkyEnvironment,
        moon: &stars::MoonTimeline,
    ) -> Result<(), String> {'''
new='''    fn refresh(&mut self,renderer:&mut Renderer,w:&mut World,p:&Player,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{self.refresh_at(renderer,w,p,env,sky,moon,1.)}
    fn refresh_at(
        &mut self,renderer:&mut Renderer,w:&mut World,p:&Player,
        env:&environment::Environment,sky:&environment::SkyEnvironment,
        moon:&stars::MoonTimeline,partial:f32
    )->Result<(),String>{'''
assert old in tail
tail=tail.replace(old,new)
tail=tail.replace("        if moved || self.clock_tick != Some(t) {","        let (rain,thunder)=w.weather.sample(partial);\n        let history=(rain.to_bits(),thunder.to_bits());\n        if moved || self.clock_tick != Some(t) || self.last_weather != Some(history) {")
tail=tail.replace("env.sample(0, t, 0., 0.)?","env.sample(0,t,rain,thunder)?").replace("sky.sample(0, t, 0., 0.)?","sky.sample(0,t,rain,thunder)?").replace("moon.phase(t), 0.","moon.phase(t),rain")
tail=tail.replace("            self.clock_tick = Some(t);","            self.clock_tick = Some(t);\n            self.last_weather=Some(history);")
s=s[:a]+tail
# Preserve exact interpolated weather light values in render paths, not just whole tick endpoints.
idx=s.index("let mut live_environment")
head=s[:idx];tail=s[idx:]
# method occurrences in actual loop only
tail=tail.replace("runtime.refresh(","runtime.refresh_at(")
anchor='''                            moon_source.as_ref().ok_or("Missing source moon")?,
                        )?;'''
# formatting has variable indentation; add extra parameter directly to each specific actual call
count=tail.count('moon_source.as_ref().ok_or("Missing source moon")?,')
assert count==2,count
pos=tail.index('moon_source.as_ref().ok_or("Missing source moon")?,')
end=pos+len('moon_source.as_ref().ok_or("Missing source moon")?,')
tail=tail[:end]+'\n                                (death_clock/0.05).clamp(0.,1.) as f32,'+tail[end:]
pos=tail.index('moon_source.as_ref().ok_or("Missing source moon")?,',end+50)
end=pos+len('moon_source.as_ref().ok_or("Missing source moon")?,')
tail=tail[:end]+'\n                            (water_accumulator/0.05).clamp(0.,1.) as f32,'+tail[end:]
s=head+tail
write(f,s)
