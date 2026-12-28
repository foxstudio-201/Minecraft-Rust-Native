from pathlib import Path
import re
q=Path(__file__).parent;p=q/'native-run/src';rx=re.compile(r'^<<<<<<<[^\n]*\n(.*?)^\|\|\|\|\|\|\|[^\n]*\n(.*?)^=======\n(.*?)^>>>>>>>[^\n]*\n',re.M|re.S)
for n in ('assets.rs','main.rs'):
 f=p/n;s=f.read_text();s,k=rx.subn(lambda m:m[1]+(m[3] if n=='main.rs' else ''),s);assert k==1 and '<<<<<<<' not in s;f.write_text(s,encoding='utf8',newline='\n')
f=p/'main.rs';s=f.read_text();a='        fs::write(dir.join("native-dripleaf-proof.txt"),';assert s.count(a)==1
b=r'''        // Isolated translated Java scenario 2, where a powered leaf resets during partial tilt,
        // then a pre-existing scheduled tick fires after the power is removed. Preserve exact schedule.
        w.leaf_queue=Default::default();w.weather_rng=crate::weather::LegacyWeatherRng::seeded(2641);
        crate::dripleaf_runtime::contact(&mut w,&standing);
        assert_eq!(Big::decode(w.get(top.0,top.1,top.2)).unwrap().tilt,Some(Tilt::Unstable));
        for _ in 1..=14{w.advance_leaf_tick();}
        assert_eq!(Big::decode(w.get(top.0,top.1,top.2)).unwrap().tilt,Some(Tilt::Partial));
        live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-redstone-dripleaf-before.bmp"),1280,720).map_err(|e|e.to_string())?;
        let power=(top.0+1,top.1,top.2);assert_eq!(w.get(power.0,power.1,power.2),AIR);w.set(power,crate::redstone_power::BLOCK);w.advance_leaf_tick();
        assert!(crate::redstone_power::powered(&w,top));assert_eq!(Big::decode(w.get(top.0,top.1,top.2)).unwrap().tilt,Some(Tilt::None));
        w.advance_leaf_tick();let powered_queue=w.leaf_queue.encode();let powered_state=w.weather_rng;let power_save=dir.join("redstone-dripleaf-powered-isolated.xyo");w.save(&power_save,&p).map_err(|e|e.to_string())?;
        live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-redstone-dripleaf-powered.bmp"),1280,720).map_err(|e|e.to_string())?;
        let(mut w,p)=World::restore_with_source(&power_save,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;w.stream(p.x,p.z,3);assert_eq!(w.leaf_queue.encode(),powered_queue);assert_eq!(w.weather_rng,powered_state);assert!(crate::redstone_power::powered(&w,top));
        live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-redstone-dripleaf-powered-reopened.bmp"),1280,720).map_err(|e|e.to_string())?;
        w.advance_leaf_tick();w.set(power,AIR);crate::dripleaf_runtime::contact(&mut w,&standing);w.advance_leaf_tick();
        assert_eq!(Big::decode(w.get(top.0,top.1,top.2)).unwrap().tilt,Some(Tilt::Unstable));
        w.advance_leaf_tick();w.advance_leaf_tick();assert_eq!(Big::decode(w.get(top.0,top.1,top.2)).unwrap().tilt,Some(Tilt::Partial));
        for _ in 21..=30{w.advance_leaf_tick();}assert_eq!(Big::decode(w.get(top.0,top.1,top.2)).unwrap().tilt,Some(Tilt::Full));assert_eq!(w.collision_boxes(top),[None;8]);
        live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join("native-redstone-dripleaf-removed.bmp"),1280,720).map_err(|e|e.to_string())?;
        fs::write(dir.join("native-redstone-dripleaf-proof.txt"),"normal_source_world=true isolated_translated_source_scenario2=true partial_t14=true powered_none_t15=true powered_save_reopen_t16=true original_pending_queue_rng_exact=true unpowered_unstable_t18=true stale_source_partial_t20=true full_t30_collision_empty=true redstone_block_static_signal_only=true\n").map_err(|e|e.to_string())?;
'''
s=s.replace(a,b+a);f.write_text(s,encoding='utf8',newline='\n'); print('Resolved 2 conflicts; staged exact source scenario camera.')
