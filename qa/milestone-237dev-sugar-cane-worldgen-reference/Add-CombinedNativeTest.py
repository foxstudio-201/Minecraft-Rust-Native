from pathlib import Path
p=Path('native-run/src/worldgen.rs');s=p.read_text(encoding='utf8');line=next(l for l in s.splitlines() if l.startswith('#[test]fn source_lush_clay_worldgen_combined_when_supplied'))
t=line.replace('source_lush_clay_worldgen_combined_when_supplied','source_sugar_cane_worldgen_combined_when_supplied').replace('XYO_LUSH_CLAY_WORLDGEN_REFERENCE','XYO_SUGAR_CANE_WORLDGEN_REFERENCE').replace('enable_v37()','enable_v38()')
a=t.index('let mut regions=vec!');b=t.index('for(region,ox,oz)in regions',a)
t=t[:a]+'''let regions=vec![("sugar-cane-lush",444,212),("sugar-cane-lush-south",444,213),("sugar-cane-pale",232,-56),("sugar-cane-pale-west",-360,-376),("sugar-cane-plains",-383,-95),("sugar-cane-birch-river",1110,52),("sugar-cane-flower",1112,595),("sugar-cane-positive-v2--384--101",-384,-101)];let mut cane_cells=0;'''+t[b:]
t=t.replace('[44,45,46,47,49,48,22,21,23,17,33,30,35,31,36,34,32]','[44,45,46,47,49,48,22,21,23,17,33,30,35,31,36,34,32,91,79,78,81]')
assert '34,32,91,79,78,81' in t
t=t.replace('if p[5]=="clay"','if p[5].starts_with("Block{minecraft:sugar_cane}"){cane_cells+=1;}if p[5]=="clay"').replace('||crate::dripleaf_runtime::is(b){','||crate::dripleaf_runtime::is(b)||crate::sugar_cane::is(b){')
a=t.index('if positive.is_some(){assert!');b=t.index('println!("source_lush_clay_worldgen_includes',a);t=t[:a]+'assert_eq!(cane_cells,10,"exact source natural cane positive both orders");println!("source_sugar_cane_natural_cells={cane_cells}");'+t[b:]
p.write_text(s+'\n'+t+'\n',encoding='utf8',newline='\n')
