from pathlib import Path
import hashlib
p=Path(__file__).parent/'native-run'/'src'
def once(name,old,new):
 f=p/name;b=f.read_bytes();assert b.count(old)==1,(name,b.count(old));f.write_bytes(b.replace(old,new));print(name,hashlib.sha256(f.read_bytes()).hexdigest().upper())
once('tool.rs',b'||crate::sugar_cane::is(block)||block==crate::cactus::FLOWER);',b'||crate::sugar_cane::is(block)||block==crate::cactus::FLOWER||crate::dry_vegetation::is(block));')
wash=r''' // Source dry plant fluid oracle case1: same actual source Water FluidState event, not a fake visual replacement.
 use sha2::{Digest,Sha256};
 let wash_source=std::env::var("XYO_SOURCE_DRY_PLANT_FLUID_WASH").map_err(|_|"Original dry plant wash source required")?;
 let wb=fs::read(wash_source).map_err(|e|e.to_string())?;assert_eq!(format!("{:X}",Sha256::digest(&wb)),"77B3716709F13D493DCDA3F2A04F8348724B1413B213FD185F81132E591D8A92");
 let st=std::str::from_utf8(&wb).unwrap();let rows=st.lines().map(|l|l.split('\t').collect::<Vec<_>>()).filter(|v|v.get(1)==Some(&"1")).collect::<Vec<_>>();
 let source_case=rows.iter().find(|v|v[0]=="C").unwrap();assert_eq!(&source_case[2..],["water","0","17","17","minecraft:blocks/dead_bush","2365","true"]);
 let o=(15,160,8);let mut wash=new_normal_world(cfg,17)?;wash.stream(18.5,14.5,3);if let Some(e)=wash.source_error(){return Err(e)}wash.clock.total=6000;wash.water_running=false;
 let abs=|q:Pos|(o.0+q.0,o.1+q.1,o.2+q.2);let rel=|q:Pos|(q.0-o.0,q.1-o.1,q.2-o.2);
 for dy in -2..=2{for dz in -7..=7{for dx in -7..=7{wash.set(abs((dx,dy,dz)),if dy==-1{STONE}else{AIR});}}}
 wash.set(abs((1,-1,0)),SAND);wash.set(abs((1,0,0)),d::DEAD);wash.set(o,WATER_START);assert_eq!(wash.get(16,160,8),d::DEAD);assert_eq!(wash.get(15,160,8),WATER_START);
 wash.drops.clear();wash.water_tick=100;wash.water_running=true;wash.water_queue=fluid::WaterQueue::new();wash.lava_queue=fluid::WaterQueue::new();wash.falling=falling::Falling::default();wash.falling.tick=100;wash.leaf_queue=oak_leaves::Queue::default();wash.leaf_queue.tick=100;wash.weather_rng=weather::LegacyWeatherRng::seeded(17);
 let raw=|w:&World,q:Pos|crate::fluid_runtime::runtime_block(w,q,w.get(q.0,q.1,q.2)).raw;
 let mut initial=std::collections::BTreeMap::<Pos,u32>::new();for dy in -1..=2{for dz in -7..=7{for dx in -7..=7{let p=(dx,dy,dz);let expected=if p==(0,0,0){WATER_START}else if p==(1,0,0){d::DEAD}else if p==(1,-1,0){SAND}else if dy==-1{STONE}else{AIR};let q=abs(p);assert_eq!(wash.get(q.0,q.1,q.2),expected,"Source exact wash prestate {p:?}");initial.insert(p,raw(&wash,q));}}}
 let mut wash_actor=wash.spawn_survival();wash_actor.selected=0;wash_actor.set_inventory_stack(27,ItemStack::EMPTY);wash_actor.motion_position=None;wash_actor.motion_velocity=None;
 let wash_view=camera(&wash_actor,[17.4,162.4,11.3],[15.8,160.4,8.5]);let mut wash_live=LiveEnvironment::new(lightblocks::installed_profiles()?,lightblocks::installed_profiles()?);
 renderer.set_source_visual_options(true,0.5);renderer.set_improved_transparency(false);renderer.set_qa_fluid_frame(Some(0));
 let keys=wash.chunks.keys().copied().collect::<std::collections::BTreeSet<_>>();let deferred=wash.water_deferred;
 let wash_shoot=|w:&mut World,label:&str,live:&mut LiveEnvironment,renderer:&mut Renderer|->Result<(),String>{let before=(w.water_queue.pending.clone(),w.lava_queue.pending.clone(),w.falling.pending.clone(),w.water_tick,w.weather_rng,w.drops.iter().map(|d|(d.stack,d.body.pos,d.body.age,d.body.delay)).collect::<Vec<_>>());
   shoot(w,&wash_view,label,live,renderer)?;assert_eq!(renderer.qa_actual_fluid_frame(),Some(0));assert_eq!(w.chunks.keys().copied().collect::<std::collections::BTreeSet<_>>(),keys);
   assert_eq!((w.water_queue.pending.clone(),w.lava_queue.pending.clone(),w.falling.pending.clone(),w.water_tick,w.weather_rng,w.drops.iter().map(|d|(d.stack,d.body.pos,d.body.age,d.body.delay)).collect::<Vec<_>>()),before);assert_eq!(w.water_deferred,deferred);Ok(())};
 wash_shoot(&mut wash,"water-wash-before",&mut wash_live,renderer)?;wash.process_fluid_event(fluid::FluidKind::Water,o);
 let pos=|v:&[&str],i:usize|->Pos{(v[i].parse().unwrap(),v[i+1].parse().unwrap(),v[i+2].parse().unwrap())};
 let n=|v:&[&str],i:usize|->u32{v[i].parse().unwrap()};
 let source_changes=rows.iter().filter(|v|v[0]=="D").map(|v|(pos(v,2),(n(v,5),n(v,6)))).collect::<std::collections::BTreeMap<_,_>>();
 let actual_changes=initial.iter().filter_map(|(&p,&old)|{let new=raw(&wash,abs(p));(new!=old).then_some((p,(old,new)))}).collect::<std::collections::BTreeMap<_,_>>();assert_eq!(actual_changes,source_changes);assert_eq!(actual_changes.len(),4);
 let source_q=rows.iter().filter(|v|v[0]=="Q"&&v[3]=="fluid").map(|v|{assert_eq!(&v[8..11],["minecraft:water","105","NORMAL"]);(n(v,9)as u64,pos(v,5))}).collect::<Vec<_>>();
 let actual_q=wash.water_queue.pending.iter().map(|(&(due,_),&p)|(due,rel(p))).collect::<Vec<_>>();assert_eq!(actual_q,source_q);assert_eq!(actual_q.len(),5);assert!(wash.lava_queue.pending.is_empty());
 let source_bq=rows.iter().filter(|v|v[0]=="Q"&&v[3]=="block").map(|v|{assert_eq!(v[10],"NORMAL");(n(v,9)as u64,pos(v,5),v[8].to_string())}).collect::<Vec<_>>();
 let actual_bq=wash.falling.pending.iter().map(|(&(due,_),&(p,b))|(due,rel(p),crate::palette::game_state(b).name.clone())).collect::<Vec<_>>();assert_eq!(actual_bq,source_bq);assert_eq!(actual_bq.len(),1);
 let source_i=rows.iter().find(|v|v[0]=="I").unwrap();assert_eq!(&source_i[3..6],["minecraft:stick","1083","2"]);assert_eq!(wash.drops.len(),1);let stick=&wash.drops[0];assert_eq!(stick.stack,ItemStack::new(STICK,2));assert_eq!((stick.body.age,stick.body.delay),(0,10));
 for j in 0..3{assert!((stick.body.pos[j]-[o.0,o.1,o.2][j]as f64-source_i[6+j].parse::<f64>().unwrap()).abs()<8e-13);}
 let source_r=rows.iter().find(|v|v[0]=="R").unwrap();let mut lr=wash.weather_rng;let next=lr.next_long();assert_eq!(raw(&wash,abs((1,0,0))),n(source_r,2));assert_eq!(next,source_r[4].parse::<i64>().unwrap());assert_eq!(wash.water_deferred,deferred);
 wash_shoot(&mut wash,"water-wash-after",&mut wash_live,renderer)?;
 let mut ledger=format!("SOURCE\tcase1\tsha=77B3716709F13D493DCDA3F2A04F8348724B1413B213FD185F81132E591D8A92\tNormal_diagnostic\tseed17\tgameTime100\tphase0\n");
 for (p,(old,new)) in actual_changes{ledger+=&format!("D\t{}\t{}\t{}\t{old}\t{new}\n",p.0,p.1,p.2);}
 for (due,p) in actual_q{ledger+=&format!("Q\tfluid\t{due}\t{}\t{}\t{}\n",p.0,p.1,p.2);}
 for (due,p,name) in actual_bq{ledger+=&format!("Q\tblock\t{due}\t{}\t{}\t{}\t{name}\n",p.0,p.1,p.2);}
 ledger+=&format!("I\tminecraft:stick\t2\t{:.12}\t{:.12}\t{:.12}\tage0\tpickup10\nR\tLevel_nextLong={next}\tdeferred_unchanged=true\tqueue_and_chunks_draw_invariant=true\n",wash.drops[0].body.pos[0]-o.0 as f64,wash.drops[0].body.pos[1]-o.1 as f64,wash.drops[0].body.pos[2]-o.2 as f64);
 fs::write(dir.join("native-dry-vegetation-water-wash-ledger.tsv"),ledger).map_err(|e|e.to_string())?;
'''
old=b' fs::write(dir.join("native-dry-vegetation-proof.txt"),'
once('main.rs',old,wash.encode()+old)
