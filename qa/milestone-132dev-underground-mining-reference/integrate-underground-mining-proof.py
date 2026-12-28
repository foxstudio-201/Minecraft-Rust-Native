from pathlib import Path
p=Path('src/main.rs');s=p.read_text()
marker='        // Focused source cloud GPU proof uses the same real runtime helper as full regression.'
assert s.count(marker)==1
s=s.replace(marker,'''        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_UNDERGROUND_MINING_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;
            let sky=sky_source.as_ref().ok_or("Source sky missing")?;
            let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            let loot=loot.as_ref().ok_or("Original loot missing")?;
            underground_mining_proof(&cfg,&mut renderer,dir,env,sky,moon,loot)?;
            fs::write(dir.join("underground-mining-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;
            return Ok(());
        }
'''+marker)
marker='unsafe fn remaining_underground_proof('
assert s.count(marker)==1
s=s.replace(marker,r"""
unsafe fn underground_mining_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline,loot:&mining::Loot)->Result<(),String>{
 unsafe{
 let source_dir=std::path::PathBuf::from(std::env::var("XYO_UNDERGROUND_PROOF_WORLDS").map_err(|e|e.to_string())?);
 let mut report=String::new();
 for(label,block,tool,item,count)in[("clay",world::CLAY,AIR,world::CLAY_BALL,4),("magma",world::MAGMA_BLOCK,WOODEN_PICKAXE,world::MAGMA_BLOCK,1),("emerald",world::EMERALD_ORE,IRON_PICKAXE,world::EMERALD,1)]{
  let file=source_dir.join(format!("native-underground-{label}.xyo"));
  let(mut w,mut cam)=World::restore_with_source(&file,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;
  cam.selected=0;for i in 0..37{cam.set_inventory_stack(i,ItemStack::EMPTY);}cam.set_inventory_stack(27,ItemStack::new(tool,1));cam.motion_position=None;
  let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);
  live.refresh(renderer,&mut w,&cam,env,sky,moon)?;renderer.sync(&mut w,&cam);
  let hit=w.hit(cam.eye(),cam.direction(),4.5).ok_or("Source generated block outside mining ray")?;
  let target=hit.block;
  assert_eq!(w.get(target.0,target.1,target.2),block);
  assert!(!w.edits.contains_key(&target));
  renderer.draw(&w,&cam,1280,720);Renderer::capture(&dir.join(format!("native-mining-{label}-before.bmp")),1280,720).map_err(|e|e.to_string())?;
  let mut control=mining::Controller::default();let mut ticks=0;
  for i in 0..1000{
    ticks=i+1;if control.tick(&mut w,&mut cam,true,loot){break}
    if control.stage().is_some_and(|s|s.1>=5)&&!dir.join(format!("native-mining-{label}-crack.bmp")).exists(){
      renderer.set_crack_stage(control.stage());renderer.draw(&w,&cam,1280,720);Renderer::capture(&dir.join(format!("native-mining-{label}-crack.bmp")),1280,720).map_err(|e|e.to_string())?;
    }
  }
  renderer.set_crack_stage(None);assert_eq!(w.get(target.0,target.1,target.2),AIR);
  assert!(w.drops.iter().any(|d|d.stack==ItemStack::new(item,count)));
  for _ in 0..8{w.tick_drops(&mut cam);}
  renderer.sync(&mut w,&cam);renderer.draw(&w,&cam,1280,720);Renderer::capture(&dir.join(format!("native-mining-{label}-drop.bmp")),1280,720).map_err(|e|e.to_string())?;
  let file=dir.join(format!("native-mining-{label}-drop.xyo"));
  w.save(&file,&cam).map_err(|e|e.to_string())?;
  let(mut reopened,mut player)=World::restore_with_source(&file,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;
  assert_eq!(reopened.get(target.0,target.1,target.2),AIR);
  assert!(reopened.drops.iter().any(|d|d.stack==ItemStack::new(item,count)));
  // Approach the actual item entity, not an inventory injection.
  for _ in 0..60{
    if let Some(d)=reopened.drops.iter().find(|d|d.stack.id==item){player.x=d.body.pos[0]as f32;player.y=d.body.pos[1]as f32;player.z=d.body.pos[2]as f32;player.motion_position=None;}
    reopened.tick_drops(&mut player);
    if (0..=35).any(|i|player.inventory_stack(i).id==item){break}
  }
  assert!((0..=35).any(|i|player.inventory_stack(i).id==item));
  renderer.sync(&mut reopened,&player);renderer.draw(&reopened,&player,1280,720);
  renderer.draw_survival_inventory(&player,1280,720,(0,0),ItemStack::EMPTY);
  Renderer::capture(&dir.join(format!("native-mining-{label}-picked-inventory.bmp")),1280,720).map_err(|e|e.to_string())?;
  report+=&format!("{label}_generated_target={target:?} ticks={ticks} source_before=true mined_drop_item={item} count={count} save_reopen=true pickup=true\n");
 }
 fs::write(dir.join("native-underground-mining-proof.txt"),report).map_err(|e|e.to_string())?;Ok(())
 }
}
"""+'\n'+marker)
p.write_text(s)


