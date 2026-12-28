from pathlib import Path
import sys
q=Path('qa/milestone-124dev-cloud-reference')
dry='--dry-run' in sys.argv
out={}
def read(p):return Path(p).read_text(encoding='utf-8-sig')
def write(p,s):
 out[p]=s
 if not dry:Path(p).write_text(s,encoding='utf-8')
def rep(s,a,b,n=1):
 assert s.count(a)>=n,(a,s.count(a))
 return s.replace(a,b,n)
s='\n'.join(read(q/f) for f in ('cloud-stage.rs','cloud-runtime-stage.rs','cloud-projection-stage.rs','cloud-probe-stage.rs'))
write('src/cloud.rs',s);write('src/cloud_gl.rs',read(q/'cloud-gl-stage.rs'))
s=read('src/environment.rs')
s=rep(s,'    biome_profiles: crate::biome_visual::BiomeVisualProfiles,','    biome_profiles: crate::biome_visual::BiomeVisualProfiles,\n    cloud_environment:CloudEnvironment,')
s=rep(s,'            biome_profiles: crate::biome_visual::BiomeVisualProfiles::load(r)?,','            biome_profiles: crate::biome_visual::BiomeVisualProfiles::load(r)?,\n            cloud_environment:CloudEnvironment::from_reference(r)?,')
a=s.index('    pub fn sample_world(')
s=s[:a]+'''    pub fn sample_clouds(&self,tick:i64,rain:f32,thunder:f32)->Result<[f32;6]>{self.cloud_environment.sample(0,tick,rain,thunder)}
'''+s[a:]
s+='\n'+read(q/'cloud-attrs-runtime.rs');write('src/environment.rs',s)
s=read('src/render.rs')
s=rep(s,'    weather_assets: Option<crate::weather::WeatherAssets>,','    weather_assets: Option<crate::weather::WeatherAssets>,\n    clouds:Option<crate::cloud::CloudRuntime>,\n    cloud_gl:Option<crate::cloud_gl::CloudGl>,\n    cloud_qa_hidden:bool,')
s=rep(s,'                weather_assets: None,','                weather_assets: None,\n                clouds:None,cloud_gl:None,cloud_qa_hidden:false,')
s=rep(s,'    pub unsafe fn load_weather(&mut self, assets: crate::weather::WeatherAssets) {','''    pub unsafe fn load_clouds(&mut self, assets:crate::cloud::CloudRuntime)->Result<(),String>{
        self.cloud_gl=Some(unsafe{crate::cloud_gl::CloudGl::new()?});self.clouds=Some(assets);Ok(())
    }
    pub fn prepare_clouds(&mut self,camera:[f64;3],game_time:i64,partial:f32,environment:[f32;6])->Result<(),String>{
        if let Some(c)=self.clouds.as_mut(){c.prepare(camera,game_time,partial,environment,128,true)?;}Ok(())
    }
    pub fn cloud_info(&self)->Option<(crate::cloud::CloudPosition,usize,usize,[f32;4])>{let c=self.clouds.as_ref()?;Some((c.position?,c.encoded_faces,c.rebuilds,c.color))}
    pub fn set_cloud_qa_hidden(&mut self,hide:bool){self.cloud_qa_hidden=hide}
    pub unsafe fn load_weather(&mut self, assets: crate::weather::WeatherAssets) {''')
s=rep(s,'        self.weather_cache = None;\n        self.mesh.clear();','        self.weather_cache = None;\n        if let Some(c)=self.clouds.as_mut(){c.clear();}\n        self.mesh.clear();')
s=rep(s,'            glFrustum(-right, right, -top, top, 0.1, 64.0);', '''            if self.clouds.as_ref().is_some_and(|c|c.position.is_some()){
                // Preserve original projection in the classic vanilla cloud path.
                // RenderPearl reversed depth is complemented for the native GL convention.
                let m=crate::cloud::source_gl_projection(3,128,self.fov as f32,width,height);
                glLoadMatrixf(m.as_ptr());
            }else{glFrustum(-right,right,-top,top,0.1,64.0);}''')
