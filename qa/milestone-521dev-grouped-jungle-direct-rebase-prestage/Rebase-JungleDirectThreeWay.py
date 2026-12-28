from pathlib import Path
import hashlib,json,shutil,subprocess,tempfile
r=Path(r'D:\dev\26.4.1 Rust');qa=r/'qa';q=qa/'milestone-521dev-grouped-jungle-direct-rebase-prestage'
base=qa/'milestone-287dev-savanna-natural-visual-reference'/'native-run';held=qa/'milestone-299dev-jungle-selector-native-reference'/'native-run';cur=r;out=q/'native-run'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
def filemap(root):
 return {str(p.relative_to(root)):sha(p) for p in sorted([*root.joinpath('src').rglob('*.rs'),root/'Cargo.toml',root/'Cargo.lock'])}
bm,hm,cm=filemap(base),filemap(held),filemap(cur)
assert [len(m) for m in [bm,hm,cm]]==[115,118,150], [len(m) for m in [bm,hm,cm]]
prior=qa/'milestone-520dev-grouped-acacia-rebase-prestage'/'candidate-source-lineage.json'
assert sha(prior)=='3404467E3DB163E2CF7B9B21626FBCF04212D943781E7D47DC4FC4AAD8124648'
assert cm==json.loads(prior.read_text(encoding='utf-8-sig'))
assert sha(r/'target/release/xyocraft2641.exe')=='5B6E3AD00FF385DEA90105CAEC7115C843CB9ED36AE3AE78D3D07B2E769725BB'
assert sha(r/'target/cracking-ice-runtime-rebase-private/release/xyocraft2641.exe')=='73F1D6445DE6D5C35DDF2F9ECE2753329963D44AF9B9055B3B6C1F806CF8D91B'
assert not out.exists();out.mkdir()
for k,v in cm.items():
 d=out/k;d.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(cur/k,d);assert sha(d)==v
def norm(p):return p.read_bytes().replace(b'\r\n',b'\n')
rows=[]
with tempfile.TemporaryDirectory(dir=q) as td:
 for k in sorted(set(bm)|set(hm)):
  b,h,c=bm.get(k),hm.get(k),cm.get(k)
  if b==h:continue
  assert h is not None,('held deletion forbidden',k)
  dest=out/k;src=held/k;orig=base/k
  if b is None:
   assert c is None,('unexpected double addition',k)
   dest.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(src,dest);mode='held-new';conf=0
  elif c==b or c==h:
   if c!=h:shutil.copyfile(src,dest)
   mode='held-only' if c==b else 'identical-both';conf=0
  elif norm(dest)==norm(orig):
   # Current differs only in file newline convention: apply actual held delta with current style.
   oldbytes=dest.read_bytes();newbytes=norm(src);dest.write_bytes(newbytes.replace(b'\n',b'\r\n') if b'\r\n' in oldbytes else newbytes)
   mode='held-only-normalized';conf=0
  elif norm(src)==norm(orig):
   mode='held-newline-only-current-exact';conf=0
  else:
   oldbytes=dest.read_bytes()
   args=[Path(td)/str(i) for i in range(3)]
   for path,data in zip(args,[norm(dest),norm(orig),norm(src)]):path.write_bytes(data)
   result=subprocess.run(['git','-c','core.autocrlf=false','merge-file','-p','-L','CURRENT20.1','-L','BASE-SAVANNA','-L','HELD-JUNGLE-DIRECT',*map(str,args)],capture_output=True)
   assert 0<=result.returncode<=127,(k,result.stderr.decode(errors='replace'))
   dest.write_bytes(result.stdout.replace(b'\n',b'\r\n') if b'\r\n' in oldbytes else result.stdout)
   mode='three-way-conflict' if result.returncode else 'three-way-clean';conf=result.returncode
  rows.append(dict(file=k,base=b,held=h,current=c,merged=sha(dest),mode=mode,conflictBlocks=conf))
assert len(rows)==22,len(rows)
for k,v in cm.items():
 if k not in {x['file'] for x in rows}:assert sha(out/k)==v,k
for name,m in [('base-held20.1-source-lineage.json',bm),('staged-held20.2-source-lineage.json',hm)]:
 (q/name).write_text(json.dumps(m,indent=2)+'\n',encoding='utf8')
shutil.copyfile(prior,q/'canonical20.1-source-lineage.json')
report=dict(status='HOLD conflicts' if any(x['conflictBlocks'] for x in rows) else 'clean',baseCount=len(bm),heldCount=len(hm),currentCount=len(cm),currentCandidateSha='5B6E3AD00FF385DEA90105CAEC7115C843CB9ED36AE3AE78D3D07B2E769725BB',deltaCount=len(rows),rows=rows)
(q/'three-way-initial-rebase.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf8')
print(json.dumps([(x['file'],x['mode'],x['conflictBlocks']) for x in rows],indent=2))
