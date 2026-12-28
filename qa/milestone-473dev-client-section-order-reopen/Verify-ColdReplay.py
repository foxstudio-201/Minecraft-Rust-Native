from pathlib import Path
from PIL import Image
from collections import Counter
import hashlib,sys,json
q=Path(sys.argv[1]);p=q.parent;a=p/(q.name+'-focused');b=p/(q.name+'-repeat-focused');sha=(q/'private-rebase-build-hash.txt').read_text().strip();proof={'candidateSha256':sha,'sameCandidateColdProcessReplay':True,'images':[],'savedSourceState':[]}
for n in ['native-moss-pale-natural.bmp','native-moss-pale-reopened.bmp','native-moss-lush-natural.bmp','native-moss-lush-reopened.bmp','native-moss-lush-inspection-light.bmp']:
 x=Image.open(a/n).convert('RGB').tobytes();y=Image.open(b/n).convert('RGB').tobytes(); assert x==y,('Cold process repeated actual RGB differs',n,sum(i!=j for i,j in zip(x,y)))
 proof['images'].append({'file':n,'rgbSha256':hashlib.sha256(x).hexdigest(),'rgbByteExact':True})
for d in (a,b):
 for label in ('pale','lush'):
  x=Image.open(d/f'native-moss-{label}-natural.bmp').convert('RGB').tobytes(); y=Image.open(d/f'native-moss-{label}-reopened.bmp').convert('RGB').tobytes(); assert x==y,('Same-run reopen actual RGB differs',d.name,label,sum(i!=j for i,j in zip(x,y)))
proof['sameRunReopenRgbExact']=True
for n in ['moss-pale-v31-isolated.xyo','moss-lush-v31-isolated.xyo']:
 x=(a/n).read_text().splitlines();y=(b/n).read_text().splitlines(); assert Counter(x)==Counter(y),('Cold process full saved state differs',n)
 # Source generation encode is ordered; do not normalize away source order/duplicates.
 x=[l for l in x if l.startswith('source_')];y=[l for l in y if l.startswith('source_')];assert x==y,('Cold source generation record order differs',n)
 proof['savedSourceState'].append({'file':n,'sourceRows':len(x),'sourceRecordSha256':hashlib.sha256(('\n'.join(x)+'\n').encode()).hexdigest(),'fullSaveMultisetExact':True,'sourceOrderExact':True})
for d in (a,b):
 text=(d/'native-moss-worldgen-proof.txt').read_text();assert all(f'source_client_render_generation{mid}_unchanged_{name}=true' in text for name in ('pale','lush') for mid in ('','_reopened'))
(q/'natural-repeat-source-state-rgb-proof.json').write_text(json.dumps(proof,indent=2),encoding='utf-8');print('COLD_REPEAT_SOURCE_STATE_AND_RGB_PASS',sha)


