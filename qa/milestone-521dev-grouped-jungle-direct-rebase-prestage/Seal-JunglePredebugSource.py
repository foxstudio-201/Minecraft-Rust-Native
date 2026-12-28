from pathlib import Path
import hashlib,json,shutil,subprocess
r=Path(r'D:\dev\26.4.1 Rust');q=r/'qa/milestone-521dev-grouped-jungle-direct-rebase-prestage';src=q/'native-run'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
old=json.loads((q/'canonical20.1-source-lineage.json').read_text(encoding='utf-8-sig'))
new={str(p.relative_to(src)):sha(p) for p in sorted(src.rglob('*')) if p.is_file()}
assert len(old)==150 and len(new)==153 and not (set(old)-set(new))
changed=[k for k in new if new[k]!=old.get(k)]
assert 'src\\worldgen.rs' not in changed and set(new)-set(old)=={'src\\jungle_tree.rs','src\\jungle_sapling.rs','src\\cocoa.rs'}
# syntax checks only; rustfmt parser, no compiler/build
for n in changed:
 if n.endswith('.rs'):
  p=src/n
  result=subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true','--emit','stdout',str(p)],capture_output=True)
  if result.returncode!=0:
   print(n,result.stderr.decode(errors='replace'));raise SystemExit(2)
print('source syntax-only rustfmt parser all changed Rust files:',len([x for x in changed if x.endswith('.rs')]))
mp=q/'source-fixture-fluid-runtime.preview.json';m=json.loads(mp.read_text())
preview=q/'installed-source-data-preview';assert not preview.exists(),preview
for e in m['candidateMetadata']:
 srcp=r/e['source'];assert sha(srcp)==e['sha256']
 dst=preview/e['file'];dst.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(srcp,dst);assert sha(dst)==e['sha256']
assert len([p for p in preview.rglob('*') if p.is_file()])==24
out=q/'candidate-source-lineage.json';out.write_text(json.dumps(new,indent=2)+'\n')
seal=dict(canonicalSha256='5B6E3AD00FF385DEA90105CAEC7115C843CB9ED36AE3AE78D3D07B2E769725BB',canonicalSourceMapSha256=sha(q/'canonical20.1-source-lineage.json'),currentSourceFiles=len(old),candidateSourceFiles=len(new),deltaFiles=len(changed),removed=0,sourceMapSha256=sha(out),manifestSha256=sha(mp),metadataCount=24,changedSourcePaths=changed,unchangedSourcePaths=len(new)-len(changed),sourceMetadataCompatibilitySha256=sha(q/'source-profiles/jungle-1109-exact-profile-compatibility.json'))
(q/'predebug-source-seal.json').write_text(json.dumps(seal,indent=2)+'\n')
print(json.dumps(seal,indent=2))