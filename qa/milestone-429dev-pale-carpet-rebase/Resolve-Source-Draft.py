from pathlib import Path
from collections import Counter
import hashlib,json,re,sys,shutil
r=Path(sys.argv[1]);q=Path(sys.argv[2]);src=q/'native-run/src';old=r/'qa/milestone-424dev-moss-vegetation-rebase';ref=r/'qa/milestone-186dev-pale-moss-carpet-reference'
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest().upper()
m=json.loads((old/'source-fixture-rebase.json').read_text(encoding='utf-8-sig'))
counts={}
for e in m['candidateMetadata']:
 prior=r/e['source'];new=Path(str(prior).replace('milestone-185dev-moss-vegetation-reference','milestone-186dev-pale-moss-carpet-reference'));assert sha(prior)==e['sha256']
 def rows(p):
  a=p.read_text(encoding='utf-8-sig').splitlines();a=[v for v in a if v and (not e['rowPrefix'] or v.startswith(e['rowPrefix']))]
  if e['dropLeadingOrdinal']:a=[v.split('\t',1)[1] for v in a]
  return a
 a,b=rows(prior),rows(new);assert len(a)==e['rowCount'];assert not (Counter(a)-Counter(b)),e['file']
 print(e['file'],len(a),'->',len(b),'source old subset exact')
 e['priorSubset']={'relative':str(prior.relative_to(r)),'sha256':sha(prior),'rowCount':len(a)};e['source']=str(new.relative_to(r));e['sha256']=sha(new);e['rowCount']=len(b);counts[e['file']]=len(b)
for file in ('assets.rs','ice_block.rs','lightblocks.rs'):
 p=src/file;s=p.read_text(encoding='utf-8-sig');pat=r'(?m)^<<<<<<<[^\n]*\n(.*?)^=======\n.*?^>>>>>>>[^\n]*\n';s,n=re.subn(pat,lambda m:m[1],s,flags=re.S);assert n==1 and '<<<<<<<' not in s,file; s=s.rstrip()+"\n"
 if file=='ice_block.rs':s=s.replace('const SOURCE_ICE_PROFILE_ROWS: usize = 653','const SOURCE_ICE_PROFILE_ROWS: usize = '+str(counts['ice-block-2641\\source-ice-block-profile.tsv'])).replace('source_ice_profiles=653 native_support','source_ice_profiles='+str(counts['ice-block-2641\\source-ice-block-profile.tsv'])+' native_support')
 p.write_text(s,encoding='utf8')
p=src/'lightblocks.rs';s=p.read_text(encoding='utf-8-sig');s=s.replace('const SOURCE_RUNTIME_LIGHT_ROWS: usize = 645','const SOURCE_RUNTIME_LIGHT_ROWS: usize = '+str(counts['light-2641\\states.tsv']));p.write_text(s,encoding='utf8')
prof=q/'profiles';prof.mkdir();for_copy=['states.tsv','ao-states.tsv','fixture.bin','pairs.bin','source-weather-height-states.tsv'];[shutil.copy2(ref/'profiles'/f,prof/f) for f in for_copy];shutil.copy2(old/'profiles/source-negative-redstone-light.tsv',prof/'source-negative-redstone-light.tsv')
for e in m['envs']:
 if e['env'] in ('XYO_RUNTIME_LIGHT_PROFILES','XYO_WEATHER_HEIGHT_REFERENCE'):
  e['relative']=str(prof.relative_to(r))
  for f in e['files']:f['sha256']=sha(prof/f['file'])
m['envs'].append({'env':'XYO_PALE_MOSS_CARPET_REFERENCE','relative':str(ref.relative_to(r)),'files':[{'file':f,'sha256':sha(ref/f)} for f in ('source-pale-moss-carpet.tsv','source-pale-carpet-placement.tsv','source-pale-moss-topper.tsv')]})
m['candidateCwd']=str((q/'native-run').relative_to(r));m['candidateHashFile']=str((q/'private-rebase-build-hash.txt').relative_to(r));m['candidateTarget']='target\\pale-carpet-rebase-private';m['suite']='17.9 pale carpet exact source';(q/'source-fixture-rebase.json').write_text(json.dumps(m,indent=2),encoding='utf8')

