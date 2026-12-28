$ErrorActionPreference='Stop';Set-Location 'D:\dev\26.4.1 Rust'
$q='qa\milestone-144dev-wide-migration-reference';$target='qa\milestone-143dev-dripstone-reference\dry-run'
if((Get-Content "$q\old-fixture-exit.txt" -Raw).Trim() -ne '0' -or (Get-Content "$q\old-fixture-stdout.log" -Raw) -notmatch 'old_13_4_id_bits=8'){throw 'Exact old fixture not ready'}
if((Get-Content 'qa\milestone-143dev-dripstone-reference\private-dripstone-full-exit.txt' -Raw).Trim() -ne '0'){throw 'Private wide build not ready'}
$p="$target\src\world.rs";if((Get-Content $p -Raw) -match 'fn actual_pre_wide_134_save_migration_when_supplied'){throw 'Already applied'}
@"
#[test]
fn actual_pre_wide_134_save_migration_when_supplied(){
 let Ok(dir)=std::env::var("XYO_WIDE_MIGRATION_REFERENCE")else{return};let dir=std::path::PathBuf::from(dir);
 let table=dir.with_file_name("milestone-39dev-biome-reference");let jar=std::path::PathBuf::from(std::env::var("XYO_REFERENCE_JAR").unwrap());let open=|seed|crate::worldgen::SourceTerrain::open(&jar,None,&table,seed);
 let file=dir.join("source-13.4-u8-world.xyo");let original=std::fs::read(&file).unwrap();let mut w=World::restore_with_source(&file,open).unwrap().0;assert_eq!(std::mem::size_of::<NativeId>(),4);
 let k=(-32,-120);let next=(-31,-120);assert!(w.chunks.is_empty());assert_eq!(w.source.as_ref().unwrap().borrow().generator_marker(),"overworld_source_ice_decor_v15");
 let mut ids=Vec::new();for l in std::fs::read_to_string(dir.join("source-13.4-u8-edits.tsv")).unwrap().lines(){let f=l.split('\t').collect::<Vec<_>>();let p=(f[0].parse::<i32>().unwrap(),f[1].parse::<i32>().unwrap(),f[2].parse::<i32>().unwrap());let b=f[3].parse::<NativeId>().unwrap();assert_eq!(w.get(p.0,p.1,p.2),b);let s=crate::palette::game_state(b);assert_eq!(crate::registry::key(&s.name,&s.properties),f[4]);ids.push((p,b));}
 w.load_chunk(k);assert!(!w.chunks.contains_key(&next));w.load_chunk(next);
 let old=std::fs::read(dir.join("source-13.4-u8-unexplored-neighbor.bin")).unwrap();assert_eq!(old.len(),98304);let mut i=0;for x in next.0*16..next.0*16+16{for z in next.1*16..next.1*16+16{for y in -64..320{assert_eq!(w.get(x,y,z),old[i] as NativeId,"old unexplored neighbor {x},{y},{z}");i+=1;}}}
 for (p,b)in ids{assert_eq!(w.get(p.0,p.1,p.2),b)}
 // Unknown but genuinely registered source state must fail the playable save load explicitly.
 let cat=crate::source_catalog::installed().unwrap();let (_,unsupported)=cat.block_states().find(|(_,s)|s.name=="minecraft:oak_door").unwrap();assert!(crate::palette::native_projection(unsupported).is_none());
 let text=String::from_utf8(original.clone()).unwrap();let changed=text.lines().map(|l|if l.starts_with("state 0 "){format!("state 0 {}",unsupported.json())}else{l.to_owned()}).collect::<Vec<_>>().join("\n");assert_ne!(changed,text);
 let tmp=std::env::temp_dir().join(format!("xyocraft-unsupported-wide-{}.xyo",std::process::id()));std::fs::write(&tmp,changed).unwrap();let err=World::restore_with_source(&tmp,open).err().expect("Unsupported playable state must reject save");assert!(err.to_string().contains("Unimplemented playable block state"),"{err}");std::fs::remove_file(tmp).unwrap();assert_eq!(std::fs::read(file).unwrap(),original);
 println!("prewide_134_save_exact=true native_id_bits=32 old_snow_crystals_exact=true old_generator_v15_preserved=true old_unexplored_neighbor_cells={i} unsupported_source_state_explicit_error=true original_save_unchanged=true");
}
"@|Add-Content $p -Encoding utf8
@"
#[test]
fn wide_palette_1025_order_and_widths_when_supplied(){
 let Ok(_)=std::env::var("XYO_WIDE_ID_REFERENCE")else{return};let cat=crate::source_catalog::installed().unwrap();let air=game_state(AIR);
 let mut states=cat.block_states().filter(|(_,s)|*s!=air&&s.name!="minecraft:glow_lichen"&&s.name!="minecraft:dripstone_block").take(1024).map(|(_,s)|s).collect::<Vec<_>>();
 states.extend(cat.block_states().filter(|(_,s)|s.name=="minecraft:glow_lichen"||s.name=="minecraft:dripstone_block").map(|(_,s)|s));
 assert_eq!(states.len(),1153);
 let mut a=Section::new(air);let mut transitions=std::collections::BTreeSet::new();transitions.insert(a.bits);
 for(i,s)in states.iter().enumerate(){let expected=cat.source_block_id(s).unwrap();assert!(expected>255);a.set(i+1,s).unwrap();assert_eq!(a.state(i+1),*s);assert_eq!(cat.source_block_id(a.state(i+1)),Some(expected));let n=i+1;assert_eq!(a.bits,(usize::BITS-n.leading_zeros())as usize);transitions.insert(a.bits);}
 let a=Section::parse(&a.json()).unwrap();let mut b=Section::new(air);for(i,s)in states.iter().enumerate().rev(){b.set(i+1,s).unwrap();}let b=Section::parse(&b.json()).unwrap();
 for i in 0..SECTION_SIZE{assert_eq!(a.state(i),b.state(i));assert_eq!(a.projected(i),b.projected(i));}
 assert_eq!(transitions,(0..=11).collect());assert_eq!(a.bits,11);
 for(i,s)in states.iter().enumerate(){if s.name=="minecraft:glow_lichen"||s.name=="minecraft:dripstone_block"{assert_eq!(a.projected(i+1),cat.source_block_id(s));}}
 let unsupported=states.iter().find(|s|native_projection(s).is_none()).unwrap();assert!(a.palette.iter().any(|s|s==*unsupported));
 println!("wide_palette_distinct_states={} bit_widths=0..11 reverse_intern_order_semantic_equal=true unsupported_preserved_not_air=true wide_playable_projection_exact=true",states.len()+1);
}
"@|Add-Content "$target\src\palette.rs" -Encoding utf8
'APPLIED'|Set-Content "$q\wide-test-apply-exit.txt"
