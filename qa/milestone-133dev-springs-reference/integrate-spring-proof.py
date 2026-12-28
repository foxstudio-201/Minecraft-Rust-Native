from pathlib import Path
p=Path('src/main.rs');s=p.read_text()
marker='        // Focused source cloud GPU proof uses the same real runtime helper as full regression.'
assert s.count(marker)==1
s=s.replace(marker,'''        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_SPRINGS_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;
            let sky=sky_source.as_ref().ok_or("Source sky missing")?;
            let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            spring_world_proof(&cfg,&mut renderer,dir,env,sky,moon)?;
            fs::write(dir.join("spring-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;
            return Ok(());
        }
'''+marker)
marker='unsafe fn remaining_underground_proof('
assert s.count(marker)==1
s=s.replace(marker,r"""
unsafe fn spring_world_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{
 unsafe{
 let targets=[("water",(-8180,142,-1396),world::WATER_START),("lava",(-8181,75,-1399),world::LAVA_START)];
 let center=(-512,-88);let mut w=new_normal_world(cfg,2641)?;
 let mut prior=World::new_source(open_source_terrain(cfg,2641)?.enable_v13()?);
 prior.load_chunk(center);w.load_chunk(center);
 for(label,p,b)in targets {assert_eq!(prior.get(p.0,p.1,p.2),STONE,"Original v13 host {label}");
   assert_eq!(w.get(p.0,p.1,p.2),b);assert!(!w.edits.contains_key(&p));}
 w.stream(-8180.5,-1396.5,1);
 if let Some(e)=w.source_error(){return Err(e)}
 let due=|q:&world::World,p:world::Pos,b:u8|{
   let events=if b==world::WATER_START{&q.water_queue.pending}else{&q.lava_queue.pending};
   events.iter().find(|(_,x)|**x==p).map(|((tick,_),_)|*tick)
 };
 for(label,p,b)in targets{assert_eq!(due(&w,p,b),Some(0),"Generated {label} must queue at source delay 0");}
 let mut cam=w.spawn();cam.x=-8180.5;cam.y=142.;cam.z=-1396.5;cam.motion_position=None;
 let save=dir.join("native-spring-scheduled.xyo");w.save(&save,&cam).map_err(|e|e.to_string())?;
 // Verify exact scheduled spring data and tick activation across save/reopen.
 let(mut reopened,_)=World::restore_with_source(&save,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;
 assert_eq!(reopened.water_queue.pending,w.water_queue.pending);
 assert_eq!(reopened.lava_queue.pending,w.lava_queue.pending);
 reopened.stream(-8180.5,-1396.5,1);
 for (label,p,b)in targets{assert_eq!(due(&reopened,p,b),Some(0),"Reopened generated {label} source schedule");}
 let executed=reopened.advance_water_tick();
 for(_,p,b)in targets{assert!(executed.contains(&p),"Generated spring did not execute");assert_eq!(reopened.get(p.0,p.1,p.2),b);}
 let mut report=format!("source_spring_two_actual_events=true scheduled_delay=0 reopened_due_unchanged=true world_tick={} executed={executed:?}\n",reopened.water_tick);
 // Separate QA visual cutaway near the untouched generated water/lava source cells.
 for(label,(x,y,z),b)in targets{
   let mut view=reopened.spawn();let mut facing=None;
   for(dx,dz)in [(1,0),(-1,0),(0,1),(0,-1)]{
     if (1..=2).all(|n|reopened.get(x+dx*n,y,z+dz*n)==AIR && reopened.get(x+dx*n,y+1,z+dz*n)==AIR){facing=Some((dx,dz));break}
   }
   let cut=facing.is_none();let(dx,dz)=facing.unwrap_or((1,0));
   if cut{for n in 1..=3{for h in -1..=2{for cross in -1..=1{reopened.set((x+dx*n+dz*cross,y+h,z+dz*n+dx*cross),AIR);}}}}
   assert_eq!(reopened.get(x,y,z),b);
   assert!(!reopened.edits.contains_key(&(x,y,z)));
   view.x=x as f32+0.5+dx as f32*2.2;view.y=y as f32-1.12;view.z=z as f32+0.5+dz as f32*2.2;view.yaw=(-(dx as f32)).atan2(dz as f32).to_degrees();view.pitch=0.;view.motion_position=None;
   reopened.set((x+dx*2,y+1,z+dz*2),GLOWSTONE);
   let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);
   live.refresh(renderer,&mut reopened,&view,env,sky,moon)?;renderer.sync(&mut reopened,&view);renderer.draw(&reopened,&view,1280,720);
   Renderer::capture(&dir.join(format!("native-source-spring-{label}.bmp")),1280,720).map_err(|e|e.to_string())?;
   report+=&format!("{label}_generated_source=({x},{y},{z}) source_target_unedited=true inspection_cutaway={cut} qa_lamp=true\n");
 }
 fs::write(dir.join("native-source-spring-proof.txt"),report).map_err(|e|e.to_string())?;Ok(())
 }
}
"""+'\n'+marker)
p.write_text(s)

