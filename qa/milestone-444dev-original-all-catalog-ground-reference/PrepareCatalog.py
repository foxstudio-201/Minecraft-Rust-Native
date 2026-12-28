from pathlib import Path
import sys
q=Path(sys.argv[1]); root=q.parent
current={line.split('\t')[0] for line in (root/'milestone-429dev-pale-carpet-rebase-focused/source-catalog-icon-routes.tsv').read_text().splitlines()}
assert len(current)==162
held={v[0]:v for v in [l.split('\t') for l in (root/'milestone-417dev-original-all-held-material-focused/native-current-held-catalog-audit.tsv').read_text().splitlines()]}
generated={v[0]:v[1:] for v in [l.split('\t') for l in (root/'milestone-413dev-original-generated-catalog-reference/source-catalog-generated-textures.tsv').read_text().splitlines()]}
cubes={v[1]:v[2:] for v in [l.split('\t') for l in (root/'milestone-407dev-original-all-simple-held-models-reference/source-simple-item-face-uv.tsv').read_text().splitlines()] if v[0]=='S'}
rows=[]
for i in sorted(current,key=int):
    v=held[i]
    if v[1]=='generated_source':
        name,tex=generated[i];kind='generated';assert cubes[name][1]=='builtin/generated'
    else:
        name=v[2];tex=name;kind='cuboid';assert cubes[name][1]=='cuboid'
    rows.append('\t'.join([i,name,kind,cubes[name][0],tex]))
assert sum('generated' in x.split('\t')[2] for x in rows)==64
assert len(rows)==162
(q/'catalog-source-ground-items.tsv').write_text('\n'.join(rows)+'\n',encoding='utf-8',newline='\n')
print('Exact current source inventory catalog=162, source geometry cuboid98/generated64')
