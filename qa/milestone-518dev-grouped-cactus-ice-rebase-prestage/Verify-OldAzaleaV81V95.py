import sys, hashlib, pathlib, json
old,new=map(pathlib.Path,sys.argv[1:3])
h=lambda b: hashlib.sha256(b).hexdigest().upper()
a,b=old.read_bytes(),new.read_bytes()
assert h(a)=="4581BB1E2909ADE4148FF1EADBB465F164830AE4456EA269A3A7D0005A444B23"
assert h(b)=="AC8BAD69C3778ECE720357C66AA238012DC38AE303868DB008A2F39F9CFD6858"
al=a.splitlines(keepends=True)
assert len(al)==518336
rows=[s.decode().split() for s in al if s.startswith((b'water_pending ',b'lava_pending '))]
assert len(rows)==7 and len({(s[0],s[2]) for s in rows})==7
rows.sort(key=lambda s: (((int(s[5])//16)&0xffffffff)<<32|((int(s[3])//16)&0xffffffff),s[0]!='water_pending',int(s[2])))
mixed=b'mixed_fluid 7\n'+b''.join(('mixed_fluid_pending '+s[0].split('_')[0]+' '+s[2]+' NORMAL\n').encode() for s in rows)
assert al[518085]==b'drops 0 0\n' and al[518324].startswith(b'state 0 ')
assert al[:2]==[b'XYO_VOXEL_WORLD 81\n',b'seed 2641\n']
expected=b'XYO_VOXEL_WORLD 95\nseed 2641\ndeath_rule none unknown 0 0\nvoid_hurt 0\n'+b''.join(al[2:518085])+mixed+b''.join(al[518085:518324])+b'generated_hives 0\n'+b''.join(al[518324:])
assert expected==b and len(b.splitlines())==518347
print(json.dumps(dict(status='PASS',oldSha256=h(a),newSha256=h(b),oldLines=len(al),newLines=len(b.splitlines()),exactReconstruction=True,oldRowsPreservedExceptHeader=True,orderedMixed=mixed.decode().splitlines(),sourcePending=rows)))
