from pathlib import Path
p=Path(__file__).parent/'visual-single-count-final-run/src';f=p/'moss_feature.rs';s=f.read_text();assert s.count('fn actual_fixture(')==1;f.write_text(s.replace('fn actual_fixture(','pub(crate) fn actual_fixture('),encoding='utf8',newline='\n')
f=p/'main.rs';s=f.read_text();needle='        if let Some(dir) = cfg\n            .proof\n            .as_ref()\n            .filter(|_| std::env::var_os("XYO_NOISE_FLOWERS_WORLDGEN_ONLY_QA").is_some())';assert s.count(needle)==1;s=s.replace(needle,'''        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_MOSS_BONEMEAL_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;let sky=sky_source.as_ref().ok_or("Source sky missing")?;let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            moss_bonemeal_visual_proof(&cfg,&mut renderer,dir,env,sky,moon)?;fs::write(dir.join("moss-bonemeal-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(())
        }
'''+needle)
s+='''
unsafe fn moss_bonemeal_visual_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{unsafe{
    use crate::{moss,moss_veg,lichen_interactions::BONE_MEAL};
    let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);
    for (name,id,expected) in [("moss",moss::BLOCKS[0],62usize),("pale-moss",moss::BLOCKS[1],65usize)]{
      let mut w=World::new_source(open_source_terrain(cfg,2641)?.enable_v30()?);let mut p=w.spawn();p.motion_position=None;p.motion_velocity=None;p.grounded=false;p.x=8.5;p.z=8.5;p.y=113.;p.pitch=-89.;p.yaw=0.;w.stream(p.x,p.z,2);
      let mut before=std::collections::BTreeMap::new();for y in 104..=119{for x in 3..=13{for z in 3..=13{w.set((x,y,z),moss_feature::actual_fixture((x,y,z),0,id));}}}for y in 104..=119{for x in 3..=13{for z in 3..=13{before.insert((x,y,z),w.get(x,y,z));}}}
      p.set_inventory_stack(27,ItemStack::new(BONE_MEAL,2));p.set_inventory_stack(28,ItemStack::new(id,1));p.set_inventory_stack(29,ItemStack::new(moss_veg::AZALEA,1));p.set_inventory_stack(30,ItemStack::new(moss_veg::FLOWERING,1));p.selected=0;
      p.x=8.5;p.z=14.5;p.y=114.;p.yaw=0.;p.pitch=-45.;live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join(format!("native-{name}-before.bmp")),1280,720).map_err(|e|e.to_string())?;
      p.x=8.5;p.z=8.5;p.y=113.;p.pitch=-89.;p.yaw=0.;w.farm_random=Some(crate::farm::FarmRandom::new(0));assert!(w.interact_item(&mut p,true));assert_eq!(p.inventory_stack(27).count,1);use crate::ore_feature::OreRandom;assert_eq!(w.farm_random.unwrap().next_long()as i64,-8599056919517061757);let changed=before.into_iter().filter_map(|(q,b)|{let now=w.get(q.0,q.1,q.2);(b!=now).then_some((q,now))}).collect::<std::collections::BTreeMap<_,_>>();assert_eq!(changed.len(),expected);
      p.x=8.5;p.z=14.5;p.y=114.;p.pitch=-45.;p.yaw=0.;live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join(format!("native-{name}-grown.bmp")),1280,720).map_err(|e|e.to_string())?;
      let save=dir.join(format!("{name}-isolated.xyo"));w.save(&save,&p).map_err(|e|e.to_string())?;let(mut w,p)=World::restore_with_source(&save,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;w.stream(p.x,p.z,2);for(&q,&id)in &changed{assert_eq!(w.get(q.0,q.1,q.2),id)}assert_eq!(p.inventory_stack(27).count,1);live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join(format!("native-{name}-reopened.bmp")),1280,720).map_err(|e|e.to_string())?;
    }
    fs::write(dir.join("native-moss-bonemeal-proof.txt"),"normal_source_world=true diagnostic_source_fixture=true actual_right_click=true seed0_exact_moss_cells=62 exact_pale_moss_cells=65 source_rng_exact=true item2_to1=true save_reopen_exact=true\n").map_err(|e|e.to_string())?;Ok(())
}}
''';f.write_text(s,encoding='utf8',newline='\n')