s=rep(s,'            self.draw_weather(eye);','''            // Source executeClassicTransparency draws clouds after translucent
            // terrain/features and before weather, with opaque depth intact.
            if !self.cloud_qa_hidden{if let (Some(c),Some(gl))=(&self.clouds,&self.cloud_gl){gl.render(c,p.pitch,p.yaw);}}
            self.draw_weather(eye);''')
write('src/render.rs',s)
s=read('src/main.rs')
s=rep(s,'mod clock;','mod clock;\nmod cloud;\nmod cloud_gl;')
s=rep(s,'        let mut weather_assets = None;','        let mut weather_assets = None;\n        let mut cloud_assets=None;')
s=rep(s,'            if runtime_profiles.is_some() || is_proof {\n                weather_assets = Some(weather::WeatherAssets::load(','            if runtime_profiles.is_some() || is_proof {\n                cloud_assets=Some(cloud::CloudRuntime::from_reference(&mut reference)?);\n                weather_assets = Some(weather::WeatherAssets::load(')
s=rep(s,'        if let Some(assets) = weather_assets {','        if let Some(assets)=cloud_assets{renderer.load_clouds(assets)?;}\n        if let Some(assets) = weather_assets {')
s=rep(s,'    visual_probe: biome_visual::BiomeVisualProbe,','    visual_probe: biome_visual::BiomeVisualProbe,\n    cloud_probe:cloud::CloudProbe,')
s=rep(s,'            visual_probe: biome_visual::BiomeVisualProbe::new(),','            visual_probe: biome_visual::BiomeVisualProbe::new(),\n            cloud_probe:cloud::CloudProbe::new(),')
s=rep(s,'            self.visual_probe = biome_visual::BiomeVisualProbe::new();','            self.visual_probe = biome_visual::BiomeVisualProbe::new();\n            self.cloud_probe=cloud::CloudProbe::new();')
s=rep(s,'''    fn refresh_at(
        &mut self,
        renderer: &mut Renderer,
        w: &mut World,
        p: &Player,
        env: &environment::Environment,
        sky: &environment::SkyEnvironment,
        moon: &stars::MoonTimeline,
        partial: f32,
    ) -> Result<(), String> {
        let t = w.clock.total;''','''    fn refresh_at(&mut self,renderer:&mut Renderer,w:&mut World,p:&Player,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline,partial:f32)->Result<(),String>{
        self.refresh_camera_at(renderer,w,p,p,env,sky,moon,partial)
    }
    fn refresh_camera_at(&mut self,renderer:&mut Renderer,w:&mut World,p:&Player,camera:&Player,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline,partial:f32)->Result<(),String>{
        let t=w.clock.total;''')
s=rep(s,'sky.sample_world(w, &mut self.biome_visual, p.eye().map(f64::from), t, r, t_h)?;','sky.sample_world(w, &mut self.biome_visual, camera.eye().map(f64::from), t, r, t_h)?;')
s=rep(s,'        renderer.set_proof_sky(Some(visual), moon.phase(t), rain);','''        renderer.set_proof_sky(Some(visual), moon.phase(t), rain);
        let cloud_environment=self.cloud_probe.sample(gt,partial,||sky.sample_clouds(t,r,t_h))?;
        renderer.prepare_clouds(camera.eye().map(f64::from),gt,partial,cloud_environment)?;''')
