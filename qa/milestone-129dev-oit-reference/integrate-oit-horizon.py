from pathlib import Path
p=Path('src/main.rs');s=p.read_text()
a='        // Focused source cloud GPU proof uses the same real runtime helper as full regression.';assert s.count(a)==1
s=s.replace(a,'''        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_OIT_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;
            let sky=sky_source.as_ref().ok_or("Source sky missing")?;
            let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            oit_horizon_proof(&cfg,&mut renderer,dir,env,sky,moon)?;
            fs::write(dir.join("oit-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;
            return Ok(());
        }
'''+a)
a='unsafe fn atmosphere_gpu_proof(';assert s.count(a)==1
s=s.replace(a,'''// Controlled actual Normal source world QA: original terrain/resources/camera; a
// deliberately marked stone wall at the source fog transition provides cloud-depth overlap.
// This does not claim an original Java world screenshot or natural mountain placement.
unsafe fn oit_horizon_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{
 unsafe{
 let mut world=new_normal_world(cfg,2641)?;
 let mut camera=world.spawn();camera.x=1417.5;camera.z=2350.5;camera.y=192.;camera.yaw=0.;camera.pitch=0.;camera.motion_position=None;
 world.clock.total=6000;world.stream(camera.x,camera.z,3);
 let mut placed=0;
 for z in [2304]{for x in 1388..=1445{for y in 190..=197{if world.set((x,y,z),STONE){placed+=1;}}}}
 let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);
 live.refresh(renderer,&mut world,&camera,env,sky,moon)?;renderer.sync(&mut world,&camera);
 let count=renderer.stats();let cloud=renderer.cloud_info().ok_or("Source cloud missing")?;let frame=renderer.atmosphere_info().ok_or("Source sky fog missing")?;
 for (name,improved,trans) in [("native-oit-fog-off",false,false),("native-oit-sky-only",true,false),("native-oit-both",true,true),("native-oit-transparency-only",false,true)]{
  renderer.set_improved_fog(improved);renderer.set_improved_transparency(trans);renderer.draw(&world,&camera,1280,720);
  if let Some(e)=renderer.source_oit_error(){return Err(e)}
  assert_eq!(renderer.source_oit_active(),trans);assert_eq!(renderer.stats(),count);assert_eq!(renderer.cloud_info().unwrap(),cloud);
  Renderer::capture(&dir.join(format!("{name}.bmp")),1280,720).map_err(|e|e.to_string())?;
 }
 renderer.set_improved_fog(true);renderer.set_improved_transparency(true);renderer.draw(&world,&camera,1280,720);
 let d=renderer.source_oit_diagnostics()?;
 if d.cloud_pixels==0||d.clouds_behind_opaque==0||d.accumulated_pixels==0||d.bins_pixels==0{return Err(format!("Controlled OIT horizon missing cloud/terrain overlap {d:?}"))}
 let read=|name:&str|fs::read(dir.join(format!("{name}.bmp"))).map_err(|e|e.to_string());
 let a=read("native-oit-fog-off")?;let b=read("native-oit-sky-only")?;let c=read("native-oit-both")?;let t=read("native-oit-transparency-only")?;
 let diff=|a:&[u8],b:&[u8]|a.iter().zip(b).filter(|(x,y)|x!=y).count();
 let off_sky=diff(&a,&b);let sky_both=diff(&b,&c);let trans_both=diff(&t,&c);
 if off_sky==0||sky_both==0||trans_both==0{return Err(format!("No branch pixel effect Off/Sky={off_sky},Sky/Both={sky_both},OIT Only/Both={trans_both}"))}
 fs::write(dir.join("native-oit-horizon-proof.txt"),format!("actual_source_normal_world=true\\ncontrolled_stone_wall_cells={placed}\\nsame_camera_tick_terrain_cloud_mesh=true\\nsource_fog_frame={frame:?}\\nsource_cloud_depth_target={d:?}\\noff_vs_sky_changed_bytes={off_sky}\\nsky_vs_both_changed_bytes={sky_both}\\ntransparency_only_vs_both_changed_bytes={trans_both}\\nactual_source_glsl_core_oit=true\\nfull_java_client_horizon_match_not_claimed=true\\n")).map_err(|e|e.to_string())?;
 // Ordinary actual Normal ocean scene. Water and precipitation share the same three OIT stages.
 let mut wet=new_normal_world(cfg,2641)?;let mut p=wet.spawn();p.x=0.5;p.y=68.;p.z=0.5;p.yaw=20.;p.pitch=-8.;p.motion_position=None;wet.clock.total=6000;
 let mut wet_live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);
 wet.weather.raining=true;wet.weather.rain=1.;wet.weather.previous_rain=1.;wet.weather.rain_time=1000;wet.weather.thunder_time=1000;
 wet_live.refresh(renderer,&mut wet,&p,env,sky,moon)?;renderer.sync(&mut wet,&p);renderer.prepare_weather(&wet,&p,1.)?;
 let weather=renderer.weather_counts();let fluid=Renderer::world_fluid_cells(&wet,&p).values().filter(|c|matches!(c,crate::fluid::Cell::Fluid(crate::fluid::FluidKind::Water,_))).count();
 if fluid==0||weather.0[0]+weather.0[1]==0{return Err("Source ocean wet OIT fixture missing actual water/precipitation".into())}
 renderer.set_improved_transparency(false);renderer.draw(&wet,&p,1280,720);Renderer::capture(&dir.join("native-oit-ocean-classic.bmp"),1280,720).map_err(|e|e.to_string())?;
 renderer.set_improved_transparency(true);renderer.draw(&wet,&p,1280,720);let wd=renderer.source_oit_diagnostics()?;
 Renderer::capture(&dir.join("native-oit-ocean-source.bmp"),1280,720).map_err(|e|e.to_string())?;
 if wd.accumulated_pixels==0||wd.bins_pixels==0{return Err("Actual wet OIT accumulator empty".into())}
 fs::write(dir.join("native-oit-wet-proof.txt"),format!("actual_normal_ocean=true\\nwater_cells={fluid}\\nsource_weather_columns={weather:?}\\nsource_oit_targets={wd:?}\\n")).map_err(|e|e.to_string())?;
 renderer.set_improved_transparency(false);renderer.set_improved_fog(true);renderer.clear_weather_frame();
 Ok(())
 }
}
'''+a)
# Full source regression call horizon fixture only after prior source scene weather/main render proofs,
# use isolated new worlds; existing full helper allows at end of source environment branch.
# Choose precise full call anchor later after dry check.
p.write_text(s)
