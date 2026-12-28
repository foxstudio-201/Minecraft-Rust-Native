from pathlib import Path
import hashlib,json,shutil,subprocess
r=Path(r'D:\dev\26.4.1 Rust');qa=r/'qa';q=qa/'milestone-520dev-grouped-acacia-rebase-prestage'
old=qa/'milestone-501dev-dry-vegetation-natural-prestage'/'native-run';held=qa/'milestone-503dev-savanna-acacia-natural-prestage'/'native-run';cur=r;out=q/'native-run'
paths=[qa/'milestone-502dev-acacia-runtime-prestage'/'prior-dry-natural-v40-staged-lineage.json',qa/'milestone-503dev-savanna-acacia-natural-prestage'/'staged-savanna-natural-v41-source-lineage.json',qa/'milestone-519dev-grouped-dry-vegetation-rebase-prestage'/'candidate-source-lineage.json']
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
maps=[json.loads(p.read_text(encoding='utf-8-sig')) for p in paths]
assert [len(m) for m in maps]==[126,129,147]
for root,m in zip([old,held,cur],maps):
 for k,v in m.items():assert sha(root/k.replace('\\','/'))==v,(root,k)
assert sha(r/'target/release/xyocraft2641.exe')=='100EC533C98AD751583A40D1760FBD7372A16E851A3343A5516EA0944FAAA6B1'
assert sha(r/'target/cracking-ice-runtime-rebase-private/release/xyocraft2641.exe')=='73F1D6445DE6D5C35DDF2F9ECE2753329963D44AF9B9055B3B6C1F806CF8D91B'
assert not out.exists();out.mkdir()
for k,v in maps[2].items():
 dest=out/k.replace('\\','/');dest.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(cur/k.replace('\\','/'),dest);assert sha(dest)==v
rows=[];base,stage,current=maps
for k in sorted(set(base)|set(stage)):
 b,h,c=base.get(k),stage.get(k),current.get(k)
 if h==b:continue
 assert h is not None,('held deletion not expected',k)
 dst=out/k.replace('\\','/');src=held/k.replace('\\','/');orig=old/k.replace('\\','/')
 if c==b or c==h:
  if c!=h:dst.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(src,dst)
  mode='held-only' if c==b else 'identical-both';conf=0
 else:
  assert b is not None and c is not None,(k,'unexpected double addition')
  res=subprocess.run(['git','-c','core.autocrlf=false','merge-file','-p','-L','CURRENT19.9','-L','BASE19.9-STAGED','-L','HELD20.1',str(dst),str(orig),str(src)],capture_output=True)
  assert 0<=res.returncode<=127,(k,res.stderr.decode(errors='replace'))
  dst.write_bytes(res.stdout);mode='three-way-conflict' if res.returncode else 'three-way-clean';conf=res.returncode
 rows.append(dict(file=k,base=b,held=h,current=c,merged=sha(dst),mode=mode,conflictBlocks=conf))
assert len(rows)==29,len(rows)
for k,v in current.items():
 if k not in {r['file'] for r in rows}:assert sha(out/k.replace('\\','/'))==v,k
for p,n in zip(paths,['base-held19.9-source-lineage.json','staged-held20.1-source-lineage.json','canonical19.9-source-lineage.json']):shutil.copyfile(p,q/n)
report=dict(status='HOLD conflicts' if any(x['conflictBlocks'] for x in rows) else 'clean',baseCount=len(base),heldCount=len(stage),currentCount=len(current),currentCandidateSha='100EC533C98AD751583A40D1760FBD7372A16E851A3343A5516EA0944FAAA6B1',mapHashes=[sha(p) for p in paths],deltaCount=len(rows),rows=rows)
(q/'three-way-initial-rebase.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf8')
print(json.dumps([(x['file'],x['mode'],x['conflictBlocks']) for x in rows],indent=2))