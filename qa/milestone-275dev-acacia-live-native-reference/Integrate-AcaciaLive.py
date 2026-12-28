from pathlib import Path
import sys
q=Path(sys.argv[1]);p=q/'native-run'/'src'
def patch(file,pairs):
 f=p/file;s=f.read_text(encoding='utf8')
 for a,b in pairs:
  if a not in s:raise ValueError(f'{file}: missing {a[:160]}')
  s=s.replace(a,b)
 f.write_text(s,encoding='utf8')
patch('craft.rs',[( '        "spruce_log" => Some(crate::spruce_tree::LOG_Y),','        "acacia_log" => Some(crate::acacia_tree::LOG_Y),\n        "acacia_leaves" => Some(crate::acacia_tree::LEAF_END),\n        "acacia_sapling" => Some(crate::acacia_tree::SAPLING_ITEM),\n        "spruce_log" => Some(crate::spruce_tree::LOG_Y),')])
patch('flat.rs',[( '| crate::spruce_tree::SAPLING_ITEM','| crate::spruce_tree::SAPLING_ITEM\n                | crate::acacia_tree::SAPLING_ITEM'),('            (crate::spruce_tree::SAPLING_ITEM, "spruce_sapling"),','            (crate::spruce_tree::SAPLING_ITEM, "spruce_sapling"),\n            (crate::acacia_tree::SAPLING_ITEM,"acacia_sapling"),')])
patch('leaf_visual.rs',[( '"Block{minecraft:oak_leaves}"=>("48b518",expected.as_str()),','"Block{minecraft:oak_leaves}"|"Block{minecraft:acacia_leaves}"=>("48b518",expected.as_str()),'),('if count!=result.biome.len()*3{return Err(format!("Incomplete leaf color oracle {count}/{}",result.biome.len()*3));}','if count!=result.biome.len()*4{return Err(format!("Incomplete leaf color oracle {count}/{}",result.biome.len()*4));}')])
patch('source_sampler_qa.rs',[( '[("leaf",["oak_leaves","birch_leaves","spruce_leaves"]),("decorator",["vine","red_mushroom","brown_mushroom"])]','[("leaf",&["oak_leaves","birch_leaves","spruce_leaves","azalea_leaves","flowering_azalea_leaves","acacia_leaves"][..]),("decorator",&["vine","red_mushroom","brown_mushroom"][..])]'),('for species in names{','for &species in names{')])
patch('acacia_sapling.rs',[('#[cfg(test)]fn source_id(', '#[cfg(test)]pub(crate) fn source_id(')])
f=p/'world.rs';s=f.read_text(encoding='utf8');a=s.index('#[test]\nfn source_birch_sapling_native_runtime_when_supplied()');b=s.index('\n#[test]',a+9);t=s[a:b].replace('source_birch','source_acacia').replace('XYO_BIRCH_SAPLING_REFERENCE','XYO_ACACIA_SAPLING_REFERENCE').replace('crate::birch_tree as birch','crate::acacia_tree as acacia').replace('birch::','acacia::').replace('birch-sapling-native','acacia-sapling-native').replace('support_loss_birch_sapling','support_loss_acacia_sapling').replace('89638618968894','33105364509212');mark='    assert_eq!(w.farm_random.unwrap().random, 33105364509212);';assert mark in t;t=t.replace(mark,mark+'''
    let source_dir=std::path::PathBuf::from(std::env::var("XYO_ACACIA_SAPLING_REFERENCE").unwrap());let rows=std::fs::read_to_string(source_dir.join("source-sapling-retry.tsv")).unwrap();let mut source_count=0;let mut source_started=false;for line in rows.lines(){let v=line.split('\\t').collect::<Vec<_>>();if v[0]=="R"{if v[1]!="-31"{if source_started{break;}continue;}source_started=true;}else if source_started&&v[0]=="B"{let p=(a.0+v[1].parse::<i32>().unwrap(),a.1+v[2].parse::<i32>().unwrap(),a.2+v[3].parse::<i32>().unwrap());assert_eq!(w.get(p.0,p.1,p.2),crate::acacia_sapling::source_id(v[4]),"Original -31 real rightclick acacia {line}");source_count+=1;}}
    assert!(source_count>30);println!("source_acacia_actual_right_click_tree_states={source_count}");
''');f.write_text(s+'\n'+t+'\n',encoding='utf8')
print('acacia actual world click/reopen regression and exact six species GPU sampler/flat item routes staged')