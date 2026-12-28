from pathlib import Path
import subprocess,json
q=Path(r'D:\dev\26.4.1 Rust\qa\milestone-521dev-grouped-jungle-direct-rebase-prestage');a=q/'normalized-source-audit';root=q/'native-run/src';rows=[]
for name in ['assets.rs','craft.rs','oak_leaves.rs','palette.rs','tool.rs','mining.rs','world.rs','main.rs','leaf_visual.rs','source_sampler_qa.rs']:
 d=a/name;p=root/name;fmt=subprocess.run(['rustfmt','--edition','2024','--config','skip_children=true','--emit','stdout',str(p)],capture_output=True)
 if fmt.returncode: (d/'resolved-format-error.txt').write_bytes(fmt.stderr);raise RuntimeError(name)
 h,sep,body=fmt.stdout.partition(b'\n');assert h.rstrip().endswith(b'.rs:')
 target=d/'resolved-actual.no-header.rs';target.write_bytes(body.lstrip(b'\r\n'))
 base=d/'current.no-header.rs';res=subprocess.run(['git','diff','--no-index','--no-color','--unified=2',str(base),str(target)],capture_output=True)
 (d/'current-to-resolved-semantic.diff').write_bytes(res.stdout)
 lines=res.stdout.decode('utf8').splitlines();rows.append(dict(file=name,additions=sum(x.startswith('+') and not x.startswith('+++') for x in lines),deletions=sum(x.startswith('-') and not x.startswith('---') for x in lines)))
(a/'current-to-resolved-semantic-report.json').write_text(json.dumps(rows,indent=2))
print(json.dumps(rows,indent=2))
