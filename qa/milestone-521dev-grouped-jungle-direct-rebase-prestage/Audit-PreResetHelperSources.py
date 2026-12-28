from pathlib import Path
import os,re,json,hashlib
q=Path(os.environ['XYO_Q521_ROOT']).resolve();r=q.parents[1]
paths=set();exts={'.ps1','.psm1','.py','.cpp'}
for root in [r/'tools/cleanup-completed',r/'tools/discord-devlog',r/'tools/git-checkpoint',r/'tools/qa-preflight',r/'tools/visual-qa']:
 paths.update(p for p in root.iterdir() if p.is_file() and p.suffix.lower() in exts|{'.md'})
for d in (r/'qa').iterdir():
 if d.is_dir() and re.match(r'^milestone-\d+dev',d.name):
  paths.update(p for p in d.iterdir() if p.is_file() and (p.suffix.lower() in exts or p.suffix.lower()=='.java' and 'oracle' in p.name.lower()))
paths.update(p for p in (r/'qa/visual-source-leaf-audit').iterdir() if p.is_file() and (p.suffix.lower() in exts or p.suffix.lower()=='.java' and 'oracle' in p.name.lower()))
for d in [q/'source-profiles',q/'jungle-mega-actual-origin-source']:
 paths.update(p for p in d.iterdir() if p.is_file() and (p.suffix.lower() in exts or p.suffix.lower()=='.java' and 'oracle' in p.name.lower()))
for n in ['source-fixture-fluid-runtime.preview.json','candidate-source-lineage.json','canonical20.1-source-lineage.json','source-manifest-jungle-exact-merge.json','predebug-source-seal.json','jungle-targeted-debug-plan.txt']:
 paths.add(q/n)
paths.update([r/'tools/git-checkpoint/PUBLIC.gitignore',r/'qa/milestone-476dev-ground-catalog-rebase-prestage/source-section-order-binding.json'])
patterns={
 'private-key':rb'-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----',
 'discord-webhook':rb'https://(?:discord(?:app)?\.com)/api/webhooks/\d+/[A-Za-z0-9_-]+',
 'github-key':rb'gh[pousr]_[a-zA-Z0-9_]{30,}|github_pat_[A-Za-z0-9_]{30,}',
 'aws-key':rb'AKIA[A-Z0-9]{16}',
 'api-key':rb'sk-[a-zA-Z0-9_-]{35,}',
 'literal-secret':rb'(?i)(?:api[_-]?key|password|secret|token)\s*[:=]\s*["\x27][A-Za-z0-9_+/=.-]{25,}["\x27]',
 'bearer-literal':rb'(?i)Bearer\s+[A-Za-z0-9_+/=.-]{30,}',
 'url-auth':rb'https?://[^/\s:@]{2,}:[^/\s@]{4,}@',
 'discord-bot-token':rb'(?<![A-Za-z0-9])(?:[A-Za-z0-9_-]{24})\.[A-Za-z0-9_-]{6}\.[A-Za-z0-9_-]{25,}',
 'literal-secure-string':rb'(?i)ConvertTo-SecureString\s+["\x27][^"\x27]{6,}["\x27]\s+-AsPlainText',
 'embedded-large-payload':rb'["\x27][A-Za-z0-9+/=]{4096,}["\x27]',
}
bad=[];good=[]
for p in sorted(paths):
 if not p.is_file():bad.append(dict(path=str(p.relative_to(r)),flags=['missing']));continue
 assert p.resolve().is_relative_to(r.resolve()) and not p.is_symlink(),p
 b=p.read_bytes();flags=[k for k,v in patterns.items() if re.search(v,b)]
 name=p.name.lower()
 if any(x in name for x in ('secret','credential','token-dump','password','oauth','session-cookie')):flags.append('sensitive-filename')
 if p.suffix.lower()=='.java' and re.search(rb'(?m)^\s*package\s+net\.minecraft',b):flags.append('possible-source-extraction')
 if len(b)>1024*1024:flags.append('large-unreviewed-content')
 if flags:bad.append(dict(path=str(p.relative_to(r)),flags=flags))
 else:good.append(dict(path=str(p.relative_to(r)).replace('\\','/'),size=len(b),sha256=hashlib.sha256(b).hexdigest().upper()))
out=q/'pre-reset-helper-backup-audit.json';assert not out.exists();out.write_text(json.dumps(dict(mode='read-only helper source audit, no copied raw data',safe=good,excluded=bad),indent=2)+'\n')
print('safe',len(good),'bytes',sum(v['size'] for v in good),'excluded',len(bad),'sha',hashlib.sha256(out.read_bytes()).hexdigest().upper())
for x in bad:print(x)
