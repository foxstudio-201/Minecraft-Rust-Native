// PRIVATE source-derived draft; not compiled into canonical. Source original Mth.sin/cos
// and LivingEntity.createItemStackToDrop(stack, true, false); only nonnegative angle.
use crate::farm::FarmRandom;
use crate::ore_feature::OreRandom;
pub fn source_death_scatter(rng: &mut FarmRandom) -> [f64;3] {
    let speed=OreRandom::next_float(rng)*0.5f32;
    let angle=OreRandom::next_float(rng)*6.2831855f32;
    let x=(angle as f64)*10430.378350470453;
    let sin=((x+0.5)as i64 & 65535)as f64;
    let cos=((x+16384.0+0.5)as i64 & 65535)as f64;
    let s=(sin*std::f64::consts::TAU/65536.).sin()as f32;
    let c=(cos*std::f64::consts::TAU/65536.).sin()as f32;
    [(-s*speed)as f64,0.2f32 as f64,(c*speed)as f64]
}
#[test]
fn original_death_scatter_and_rng_when_supplied(){
 use std::collections::BTreeMap;use sha2::{Digest,Sha256};
 let Ok(file)=std::env::var("XYO_DEATH_INVENTORY_REFERENCE") else{return};
 let raw=std::fs::read(file).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"0454B318715DE4E61C80D9854F4B885D2E28151793459D055681F213C6F52788");
 let mut by_case=BTreeMap::<String,FarmRandom>::new();let (mut ticks,mut g)=(0,0);let mut max=0f64;
 for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();match v[0]{
  "D"=>{let seed=v[1].split('_').nth(2).unwrap().parse::<u64>().unwrap();assert!(by_case.insert(v[1].into(),FarmRandom::new(seed)).is_none());}
  "E"=>{let actual=source_death_scatter(by_case.get_mut(v[1]).unwrap());for j in 0..3{max=max.max((actual[j]-v[10+j].parse::<f64>().unwrap()).abs());}assert_eq!((&v[13..17]),["40","0","true","true"]);ticks+=1;}
  "G"=>{assert_eq!(OreRandom::next_long(by_case.get_mut(v[1]).unwrap())as i64,v[3].parse::<i64>().unwrap());g+=1;}
  _=>{}
 }}
 assert_eq!((ticks,g,by_case.len()),(84,24,24));assert!(max<5.1e-13);println!("source_original_death_scatter_84_items_24_rng_exact=true max_float_error={max}");
}
// Java yaw/pitch exactly; Native camera convention conversion requires runtime fixture.
fn source_trig(angle:f64,cos:bool)->f32{
 let i=((angle.abs()*10430.378350470453+if cos{16384.0}else{0.0}+0.5)as i64&65535)as f64;
 let x=(i*std::f64::consts::TAU/65536.).sin()as f32;
 if !cos&&angle<0.{-x}else{x}
}
pub fn source_menu_drop(rng:&mut FarmRandom,java_yaw:f32,java_pitch:f32)->[f64;3]{
 let x=(java_pitch*0.017453292f32)as f64;let y=(java_yaw*0.017453292f32)as f64;
 let (sx,cx,sy,cy)=(source_trig(x,false),source_trig(x,true),source_trig(y,false),source_trig(y,true));
 let a=OreRandom::next_float(rng)*6.2831855f32;let magnitude=0.02f32*OreRandom::next_float(rng);
 [(-sy*cx*0.3f32)as f64+(a as f64).cos()*magnitude as f64,
  ((-sx*0.3f32+0.1f32)+(OreRandom::next_float(rng)-OreRandom::next_float(rng))*0.1f32)as f64,
  (cy*cx*0.3f32)as f64+(a as f64).sin()*magnitude as f64]
}
#[test]fn original_death_container_scatter_and_non_scatter_when_supplied(){
 use std::collections::BTreeMap;use sha2::{Digest,Sha256};
 let Ok(file)=std::env::var("XYO_DEATH_CONTAINER_REFERENCE")else{return};let raw=std::fs::read(file).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),"34D5223A5404A387FB21F450FBE66A88D98DF14B40B797ABBC408C13CFD454E8");
 let mut rngs=BTreeMap::<String,FarmRandom>::new();let mut totals=(0,0);let mut max=0f64;
 for line in std::str::from_utf8(&raw).unwrap().lines(){let v=line.split('\t').collect::<Vec<_>>();if v[0]!="E"{continue}let rng=rngs.entry(v[1].into()).or_insert_with(||FarmRandom::new(v[1].split('_').last().unwrap().parse().unwrap()));let xyz=if v[3]=="true"{totals.0+=1;source_death_scatter(rng)}else{assert_eq!(v[3],"false");totals.1+=1;source_menu_drop(rng,73.,-29.)};assert_eq!(v[4],"false");assert_eq!(v[14],"40");for i in 0..3{max=max.max((xyz[i]-v[11+i].parse::<f64>().unwrap()).abs());}}
 assert_eq!((totals,rngs.len()),((12,24),8));assert!(max<5.1e-13);println!("source_actual_death_scatter12_menu_drop24_seeded_exact=true max_float_error={max}");
}

