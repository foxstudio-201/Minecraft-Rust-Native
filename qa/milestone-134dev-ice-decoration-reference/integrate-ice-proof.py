from pathlib import Path
p=Path('src/main.rs');s=p.read_text()
marker='        // Focused source cloud GPU proof uses the same real runtime helper as full regression.'
assert s.count(marker)==1
s=s.replace(marker,'''        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_ICE_DECOR_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;
            let sky=sky_source.as_ref().ok_or("Source sky missing")?;
            let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            ice_decoration_world_proof(&cfg,&mut renderer,dir,env,sky,moon)?;
            fs::write(dir.join("ice-decor-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;
            return Ok(());
        }
'''+marker)
marker='unsafe fn remaining_underground_proof('
assert s.count(marker)==1
s=s.replace(marker,r"""
#[inline(never)]
unsafe fn ice_decoration_world_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{
 unsafe{
 let mut report=String::new();
 for(label,p,b)in[("snow",(-512,-10,-1914),world::SNOW_START),("crystal",(-495,-7,-1905),world::crystal_id(4,false))]{
   let mut w=new_normal_world(cfg,2641)?;
   // Match Java oracle chunk origin activation order; native world loads neighboring chunks deterministically.
   for x in -32..=-31{w.load_chunk((x,-120));}
   assert_eq!(w.get(p.0,p.1,p.2),b,"Actual source {label}");
   assert!(!w.edits.contains_key(&p));
   let mut prior=World::new_source(open_source_terrain(cfg,2641)?.enable_v14()?);
   for x in -32..=-31{prior.load_chunk((x,-120));}
   assert_eq!(prior.get(p.0,p.1,p.2),AIR);
   drop(prior);
   // Save the untouched target, then check readback and physics.
   let(x,y,z)=p;let mut cam=w.spawn();cam.x=x as f32+0.5;cam.y=y as f32+1.;cam.z=z as f32+0.5;cam.motion_position=None;
   let path=dir.join(format!("native-source-ice-{label}.xyo"));w.save(&path,&cam).map_err(|e|e.to_string())?;
   let(mut w,_)=World::restore_with_source(&path,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;
   assert_eq!(w.get(x,y,z),b);assert!(!w.edits.contains_key(&p));
   let outline=w.boxes(p)[0].ok_or("Source ice decoration outline")?;
   let collision=w.collision_boxes(p)[0];
   if label=="snow"{assert_eq!(outline,([0.;3],[1.,0.125,1.]));assert!(collision.is_none())}
   else{assert_eq!(outline,world::crystal_box(4));assert_eq!(collision,Some(outline))}
   let mut facing=None;
   for(dx,dz)in [(1,0),(-1,0),(0,1),(0,-1)]{
     if (1..=2).all(|n|w.get(x+dx*n,y,z+dz*n)==AIR&&w.get(x+dx*n,y+1,z+dz*n)==AIR){facing=Some((dx,dz));break}
   }
   let cut=facing.is_none();let(dx,dz)=facing.unwrap_or((1,0));
   if cut{for n in 1..=3{for h in 0..=2{for cross in -1..=1{let q=(x+dx*n+dz*cross,y+h,z+dz*n+dx*cross);w.set(q,AIR);}}}}
   assert_eq!(w.get(x,y,z),b);assert!(!w.edits.contains_key(&p));
   cam.x=x as f32+0.5+dx as f32*2.2;cam.y=y as f32-0.8;cam.z=z as f32+0.5+dz as f32*2.2;cam.yaw=(-(dx as f32)).atan2(dz as f32).to_degrees();cam.pitch=((y as f32+(outline.0[1]+outline.1[1])*0.5-cam.eye()[1])/2.2).atan().to_degrees();cam.motion_position=None;
   w.set((x+dx*2,y+2,z+dz*2),GLOWSTONE);
   let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);
   live.refresh(renderer,&mut w,&cam,env,sky,moon)?;renderer.sync(&mut w,&cam);renderer.draw(&w,&cam,1280,720);
   Renderer::capture(&dir.join(format!("native-source-ice-{label}.bmp")),1280,720).map_err(|e|e.to_string())?;
   report+=&format!("{label}_generated_pos={p:?} target_unedited=true save_reopen=true exact_outline_collision=true inspection_cutaway={cut} qa_lamp=true\n");
 }
 fs::write(dir.join("native-source-ice-decor-proof.txt"),report).map_err(|e|e.to_string())?;Ok(())
 }
}
"""+'\n'+marker)
p.write_text(s)


