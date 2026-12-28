from pathlib import Path
import hashlib,re
a=Path('qa/milestone-185dev-moss-vegetation-reference');q=Path('qa/milestone-186dev-pale-moss-carpet-reference')
files=['profiles/states.tsv','profiles/ao-states.tsv','profiles/source-weather-height-states.tsv','source-ice-decor-shapes.tsv','source-placement-support.tsv','source-lichen-tools.tsv','source-ice-block-profile.tsv','source-decorator-support.tsv']
pairs={hashlib.sha256((a/n).read_bytes()).hexdigest():hashlib.sha256((q/n).read_bytes()).hexdigest() for n in files}
assert len((q/'source-placement-support.tsv').read_text().splitlines())==807
assert sum(l.startswith('S\t') for l in (q/'source-decorator-support.tsv').read_text().splitlines())==216
assert sum(l.startswith('S\t') for l in (q/'source-ice-block-profile.tsv').read_text().splitlines())==815
for f in (q/'runtime-run/src').glob('*.rs'):
 s=f.read_text(encoding='utf8');old=s
 for x,y in pairs.items():s=s.replace(x,y).replace(x.upper(),y.upper())
 if f.name in ['decorators.rs','freeze_gen.rs','ice_decor.rs','ice_placement.rs','lichen.rs','precipitation_tick.rs','weather.rs']:s=re.sub(r'(?<![0-9])645(?![0-9])','807',s)
 if f.name=='decorators.rs':s=s.replace('boxes.len()!=54','boxes.len()!=216').replace('(807,54)','(807,216)')
 if f.name=='ice_block.rs':s=s.replace('map.len()!=653','map.len()!=815')
 if f.name in ['decorators.rs','freeze_gen.rs','ice_block.rs','ice_decor.rs','ice_placement.rs','lichen.rs']:s=s.replace('std::env::var("XYO_MOSS_VEGETATION_REFERENCE").or_else(','std::env::var("XYO_PALE_MOSS_CARPET_REFERENCE").or_else(|_|std::env::var("XYO_MOSS_VEGETATION_REFERENCE")).or_else(')
 if s!=old: f.write_text(s,encoding='utf8',newline='\n');print(f.name)
