import pathlib,os,hashlib,json,sys
p=pathlib.Path(sys.argv[1]).resolve(); out=pathlib.Path(sys.argv[2])
rows=[]
for f in sorted(p.rglob('*')):
 if not f.is_file():continue
 assert f.resolve().is_relative_to(p) and f.suffix in ('.bin','.o','.lock')
 st=f.stat();assert st.st_nlink==1,(str(f),st.st_nlink)
 h=hashlib.sha256()
 with f.open('rb') as q:
  for b in iter(lambda:q.read(8<<20),b''):h.update(b)
 rows.append(dict(path=str(f),bytes=st.st_size,sha256=h.hexdigest().upper(),hardlinks=st.st_nlink))
assert len(rows)==520 and sum(f['bytes'] for f in rows)==1833108746
out.write_text(json.dumps(rows,indent=2),encoding='utf8')
print('EXACT_REBUILDABLE_CACHE_DRY_RUN',len(rows),sum(f['bytes'] for f in rows))
