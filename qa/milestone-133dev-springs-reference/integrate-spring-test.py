from pathlib import Path
p=Path('src/worldgen.rs');s=p.read_text()
a=s.index('#[test]\nfn source_remaining_underground_when_supplied()')
# This test is last (source module); brace count for exact test.
start=s.index('{',a);balance=1;i=start+1
# braces in format strings balanced too, no strings with unmatched brace in fixture.
while balance:
 if s[i]=='{':balance+=1
 if s[i]=='}':balance-=1
 i+=1
t=s[a:i]
t=t.replace('source_remaining_underground_when_supplied','source_springs_when_supplied').replace('XYO_REMAINING_UNDERGROUND_REFERENCE','XYO_SPRINGS_REFERENCE').replace('XYO_UNDERGROUND_REGION','XYO_SPRINGS_REGION')
start=t.index('    for (region, ox, oz) in [')
end=t.index('    ] {',start)+7
t=t[:start]+'''    for (region, ox, oz) in [("ocean",0,0),("mountain",64,176),("lush",444,212),("ice",-512,-88),("grove-east",825,-411),("grove-center",0,-411)] {'''+t[end:]
t=t.replace('.enable_v13()','.enable_latest()').replace('source-underground-{region}-{label}-post.tsv','source-springs-{region}-{label}.tsv')
t=t.replace('            let mut expected_post = Vec::new();','            let mut expected_post = Vec::new();let mut source_spring_rng=BTreeMap::new();let mut source_ticks=Vec::new();')
needle='                } else if p[0] == "B" {'
assert t.count(needle)==1
t=t.replace(needle,'''                }else if p[0]=="R"{
                    source_spring_rng.insert((p[1].parse::<i32>().unwrap(),p[2].parse::<i32>().unwrap(),p[3].parse::<usize>().unwrap()),(p[4].parse::<bool>().unwrap(),p[5].parse::<i64>().unwrap()as u64));
                }else if p[0]=="S"{
                    source_ticks.push(((p[3].parse::<i32>().unwrap(),p[4].parse::<i32>().unwrap(),p[5].parse::<i32>().unwrap()),match p[6]{"water"=>crate::world::WATER_START,"lava"=>crate::world::LAVA_START,_=>panic!("Unexpected source fluid")},p[7].parse::<u32>().unwrap()));
'''+needle)
needle='            let mismatch = traces'
assert t.count(needle)==1
t=t.replace(needle,'''            let spring_mismatch=source_spring_rng.iter().filter(|(k,v)|t.spring_trace.get(k)!=Some(v)).map(|(k,v)|(k,v,t.spring_trace.get(k))).take(20).collect::<Vec<_>>();
            assert!(spring_mismatch.is_empty()&&source_spring_rng.len()==t.spring_trace.len(),"Spring RNG {region} {label}: expected {} actual {} mismatch {spring_mismatch:?}",source_spring_rng.len(),t.spring_trace.len());
            assert_eq!(t.spring_ticks,source_ticks,"Exact source schedule calls {region} {label}");
'''+needle)
t=t.replace('"source_remaining_{region}_{label}_rng={} changed_cells={} disk_post={} save_reopen=true",','"source_springs_{region}_{label}_stage6_rng={} changed_cells={} disk_post={} save_reopen=true",')
t=t.replace('                t.decoration_post.len()\n            );','                t.decoration_post.len()\n            );println!("source_springs_rng={} exact_ticks={} save_reopen=true",source_spring_rng.len(),source_ticks.len());')
p.write_text(s+'\n'+t+'\n')

