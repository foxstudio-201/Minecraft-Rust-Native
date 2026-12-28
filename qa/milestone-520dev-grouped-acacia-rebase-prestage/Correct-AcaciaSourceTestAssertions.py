from pathlib import Path
import hashlib,json
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-520dev-grouped-acacia-rebase-prestage');s=q/'native-run'/'src';r=q.parent
h=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
a=s/'ground_catalog_proof.rs';b=s/'portrait_held_models_proof.rs'
rows=[dict(file=str(a.relative_to(q/'native-run')).replace('/','\\'),before=h(a)),dict(file=str(b.relative_to(q/'native-run')).replace('/','\\'),before=h(b))]
f=r/'visual-source-leaf-audit'/'acacia-ground-increment'/'source-catalog-ground-normal-light.tsv';assert len(f.read_text().splitlines())==666 and h(f)=='5E0479DE15010324E89901800F7AE28FD462AC259941CA40960FCF4DE8DE4829'
x=a.read_bytes();old=b'assert_eq!(light_rows,39159)';new=b'assert_eq!(light_rows,39825)';assert x.count(old)==1;a.write_bytes(x.replace(old,new))
x=b.read_bytes();checks=[('catalog-source-held-items.tsv','CC54FB3CE101A14849164AA682DE0BCD2641CA173B2F5FACBD346A8A8AE4226F'),('source-inventory-held-items.tsv','76B91D0A7317B25EF8A50938D80D889CE7872E363DCA862B1594078DCF4580D7'),('source-inventory-held-item-normal.tsv','187D4C650F65F372C1F808A861088C6CFC4C88F8BF0D4DB80F473799CCB86611')]
for n,digest in checks:
 assert h(r/'visual-source-leaf-audit'/'acacia-held-increment'/n)==digest
 assert x.count(digest.encode())==1;x=x.replace(digest.encode(),digest.lower().encode())
b.write_bytes(x)
rows[0]['after']=h(a);rows[1]['after']=h(b)
oldmap=json.loads((q/'failed-pre-test-only-correction'/'candidate-source-lineage.json').read_text(encoding='utf8-sig'))
newmap={str(p.relative_to(q/'native-run')).replace('/','\\'):h(p) for p in sorted((q/'native-run').rglob('*')) if p.is_file()}
assert len(newmap)==150 and set(oldmap)==set(newmap)
changed={k for k in oldmap if oldmap[k]!=newmap[k]}
assert changed=={r['file'] for r in rows},changed
(q/'candidate-source-lineage.json').write_text(json.dumps(newmap,indent=2)+'\n')
report=dict(status='TEST_ONLY',oldSourceMapSha256=h(q/'failed-pre-test-only-correction'/'candidate-source-lineage.json'),newSourceMapSha256=h(q/'candidate-source-lineage.json'),changed=rows,originalGroundIncrementRows=666,groundOld=39159,groundCurrent=39825,heldExactSourceHashes=checks,originalDebugSha256=h(q/'debug-targeted-test'/'xyocraft2641-test.exe'),migrationActualLogSha256=h(q/'targeted-world-source_savanna_v41_native_migration_when_supplied.log'),oldActualMigrationPassed=True)
(q/'acacia-test-only-corrections.json').write_text(json.dumps(report,indent=2)+'\n')
print(report['newSourceMapSha256'])