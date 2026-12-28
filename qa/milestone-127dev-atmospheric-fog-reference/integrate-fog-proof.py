from pathlib import Path
p=Path('src/main.rs');s=p.read_text()
anchor='        // Focused source cloud GPU proof uses the same real runtime helper as full regression.'
assert s.count(anchor)==1
s=s.replace(anchor,'''        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_FOG_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;
            let sky=sky_source.as_ref().ok_or("Source sky missing")?;
            let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            let mut scene=new_normal_world(&cfg,2641)?;
            let mut camera=scene.spawn();
            camera.x=1417.5;camera.z=2350.5;camera.y=104.;camera.yaw=90.;camera.pitch=-12.;camera.motion_position=None;
            scene.clock.total=12000;
            let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);
            live.refresh(&mut renderer,&mut scene,&camera,env,sky,moon)?;
            renderer.sync(&mut scene,&camera);
            atmosphere_gpu_proof(&mut renderer,dir,&scene,&camera)?;
            fs::write(dir.join("fog-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;
            return Ok(());
        }
'''+anchor)
anchor='unsafe fn cloud_gpu_proof('
assert s.count(anchor)==1
s=s.replace(anchor,'''unsafe fn atmosphere_gpu_proof(renderer:&mut Renderer,dir:&std::path::Path,scene:&World,camera:&Player)->Result<(),String>{
    let frame=renderer.atmosphere_info().ok_or("Source atmosphere not active")?;
    let count=renderer.stats();
    let clouds=renderer.cloud_info().ok_or("No cloud geometry")?;
    renderer.set_improved_fog(false);
    renderer.draw(scene,camera,1280,720);
    Renderer::capture(&dir.join("native-fog-off.bmp"),1280,720).map_err(|e|e.to_string())?;
    renderer.set_improved_fog(true);
    renderer.draw(scene,camera,1280,720);
    Renderer::capture(&dir.join("native-fog-sky-only.bmp"),1280,720).map_err(|e|e.to_string())?;
    assert_eq!(count,renderer.stats());assert_eq!(clouds,renderer.cloud_info().unwrap());
    let a=fs::read(dir.join("native-fog-off.bmp")).map_err(|e|e.to_string())?;
    let b=fs::read(dir.join("native-fog-sky-only.bmp")).map_err(|e|e.to_string())?;
    let changed=a.iter().zip(b.iter()).filter(|(a,b)|a!=b).count();
    if changed==0{return Err("No visible sky-only fog branch effect in same-camera scene".into())}
    fs::write(dir.join("native-atmospheric-runtime-proof.txt"),format!("actual_normal_world=true\\nimproved_fog_off_and_sky_only=true\\nsame_camera_tick_geometry_clouds=true\\nchanged_bytes={changed}\\nsource_atmospheric_frame={frame:?}\\noriginal_full_oit_not_done=true\\n")).map_err(|e|e.to_string())?;
    Ok(())
}

'''+anchor)
p.write_text(s)
p=Path('src/render.rs');s=p.read_text();a='    pub fn set_atmosphere(&mut self, frame: Option<crate::atmosphere::AtmosphericFrame>) {'
assert s.count(a)==1
s=s.replace(a,'''    pub fn atmosphere_info(&self)->Option<crate::atmosphere::AtmosphericFrame>{self.atmospheric}
'''+a);p.write_text(s)
