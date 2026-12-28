from pathlib import Path
import os,hashlib,json,re,subprocess,datetime
q=Path(os.environ['XYO_Q521_ROOT']).resolve();r=q.parents[1];g=r/'tools/git-checkpoint/source-repo';src=q/'native-run';m=q/'candidate-source-lineage.json'
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest().upper()
assert sha(m)=='9896717FE2DD0C8DF0801D3C97D976B73153C5D3481615BF84B2298D93908A43'
rows=json.loads(m.read_text());assert len(rows)==153
assert {str(p.relative_to(src)):sha(p) for p in src.rglob('*') if p.is_file()}==rows
parent='e0a7bec43c4c77b9781c3dd1cf8d8c850a442adf';main='7b920f64b61fe03d96e9a602b19ee6d42c840500'
branch='backup/pre-reset-2026-12-28-20.2';ref='refs/heads/'+branch
index=q/'pre-reset-source-only-backup.git-index';receipt=q/'pre-reset-source-only-backup-receipt.json';assert not index.exists() and not receipt.exists()
def git(*a,env=None,check=True):
 p=subprocess.run(['git','-C',str(g),*a],capture_output=True,env=env,check=check)
 return p.stdout
def txt(*a,env=None):return git(*a,env=env).decode().strip()
assert txt('remote','get-url','origin')=='https://github.com/foxstudio-201/Minecraft-Rust-Native.git'
assert txt('symbolic-ref','HEAD')=='refs/heads/26.4.1' and txt('rev-parse','HEAD')==parent and not txt('status','--porcelain')
refs=lambda:dict((v.split()[1],v.split()[0]) for v in txt('ls-remote','--heads','origin','main','26.4.1',branch).splitlines())
before=refs();assert before=={'refs/heads/26.4.1':parent,'refs/heads/main':main},before
assert not txt('for-each-ref','--format=%(refname)',ref)
e=os.environ.copy();e['GIT_INDEX_FILE']=str(index);git('read-tree',parent,env=e)
for k in sorted(rows):
 p=src/k;v=k.replace('\\','/');assert v in {'Cargo.toml','Cargo.lock'} or v.startswith('src/') and v.endswith('.rs')
 blob=txt('hash-object','-w','--no-filters',str(p),env=e);git('update-index','--add','--cacheinfo','100644',blob,v,env=e)
tree=txt('write-tree',env=e)
paths=set(txt('ls-tree','-r','--name-only',tree).splitlines());docs={'.gitignore','AGENTS.md','README.md','xyolauncher-native.json'}
assert paths=={k.replace('\\','/') for k in rows}|docs and len(paths)==157
for k,v in rows.items():assert hashlib.sha256(git('show',tree+':'+k.replace('\\','/'))).hexdigest().upper()==v
for p in docs:assert git('show',tree+':'+p)==git('show',parent+':'+p)
commit=txt('commit-tree',tree,'-p',parent,'-m','backup: pre-reset in-progress 20.2 source snapshot (unverified release)')
git('update-ref',ref,commit,'0'*40)
# Push explicitly only this new ref; no upstream or main/26.4.1 change.
push=subprocess.run(['git','-C',str(g),'push','origin',ref+':'+ref],capture_output=True,check=True)
after=refs();assert after=={**before,ref:commit},after
assert txt('rev-parse','HEAD')==parent and txt('symbolic-ref','HEAD')=='refs/heads/26.4.1' and not txt('status','--porcelain')
out=dict(status='PUSH_VERIFIED',branch=branch,commit=commit,tree=tree,sourceMapSha256=sha(m),sourceFiles=153,trackedFiles=157,docsUnchanged=sorted(docs),remote='https://github.com/foxstudio-201/Minecraft-Rust-Native.git',publishedBranchBefore=parent,publishedBranchAfter=after['refs/heads/26.4.1'],mainBefore=main,mainAfter=after['refs/heads/main'],remoteRef=after[ref],releaseStatus='in-progress unverified candidate; not canonical',excluded='all local source fixtures, JAR/assets, QA/raw/images/logs, compiler/test binaries, saves, secrets, local credentials',utc=datetime.datetime.now(datetime.timezone.utc).isoformat())
receipt.write_text(json.dumps(out,indent=2)+'\n')
print(json.dumps(out,indent=2),sha(receipt))
