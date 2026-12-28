from pathlib import Path
from collections import Counter
import hashlib,json,re
old=Path('qa/milestone-214dev-hanging-roots-reference');new=Path('qa/milestone-220dev-big-dripleaf-reference');q=Path('qa/milestone-493dev-dripleaf-runtime-prestage');src=q/'native-run/src';fs=['source-ice-decor-shapes.tsv','source-placement-support.tsv','source-lichen-tools.tsv','source-ice-block-profile.tsv','source-decorator-support.tsv','profiles/states.tsv','profiles/ao-states.tsv','profiles/source-weather-height-states.tsv'];report=[]
for f in fs:
 def vals(d):
  rows=(d/f).read_text().splitlines()
  if f=='profiles/states.tsv':rows=[l.split('\t',1)[1] for l in rows]
  return Counter(rows)
 a,b=vals(old),vals(new);added=list((b-a).elements());assert not (a-b) and len(added)==56 and all('dripleaf' in l for l in added)
 report.append({'file':f,'oldSha256':hashlib.sha256((old/f).read_bytes()).hexdigest(),'newSha256':hashlib.sha256((new/f).read_bytes()).hexdigest(),'oldRows':sum(a.values()),'newRows':sum(b.values()),'oldUnchanged':True,'exact56DripleafOnly':True})
(q/'source-profile-977-compatibility.json').write_text(json.dumps(report,indent=2)+'\n')
for n in ['freeze_gen.rs','ice_decor.rs','ice_placement.rs','precipitation_tick.rs','lichen.rs','ice_block.rs','decorators.rs','lightblocks.rs','weather.rs']:
 p=src/n;s=p.read_text(encoding='utf8')
 for e in report:s=s.replace(e['oldSha256'],e['newSha256']).replace(e['oldSha256'].upper(),e['newSha256'].upper())
 # These nine modules contain only exact source profile size assertions for 921. Preserve shadow-specific checks until the new source shadow oracle arrives.
 if n=='lightblocks.rs':
  s=s.replace('const SOURCE_RUNTIME_LIGHT_ROWS: usize = 921;','const SOURCE_RUNTIME_LIGHT_ROWS: usize = 977;').replace('actual_production_precipitation_motion_and_support_profiles=921,921','actual_production_precipitation_motion_and_support_profiles=977,977')
 else:s=re.sub(r'\b921\b','977',s)
 if n=='ice_block.rs':s=s.replace('SOURCE_ICE_PROFILE_ROWS: usize = 929','SOURCE_ICE_PROFILE_ROWS: usize = 985')
 # Exact source fixture path must use expanded 977 dripleaf profile, not silently fall back to 921.
 s=s.replace('std::env::var("XYO_HANGING_ROOTS_REFERENCE").or_else','std::env::var("XYO_BIG_DRIPLEAF_REFERENCE").or_else(|_|std::env::var("XYO_HANGING_ROOTS_REFERENCE")).or_else')
 p.write_text(s,encoding='utf8')
print('SOURCE_PROFILES_977_EXACT_PRESTAGED_WITH_8_ORIGINAL_SUBSET_CHECKS')
