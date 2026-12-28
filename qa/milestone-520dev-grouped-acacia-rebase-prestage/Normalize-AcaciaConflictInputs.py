from pathlib import Path
import hashlib,json,subprocess,tempfile,difflib
r=Path(r'D:\dev\26.4.1 Rust');qa=r/'qa';q=qa/'milestone-520dev-grouped-acacia-rebase-prestage'
base=qa/'milestone-501dev-dry-vegetation-natural-prestage'/'native-run'/'src';held=qa/'milestone-503dev-savanna-acacia-natural-prestage'/'native-run'/'src';cur=r/'src';out=q/'native-run'/'src'
sha=lambda b:hashlib.sha256(b).hexdigest().upper()
names=['assets.rs','lightblocks.rs','main.rs','palette.rs','world.rs'];rows=[]
archive=q/'initial-conflicted-source';assert not archive.exists();archive.mkdir()
for n in names:
 d=out/n;old=d.read_bytes();(archive/n).write_bytes(old)
 inputs=[(p/n).read_bytes() for p in (cur,base,held)]
 normalized=[x.replace(b'\r\n',b'\n') for x in inputs]
 with tempfile.TemporaryDirectory(dir=q) as temp:
  t=Path(temp);paths=[t/x for x in ('current','base','held')]
  for p,b in zip(paths,normalized):p.write_bytes(b)
  z=subprocess.run(['git','-c','core.autocrlf=false','merge-file','-p','-L','CURRENT19.9','-L','BASE19.9-STAGED','-L','HELD20.1',*map(str,paths)],capture_output=True)
  assert 0<=z.returncode<=127,(n,z.stderr)
 # Restore exact current line ending bytes for every shared line, preserving untouched current hunks.
 orig=inputs[0].splitlines(keepends=True);norm=normalized[0].splitlines(keepends=True);merged=z.stdout.splitlines(keepends=True)
 m=difflib.SequenceMatcher(None,norm,merged,autojunk=False)
 for k,j,l in m.get_matching_blocks():merged[j:j+l]=orig[k:k+l]
 d.write_bytes(b''.join(merged))
 rows.append(dict(file=n,originalConflictSha256=sha(old),normalizedConflictBlocks=z.returncode,mergedSha256=sha(d.read_bytes()),currentSha256=sha(inputs[0]),baseSha256=sha(inputs[1]),heldSha256=sha(inputs[2])))
(q/'normalized-conflict-reconciliation.json').write_text(json.dumps(rows,indent=2)+'\n',encoding='utf8')
print(json.dumps([(x['file'],x['normalizedConflictBlocks']) for x in rows]))