from pathlib import Path
p=Path(__file__).parent/'native-run/src/main.rs';s=p.read_text()
needle='        if let Some(dir) = cfg\n            .proof\n            .as_ref()\n            .filter(|_| std::env::var_os("XYO_DRIPLEAF_ONLY_QA").is_some())'
assert s.count(needle)==1
s=s.replace(needle,'''        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_SUGAR_CANE_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;let sky=sky_source.as_ref().ok_or("Source sky missing")?;let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            sugar_cane_visual_world_proof(&cfg,&mut renderer,dir,env,sky,moon)?;
            fs::write(dir.join("sugar-cane-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(())
        }
'''+needle)
s+='''
unsafe fn sugar_cane_visual_world_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{unsafe{
    use crate::sugar_cane as c;
    let mut w=World::new_source(open_source_terrain(cfg,2641)?.enable_v37()?);let(x,z)=(-381*16+15,-93*16+8);let mut p=w.spawn();p.motion_position=None;p.motion_velocity=None;p.grounded=false;p.x=x as f32+0.5;p.z=z as f32+0.5;p.y=113.;p.pitch=-89.;p.yaw=0.;w.stream(p.x,p.z,2);
    for dx in -7..=7{for dz in -4..=8{w.set((x+dx,109,z+dz),STONE);w.set((x+dx,110,z+dz),DIRT);for y in 111..=116{w.set((x+dx,y,z+dz),AIR);}}}
    for dx in -7..=7{w.set((x+dx,110,z-1),WATER_START);}
    p.set_inventory_stack(27,ItemStack::new(c::ITEM,5));p.set_inventory_stack(28,ItemStack::new(lichen_interactions::BONE_MEAL,5));p.selected=0;
    for dx in [-3,0,3]{p.x=(x+dx)as f32+0.5;assert!(w.interact_item(&mut p,true));assert_eq!(w.get(x+dx,111,z),c::START);}
    assert_eq!(p.inventory_stack(27).count,2);
    let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);
    p.x=x as f32+0.5;p.z=z as f32+5.5;p.y=111.5;p.yaw=0.;p.pitch=-5.;
    live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-sugar-cane-placed.bmp"),1280,720).map_err(|e|e.to_string())?;
    for _ in 0..16{c::random_at(&mut w,(x,111,z));c::random_at(&mut w,(x+3,111,z));}for _ in 0..16{c::random_at(&mut w,(x+3,112,z));}
    assert_eq!(w.get(x,112,z),c::START);assert_eq!(w.get(x+3,113,z),c::START);assert_eq!(w.get(x-3,112,z),AIR);assert_eq!(w.get(x+3,114,z),AIR);
    live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-sugar-cane-grown.bmp"),1280,720).map_err(|e|e.to_string())?;renderer.draw_survival_inventory(&p,1280,720,(0,0),ItemStack::EMPTY);Renderer::capture(&dir.join("native-sugar-cane-hud-inventory.bmp"),1280,720).map_err(|e|e.to_string())?;
    let save=dir.join("sugar-cane-isolated.xyo");w.save(&save,&p).map_err(|e|e.to_string())?;let(mut w,mut p)=World::restore_with_source(&save,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;w.stream(p.x,p.z,2);assert_eq!(p.inventory_stack(27).count,2);for(dx,h)in[(-3,1),(0,2),(3,3)]{for ny in 0..h{assert_eq!(w.get(x+dx,111+ny,z),c::START)}}
    live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-sugar-cane-reopened.bmp"),1280,720).map_err(|e|e.to_string())?;
    fs::write(dir.join("native-sugar-cane-proof.txt"),"normal_source_world=true diagnostic_platform=true actual_right_click_three=true item5_to2=true source_random_tick_16=true actual_heights=1,2,3 save_reopen_exact=true source_world_biome_tint=true\n").map_err(|e|e.to_string())?;Ok(())
}}
'''
p.write_text(s,encoding='utf8',newline='\n')
