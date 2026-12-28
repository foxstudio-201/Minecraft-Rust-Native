from pathlib import Path
import hashlib,json,os,stat,datetime
r=Path(r'D:\dev\26.4.1 Rust').resolve();q=r/'qa/milestone-521dev-grouped-jungle-direct-rebase-prestage';old=r/'qa/milestone-506dev-fluid-supported-runtime-prestage';target=r/'target/fluid-runtime-private/debug/incremental';assert target.resolve()==target and target.is_dir()
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
read=lambda p:json.loads(p.read_text(encoding='utf-8-sig'))
release=r/'target/fluid-runtime-private/release/xyocraft2641.exe';expected='9BA343A3FB1EFEEF60BE8F0B6731BAB6FCD43A748FC17E8DF747EEBF04B32200';assert sha(release)==expected
m=read(old/'test-source-metadata.json');test=Path(m['testExePath']);assert sha(test)==m['testExeSha256'] and m['candidateSha256']==expected and not test.is_relative_to(target)
approval=r/'qa/visual-checkpoint-approvals/19.5.3-dev.json';a=read(approval);assert a['status']=='PASS' and a['candidateSha256']==expected and a['independentReviewer'] and a['fullRegressionPassed']
git=r/'tools/git-checkpoint/receipts/19.5.3-dev.json';g=read(git);assert g['state']=='pushed' and g['verifiedExeSha256']==expected and g['commit']=='13a4a8f61034ad998f295809910c4e35a9cd85cb'
disc=old/'discord-19.5.3-actual-get-proof.json';d=read(disc);assert d['httpStatus']==200 and d['actualGetVerified'] and d['contentMatch'] and d['noPing']
dot=r/'tools/cleanup-completed/dot-deliveries/19.5.3-dev.json';dt=read(dot);assert dt['dotDelivered'] and dt['candidateSha256']==expected and dt['discordMessageId']==d['messageId'] and dt['discordReceiptSha256']==d['receiptSha256']
full=old/'private-rebase-full.log';exitp=old/'private-rebase-full-exit.txt';prom=old/'promotion-19.5.3.log'
assert exitp.read_text(encoding='utf-8-sig').strip()=='0' and '451 passed; 0 failed' in full.read_text(encoding='utf8-sig') and expected in prom.read_text(encoding='utf8-sig')
prior=r/'target/grouped-acacia-rebase-private/release/xyocraft2641.exe';canon=r/'target/release/xyocraft2641.exe';assert sha(prior)==sha(canon)=='5B6E3AD00FF385DEA90105CAEC7115C843CB9ED36AE3AE78D3D07B2E769725BB'
protected=[approval,git,disc,dot,full,exitp,prom,old/'test-source-metadata.json',old/'private-rebase-build-hash.txt',release,test,prior,canon,q/'debug-targeted-test/xyocraft2641-test.exe',q/'debug-held-corrected-test/xyocraft2641-test.exe']
rows=[];dirs=[]
def inspect(p):
 s=p.lstat()
 assert not getattr(s,'st_file_attributes',0)&stat.FILE_ATTRIBUTE_REPARSE_POINT and not p.is_symlink(),p
 return s
inspect(target)
for p in sorted(target.rglob('*')):
 s=inspect(p)
 assert p.resolve().is_relative_to(target),p
 if p.is_file():
  assert s.st_nlink==1 and p.suffix.lower() not in {'.exe','.dll','.pdb','.tsv','.json','.xyo','.bmp','.png','.log'},(p,s.st_nlink)
  rows.append(dict(relative=str(p.relative_to(target)),size=s.st_size,sha256=sha(p),links=s.st_nlink))
 elif p.is_dir():dirs.append(str(p.relative_to(target)))
 else:raise AssertionError(p)
assert rows and all(not p.is_relative_to(target) for p in protected)
manifest=q/'closed-fluid-runtime-incremental-dryrun.json'
assert not manifest.exists()
o=dict(mode='DRY_RUN_NO_DELETE',approvedScope='read-only exact old published q506 fluid-runtime debug incremental',target=str(target),checkpoint='19.5.3-dev',candidateSha256=expected,fullTests=451,gitCommit=g['commit'],discordMessageId=d['messageId'],dotMessageId=dt['dotMessageId'],protected=[dict(path=str(p),sha256=sha(p)) for p in protected],files=len(rows),bytes=sum(x['size'] for x in rows),directories=dirs,rows=rows,allLinks1=True,allReparseFalse=True,binaryOutsideScope=True,createdUtc=datetime.datetime.now(datetime.timezone.utc).isoformat())
manifest.write_text(json.dumps(o,indent=2)+'\n')
print(manifest,sha(manifest),o['files'],o['bytes'])