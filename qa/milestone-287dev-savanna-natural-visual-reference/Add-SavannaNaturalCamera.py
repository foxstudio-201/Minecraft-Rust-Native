from pathlib import Path
q=Path(__file__).parent;p=q/'native-run/src/main.rs';s=p.read_text();a='        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_ACACIA_RUNTIME_ONLY_QA").is_some())';assert s.count(a)==1
b=r'''        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_NATURAL_SAVANNA_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;let sky=sky_source.as_ref().ok_or("Source sky missing")?;let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            natural_savanna_visual_proof(&cfg,&mut renderer,dir,env,sky,moon)?;fs::write(dir.join("natural-savanna-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(())
        }
''';s=s.replace(a,b+a);p.write_text(s,encoding='utf8',newline='\n')
a=s.index('fn source_plains_camera_candidates(');b=s.index('\nunsafe fn cave_vine_world_proof',a);cam=s[a:b].replace('source_plains_camera_candidates','source_acacia_camera_candidates').replace('matches!(id, LOG | LOG_X | LOG_Z)','matches!(id, crate::acacia_tree::LOG_X | crate::acacia_tree::LOG_Y | crate::acacia_tree::LOG_Z)').replace('y as f32 + 3.2','y as f32 + 4.0').replace('for radius in [8., 10., 12., 14.]','for radius in [10., 12., 14., 16.]').replace('for dy in [0.8, 2.5, 4., 6., 8.]','for dy in [1.2, 3., 5., 7., 9.]')
start=cam.index('                if w.get(');end=cam.index('                let mut logs',start)
cam=cam[:start]+r'''                let (ex,ey,ez)=(eye[0].floor() as i32,eye[1].floor() as i32,eye[2].floor() as i32);
                if (-1..=1).any(|dx|(-1..=1).any(|dz|w.get(ex+dx,ey,ez+dz)!=AIR))||w.get(ex,ey+1,ez)!=AIR {continue;}
'''+cam[end:]
func=r'''
unsafe fn natural_savanna_visual_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{unsafe{
 use crate::acacia_tree as ac;let source=std::path::PathBuf::from(std::env::var("XYO_SAVANNA_WORLDGEN_REFERENCE").map_err(|_|"Missing original Savanna reference")?);
 let mut w=World::new_source(open_source_terrain(cfg,2641)?.enable_v41()?);assert_eq!(w.source_generator_marker(),Some("overworld_source_savanna_trees_v41"));let mut p=w.spawn();p.motion_position=None;p.motion_velocity=None;p.grounded=false;
 let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);let mut stats=Vec::new();let mut sample=std::collections::BTreeMap::new();let mut cameras=Vec::new();
 for(label,name,ox,oz,count)in[("savanna","savanna-160-118",-160,118,88),("plateau","plateau-508-398",-508,-398,73),("windswept","windswept510-212",510,212,68)]{
  let mut expected=std::collections::BTreeMap::new();for line in fs::read_to_string(source.join(format!("source-{name}-forward.tsv"))).map_err(|e|e.to_string())?.lines(){let v=line.split('\t').collect::<Vec<_>>();if v[0]!="B"{continue}if !v[5].starts_with("Block{minecraft:acacia_log}")&&!v[5].starts_with("Block{minecraft:acacia_leaves}"){continue}expected.insert((v[1].parse::<i32>().unwrap(),v[2].parse::<i32>().unwrap(),v[3].parse::<i32>().unwrap()),crate::acacia_sapling::source_id(v[5]));}
  assert_eq!(expected.len(),count);w.load_chunk((ox,oz));w.load_chunk((ox+1,oz));for (&(x,y,z),&id) in &expected{assert_eq!(w.get(x,y,z),id,"Original {label} source state {x},{y},{z}");}
  let root=expected.iter().filter(|(_,b)|matches!(**b,ac::LOG_X|ac::LOG_Y|ac::LOG_Z)).map(|(q,_)|*q).min_by_key(|q|q.1).ok_or("Missing source root")?;p.x=root.0 as f32+0.5;p.y=root.1 as f32;p.z=root.2 as f32+0.5;w.stream(p.x,p.z,3);
  let focus=expected.iter().filter(|(q,_)|(q.0-root.0).abs()<=9&&(q.2-root.2).abs()<=9).map(|(&q,&id)|(q,id)).collect::<std::collections::BTreeMap<_,_>>();let(cam,_,review)=source_acacia_camera_candidates(&w,root,&focus)?;stats.push(format!("{label}_source_root={root:?} source_cells={count} {review}"));cameras.push((label,cam));sample.extend(expected);
  (p.x,p.y,p.z,p.yaw,p.pitch)=(cam[0],cam[1],cam[2],cam[3],cam[4]);w.stream(p.x,p.z,2);live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join(format!("native-{label}-acacia-natural.bmp")),1280,720).map_err(|e|e.to_string())?;
 }
 w.flush_source_tree_runtime();let queue=w.leaf_queue.clone();let save=dir.join("savanna-natural-v41-isolated.xyo");w.save(&save,&p).map_err(|e|e.to_string())?;let(mut w,mut p)=World::restore_with_source(&save,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;assert_eq!(w.source_generator_marker(),Some("overworld_source_savanna_trees_v41"));assert_eq!(w.leaf_queue,queue);for (&(x,y,z),&id) in &sample{assert_eq!(w.get(x,y,z),id,"Original source reopened {x},{y},{z}");}
 for(label,cam)in cameras{(p.x,p.y,p.z,p.yaw,p.pitch)=(cam[0],cam[1],cam[2],cam[3],cam[4]);w.stream(p.x,p.z,2);live.refresh(renderer,&mut w,&p,env,sky,moon)?;renderer.sync(&mut w,&p);renderer.draw(&w,&p,1280,720);Renderer::capture(&dir.join(format!("native-{label}-acacia-reopened.bmp")),1280,720).map_err(|e|e.to_string())?;}
 fs::write(dir.join("native-savanna-natural-proof.txt"),format!("normal_source_world=true diagnostic_platform=false seed2641 original_stage9_indices=1,12 sampled_source_cells={} natural_terrain_unmodified=true queue_and_save_reopen_exact=true {}\n",sample.len(),stats.join(" "))).map_err(|e|e.to_string())?;Ok(())
}}
''';p.write_text(s+'\n'+cam+'\n'+func,encoding='utf8',newline='\n');print('Natural Savanna source camera staged')
