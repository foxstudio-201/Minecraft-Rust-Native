from pathlib import Path
p=Path('src/main.rs');s=p.read_text()
marker='        // Focused source cloud GPU proof uses the same real runtime helper as full regression.'
assert s.count(marker)==1
s=s.replace(marker,'''        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_UNDERGROUND_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;
            let sky=sky_source.as_ref().ok_or("Source sky missing")?;
            let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            remaining_underground_proof(&cfg,&mut renderer,dir,env,sky,moon)?;
            fs::write(dir.join("underground-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;
            return Ok(());
        }
'''+marker)
marker='unsafe fn oit_horizon_proof('
assert s.count(marker)==1
s=s.replace(marker,r"""
// Actual source Normal terrain. Source features spawn before camera inspection;
// optional labelled cutaway only clears surrounding blocks, never the target.
unsafe fn remaining_underground_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{
 unsafe{
 let mut report=String::new();
 for (label,cx,cz,target,lo,hi) in [("emerald",64,176,world::EMERALD_ORE,90,150),("clay",508,463,world::CLAY,10,60),("magma",508,463,world::MAGMA_BLOCK,40,70)]{
   let mut w=new_normal_world(cfg,2641)?;
   for x in cx..=cx+1{w.load_chunk((x,cz));}
   if let Some(e)=w.source_error(){return Err(e)}
   let mut old=World::new_source(open_source_terrain(cfg,2641)?.enable_v12()?);
   for x in cx..=cx+1{old.load_chunk((x,cz));}
   let mut pos=None;let mut exposed=None;
   for x in cx*16..(cx+2)*16{for z in cz*16..(cz+1)*16{for y in lo..=hi{
    if w.get(x,y,z)==target&&old.get(x,y,z)!=target{
     let b=old.get(x,y,z);
     if pos.is_none(){pos=Some(((x,y,z),b));}
     for(dx,dz)in[(1,0),(-1,0),(0,1),(0,-1)]{
       if (1..=3).all(|n|w.get(x+dx*n,y,z+dz*n)==AIR&&w.get(x+dx*n,y+1,z+dz*n)==AIR){
          exposed=Some(((x,y,z),b,dx,dz));break
       }
     }
    }
   }}}
   let (p,b,dx,dz,cut)=if let Some((p,b,dx,dz))=exposed{(p,b,dx,dz,false)}else{let(p,b)=pos.ok_or(format!("No actual generated {label}"))?;
    // Inspection cutaway, isolated world only: preserve source feature itself.
    for x in p.0+1..=p.0+3{for y in p.1-1..=p.1+2{for z in p.2-1..=p.2+1{w.set((x,y,z),AIR);}}}
    (p,b,1,0,true)};
   let(x,y,z)=p;assert_eq!(w.get(x,y,z),target);assert!(!w.edits.contains_key(&p));
   let mut cam=w.spawn();cam.x=x as f32+0.5+dx as f32*2.2;cam.y=y as f32-1.12;cam.z=z as f32+0.5+dz as f32*2.2;cam.yaw=(-(dx as f32)).atan2(dz as f32).to_degrees();cam.pitch=0.;cam.motion_position=None;
   w.set((x+dx*2,y+1,z+dz*2),GLOWSTONE); // explicit inspection lamp
   let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);
   live.refresh(renderer,&mut w,&cam,env,sky,moon)?;renderer.sync(&mut w,&cam);
   if let Some(e)=w.source_error(){return Err(e)}
   renderer.draw(&w,&cam,1280,720);
   Renderer::capture(&dir.join(format!("native-underground-{label}.bmp")),1280,720).map_err(|e|e.to_string())?;
   let file=dir.join(format!("native-underground-{label}.xyo"));
   w.save(&file,&cam).map_err(|e|e.to_string())?;
   let(reopened,_)=World::restore_with_source(&file,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;
   assert_eq!(reopened.get(x,y,z),target);assert!(!reopened.edits.contains_key(&p));
   assert!(fs::read_to_string(&file).map_err(|e|e.to_string())?.contains("generator overworld_source_all_underground_v13"));
   report+=&format!("{label}_actual_source_pos={p:?} prior_v12={} now_v13={} inspection_cutaway={cut} qa_lamp=true generated_target_unedited=true saved_reopened=true\n",crate::palette::game_state(b).name,crate::palette::game_state(target).name);
 }
 fs::write(dir.join("native-remaining-underground-proof.txt"),report).map_err(|e|e.to_string())?;
 Ok(())
 }
}
"""+'\n'+marker)
p.write_text(s)