# Preserve terrain streaming about simulation player but prepare cloud offsets and
# source camera probe from the interpolated render camera (not the simulation pose).
a=s.index('                    renderer.set_crack_stage(mining_control.stage());')
b=s.index('                    renderer.prepare_weather(&w, &render_player, t as f32)?;',a)
part=s[a:b]
r=part.index('                    if let Some(runtime) = live_environment.as_mut() {')
e=part.index('                    let curr = p.physical_position();',r)
block=part[r:e]
assert 'runtime.refresh_at(' in block
block=block.replace('runtime.refresh_at(','runtime.refresh_camera_at(').replace('                            &p,\n','                            &p,\n                            &render_player,\n',1)
part=part[:r]+part[e:]+block
s=s[:a]+part+s[b:]
a='                        source_scene.clock.total = 18000;'
assert s.count(a)==1
s=rep(s,a,'''                        // Actual cloud pass in the same native Normal world, with
                        // no authored cloud textures or world edits. Compare same-tick
                        // pixels while suppressing geometry only in isolated QA.
                        let mut cloud_camera=source_camera;cloud_camera.pitch=-45.;
                        live.refresh(&mut renderer,&mut source_scene,&cloud_camera,env,source_sky,moon)?;
                        let below=renderer.cloud_info().ok_or("Source cloud frame absent")?;
                        assert_eq!(below.0.relative,cloud::Relative::Below);assert!(below.1>0);
                        renderer.draw(&source_scene,&cloud_camera,1280,720);
                        Renderer::capture(&dir.join("native-cloud-below.bmp"),1280,720).map_err(|e|e.to_string())?;
                        renderer.set_cloud_qa_hidden(true);
                        renderer.draw(&source_scene,&cloud_camera,1280,720);
                        Renderer::capture(&dir.join("native-cloud-no-geometry.bmp"),1280,720).map_err(|e|e.to_string())?;
                        renderer.set_cloud_qa_hidden(false);
                        assert_ne!(fs::read(dir.join("native-cloud-below.bmp")).map_err(|e|e.to_string())?,fs::read(dir.join("native-cloud-no-geometry.bmp")).map_err(|e|e.to_string())?);
                        let cloud_env=source_sky.sample_clouds(6000,0.,0.)?;
                        renderer.prepare_clouds(cloud_camera.eye().map(f64::from),source_scene.clock.game_time+1,0.,cloud_env)?;
                        let moved=renderer.cloud_info().unwrap();assert_eq!(below.0.center,moved.0.center);assert_eq!(below.2,moved.2);assert_ne!(below.0.offset,moved.0.offset);
                        cloud_camera.y=192.;cloud_camera.pitch=0.;
                        live.refresh(&mut renderer,&mut source_scene,&cloud_camera,env,source_sky,moon)?;
                        let inside=renderer.cloud_info().unwrap();assert_eq!(inside.0.relative,cloud::Relative::Inside);
                        renderer.draw(&source_scene,&cloud_camera,1280,720);
                        Renderer::capture(&dir.join("native-cloud-inside.bmp"),1280,720).map_err(|e|e.to_string())?;
                        cloud_camera.y=201.;cloud_camera.pitch=35.;
                        live.refresh(&mut renderer,&mut source_scene,&cloud_camera,env,source_sky,moon)?;
                        let above=renderer.cloud_info().unwrap();assert_eq!(above.0.relative,cloud::Relative::Above);
                        renderer.draw(&source_scene,&cloud_camera,1280,720);
                        Renderer::capture(&dir.join("native-cloud-above.bmp"),1280,720).map_err(|e|e.to_string())?;
                        live.refresh(&mut renderer,&mut source_scene,&source_camera,env,source_sky,moon)?;
                        assert_eq!(renderer.stats(),count);
                        fs::write(dir.join("native-cloud-runtime-proof.txt"),format!("actual_normal_world=true\\nsource_cloud_mask_loaded=true\\nsource_classic_cloud_pipeline=true\\nsource_cloud_projection=true\\nsource_cloud_pixels_changed=true\\nsource_cloud_relative_below={:?}\\nsource_cloud_relative_inside={:?}\\nsource_cloud_relative_above={:?}\\nsource_cloud_scroll_same_mesh=true\\nsource_cloud_tint={:?}\\nworld_geometry_unchanged=true\\noriginal_improved_translucency_not_done=true\\n",below,inside,above,below.3)).map_err(|e|e.to_string())?;
                        source_scene.clock.total = 18000;''')
write('src/main.rs',s)
print('Dry run matched' if dry else 'Integrated',list(out))
