from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage')/'native-run/src'
p=q/'world.rs';s=p.read_text();a=s.index('#[test]\nfn source_acacia_native_leaf_lifecycle_when_supplied()');b=s.index('\n#[test]',a+8);t=s[a:b].replace('ACACIA','JUNGLE').replace('Acacia','Jungle').replace('acacia','jungle');s=s[:b]+'\n'+t+s[b:];p.write_text(s)
p=q/'jungle_sapling.rs';s=p.read_text();s=s.replace('#[cfg(test)]fn jungle_growth_fixture','pub(crate) fn jungle_growth_fixture').replace('#[cfg(test)]pub(crate) fn jungle_source_state','pub(crate) fn jungle_source_state')
s+=r'''
/// Original direct bonemeal scenes for the bounded QA proof only; not natural generation.
/// The actual source cases are scene0 normal, scene1 complete 2x2, scene2 blocked 2x2.
pub(crate) fn source_meal_case(scene:i32)->Result<(BTreeMap<Pos,NativeId>,i64),String>{
 use sha2::{Digest,Sha256};
 let root=std::path::PathBuf::from(std::env::var("XYO_JUNGLE_SAPLING_REFERENCE").map_err(|_|"Original jungle sapling source fixture required")?);
 let bytes=std::fs::read(root.join("source-jungle-sapling-meal-v3.tsv")).map_err(|e|e.to_string())?;
 assert_eq!(format!("{:X}",Sha256::digest(&bytes)),"F7181E79F4FE34ADF7DD81D26C78EC3ABEC913C77080A7715F5052C10CE7C308");
 let mut selected=false;let mut meta=None;let mut out=BTreeMap::new();
 for l in std::str::from_utf8(&bytes).map_err(|e|e.to_string())?.lines(){
  let v=l.split('\t').collect::<Vec<_>>();
  if v[0]=="F"{
   if selected{break}
   selected=v[1]==scene.to_string()&&v[2]=="1"&&v[3]=="111"&&v[4]=="-31";
   if selected{assert_eq!(&v[5..7],&["true","4"]);meta=Some((v[7].parse::<i64>().unwrap(),v[8].parse::<usize>().unwrap()));}
  }else if selected&&v[0]=="B"{assert!(out.insert((v[1].parse().unwrap(),v[2].parse().unwrap(),v[3].parse().unwrap()),jungle_source_state(v[4])).is_none());}
 }
 let (peek,count)=meta.ok_or("Original exact meal scene absent")?;
 assert_eq!(out.len(),count);assert_eq!(count,[68,475,0][scene as usize]);Ok((out,peek))
}
pub(crate) fn prepare_direct_case(w:&mut World,root:Pos,scene:i32){
 for dy in -1..=16{for dz in -9..=9{for dx in -9..=9{
  let q=(root.0+dx,root.1+dy,root.2+dz);let want=jungle_growth_fixture((dx,dy,dz),scene,1,true);
  if w.get(q.0,q.1,q.2)!=want{assert!(w.set(q,want));}
 }}}
}
pub(crate) fn perform_direct_meal(w:&mut World,p:&mut Player,root:Pos,scene:i32)->Result<BTreeMap<Pos,NativeId>,String>{
 let (expected,next)=source_meal_case(scene)?;
 w.weather_rng.state=crate::farm::FarmRandom::new(-31i64 as u64).random;
 p.x=root.0 as f32+0.5;p.y=root.1 as f32;p.z=root.2 as f32-3.5;p.motion_position=None;p.motion_velocity=None;p.grounded=true;p.yaw=180.;
 p.pitch=((root.1 as f32+0.25-(p.y+1.62))/4.).atan().to_degrees();p.selected=0;
 let meal=crate::lichen_interactions::BONE_MEAL;p.set_inventory_stack(27,ItemStack::new(meal,5));
 assert_eq!(w.hit(p.eye(),p.direction(),4.5).map(|h|h.block),Some(root));
 assert!(w.interact_item(p,true));assert_eq!(p.inventory_stack(27),ItemStack::new(meal,4));
 let mut rng=w.weather_rng;assert_eq!(rng.next_long(),next,"Actual source Jungle meal RNG phase");
 let mut actual=BTreeMap::new();
 for dx in -9..=9{for dz in -9..=9{for dy in -1..=16{
  let q=(root.0+dx,root.1+dy,root.2+dz);let before=jungle_growth_fixture((dx,dy,dz),scene,1,true);let b=w.get(q.0,q.1,q.2);
  if b!=before{actual.insert((dx,dy,dz),b);}
 }}}
 assert_eq!(actual,expected,"Actual source Jungle meal scene{scene}");assert!(w.drops.is_empty());
 Ok(actual)
}
#[test]fn source_jungle_actual_world_meal_and_blocked_group_when_supplied(){
 if std::env::var_os("XYO_JUNGLE_SAPLING_REFERENCE").is_none(){return}
 for scene in 0..=2{
  let mut w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![AIR]});let root=(15,111,8);
  for x in -1..=2{for z in -1..=1{w.load_chunk((x,z));}}
  prepare_direct_case(&mut w,root,scene);let mut p=w.spawn_survival();
  let got=perform_direct_meal(&mut w,&mut p,root,scene).unwrap();
  let path=std::env::temp_dir().join(format!("jungle-direct-meal-{scene}-{}-isolated.xyo",std::process::id()));
  w.save(&path,&p).unwrap();let(mut restored,rp)=World::restore(&path).unwrap();
  for x in -1..=2{for z in -1..=1{restored.load_chunk((x,z));}}
  for dx in -9..=9{for dz in -9..=9{for dy in -1..=16{let q=(root.0+dx,root.1+dy,root.2+dz);assert_eq!(w.get(q.0,q.1,q.2),restored.get(q.0,q.1,q.2));}}}
  assert_eq!(w.weather_rng.state,restored.weather_rng.state);assert_eq!(w.leaf_queue,restored.leaf_queue);assert_eq!(p.inventory_stack(27),rp.inventory_stack(27));std::fs::remove_file(path).unwrap();
  println!("actual_jungle_direct_meal_scene={scene} source_changed={} exact_state_Level_rng_inventory_and_reopen=true",got.len());
 }
}
'''
p.write_text(s)
print('new direct actual meal and wet leaf lifecycle controls')