from pathlib import Path
p=Path('qa/milestone-493dev-dripleaf-runtime-prestage/native-run/src')
a=p/'redstone_power.rs';s=a.read_text();old='let mut counts=[0;5];let mut scene=-1;';new='''let mut counts=[0;5];let mut collision_probes=0;let source=std::path::PathBuf::from(std::env::var("XYO_BIG_DRIPLEAF_REFERENCE").unwrap()).join("source-big-dripleaf-fall.tsv");let raw=std::fs::read(source).unwrap();use sha2::{Digest,Sha256};assert_eq!(format!("{:X}",Sha256::digest(&raw)),"B9BFF7BCD82946E7081228C35CD8FB911059D384D4A2B6FF51F5EEB79AE8162E");let mut fall=std::collections::BTreeMap::new();for l in std::str::from_utf8(&raw).unwrap().lines().filter(|l|l.starts_with("F\\t")){let v=l.split('\\t').collect::<Vec<_>>();assert!(fall.insert(BLOCK_BASE+v[1].parse::<NativeId>().unwrap(),(v[2].parse::<f64>().unwrap(),v[3]=="true")).is_none());}assert_eq!(fall.len(),32);
 let probe=|world:&World,template:&Player,b:NativeId|{let mut probe=template.clone();probe.x=15.5;probe.y=112.2;probe.z=8.5;probe.motion_position=Some([15.5,112.2,8.5]);probe.motion_velocity=Some([0.,-0.5,0.]);probe.grounded=false;world.travel_tick(&mut probe,0.,0.,false,false);let want=fall[&b];assert!((probe.physical_position()[1]-want.0).abs()<0.000002);assert_eq!(probe.grounded,want.1);};
 let mut scene=-1;'''
assert s.count(old)==1;s=s.replace(old,new)
old='assert_eq!(state,expected,"{l}");let queue=';new='assert_eq!(state,expected,"{l}");let source_b=w.get(p.0,p.1,p.2);probe(&w,&player,source_b);collision_probes+=1;let queue='
assert s.count(old)==1;s=s.replace(old,new)
old='assert_eq!(o.collision_boxes(p),w.collision_boxes(p),"{l}");}counts[3]+=1;';new='assert_eq!(o.collision_boxes(p),w.collision_boxes(p),"{l}");probe(o,&player,source_b);collision_probes+=1;}counts[3]+=1;';assert s.count(old)==1;s=s.replace(old,new)
s=s.replace('assert_eq!(counts,[1,6,24,564,4]);','assert_eq!(counts,[1,6,24,564,4]);assert!(collision_probes>564);').replace('original_tool_profiles=7");','original_tool_profiles=7 actual_collision_probes_against_original_fall32={collision_probes}");')
a.write_text(s)
a=p/'dripleaf_runtime.rs';s=a.read_text();old='let path=std::path::Path::new(&dir).join("isolated-dripleaf-tilt-pending.xyo");';new='let path=std::env::temp_dir().join(format!("isolated-dripleaf-tilt-pending-{}-qa.xyo",std::process::id()));assert!(!path.exists());';assert s.count(old)==1;s=s.replace(old,new).replace('assert_eq!(transitions,vec![(3,Tilt::Partial),(13,Tilt::Full),(113,Tilt::None)]);println!','assert_eq!(transitions,vec![(3,Tilt::Partial),(13,Tilt::Full),(113,Tilt::None)]);std::fs::remove_file(path).unwrap();println!')
a.write_text(s)
print('POWERED_TICK_BOUNDARY_ACTUAL_MOVEMENT_PROBES_STAGED')
