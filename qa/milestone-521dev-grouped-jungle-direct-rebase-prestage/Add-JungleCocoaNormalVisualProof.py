from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage')
p=q/'native-run/src/main.rs';s=p.read_text()
a='        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_ACACIA_RUNTIME_ONLY_QA").is_some()){'
assert s.count(a)==1
b='''        if let Some(dir)=cfg.proof.as_ref().filter(|_|std::env::var_os("XYO_JUNGLE_COCOA_RUNTIME_ONLY_QA").is_some()){
            let env=env_source.as_ref().ok_or("Source environment missing")?;let sky=sky_source.as_ref().ok_or("Source sky missing")?;let moon=moon_source.as_ref().ok_or("Source moon missing")?;
            unsafe{jungle_cocoa_direct_visual_proof(&cfg,&mut renderer,dir,env,sky,moon)?;}
            fs::write(dir.join("jungle-cocoa-focused-pass.txt"),"PASS").map_err(|e|e.to_string())?;return Ok(());
        }
'''+a
s=s.replace(a,b)
a='let acacia_scope=std::env::var_os("XYO_GROUND_ACACIA_ONLY_QA").is_some();'
assert s.count(a)==1;s=s.replace(a,a+'let jungle_scope=std::env::var_os("XYO_GROUND_JUNGLE_COCOA_ONLY_QA").is_some();')
s=s.replace('+acacia_scope as u8)<=1','+acacia_scope as u8+jungle_scope as u8)<=1')
a='else if acacia_scope{vec![crate::acacia_tree::LOG_Y,crate::acacia_tree::LEAF_END,crate::acacia_tree::SAPLING_ITEM]}else{CATALOG.to_vec()}'
assert s.count(a)==1
s=s.replace(a,'else if acacia_scope{vec![crate::acacia_tree::LOG_Y,crate::acacia_tree::LEAF_END,crate::acacia_tree::SAPLING_ITEM]}else if jungle_scope{crate::jungle_tree::LOG_BASES.into_iter().map(|x|x+1).chain([crate::jungle_tree::LEAF_END,crate::jungle_tree::SAPLING_ITEM,crate::cocoa::BEANS]).collect()}else{CATALOG.to_vec()}')
s+=r'''
unsafe fn jungle_cocoa_direct_visual_proof(cfg:&Launch,renderer:&mut Renderer,dir:&std::path::Path,env:&environment::Environment,sky:&environment::SkyEnvironment,moon:&stars::MoonTimeline)->Result<(),String>{unsafe{
 use crate::jungle_tree as j;use crate::cocoa::{Cocoa,Dir};use crate::jungle_sapling as js;
 let root=(-6081,111,-1480);
 let mut live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);
 let mut capture=|w:&mut World,p:&Player,name:&str|->Result<(),String>{
  live.refresh(renderer,w,p,env,sky,moon)?;renderer.sync(w,p);renderer.draw(w,p,1280,720);
  Renderer::capture(&dir.join(name),1280,720).map_err(|e|e.to_string())
 };
 let mut frame=Vec::new();
 for scene in 0..=1{
  let mut w=new_normal_world(cfg,2641)?;let mut p=w.spawn_survival();
  p.x=root.0 as f32+0.5;p.y=root.1 as f32;p.z=root.2 as f32-3.5;p.motion_position=None;p.motion_velocity=None;p.grounded=true;
  w.stream(p.x,p.z,3);
  // Controlled Normal-world platform, not a natural tree claim.
  js::prepare_direct_case(&mut w,root,if scene==1{2}else{0});
  p.yaw=180.;p.pitch=((root.1 as f32+0.25-(p.y+1.62))/4.).atan().to_degrees();
  if scene==0{
   assert!(w.set(root,AIR));p.selected=0;p.set_inventory_stack(27,ItemStack::new(j::SAPLING_ITEM,2));
   p.pitch=((root.1 as f32-0.001-(p.y+1.62))/4.).atan().to_degrees();
   assert_eq!(w.hit(p.eye(),p.direction(),4.5).map(|h|h.block),Some((root.0,root.1-1,root.2)));
   assert!(w.interact_item(&mut p,true));assert_eq!(w.get(root.0,root.1,root.2),j::SAPLING_0);assert_eq!(p.inventory_stack(27).count,1);
   p.pitch=((root.1 as f32+0.25-(p.y+1.62))/4.).atan().to_degrees();
   capture(&mut w,&p,"native-jungle-sapling-planted.bmp")?;
   p.set_inventory_stack(27,ItemStack::new(crate::lichen_interactions::BONE_MEAL,5));w.weather_rng.state=crate::farm::FarmRandom::new(-31i64 as u64).random;
   assert!(w.interact_item(&mut p,true));assert_eq!(p.inventory_stack(27).count,4);assert_eq!(w.get(root.0,root.1,root.2),j::SAPLING_1);let mut rr=w.weather_rng;assert_eq!(rr.next_long(),6541254794398953614);
  }else{
   let got=js::perform_direct_meal(&mut w,&mut p,root,2)?;assert!(got.is_empty());
   capture(&mut w,&p,"native-jungle-mega-blocked.bmp")?;
   assert!(w.set((root.0,root.1+3,root.2),AIR));
   capture(&mut w,&p,"native-jungle-mega-before.bmp")?;
  }
  let actual=js::perform_direct_meal(&mut w,&mut p,root,scene)?;
  let expected=if scene==0{68}else{475};assert_eq!(actual.len(),expected);
  // Eye is outside actual source tree bounds; use ordinary Normal-world renderer.
  p.x=root.0 as f32+7.5;p.y=root.1 as f32+4.;p.z=root.2 as f32-19.5;p.grounded=false;
  let eye=p.eye();let target=[root.0 as f32+0.5,root.1 as f32+6.,root.2 as f32+0.5];let d=[target[0]-eye[0],target[1]-eye[1],target[2]-eye[2]];
  p.yaw=d[0].atan2(-d[2]).to_degrees();p.pitch=d[1].atan2((d[0]*d[0]+d[2]*d[2]).sqrt()).to_degrees();
  assert_eq!(w.get(eye[0].floor() as i32,eye[1].floor() as i32,eye[2].floor() as i32),AIR);
  let mut min=[f64::INFINITY;2];let mut max=[f64::NEG_INFINITY;2];let(sy,cy)=(p.yaw as f64).to_radians().sin_cos();let(sp,cp)=(p.pitch as f64).to_radians().sin_cos();
  let right=[cy,0.,sy];let up=[-sy*sp,cp,cy*sp];let forward=[sy*cp,sp,-cy*cp];let scale=360./35f64.to_radians().tan();
  for (&(x,y,z),&b) in &actual{if b==AIR||y<0{continue}for a in 0..=1{for h in 0..=1{for c in 0..=1{
   let r=[(root.0+x+a)as f64-eye[0]as f64,(root.1+y+h)as f64-eye[1]as f64,(root.2+z+c)as f64-eye[2]as f64];let dot=|v:[f64;3]|r[0]*v[0]+r[1]*v[1]+r[2]*v[2];let depth=dot(forward);assert!(depth>0.1);
   let s=[640.+scale*dot(right)/depth,360.-scale*dot(up)/depth];for i in 0..2{min[i]=min[i].min(s[i]);max[i]=max[i].max(s[i]);}
  }}}}
  assert!(min[0]>=60.&&min[1]>=35.&&max[0]<=1220.&&max[1]<=635.,"Actual direct Jungle tree whole visible bounds {min:?} {max:?}");
  let name=if scene==0{"native-jungle-single-grown.bmp"}else{"native-jungle-mega-grown.bmp"};capture(&mut w,&p,name)?;
  if scene==1{
   let save=dir.join("jungle-mega-grown-isolated.xyo");w.save(&save,&p).map_err(|e|e.to_string())?;let(mut rw,rp)=World::restore_with_source(&save,|seed|open_source_terrain(cfg,seed)).map_err(|e|e.to_string())?;rw.stream(rp.x,rp.z,3);
   for (&(x,y,z),&b) in &actual{assert_eq!(rw.get(root.0+x,root.1+y,root.2+z),b);}assert_eq!(rw.weather_rng.state,w.weather_rng.state);assert_eq!(rw.leaf_queue,w.leaf_queue);assert_eq!(rp.inventory_stack(27),p.inventory_stack(27));
   capture(&mut rw,&rp,"native-jungle-mega-reopened.bmp")?;
  }
  frame.push(format!("scene={scene} exact_source_changed={expected} source_Level_rng_inventory=true whole_source_projection={min:?}/{max:?} eye={eye:?}"));
 }
 // Same-cell Cocoa outline/ray source control, actual Survival right-click and support loss.
 let mut w=new_normal_world(cfg,2641)?;let c=root;let support=(c.0+1,c.1,c.2);let mut p=w.spawn_survival();p.x=c.0 as f32-2.5;p.y=c.1 as f32-1.12;p.z=c.2 as f32+0.5;p.motion_position=None;p.motion_velocity=None;p.grounded=false;p.yaw=90.;p.pitch=0.;w.stream(p.x,p.z,3);
 for dx in -9..=9{for dz in -9..=9{for dy in -2..=8{let pos=(c.0+dx,c.1+dy,c.2+dz);let want=if dy==-2{GRASS}else{AIR};if w.get(pos.0,pos.1,pos.2)!=want{w.set(pos,want);}}}}
 assert!(w.set(support,j::LOG_Y));p.selected=0;p.set_inventory_stack(27,ItemStack::new(crate::cocoa::BEANS,3));assert_eq!(w.hit(p.eye(),p.direction(),4.5).map(|h|h.block),Some(support));assert!(w.interact_item(&mut p,true));assert_eq!(w.get(c.0,c.1,c.2),Cocoa{age:0,facing:Dir::East}.encode());assert_eq!(p.inventory_stack(27).count,2);
 let target_hit=w.hit([c.0 as f32-2.5,c.1 as f32+0.55,c.2 as f32+0.5],[1.,0.,0.],4.5).unwrap();let adjacent=w.hit([c.0 as f32-2.5,c.1 as f32+0.55,c.2 as f32+0.10],[1.,0.,0.],4.5).unwrap();assert_eq!(target_hit.block,c);assert_eq!(adjacent.block,support);assert_eq!(target_hit.face,(-1,0,0));assert_eq!(adjacent.face,(-1,0,0));
 capture(&mut w,&p,"native-cocoa-placed-age0.bmp")?;
 p.set_inventory_stack(27,ItemStack::new(crate::lichen_interactions::BONE_MEAL,3));assert!(w.interact_item(&mut p,true));assert!(w.interact_item(&mut p,true));assert!(!w.interact_item(&mut p,true));assert_eq!(p.inventory_stack(27).count,1);assert_eq!(w.get(c.0,c.1,c.2),Cocoa{age:2,facing:Dir::East}.encode());
 capture(&mut w,&p,"native-cocoa-grown-age2.bmp")?;
 assert!(w.set(support,AIR));assert_eq!(w.get(c.0,c.1,c.2),AIR);assert_eq!(w.drops.len(),1);assert_eq!(w.drops[0].stack,ItemStack::new(crate::cocoa::BEANS,3));
 capture(&mut w,&p,"native-cocoa-support-loss-beans.bmp")?;
 frame.push("cocoa_source_age0_east_actual_hit_and_adjacent_miss_same_cell=true meal2_age2_count3_support_loss=true".into());
 fs::write(dir.join("native-jungle-cocoa-runtime-proof.txt"),frame.join("\n")).map_err(|e|e.to_string())?;Ok(())
}}
'''
p.write_text(s)
print('direct Normal runtime visuals and seven actual source ground item scope')