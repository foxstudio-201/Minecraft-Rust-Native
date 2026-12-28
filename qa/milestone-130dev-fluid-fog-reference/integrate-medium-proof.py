from pathlib import Path
p=Path('src/main.rs');s=p.read_text()
marker='unsafe fn oit_horizon_proof('
assert s.count(marker)==1
code=r"""
unsafe fn medium_fog_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{
   unsafe {
     use fluid_fog::Medium;
     let mut w=new_normal_world(cfg,2641)?;
     let mut camera=w.spawn();camera.x=0.5;camera.z=0.5;camera.y=59.;camera.yaw=20.;camera.pitch=-4.;camera.motion_position=None;camera.eye_water=true;camera.water_vision_ticks=0;
     w.clock.total=6000;w.stream(camera.x,camera.z,3);
     let eye=camera.eye().map(|x|x.floor()as i32);
     if !matches!(world::contained_fluid(w.get(eye[0],eye[1],eye[2])),Some((fluid::FluidKind::Water,_))){return Err(format!("QA original ocean camera not in water: {eye:?}"));}
     let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);
     renderer.set_improved_fog(true);renderer.set_improved_transparency(true);renderer.set_camera_aspect(1280,720);
     renderer.set_qa_fluid_frame(Some(w.clock.game_time as u64));
     live.refresh(renderer,&mut w,&camera,env,sky,moon)?;
     renderer.sync(&mut w,&camera);
     let mut frames=Vec::new();
     for (label,ticks) in [("native-medium-water-entry",0),("native-medium-water-100",100),("native-medium-water-600",600)]{
       camera.water_vision_ticks=ticks;
       live.refresh(renderer,&mut w,&camera,env,sky,moon)?;
       assert_eq!(renderer.camera_medium(),Medium::Water);
       let f=renderer.atmosphere_info().ok_or("No water fog")?;
       if f.ranges.environmental_end<=0. {return Err("No water vision range".into());}
       frames.push(f);
       renderer.draw(&w,&camera,1280,720);
       if let Some(e)=renderer.source_oit_error(){return Err(e);}
       Renderer::capture(&dir.join(format!("{label}.bmp")),1280,720).map_err(|e|e.to_string())?;
     }
     assert!(frames[0].ranges.environmental_end<frames[1].ranges.environmental_end&&frames[1].ranges.environmental_end<frames[2].ranges.environmental_end);
     let original=fs::read(dir.join("native-medium-water-600.bmp")).map_err(|e|e.to_string())?;
     let geometry=renderer.fluid_geometry_rebuild_count();
     renderer.set_camera_aspect(960,540);live.refresh(renderer,&mut w,&camera,env,sky,moon)?;renderer.draw(&w,&camera,960,540);
     if let Some(e)=renderer.source_oit_error(){return Err(e);}
     assert!(renderer.source_oit_active());
     let resize=renderer.source_oit_diagnostics()?;
     Renderer::capture(&dir.join("native-medium-water-resized.bmp"),960,540).map_err(|e|e.to_string())?;
     renderer.set_improved_transparency(false);renderer.set_camera_aspect(1280,720);live.refresh(renderer,&mut w,&camera,env,sky,moon)?;renderer.draw(&w,&camera,1280,720);
     assert!(!renderer.source_oit_active());
     renderer.set_improved_transparency(true);renderer.draw(&w,&camera,1280,720);
     if let Some(e)=renderer.source_oit_error(){return Err(e);}
     assert!(renderer.source_oit_active());assert_eq!(renderer.fluid_geometry_rebuild_count(),geometry);
     Renderer::capture(&dir.join("native-medium-water-restored.bmp"),1280,720).map_err(|e|e.to_string())?;
     let restored=fs::read(dir.join("native-medium-water-restored.bmp")).map_err(|e|e.to_string())?;
     let resize_diff=original.iter().zip(&restored).filter(|(a,b)|a!=b).count();
     if resize_diff>0{return Err(format!("OIT restored frame changed {resize_diff} bytes"));}
     let mut moving=camera.clone();moving.water_vision_ticks=0;moving.air=300;
     for _ in 0..100 {w.travel_tick_controls(&mut moving,0.,0.,false,false,false,true);}
     assert_eq!(moving.water_vision_ticks,100);
     // Isolated controlled lava, no Java or user save modified. Natural ocean
     // camera is reused to keep the same original terrain in this diagnostic.
     let lava_pos=(eye[0],eye[1],eye[2]);
     w.set(lava_pos,world::LAVA_START);w.set((eye[0],eye[1]+1,eye[2]),world::LAVA_START);
     camera.eye_water=false;camera.water_vision_ticks=0;
     live.refresh(renderer,&mut w,&camera,env,sky,moon)?;renderer.sync(&mut w,&camera);
     assert_eq!(renderer.camera_medium(),Medium::Lava);
     let lava=renderer.atmosphere_info().ok_or("No lava fog")?;
     assert_eq!(lava.ranges.environmental_end,1.);assert_eq!(lava.ranges.environmental_start,0.25);
     renderer.draw(&w,&camera,1280,720);Renderer::capture(&dir.join("native-medium-lava.bmp"),1280,720).map_err(|e|e.to_string())?;
     // Actual source generated powder snow from the prior source canyon oracle.
     let mut snow=new_normal_world(cfg,2641)?;
     let mut p=snow.spawn();p.x=-463.5;p.z=-235.5;p.y=71.5-p.pose.eye();p.yaw=0.;p.pitch=0.;p.motion_position=None;
     snow.clock.total=6000;snow.stream(p.x,p.z,3);
     assert_eq!(snow.get(-464,71,-236),POWDER_SNOW);
     let mut snow_live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);
     snow_live.refresh(renderer,&mut snow,&p,env,sky,moon)?;renderer.sync(&mut snow,&p);
     assert_eq!(renderer.camera_medium(),Medium::PowderSnow);
     let powder=renderer.atmosphere_info().ok_or("No powder fog")?;
     assert_eq!(powder.ranges.environmental_end,2.);assert_eq!(powder.ranges.environmental_start,0.);
     renderer.draw(&snow,&p,1280,720);Renderer::capture(&dir.join("native-medium-powder-snow.bmp"),1280,720).map_err(|e|e.to_string())?;
     renderer.set_qa_fluid_frame(None);renderer.set_improved_transparency(false);renderer.set_improved_fog(true);
     fs::write(dir.join("native-medium-fog-proof.txt"),format!("actual_source_ocean_water=true\nwater_fog_frames={frames:?}\nsource_travel_100_water_ticks={}\nsource_medium_lava_controlled={lava:?}\nsource_generated_powder_snow={powder:?}\noit_resize_diagnostics={resize:?}\noit_resize_toggle_restore_changed_bytes={resize_diff}\nsource_fluid_geometry_unchanged=true\n",moving.water_vision_ticks)).map_err(|e|e.to_string())?;
     Ok(())
   }
}
"""
s=s.replace(marker,code+'\n'+marker)
needle='        // Focused source cloud GPU proof uses the same real runtime helper as full regression.'
assert s.count(needle)==1
s=s.replace(needle,'''        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_MEDIUM_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;
            let sky=sky_source.as_ref().ok_or("Source sky missing")?;
            let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            medium_fog_proof(&cfg,&mut renderer,dir,env,sky,moon)?;
            fs::write(dir.join("medium-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;
            return Ok(());
        }
'''+needle)
needle='                        oit_horizon_proof(&cfg, &mut renderer, dir, env, source_sky, moon)?;'
assert s.count(needle)==1
s=s.replace(needle,needle+'\n                        medium_fog_proof(&cfg,&mut renderer,dir,env,source_sky,moon)?;')
p.write_text(s)
