from pathlib import Path
import hashlib,json,os,stat,datetime,shutil
r=Path(r'D:\dev\26.4.1 Rust').resolve();q=r/'qa/milestone-521dev-grouped-jungle-direct-rebase-prestage'
mp=q/'closed-fluid-survival-incremental-dryrun.json'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
assert sha(mp)=='8B5A10FAE009FD67B1D6A988E97C5C75D447A6B3C967ECAA55353AB0C31FE5C9'
m=json.loads(mp.read_text());t=Path(m['target']);expected=(r/'target/fluid-survival-private/debug/incremental').resolve()
assert t==expected and t.resolve()==t and t.is_dir() and m['files']==264 and m['bytes']==955839880 and m['allLinks1'] and m['allReparseFalse']
def inspect(p):
 st=p.lstat()
 assert not getattr(st,'st_file_attributes',0)&stat.FILE_ATTRIBUTE_REPARSE_POINT and not p.is_symlink(),p
 return st
inspect(t)
for x in m['protected']:
 p=Path(x['path']);assert not p.resolve().is_relative_to(t) and sha(p)==x['sha256'],p
files={str(p.relative_to(t)):p for p in t.rglob('*') if p.is_file()};dirs={str(p.relative_to(t)):p for p in t.rglob('*') if p.is_dir()}
assert set(files)=={x['relative'] for x in m['rows']} and set(dirs)==set(m['directories'])
for x in m['rows']:
 p=files[x['relative']];assert p.resolve().is_relative_to(t);s=inspect(p);assert s.st_size==x['size'] and s.st_nlink==1 and sha(p)==x['sha256'],p
for p in dirs.values():assert p.resolve().is_relative_to(t);inspect(p)
before=shutil.disk_usage(r).free
for x in m['rows']:files[x['relative']].unlink()
for p in sorted(dirs.values(),key=lambda p:len(p.parts),reverse=True):p.rmdir()
t.rmdir();assert not t.exists()
after=shutil.disk_usage(r).free
for x in m['protected']:
 p=Path(x['path']);assert sha(p)==x['sha256'],p
o=dict(status='PASS',scope='only root-approved exact manifest files/directories',manifestSha256=sha(mp),removedFiles=m['files'],logicalBytes=m['bytes'],freeBefore=before,freeAfter=after,reclaimedBytes=after-before,allProtectedExact=True,actualEndUtc=datetime.datetime.now(datetime.timezone.utc).isoformat())
out=q/'closed-fluid-survival-incremental-retirement-receipt.json';assert not out.exists();out.write_text(json.dumps(o,indent=2)+'\n');print(json.dumps(o,indent=2),sha(out))