import hashlib,json,shutil
from pathlib import Path
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage');src=q/'native-run'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
mapfile=q/'candidate-source-lineage.json';seal=q/'predebug-source-seal.json';old=json.loads(mapfile.read_text());assert sha(mapfile)=='D833840C7BDAD12FB8B28F01F999E4129720E0D525ED15CB03819F0672AD2CF3'
p=src/'src/portrait_held_models_proof.rs';b=p.read_bytes();assert sha(p)==old['src\\portrait_held_models_proof.rs']
archive=q/'failed-held-digest-test-only-previous';assert not archive.exists();archive.mkdir()
for f in [mapfile,seal,p]:shutil.copyfile(f,archive/f.name);assert sha(archive/f.name)==sha(f)
oldexe=q/'debug-targeted-test/xyocraft2641-test.exe';assert sha(oldexe)=='FC2FAC3B0225A6E7D7787F9108B6DFE50B142289053E36FBB742AF3ED56AC579'
a=q.parent/'visual-source-leaf-audit/jungle-cocoa-held-increment'
hashes=[('catalog-source-held-items.tsv','6BA2B78CBA74367F60FA516DE4993C5C2A14836C82B58E398E82F1C60E2047BB'),('source-inventory-held-items.tsv','693A5EC05251136A584146D825CA25E6CEA2753A28328314B0792C7415CC8BA5'),('source-inventory-held-item-normal.tsv','6A41D5D0B09CB3EE0D38DCA6D1E153D8A6B2E7970CFA7E9F632BBFC587161F7D')]
for f,h in hashes:
 assert sha(a/f)==h and b.count(h.encode())==1;b=b.replace(h.encode(),h.lower().encode())
p.write_bytes(b)
new={str(p.relative_to(src)):sha(p) for p in sorted(src.rglob('*')) if p.is_file()}
assert set(old)==set(new) and [k for k in new if new[k]!=old[k]]==['src\\portrait_held_models_proof.rs']
mapfile.write_text(json.dumps(new,indent=2)+'\n')
current=json.loads(seal.read_text());current['sourceMapSha256']=sha(mapfile);current['heldTestOnlyCaseCorrection']=True;seal.write_text(json.dumps(current,indent=2)+'\n')
proof=dict(oldMapSha256=sha(archive/mapfile.name),newMapSha256=sha(mapfile),oldFileSha256=sha(archive/p.name),newFileSha256=sha(p),oldArtifactSha256=sha(oldexe),oldFailureSha256=sha(q/'targeted-portrait_held_models_proof-native_original_inventory_third_person_item_models_when_supplied.log'),originalSourceHashes=hashes,onlyChanged='src\\portrait_held_models_proof.rs',productionChanged=False)
(q/'held-digest-test-only-correction.json').write_text(json.dumps(proof,indent=2)+'\n')
print(json.dumps(proof,indent=2))