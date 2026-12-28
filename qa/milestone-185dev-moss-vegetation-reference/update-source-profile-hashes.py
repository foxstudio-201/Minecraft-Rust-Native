from pathlib import Path
import hashlib,re
a=Path('qa/milestone-184dev-moss-block-reference');q=Path('qa/milestone-185dev-moss-vegetation-reference')
files=['profiles/states.tsv','profiles/ao-states.tsv','profiles/source-weather-height-states.tsv','source-ice-decor-shapes.tsv','source-placement-support.tsv','source-lichen-tools.tsv','source-ice-block-profile.tsv','source-decorator-support.tsv']
pairs={hashlib.sha256((a/n).read_bytes()).hexdigest():hashlib.sha256((q/n).read_bytes()).hexdigest() for n in files}
assert len((q/'source-placement-support.tsv').read_text().splitlines())==645
assert sum(l.startswith('S\t') for l in (q/'source-decorator-support.tsv').read_text().splitlines())==54
assert sum(l.startswith('S\t') for l in (q/'source-ice-block-profile.tsv').read_text().splitlines())==653
for f in (q/'runtime-run/src').glob('*.rs'):
 s=f.read_text(encoding='utf8');old=s
 for x,y in pairs.items():s=s.replace(x,y).replace(x.upper(),y.upper())
 if f.name in ['decorators.rs','freeze_gen.rs','ice_decor.rs','ice_placement.rs','lichen.rs','precipitation_tick.rs','weather.rs']:s=re.sub(r'(?<![0-9])642(?![0-9])','645',s)
 if f.name=='decorators.rs':s=s.replace('boxes.len()!=51','boxes.len()!=54').replace('(645,51)','(645,54)')
 if f.name=='ice_block.rs':s=s.replace('map.len()!=650','map.len()!=653')
 if f.name in ['decorators.rs','freeze_gen.rs','ice_block.rs','ice_decor.rs','ice_placement.rs','lichen.rs']:s=s.replace('std::env::var("XYO_MOSS_BLOCK_REFERENCE").or_else(','std::env::var("XYO_MOSS_VEGETATION_REFERENCE").or_else(|_|std::env::var("XYO_MOSS_BLOCK_REFERENCE")).or_else(')
 if s!=old: f.write_text(s,encoding='utf8',newline='\n');print(f.name)
f=q/'runtime-run/src/moss_veg.rs';s=f.read_text(encoding='utf8').replace('v[3].parse().unwrap(),"{l}"','v[3].parse::<bool>().unwrap(),"{l}"')
start=s.index('let parse=|s:&str|');end=s.index(';\n',start)
s=s[:start]+'''let parse=|s:&str|s.split("AABB[").skip(1).map(|a|{let parts=a.split(']').collect::<Vec<_>>();parts[0].split(',').chain(parts[1].trim_start_matches(" -> [").split(',')).map(|v|v.trim().parse::<f32>().unwrap()).collect::<Vec<_>>()}).collect::<Vec<_>>()'''+s[end:]
f.write_text(s,encoding='utf8',newline='\n')