use crate::world::*;
fn fixture_item(name:&str,count:&str,wear:&str)->ItemStack{
 let id=match name{"minecraft:air"=>AIR,"minecraft:dirt"=>DIRT,"minecraft:stone"=>STONE,"minecraft:oak_planks"=>PLANK,"minecraft:apple"=>APPLE,"minecraft:bread"=>BREAD,"minecraft:wooden_pickaxe"=>WOODEN_PICKAXE,"minecraft:shears"=>crate::lichen::SHEARS,"minecraft:stick"=>STICK,"minecraft:birch_planks"=>41,"minecraft:iron_ore"=>IRON_ORE,"minecraft:coal"=>COAL,"minecraft:iron_ingot"=>IRON_INGOT,_=>panic!("Unknown original fixture item {name}")};ItemStack::new(id,count.parse().unwrap()).with_damage(wear.parse().unwrap())
}
fn native_slot(source:&str)->usize{match source.parse::<usize>().unwrap(){s@0..=8=>27+s,s@9..=35=>s-9,40=>36,_=>panic!("Unsupported original fixture slot {source}")}}
fn original_cases(file:&str,sha:&str)->Option<std::collections::BTreeMap<String,Vec<Vec<String>>>>{
 use sha2::{Digest,Sha256};let Ok(file)=std::env::var(file)else{return None};let raw=std::fs::read(file).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&raw)),sha);
 let mut cases=std::collections::BTreeMap::<String,Vec<Vec<String>>>::new();for l in std::str::from_utf8(&raw).unwrap().lines(){let v=l.split('\t').map(str::to_string).collect::<Vec<_>>();if v[0]=="DEFAULT"{assert_eq!(&v[1..],["false","false","40"]);continue}cases.entry(v[1].clone()).or_default().push(v);}Some(cases)
}
fn fixture_world()->(World,Player){let w=World::new_flat(2641,FlatSpec{min:-64,height:384,layers:vec![STONE;175]});let mut p=w.spawn_survival();p.x=8.5;p.y=112.;p.z=8.5;p.motion_position=None;p.motion_velocity=None;p.pose=PlayerPose::Standing;(w,p)}
fn inv_stage(rows:&[Vec<String>],stage:&str,p:&Player)->usize{let mut n=0;for v in rows.iter().filter(|v|v[0]=="I"&&v[2]==stage){assert_eq!(p.inventory_stack(native_slot(&v[3])),fixture_item(&v[4],&v[5],&v[6]),"Source stage {v:?}");n+=1}n}
fn set_before(rows:&[Vec<String>],p:&mut Player){for v in rows.iter().filter(|v|v[0]=="I"&&v[2]=="before"){p.set_inventory_stack(native_slot(&v[3]),fixture_item(&v[4],&v[5],&v[6]));}}
fn near_vec(a:[f64;3],v:&[String],i:usize)->bool{(0..3).all(|j|(a[j]-v[i+j].parse::<f64>().unwrap()).abs()<5.1e-13)}
fn check_drop(d:&crate::drops::DropEntity,v:&[String],item:usize,pos:usize,vel:usize,delay:usize){assert_eq!(d.stack,fixture_item(&v[item],&v[item+1],&v[item+2]));assert!(near_vec(d.body.pos,v,pos)&&near_vec(d.body.velocity,v,vel),"Source full drop {v:?} actual {:?}/{:?}",d.body.pos,d.body.velocity);assert_eq!(d.body.delay,v[delay].parse::<u16>().unwrap());assert_eq!(d.body.age,0);}
#[test]fn source_equipment_death_and_respawn_actual_native_fixture_when_supplied(){
 let Some(cases)=original_cases("XYO_DEATH_INVENTORY_REFERENCE","0454B318715DE4E61C80D9854F4B885D2E28151793459D055681F213C6F52788")else{return};let (mut inv,mut h,mut e,mut g)=(0,0,0,0);
 let output=std::path::PathBuf::from(std::env::var("XYO_DEATH_TEST_OUTPUT").unwrap());std::fs::create_dir_all(&output).unwrap();
 for (case,rows) in cases{
  let v=case.split('_').collect::<Vec<_>>();let keep=v[1]=="true";let seed=v[2].parse::<u64>().unwrap();let mut rng=FarmRandom::new(seed);let (mut w,mut p)=fixture_world();p.selected=v[3].parse().unwrap();p.health=1.;p.food=7;p.saturation=1.25;set_before(&rows,&mut p);
  for stage in ["before","dead","respawn","reopened"]{
   if stage=="dead"{w.source_fixture_death_equipment(&mut p,keep,&mut rng);let actual=rows.iter().filter(|v|v[0]=="E").collect::<Vec<_>>();assert_eq!(w.drops.len(),actual.len());for (d,v) in w.drops.iter().zip(actual){check_drop(d,v,4,7,10,13);e+=1;}
    let gr=rows.iter().find(|v|v[0]=="G").unwrap();assert_eq!(OreRandom::next_long(&mut rng)as i64,gr[3].parse::<i64>().unwrap());g+=1;
   }else if stage=="respawn"{w.source_fixture_respawn_equipment(&mut p,keep);}else if stage=="reopened"{let file=output.join(format!("{case}.xyo"));let old=w.drops.iter().map(|d|(d.stack,d.body.pos,d.body.velocity,d.body.delay,d.body.age)).collect::<Vec<_>>();w.save(&file,&p).unwrap();let (nw,np)=World::restore(&file).unwrap();assert_eq!(nw.drops.iter().map(|d|(d.stack,d.body.pos,d.body.velocity,d.body.delay,d.body.age)).collect::<Vec<_>>(),old);w=nw;p=np;}
   inv+=inv_stage(&rows,stage,&p);let v=rows.iter().find(|v|v[0]=="H"&&v[2]==stage).unwrap();assert_eq!((p.selected,p.health,p.food,p.saturation),(v[3].parse().unwrap(),v[5].parse().unwrap(),v[6].parse().unwrap(),v[7].parse().unwrap()));h+=1;
  }
 }
 assert_eq!((inv,h,e,g),(672,96,84,24));println!("source_equipment_death_native_fixture_24_cases_672_slots_84_drops_24_rng_96_player_states_save_reopen=true test_only_no_live_rule=true");
}
#[test]fn source_death_container_removal_actual_native_fixture_when_supplied(){
 let Some(cases)=original_cases("XYO_DEATH_CONTAINER_REFERENCE","34D5223A5404A387FB21F450FBE66A88D98DF14B40B797ABBC408C13CFD454E8")else{return};let (mut inv,mut h,mut e,mut menu)=(0,0,0,0);
 for(case,rows)in cases{let v=case.split('_').collect::<Vec<_>>();let table=v[0]=="table";let keep=v[1]=="true";let mut rng=FarmRandom::new(v[2].parse().unwrap());let(mut w,mut p)=fixture_world();p.selected=2;set_before(&rows,&mut p);for v in rows.iter().filter(|v|v[0]=="M"&&v[2]=="before"){let item=fixture_item(&v[4],&v[5],&v[6]);if v[3]=="carried"{p.carried=item;}else{let i=v[3].parse::<usize>().unwrap();if i!=0{if table{p.table_crafting[i-1]=item}else{p.crafting[i-1]=item}}}}
  for stage in ["before","died","removed","respawn"]{if stage=="died"{p.health=0.;w.source_fixture_death_equipment(&mut p,keep,&mut rng);}else if stage=="removed"{w.source_fixture_death_menu_remove(&mut p,table,&mut rng,73.,-29.);let drops=rows.iter().filter(|v|v[0]=="E").collect::<Vec<_>>();assert_eq!(drops.len(),w.drops.len());for (d,v) in w.drops.iter().zip(drops){check_drop(d,v,5,8,11,14);assert_ne!(d.stack.id,STICK,"Unclaimed result must never be emitted");e+=1;}}else if stage=="respawn"{w.source_fixture_respawn_equipment(&mut p,keep);}
   inv+=inv_stage(&rows,stage,&p);let v=rows.iter().find(|v|v[0]=="H"&&v[2]==stage).unwrap();assert_eq!((p.selected,p.health),(v[3].parse().unwrap(),v[4].parse().unwrap()));if stage=="respawn"{assert_eq!(v[5],"0","Original new player has no emitted drops");assert_eq!(w.drops.len(),rows.iter().filter(|v|v[0]=="E").count(),"Native old death drops remain in world");}else{assert_eq!(w.drops.len(),v[5].parse::<usize>().unwrap());}h+=1;
   for v in rows.iter().filter(|v|v[0]=="M"&&v[2]==stage){let want=fixture_item(&v[4],&v[5],&v[6]);if v[3]=="carried"{assert_eq!(p.carried,want)}else{let i=v[3].parse::<usize>().unwrap();if i!=0{assert_eq!(if table{p.table_crafting[i-1]}else{p.crafting[i-1]},want);}}menu+=1;}
  }
 }
 assert_eq!((inv,h,e,menu),(160,32,36,128));println!("source_death_container_native_fixture_8_cases_160_slots_36_drops_32_player_headers_128_menu_records_96_native_cursor_input_checks_32_virtual_output_source_only_no_output_dropped=true test_only_no_live_rule=true");
}



