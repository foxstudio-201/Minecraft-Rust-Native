import hashlib,struct as s,sys
for path in sys.argv[1:]:
 d=open(path,'rb').read();p=s.unpack_from('<I',d,60)[0];n=s.unpack_from('<H',d,p+6)[0];a=p+24+s.unpack_from('<H',d,p+20)[0];ss=[(d[x:x+8].rstrip(b'\0'),*s.unpack_from('<IIII',d,x+8)) for x in range(a,a+40*n,40)];pd=next(q for q in ss if q[0]==b'.pdata');fs=[s.unpack_from('<III',d,x) for x in range(pd[4],pd[4]+pd[1]-11,12)];off=lambda r:next((q[4]+r-q[2] for q in ss if q[2]<=r<q[2]+q[1]),None);rdata=next(q for q in ss if q[0]==b'.rdata');text=next(q for q in ss if q[0]==b'.text');needle=b'Missing density node type';so=d.find(needle,rdata[4],rdata[4]+rdata[1]);assert so>=0;sr=so-rdata[4]+rdata[2];raw=d[text[4]:text[4]+text[1]];refs=[]
 for i in range(len(raw)-7):
  if 0x48<=raw[i]<0x50 and raw[i+1]==0x8d and raw[i+2]&0xc7==5:
   t=text[2]+i+7+s.unpack_from('<i',raw,i+3)[0]
   if sr-128<=t<=sr and all(32<=b<127 for b in d[off(t):so+len(needle)]):refs.append(text[2]+i)
 matches={next(f for f in fs if f[0]<=r<f[1]) for r in refs};
 print(hashlib.sha256(d).hexdigest(),"candidate compiler functions by merged density error string xrefs",[(hex(a),hex(b)) for a,b,_ in sorted(matches)])
 for begin,end,unwind in sorted(matches):
  u=off(unwind);count=d[u+2];i=0;stack=0;ops=[]
  while i<count:
   op=d[u+5+i*2]&15;info=d[u+5+i*2]>>4;i+=1
   if op==0:stack+=8;ops.append(('push',info,8))
   elif op==1:
    n=s.unpack_from('<H' if info==0 else '<I',d,u+4+i*2)[0]*(8 if info==0 else 1);i+=1 if info==0 else 2;stack+=n;ops.append(('large',info,n))
   elif op==2:stack+=8+info*8;ops.append(('small',info,8+info*8))
   elif op in (4,8):i+=1
   elif op in (5,9):i+=2
   elif op==10:stack+=40+8*info
   elif op==3:pass
   else:raise AssertionError(('unknown unwind op',op))
  print(hashlib.sha256(d).hexdigest(),f'compilerRVA={begin:x}..{end:x}',f'frames={stack} +8 return',f'prologue={d[u+1]}',ops)