from pathlib import Path
import hashlib,json,sys
import numpy as np
from PIL import Image
q=Path(sys.argv[1]).resolve();d=q/'nonlethal-camera-causal-diagnostic';out=d/'actual-camera';root=q.parent
sha=lambda f:hashlib.sha256(f.read_bytes()).hexdigest().upper()
orig=root/'visual-source-leaf-audit/source-cactus-hurt-camera-reopen.tsv';assert sha(orig)=='FA498822179F67062FF1B2DD29D549755E23F48444DCC585ECD6A4004CD15E2E'
actual=json.loads((d/'actual-causal-diagnostic-receipt.json').read_text(encoding='utf-8-sig'));assert actual['actualExitCode']==0 and sha(out/'native-cactus-camera-projection.tsv')==actual['matrixSha256']
source={};states={}
for l in orig.read_text().splitlines():
 v=l.split('\t')
 if v[0]=='M':source[v[1],float(v[2])]=np.array(v[3:],dtype=np.float32)
 elif v[0]=='S':states[v[1]]=v
assert len(source)==6 and len(states)==2
results=[];rows={}
for l in (out/'native-cactus-camera-projection.tsv').read_text().splitlines():
 v=l.split('\t');assert len(v)==60,v;label=v[0];duration=int(v[1]);cooldown=int(v[2]);assert (int(v[3]),float(v[4]),float(v[5]),float(v[6]))==(3,0,70,16)
 phase='before' if duration==10 else 'loaded';assert states[phase][5]=='16.0000000' and int(states[phase][7])==3 and int(states[phase][8])==duration
 a=np.array(v[12:28],dtype=np.float32);e=np.array(v[28:44],dtype=np.float32);actualp=np.array(v[44:60],dtype=np.float32)
 error=float(np.max(np.abs(e-source[phase,0.])));assert error<=2e-7,(label,error)
 # column major float32 matrix multiply in exactly the runtime left-to-right addition order.
 computed=np.empty(16,dtype=np.float32)
 for i in range(16):
  c,r=divmod(i,4);computed[i]=((a[r]*e[c*4]+a[4+r]*e[c*4+1])+a[8+r]*e[c*4+2])+a[12+r]*e[c*4+3]
 p_error=float(np.max(np.abs(computed-actualp)));assert p_error<=2e-7,(label,p_error)
 rows[label]=(v,a,e,actualp);results.append(dict(label=label,sourcePhase=phase,duration=duration,cooldown=cooldown,sourceMatrixMaxAbsError=error,actualGLPtimesPoseMaxAbsError=p_error,sin=float(e[1])))
assert set(rows)=={'loaded-a','loaded-b','pre-save-a','pre-save-b','pre-save-cooldown0'}
assert all(rows[k][0][7:12]==rows['loaded-a'][0][7:12] for k in rows)
def raw(label):return out/f'native-cactus-camera-{label}.bmp'
def rgb(f):return np.asarray(Image.open(f).convert('RGB'),dtype=np.int16)
def compare(a,b):
 x,y=rgb(a),rgb(b);d=np.abs(x-y);changed=np.any(d!=0,axis=2);ys,xs=np.nonzero(changed);return dict(a=str(a.name),b=str(b.name),changedPixels=int(changed.sum()),maxChannel=int(d.max()),bbox=None if not len(xs) else [int(xs.min()),int(ys.min()),int(xs.max()),int(ys.max())],rawExact=sha(a)==sha(b))
cs=[compare(raw(a),raw(b)) for a,b in [('loaded-a','loaded-b'),('pre-save-a','pre-save-b'),('pre-save-a','pre-save-cooldown0')]];assert all(c['changedPixels']==0 and c['rawExact'] for c in cs),cs
controlled=compare(raw('pre-save-a'),raw('loaded-a'));assert controlled['changedPixels']>0
focus=root/'milestone-497dev-cactus-runtime-focused';before=focus/'native-cactus-contact-after.bmp';loaded=focus/'native-cactus-contact-reopened.bmp';original=compare(before,loaded);same_state_original=[compare(before,raw('pre-save-a')),compare(loaded,raw('loaded-a'))]
report=dict(scope='Actual original Java nonlethal camera source matrix and exact matched-state Native diagnostics; original wall-clock frames retained; no blanket tolerance for source pixels',originalSourceSha256=sha(orig),productionCandidateSha256=actual['exactProductionCandidateSha256'],diagnosticSha256=actual['derivativeSha256'],originalSaveSha256=actual['originalSaveSha256'],sourceActualMatrices=results,matchedStateControls=cs,controlledBeforeVsLoaded=controlled,originalBeforeVsLoaded=original,originalVsControlledSameState=same_state_original,originalSameStateRgbExact=all(c['changedPixels']==0 for c in same_state_original));f=d/'nonlethal-camera-source-comparison.json';f.write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report,indent=2));print('SOURCE_NONLETHAL_ACTUAL_MATRIX_AND_MATCHED_STATE_PASS',sha(f))
