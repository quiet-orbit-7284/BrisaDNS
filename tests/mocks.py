import subprocess as sp
def run(*cmd):sp.run(cmd,check=True)
def symbols(*args):
    return {l.split()[-1] for l in sp.check_output(['nm',*args],text=True,stderr=sp.DEVNULL).splitlines() if l.strip()}
from pathlib import Path
Path('build').mkdir(exist_ok=True)
run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-type=staticlib','instalador/main.rs','-o','build/libsetup.a')
run('gcc','-std=c11','-O2','-fshort-wchar','tests/install.c','build/libsetup.a','-o','build/install','-pthread','-ldl','-lm')
run('build/install')
run('rustc','--edition=2021','-O','--crate-name=brisa_core','--crate-type=rlib','rust/lib.rs','-o','build/libbrisa_core.rlib')
run('rustc','--edition=2021','-O','-Cpanic=abort','--crate-type=staticlib','--extern','brisa_core=build/libbrisa_core.rlib','src/main.rs','-o','build/libcliente.a')
run('gcc','-c','-Wall','-Wextra','-O2','-fno-strict-aliasing','-maccumulate-outgoing-args','tests/winmock.c','-o','build/mock.o')
missing={n for n in symbols('-u','build/libcliente.a') if n.startswith('win_')}-symbols('--defined-only','build/mock.o')
noop={'win_'+name for name in ('SetWindowSubclass SetFocus AcquireSRWLockShared ReleaseSRWLockShared TryAcquireSRWLockExclusive MonitorFromWindow SetWindowPos SetWindowLongW DeleteObject IsWindowVisible DwmSetWindowAttribute InitCommonControlsEx AcquireSRWLockExclusive ReleaseSRWLockExclusive SetProcessDPIAware GetModuleHandleW GetDC ReleaseDC CreateFontW CreateSolidBrush LoadIconW LoadCursorW AdjustWindowRectEx InvalidateRect RegisterWindowMessageW Shell_NotifyIconW SetTimer UpdateWindow').split()}
run('gcc','build/mock.o','build/libcliente.a','-o','build/mock','-pthread','-ldl','-lm',*[f"-Wl,--defsym,{name}="+("win_ok" if name in noop else "abort") for name in sorted(missing)])
for test in range(13):run('build/mock',str(test))
import socket, threading, struct
from contextlib import ExitStack
with ExitStack() as stack:
    results=[[],[],[]]
    workers=[]
    def upstream(server,index,count):
        for _ in range(count):
            q,a=server.recvfrom(2048)
            results[index].append('switch' if b'switch' in q else 'site' if b'marvelrivals' in q else 'probe')
            if index==2:reply=q[:2]+struct.pack('!5H',0x8182,1,0,0,0)+q[12:]
            else:reply=q[:2]+struct.pack('!5H',0x8180,1,1,0,0)+q[12:]+struct.pack('!HHHIH',0xc00c,1,1,60,4)+socket.inet_aton('192.0.2.%d'%(index+1))
            server.sendto(reply,a)
    for i,count in enumerate([2,3,1]):
        server=stack.enter_context(socket.socket(socket.AF_INET,socket.SOCK_DGRAM))
        server.settimeout(9);server.bind(('127.0.0.1',55331+i))
        if not i:first=server
        t=threading.Thread(target=upstream,args=(server,i,count),daemon=True);t.start();workers.append(t)
    sp.run(['build/mock','13'],check=True,timeout=12)
    for t in workers:t.join()
    assert results==[['probe','switch'],['probe','probe','switch'],['probe']],results
    t=threading.Thread(target=upstream,args=(first,0,2),daemon=True);t.start()
    sp.run(['build/mock','40'],check=True,timeout=12)
    t.join();assert results[0][-2:]==['probe','probe'],results
    for test in (44,45,46,70,71,74,78,79):
        count={46:2,70:2,74:2,78:3}.get(test,1)
        t=threading.Thread(target=upstream,args=(first,0,count),daemon=True);t.start()
        sp.run(['build/mock',str(test)],check=True,timeout=12)
        t.join()
    assert results[0]==['probe','switch']+5*['probe']+['site']+9*['probe'],results
for test in [*range(14,40),41,42,43,*range(47,70),72,73,75,76,77,*range(80,90)]:run("build/mock",str(test))
