import ctypes as c, ctypes.wintypes as w, os, pathlib, subprocess, sys, struct
K=c.WinDLL('kernel32',use_last_error=True); D=c.WinDLL('dbghelp',use_last_error=True)
U64=c.c_ulonglong; P=c.c_void_p
class SI(c.Structure): _fields_=[('cb',w.DWORD),('reserved',w.LPWSTR),('desktop',w.LPWSTR),('title',w.LPWSTR),('x',w.DWORD),('y',w.DWORD),('xs',w.DWORD),('ys',w.DWORD),('xc',w.DWORD),('yc',w.DWORD),('fill',w.DWORD),('flags',w.DWORD),('show',w.WORD),('reserved2',w.WORD),('pres',P),('hin',P),('hout',P),('herr',P)]
class PI(c.Structure): _fields_=[('process',P),('thread',P),('pid',w.DWORD),('tid',w.DWORD)]
class A(c.Structure): _fields_=[('off',U64),('seg',w.WORD),('mode',c.c_int)]
class SF(c.Structure): _fields_=[('PC',A),('ret',A),('frame',A),('stack',A),('backing',A),('table',P),('params',U64*4),('far',w.BOOL),('virt',w.BOOL),('reserved',U64*3),('kdhelp',c.c_byte*512)]
class SYM(c.Structure): _fields_=[('size',w.ULONG),('type',w.ULONG),('reserved',U64*2),('index',w.ULONG),('infoSize',w.ULONG),('modBase',U64),('flags',w.ULONG),('value',U64),('address',U64),('reg',w.ULONG),('scope',w.ULONG),('tag',w.ULONG),('nameLen',w.ULONG),('maxName',w.ULONG),('name',c.c_char*1)]
K.CreateProcessW.argtypes=[w.LPCWSTR,w.LPWSTR,P,P,w.BOOL,w.DWORD,P,w.LPCWSTR,c.POINTER(SI),c.POINTER(PI)]; K.CreateProcessW.restype=w.BOOL
K.WaitForDebugEvent.argtypes=[P,w.DWORD];K.ContinueDebugEvent.argtypes=[w.DWORD,w.DWORD,w.DWORD];K.OpenThread.argtypes=[w.DWORD,w.BOOL,w.DWORD];K.OpenThread.restype=P;K.GetThreadContext.argtypes=[P,P];K.CloseHandle.argtypes=[P]
D.SymInitializeW.argtypes=[P,w.LPCWSTR,w.BOOL];D.SymSetOptions.argtypes=[w.DWORD];D.SymFromAddr.argtypes=[P,U64,c.POINTER(U64),P];D.SymGetModuleBase64.argtypes=[P,U64];D.SymGetModuleBase64.restype=U64;D.SymCleanup.argtypes=[P];D.StackWalk64.argtypes=[w.DWORD,P,P,P,P,P,P,P,P];D.StackWalk64.restype=w.BOOL
exe=sys.argv[1];args=sys.argv[2:];cmd=c.create_unicode_buffer(subprocess.list2cmdline([exe]+args));si=SI();si.cb=c.sizeof(si);si.flags=1;si.show=0;pi=PI();assert K.CreateProcessW(exe,cmd,None,None,False,0x2|0x08000000,None,os.getcwd(),c.byref(si),c.byref(pi)),c.get_last_error()
print('debug process',pi.pid,flush=True);event=c.create_string_buffer(176);status=0x10002
while True:
 if not K.WaitForDebugEvent(event,120000): raise OSError(c.get_last_error(),'WaitForDebugEvent')
 code,pid,tid=struct.unpack_from('<III',event.raw);status=0x10002
 if code in (3,6):
  handle=struct.unpack_from('<Q',event.raw,16)[0]
  if handle: K.CloseHandle(handle)
 if code==1:
  exc,flags,rec,addr=struct.unpack_from('<IIQQ',event.raw,16);first=struct.unpack_from('<I',event.raw,168)[0]
  if exc==0xc00000fd:
   print('STACK_OVERFLOW',hex(addr),'first',first,'tid',tid,flush=True);D.SymSetOptions(0x10|0x200|0x4);print('symbols',D.SymInitializeW(pi.process,str(pathlib.Path(exe).parent),True),flush=True)
   h=K.OpenThread(0x0008|0x0040|0x0010,False,tid);raw=c.create_string_buffer(1248);ptr=(c.addressof(raw)+15)&~15;c.c_uint.from_address(ptr+48).value=0x10000b;assert K.GetThreadContext(h,ptr),c.get_last_error();rip=U64.from_address(ptr+248).value;rsp=U64.from_address(ptr+152).value;rbp=U64.from_address(ptr+160).value;print('rip/rsp/rbp',hex(rip),hex(rsp),hex(rbp),flush=True)
   frame=SF();frame.PC=A(rip,0,3);frame.stack=A(rsp,0,3);frame.frame=A(rbp,0,3)
   def sy(a):
    buf=c.create_string_buffer(c.sizeof(SYM)+2048);s=SYM.from_buffer(buf);s.size=c.sizeof(SYM);s.maxName=2048;disp=U64();ok=D.SymFromAddr(pi.process,a,c.byref(disp),buf);name=c.string_at(c.addressof(buf)+SYM.name.offset,s.nameLen).decode('utf8','replace') if ok else '?';base=D.SymGetModuleBase64(pi.process,a);return f'{a:016x} module+{a-base:x} {name}+{disp.value:x}'
   for i in range(128):
    print(i,sy(frame.PC.off),'sp',hex(frame.stack.off),flush=True)
    if not D.StackWalk64(0x8664,pi.process,h,c.byref(frame),ptr,None,c.cast(D.SymFunctionTableAccess64,P),c.cast(D.SymGetModuleBase64,P),None):break
    if not frame.PC.off:break
   K.CloseHandle(h);D.SymCleanup(pi.process);status=0x80010001
  elif exc not in (0x80000003,0x80000004):status=0x80010001
 if code==5:
  rc=struct.unpack_from('<I',event.raw,16)[0]; print('exit',hex(rc),flush=True);K.ContinueDebugEvent(pid,tid,status);break
 K.ContinueDebugEvent(pid,tid,status)
K.CloseHandle(pi.thread);K.CloseHandle(pi.process)