#[test]
fn original_supported_one_cursor_mixed_death_runtime_when_supplied(){
    use crate::death_rule::{DeathRule,Menu,Phase};
    let Some(cases)=original_cases("XYO_DEATH_MIXED_REFERENCE","A1E28BB428EE93B9929D251C49AA1D63060A338FA1D529A8581239CB62F2DB3D")else{return};
    let dir=std::path::PathBuf::from(std::env::var("XYO_DEATH_MIXED_OUTPUT").unwrap());assert!(!dir.exists());std::fs::create_dir_all(&dir).unwrap();
    let(mut drops,mut inv,mut menu_checks,mut furnace_checks,mut rngs)=(0,0,0,0,0);
    for(case,rows)in cases {
        let fields=case.split('_').collect::<Vec<_>>();let table=fields[0]=="mixed";let keep=fields[fields.len()-2]=="true";let seed=fields.last().unwrap().parse::<u64>().unwrap();let(mut w,mut p)=fixture_world();p.selected=2;p.yaw=-107.;p.pitch=29.;
        w.death_rule=Some(DeathRule::fresh(seed));w.death_rule.as_mut().unwrap().keep=keep;
        set_before(&rows,&mut p);
        for v in rows.iter().filter(|v|v[0]=="M"&&v[2]=="before") {
            let item=fixture_item(&v[5],&v[6],&v[7]);
            if v[4]=="carried"{if v[3]=="external"{p.carried=item;}else{assert_eq!(item,ItemStack::EMPTY);}}
            else{let i=v[4].parse::<usize>().unwrap();if i!=0{if v[3]=="inventory"{p.crafting[i-1]=item}else if table{p.table_crafting[i-1]=item}}}
        }
        let furnace_pos=(10,112,8);
        if !table {
            let mut furnace=crate::furnace::Furnace::default();
            for v in rows.iter().filter(|v|v[0]=="F"&&v[2]=="before"){furnace.slots[v[3].parse::<usize>().unwrap()]=fixture_item(&v[4],&v[5],&v[6]);}
            w.set(furnace_pos,FURNACE_START);w.furnaces.insert(furnace_pos,furnace);
        }
        for stage in ["before","died","respawn"] {
            if stage=="died"{
                p.health=0.;assert!(w.process_player_death(&mut p,if table{Menu::Table}else{Menu::Furnace}).unwrap());
                let source=rows.iter().filter(|v|v[0]=="E"&&v[3]=="true").collect::<Vec<_>>();
                assert_eq!(source.len(),w.drops.len());for(d,v)in w.drops.iter().zip(source){check_drop(d,v,5,8,11,14);}
                let file=dir.join(format!("{case}-dead.xyo"));let before=w.drops.iter().map(|d|(d.stack,d.body.pos,d.body.velocity,d.body.delay,d.body.age)).collect::<Vec<_>>();w.save(&file,&p).unwrap();let(nw,np)=World::restore(&file).unwrap();w=nw;p=np;
                assert_eq!(w.death_rule.unwrap().phase,Phase::DeadEquipmentProcessed);assert!(!w.process_player_death(&mut p,Menu::None).unwrap());assert_eq!(w.drops.iter().map(|d|(d.stack,d.body.pos,d.body.velocity,d.body.delay,d.body.age)).collect::<Vec<_>>(),before);
            }else if stage=="respawn"{
                assert!(w.respawn_player_runtime(&mut p).unwrap());
                let source=rows.iter().filter(|v|v[0]=="E").collect::<Vec<_>>();
                assert_eq!(source.len(),w.drops.len());for(d,v)in w.drops.iter().zip(source){check_drop(d,v,5,8,11,14);assert_ne!(d.stack.id,STICK);drops+=1;}
                let g=rows.iter().find(|v|v[0]=="G").unwrap();let mut rng=w.death_rule.unwrap().rng;assert_eq!(OreRandom::next_long(&mut rng)as i64,g[3].parse::<i64>().unwrap());assert_eq!(g[4],"true");rngs+=1;
                assert_eq!(w.death_rule.unwrap().phase,Phase::Alive);assert!(!w.respawn_player_runtime(&mut p).unwrap());
                let file=dir.join(format!("{case}-respawn.xyo"));w.save(&file,&p).unwrap();let(nw,np)=World::restore(&file).unwrap();w=nw;p=np;
                assert!(p.carried.id==AIR&&p.crafting.iter().chain(p.table_crafting.iter()).all(|s|s.id==AIR));
            }
            inv+=inv_stage(&rows,stage,&p);let h=rows.iter().find(|v|v[0]=="H"&&v[2]==stage).unwrap();assert_eq!((p.selected,p.health),(h[3].parse().unwrap(),h[4].parse().unwrap()));
            for v in rows.iter().filter(|v|v[0]=="M"&&v[2]==stage){
                let want=fixture_item(&v[5],&v[6],&v[7]);if v[4]=="carried"{if v[3]=="inventory"{assert_eq!(want,ItemStack::EMPTY);}else{assert_eq!(p.carried,want);menu_checks+=1;}}
                else{let i=v[4].parse::<usize>().unwrap();if i!=0{if v[3]=="inventory"{assert_eq!(p.crafting[i-1],want);menu_checks+=1;}else if table{assert_eq!(p.table_crafting[i-1],want);menu_checks+=1;}}}
            }
            for v in rows.iter().filter(|v|v[0]=="F"&&(v[2]==stage||stage=="respawn"&&v[2]=="removed")){
                assert!(!table);assert_eq!(w.furnaces[&furnace_pos].slots[v[3].parse::<usize>().unwrap()],fixture_item(&v[4],&v[5],&v[6]));furnace_checks+=1;
            }
        }
    }
    assert_eq!((drops,inv,furnace_checks,rngs),(44,120,48,8));assert_eq!(menu_checks,96);println!("source_supported_active_single_cursor_mixed_runtime_actual_native_cases8_drops44_rng8_inventory120_menu96_furnace48_saved_reopen=true no_duplicate=true no_virtual_output=true");
}
#[test]
fn legacy_death_keeps_wear_and_explicit_unsupported_preflight_no_loss(){
    let (mut w,mut p)=fixture_world();p.health=0.;p.selected=2;p.set_inventory_stack(29,ItemStack::new(WOODEN_PICKAXE,1).with_damage(7));p.carried=ItemStack::new(APPLE,2);
    assert!(w.death_rule.is_none());assert!(!w.process_player_death(&mut p,crate::death_rule::Menu::Inventory).unwrap());assert!(w.respawn_player_runtime(&mut p).unwrap());assert_eq!(p.inventory_stack(29).damage,7);assert_eq!(p.carried,ItemStack::new(APPLE,2));assert_eq!(p.selected,2);assert!(w.drops.is_empty());
    w.initialize_source_death_rule();assert!(!w.death_rule.unwrap().keep);p.health=0.;p.set_inventory_stack(27,ItemStack::new(u32::MAX,1));let old=w.death_rule;let before=p.inventory_stack(27);assert!(w.process_player_death(&mut p,crate::death_rule::Menu::Inventory).is_err());assert_eq!(w.death_rule,old);assert_eq!(p.inventory_stack(27),before);assert_eq!(p.inventory_stack(29).damage,7);assert!(w.drops.is_empty());
}
#[test]
fn actual_all_supported_catalog_death_drop_restore_recovery_when_supplied(){
    use std::collections::BTreeMap;
    let Ok(output)=std::env::var("XYO_DEATH_ALL_CATALOG_OUTPUT")else{return};
    let out=std::path::PathBuf::from(output);assert!(!out.exists());std::fs::create_dir_all(&out).unwrap();
    assert_eq!(CATALOG.len(),188);let all=CATALOG.iter().copied().collect::<std::collections::BTreeSet<_>>();assert_eq!(all.len(),188);
    // Bind exact original Java per-item limits for currently supported 162 + two additions.
    // Only 11 currently supported items are damageable; broader staged tool work is not canonical yet.
    use sha2::{Digest,Sha256};
    let source_root=std::path::PathBuf::from(std::env::var("XYO_DEATH_CATALOG_LIMITS_ROOT").unwrap());let mut limits=BTreeMap::<NativeId,(u8,u16,bool)>::new();
    for (relative,sha,count) in [
        ("milestone-444dev-original-all-catalog-ground-reference/source-catalog-inventory-limits.tsv","85939B2DA76FBFB5E0747CA95240F541973154646D78C952211231FE6C3842E4",162),
        ("visual-source-leaf-audit/glow-berries-ground-increment/source-catalog-inventory-limits.tsv","349566275FB40B44F9A9169E4A68C2CB08770BDA31E777F2EA1E5CA10B76E650",1),
        ("visual-source-leaf-audit/spore-blossom-ground-increment/source-catalog-inventory-limits.tsv","C4EDC9D3A02295C1F5FD32969EEA9A57C22C73629B405D67442DF645084F0308",1),("visual-source-leaf-audit/azalea-leaf-ground-increment/source-catalog-inventory-limits.tsv","10EB58F7161899A765982461FEA57B5715E5D68EA8F75E23F3179E0A7D52F938",2),("visual-source-leaf-audit/rooted-hanging-ground-increment/source-catalog-inventory-limits.tsv","0815F6731801FBE382562BF469E3FE35FF00C97BEEFE74B6BB5EF78C3E543979",2),("visual-source-leaf-audit/dripleaf-redstone-ground-increment/source-catalog-inventory-limits.tsv","F952AE1A4C8F0603A352A6D80927E5D03EB7CA9F44F21197EB82CBBCC9F04E99",3),("visual-source-leaf-audit/sugar-cane-ground-increment/source-catalog-inventory-limits.tsv","5FEDB410018D38BC483BCE7E6D2C03F34646119373064E6DDCE01616769EBBE4",1),("visual-source-leaf-audit/cactus-ground-increment/source-catalog-inventory-limits.tsv","D24956C5D099BE415095570F601492408A5B8BFC69F26BEB3A37921BE4C435E5",2),("visual-source-leaf-audit/brittle-ice-ground-increment/source-catalog-inventory-limits.tsv","D904023D9F07A297E9540EFBB4174CC6C8A2D934A792F42E6B08190CB905EA52",1),("visual-source-leaf-audit/dry-vegetation-ground-increment/source-catalog-inventory-limits.tsv","2ED0DD1E9CAB66B99771F29E088E3075A046A4BD08A8C0BFD08BB614B9F445AB",3),("visual-source-leaf-audit/acacia-ground-increment/source-catalog-inventory-limits.tsv","AFADFB3272A9ECFDE1239E292BF1F382F4DB3399AD0647D82D33721126F8438B",3),("visual-source-leaf-audit/jungle-cocoa-ground-increment/source-catalog-inventory-limits.tsv","E46703FEC5A3283E797F7C31C9CBB63F89F86789561B5735FA28023E957F529D",7)]{
        let bytes=std::fs::read(source_root.join(relative)).unwrap();assert_eq!(format!("{:X}",Sha256::digest(&bytes)),sha);let text=std::str::from_utf8(&bytes).unwrap();assert_eq!(text.lines().count(),count);
        for l in text.lines(){let v=l.split('\t').collect::<Vec<_>>();assert_eq!(v.len(),5);let id=v[0].parse().unwrap();let row=(v[2].parse().unwrap(),v[3].parse().unwrap(),v[4].parse().unwrap());assert!(limits.insert(id,row).is_none());}
    }
    assert_eq!(limits.keys().copied().collect::<std::collections::BTreeSet<_>>(),all);let expected_wear=limits.values().filter(|(_,damage,damageable)|*damage>1&&*damageable).count();assert_eq!(expected_wear,11);
    let totals=|p:&Player|{let mut map=BTreeMap::<(NativeId,u16),u32>::new();for i in 0..37{let s=p.inventory_stack(i);if s.id!=AIR{*map.entry((s.id,s.damage)).or_default()+=s.count as u32}}map};
    let drops=|w:&World|{let mut map=BTreeMap::<(NativeId,u16),u32>::new();for d in &w.drops{*map.entry((d.stack.id,d.stack.damage)).or_default()+=d.stack.count as u32}map};
    let mut verified=0;let mut kept=0;let mut wear_items=0;
    for (batch,ids) in CATALOG.chunks(36).enumerate(){
        let (mut w,mut p)=fixture_world();w.initialize_source_death_rule();assert!(!w.death_rule.unwrap().keep);p.selected=2;
        let slots=(27..36).chain(std::iter::once(36)).chain(0..26).collect::<Vec<_>>();assert_eq!(slots.len(),36);
        for (&id,i) in ids.iter().zip(slots){
            assert!(crate::drops::supported_item(id));let(limit,damage,damageable)=limits[&id];assert_eq!((max_stack(id),max_damage(id),tool_item(id)),(limit,damage,damageable),"Original source catalog limit {id}");let wear=if damageable&&damage>1{damage-1}else{0};wear_items+=usize::from(wear>0);
            let s=ItemStack::new(id,limit.min(17)).with_damage(wear);p.set_inventory_stack(i,s);
        }
        let before=totals(&p);assert_eq!(before.len(),ids.len());
        // Explicit keep=true source control: all current stack/wear entries survive,
        // including offhand and selected slot, source death emits no equipment.
        let (mut keep_w,mut keep_p)=fixture_world();keep_w.initialize_source_death_rule();keep_w.death_rule.as_mut().unwrap().keep=true;keep_p=p;keep_p.health=0.;
        assert!(keep_w.process_player_death(&mut keep_p,crate::death_rule::Menu::None).unwrap());assert!(keep_w.drops.is_empty());assert_eq!(totals(&keep_p),before);
        let kfile=out.join(format!("catalog-{batch}-keep-dead.xyo"));keep_w.save(&kfile,&keep_p).unwrap();let(mut keep_w,mut keep_p)=World::restore(&kfile).unwrap();
        assert!(!keep_w.process_player_death(&mut keep_p,crate::death_rule::Menu::None).unwrap());assert!(keep_w.respawn_player_runtime(&mut keep_p).unwrap());assert_eq!(keep_p.selected,2);assert_eq!(totals(&keep_p),before);assert!(keep_w.drops.is_empty());keep_w.save(&kfile,&keep_p).unwrap();let(kw,kp)=World::restore(&kfile).unwrap();assert_eq!(totals(&kp),before);assert_eq!(kp.selected,2);assert!(kw.drops.is_empty());kept+=ids.len();
        p.health=0.;
        assert!(w.process_player_death(&mut p,crate::death_rule::Menu::None).unwrap());assert!(totals(&p).is_empty());assert_eq!(w.drops.len(),ids.len());assert_eq!(drops(&w),before);
        assert!(w.drops.iter().all(|d|d.body.delay==40&&d.body.age==0));
        let file=out.join(format!("catalog-{batch}-dead.xyo"));w.save(&file,&p).unwrap();let(mut w,mut p)=World::restore(&file).unwrap();
        assert_eq!(drops(&w),before);assert!(!w.process_player_death(&mut p,crate::death_rule::Menu::None).unwrap());assert!(w.respawn_player_runtime(&mut p).unwrap());assert_eq!(drops(&w),before);assert!(totals(&p).is_empty());
        p.x=-30.;p.y=112.;p.z=-30.;p.motion_position=None;p.motion_velocity=None;
        for _ in 0..40{w.tick_drops(&mut p);}assert_eq!(drops(&w),before);
        for _ in 0..256{let Some(d)=w.drops.first()else{break};p.x=d.body.pos[0]as f32;p.y=d.body.pos[1]as f32;p.z=d.body.pos[2]as f32;p.motion_position=None;w.tick_drops(&mut p);}
        assert!(w.drops.is_empty(),"Death recovery lost catalog batch {batch}");assert_eq!(totals(&p),before);for _ in 0..10{w.tick_drops(&mut p);}assert_eq!(totals(&p),before);
        let recovered=out.join(format!("catalog-{batch}-recovered.xyo"));w.save(&recovered,&p).unwrap();let(w,p)=World::restore(&recovered).unwrap();assert!(w.drops.is_empty());assert_eq!(totals(&p),before);verified+=ids.len();
    }
    assert_eq!((verified,kept),(188,188));assert_eq!(wear_items,expected_wear);println!("actual_death_catalog188_six_batches_source_stack_and_wear_retained_save_mid_dead_respawn_delay40_recover_once_no_duplicate=true keep_true_all188_exact=true near_break_wear_items={wear_items}");
}





