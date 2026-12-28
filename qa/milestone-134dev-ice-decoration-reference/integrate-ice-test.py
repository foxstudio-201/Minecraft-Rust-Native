from pathlib import Path
p=Path('src/worldgen.rs');s=p.read_text()
a=s.index('#[test]\nfn source_springs_when_supplied()')
start=s.index('{',a);bal=1;i=start+1
while bal:
 if s[i]=='{':bal+=1
 elif s[i]=='}':bal-=1
 i+=1
t=s[a:i].replace('source_springs_when_supplied','source_ice_decor_when_supplied').replace('XYO_SPRINGS_REFERENCE','XYO_ICE_DECOR_REFERENCE').replace('XYO_SPRINGS_REGION','XYO_ICE_DECOR_REGION').replace('.enable_v14()','.enable_latest()')
start=t.index('    for (region, ox, oz) in [');end=t.index('    ] {',start)+7
t=t[:start]+'''    for (region,ox,oz)in[("ice-east",317,-345),("ice-west",-32,-120),("ice-mid",-159,-27)] {'''+t[end:]
t=t.replace('source-springs-{region}-{label}.tsv','source-ice-decor-{region}-{label}.tsv')
needle='            let mut source_spring_rng = BTreeMap::new();'
assert t.count(needle)==1
t=t.replace(needle,needle+'\n            let mut source_ice_rng=BTreeMap::new();')
needle='                } else if p[0] == "R" {'
assert t.count(needle)==1
t=t.replace(needle,'''                }else if p[0]=="I"{
                 let index=p[3].parse::<usize>().unwrap();assert_eq!(index,p[4].parse::<usize>().unwrap());
                 source_ice_rng.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),index),(p[5].parse::<bool>().unwrap(),p[6].parse::<i64>().unwrap()as u64));
'''+needle)
needle='            let spring_mismatch = source_spring_rng'
assert t.count(needle)==1
t=t.replace(needle,'''            let ice_mismatch=source_ice_rng.iter().filter(|(k,v)|t.ice_decor_trace.get(k)!=Some(v)).map(|(k,v)|(k,v,t.ice_decor_trace.get(k))).take(20).collect::<Vec<_>>();
            assert!(ice_mismatch.is_empty()&&source_ice_rng.len()==t.ice_decor_trace.len(),"Source ice decoration RNG {region} {label} mismatch={ice_mismatch:?}");
'''+needle)
old='''                crate::palette::game_state(b)
                    .name
                    .trim_start_matches("minecraft:")
                    .to_owned()'''
assert t.count(old)==1
t=t.replace(old,'''                let state=crate::palette::game_state(b);
                if crate::world::ice_decor_state(b){format!("Block{{{}}}[{}]",state.name,state.properties.iter().map(|(k,v)|format!("{k}={v}")).collect::<Vec<_>>().join(","))}else{state.name.trim_start_matches("minecraft:").to_owned()}''')
t=t.replace('let name = |b| {','let name = |b:u8| {')
t=t.replace('source_springs_{region}_{label}_stage6_rng','source_ice_decor_{region}_{label}_stage6_rng').replace('source_springs_rng={} exact_ticks={} save_reopen=true','source_ice_decor_stage8_rng={} exact_ticks={} save_reopen=true')
t=t.replace('            let saved = t.encode_decoration();','            println!("source_ice_stage7_rng={} positive={}",source_ice_rng.len(),source_ice_rng.values().filter(|(b,_)|*b).count());\n            let saved = t.encode_decoration();')
p.write_text(s+'\n'+t+'\n')

