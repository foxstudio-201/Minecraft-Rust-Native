from pathlib import Path
import os,hashlib,json,shutil,stat
q=Path(os.environ['XYO_Q521_ROOT']).resolve(); r=q.parents[1]; qa=r/'qa'; t=r/'target/grouped-jungle-direct-rebase-private/release'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
# Exact verified prior artifacts and no rewrite.
assert sha(t/'xyocraft2641.exe')=='473625BF5BE08BB5727A32240FF389F48592E73881AC3EC53342DE4DE25868CE'
assert sha(q/'candidate-source-lineage.before-root-source-fixture-fix.json')=='DA12C397AA61B31C28471AFAA27781C245B94FD3C8055A13A4E2040A068B335C'
assert sha(q/'source-fixture-fluid-runtime.preview.before-root-source-fixture-fix.json')=='A52026A8C2A42E62E2C0B97FE0539FE674FB45E0980B62D878164365EA841D25'
assert sha(q/'independent-jungle-translated-origin-debug-review.json')=='1B0B830E6DB14A7F17A04C824568DCA5F985EB053663978B00CC3405AC5BEAEE'
assert sha(q/'audio-process-review-approved.json')=='D4131326F30774BD12D4363C8E0AE9E9B663CF8E332B3B96FC261EA7DF6922E3'
assert (q/'private-rebase-jungle-direct-actual-exit.txt').read_text().strip()=='1'
main=['acacia-ground-item-focused','acacia-runtime-focused','brittle-ice-ground-item-focused','cactus-natural-focused','cracking-ice-runtime-focused','dry-natural-focused','dry-vegetation-ground-item-focused','dry-vegetation-runtime-focused','jungle-cocoa-runtime-focused','savanna-acacia-natural-focused','v39-old-azalea-cold-smoke','v41-weather-cold-smoke']
actual=[qa/('milestone-521dev-'+x) for x in main]
assert all(x.is_dir() for x in actual)
assert sum(len(list(x.glob('*.bmp'))) for x in actual)==92
root_names=['audio-after-preflight.stderr.log','audio-after-preflight.stdout.log','audio-process-review-approved.json','audio-watcher-launch.json','canonical-lineage-preflight.json','early-source-fixture-preflight-exit.txt','early-source-fixture-preflight.log','early-v41-weather-cold-smoke-receipt.json','exact-source-profile-selector-binding.log','phase-timing.jsonl','preview-identity-postbuild.json','preview-identity-prebuild.json','release-controller-launch.json','release-controller.stderr.log','release-controller.stdout.log','resume-cold-launch.json','resume-cold.stderr.log','resume-cold.stdout.log']
root_files=[q/x for x in root_names]+sorted(q.glob('private-rebase-*-actual*'))+[q/x for x in ['private-rebase-build-exit.txt','private-rebase-build-hash.txt','private-rebase-build.log']]
assert all(x.is_file() for x in root_files)
proof=q/'fluid-ambient-audio-process-proof-e4c886aaaef544b99a711ecd771f1e6a'
assert proof.is_dir() and len(list((t/'source-data').rglob('*.tsv')))>0
a=q/'failed-473625BF-origin-fixture';assert not a.exists();a.mkdir();assert a.resolve().is_relative_to(q)
rows=[]
def check(p):
 assert p.resolve().is_relative_to(r) and not p.is_symlink() and not (getattr(p.lstat(),'st_file_attributes',0)&stat.FILE_ATTRIBUTE_REPARSE_POINT),p
def record(p,d):
 check(p);assert not d.exists() and d.parent.resolve().is_relative_to(a);rows.append(dict(original=str(p),archive=str(d),sha256=sha(p),bytes=p.stat().st_size))
def mv(p,d):
 check(p);assert not d.exists();d.parent.mkdir(parents=True,exist_ok=True)
 if p.is_file():record(p,d)
 else:
  for z in p.rglob('*'):
   check(z)
   if z.is_file():record(z,d/z.relative_to(p))
 p.rename(d)
# Cargo exe is hardlinked; preserve detached immutable copy, move original link separately.
exe=t/'xyocraft2641.exe';d=a/'xyocraft2641.exe';record(exe,d);shutil.copyfile(exe,d);assert d.stat().st_nlink==1 and sha(d)==sha(exe)
(a/'original-layout').mkdir();exe.rename(a/'original-layout/xyocraft2641.exe')
mv(t/'source-data',a/'source-data')
for p in root_files:mv(p,a/p.name)
mv(proof,a/proof.name)
for p in actual:mv(p,a/'actual'/p.name)
for n in ['main.rs.before-root-source-fixture-fix','jungle_sapling.rs.before-root-source-fixture-fix','candidate-source-lineage.before-root-source-fixture-fix.json','source-fixture-fluid-runtime.preview.before-root-source-fixture-fix.json','Run-PreviewJungleCocoaFocused.draft.before-root-source-fixture-fix.ps1']:
 p=q/n; d=a/'source-control'/p.name;d.parent.mkdir(exist_ok=True);record(p,d);shutil.copyfile(p,d)
for x in rows:
 p=Path(x['archive']);assert p.is_file() and sha(p)==x['sha256'] and p.stat().st_size==x['bytes'],p
receipt=dict(candidate='473625BF5BE08BB5727A32240FF389F48592E73881AC3EC53342DE4DE25868CE',oldSourceMap='DA12C397AA61B31C28471AFAA27781C245B94FD3C8055A13A4E2040A068B335C',reason='Actual full map equals original Java exact absolute origin440 but QA used other origin475; unchanged original failed source evidence',actualRawBmp=92,actualDirs=12,rows=rows)
p=a/'archive.json';p.write_text(json.dumps(receipt,indent=2)+'\n');print(sha(p),len(rows),sum(x['bytes'] for x in rows))
