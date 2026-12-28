from pathlib import Path
import hashlib,re
a=Path('qa/milestone-182dev-single-flower-reference');q=Path('qa/milestone-184dev-moss-block-reference')
files=['profiles/states.tsv','profiles/ao-states.tsv','profiles/source-weather-height-states.tsv','source-ice-decor-shapes.tsv','source-placement-support.tsv','source-lichen-tools.tsv','source-ice-block-profile.tsv','source-decorator-support.tsv']
pairs={hashlib.sha256((a/n).read_bytes()).hexdigest():hashlib.sha256((q/n).read_bytes()).hexdigest() for n in files}
assert len((q/'source-placement-support.tsv').read_text().splitlines())==642
assert sum(l.startswith('S\t') for l in (q/'source-decorator-support.tsv').read_text().splitlines())==51
assert sum(l.startswith('S\t') for l in (q/'source-ice-block-profile.tsv').read_text().splitlines())==650
for f in (q/'runtime-run/src').glob('*.rs'):
 s=f.read_text(encoding='utf8');old=s
 for x,y in pairs.items():s=s.replace(x,y).replace(x.upper(),y.upper())
 if f.name in ['decorators.rs','freeze_gen.rs','ice_decor.rs','ice_placement.rs','lichen.rs','precipitation_tick.rs','weather.rs']:s=re.sub(r'(?<![0-9])640(?![0-9])','642',s)
 if f.name=='decorators.rs':s=s.replace('boxes.len()!=49','boxes.len()!=51').replace('(642,49)','(642,51)')
 if f.name=='ice_block.rs':s=s.replace('map.len()!=648','map.len()!=650')
 if s!=old: f.write_text(s,encoding='utf8',newline='\n');print(f.name)
