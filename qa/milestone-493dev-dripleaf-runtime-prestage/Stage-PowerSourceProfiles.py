from pathlib import Path
from collections import Counter
import hashlib,json,re
old=Path('qa/milestone-220dev-big-dripleaf-reference');new=Path('qa/milestone-225dev-big-dripleaf-redstone-reference');q=Path('qa/milestone-493dev-dripleaf-runtime-prestage');src=q/'native-run/src';fs=['source-ice-decor-shapes.tsv','source-placement-support.tsv','source-lichen-tools.tsv','source-ice-block-profile.tsv','source-decorator-support.tsv','profiles/states.tsv','profiles/ao-states.tsv','profiles/source-weather-height-states.tsv'];report=[]
for f in fs:
 def vals(d):
  rows=(d/f).read_text().splitlines()
  if f=='profiles/states.tsv':rows=[l.split('\t',1)[1] for l in rows]
  return Counter(rows)
 a,b=vals(old),vals(new);added=list((b-a).elements());assert not (a-b) and len(added)==1 and 'redstone_block' in added[0],(f,added)
 report.append({'file':f,'oldSha256':hashlib.sha256((old/f).read_bytes()).hexdigest(),'newSha256':hashlib.sha256((new/f).read_bytes()).hexdigest(),'oldRows':sum(a.values()),'newRows':sum(b.values()),'oldUnchanged':True,'exactOneRedstoneBlockOnly':True})
(q/'source-profile-978-compatibility.json').write_text(json.dumps(report,indent=2)+'\n')
for n in ['freeze_gen.rs','ice_decor.rs','ice_placement.rs','precipitation_tick.rs','lichen.rs','ice_block.rs','decorators.rs','lightblocks.rs','weather.rs']:
 p=src/n;s=p.read_text(encoding='utf8')
 for e in report:s=s.replace(e['oldSha256'],e['newSha256']).replace(e['oldSha256'].upper(),e['newSha256'].upper())
 s=re.sub(r'\b977\b','978',s)
 if n=='ice_block.rs':s=s.replace('SOURCE_ICE_PROFILE_ROWS: usize = 985','SOURCE_ICE_PROFILE_ROWS: usize = 986')
 s=s.replace('std::env::var("XYO_BIG_DRIPLEAF_REFERENCE").or_else','std::env::var("XYO_DRIPLEAF_POWER_REFERENCE").or_else(|_|std::env::var("XYO_BIG_DRIPLEAF_REFERENCE")).or_else')
 p.write_text(s,encoding='utf8')
print('SOURCE_PROFILE_978_EXACT_PRIOR977_UNCHANGED_WITH_ONE_REDSTONE_BLOCK')
