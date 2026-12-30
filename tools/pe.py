"""Generate a conventional x64 PE import table and Windows resources for GNU ld."""
import re, struct, subprocess, sys
setup="--setup" in sys.argv
from pathlib import Path
from collections import defaultdict
root=Path(__file__).resolve().parents[1]
build=root/'build'
imports=defaultdict(list)
headers=(root/'src/win.h').read_text().split('// end dll')[0]
parts=re.split(r'// dll (\w+)\n',headers)[1:]
decl={k:v for k,v in zip(parts[::2],parts[1::2])}
decl['WS2_32']=(root/'src/net.h').read_text().split('#else')[0]
decl['SECUR32']=(root/'src/schannel.h').read_text()
for sym in subprocess.check_output(['nm','-u',build/('setup.o' if setup else 'app.o')],text=True).splitlines():
    name=sym.split()[-1]
    dll=next(k for k,v in decl.items() if re.search(r'\b'+name+r'\s*\(',v))
    imports[dll].append(name)
# Use explicit names for Schannel functions that may also appear in network code.
lines=[]
p=lines.append
p('.section .data,"aw"\n.align 8\n.quad start')
p('.section .idata$2,"aw"')
for dll in imports:
    p(f'.long ilt{dll}-0x400000,0,0,dll{dll}-0x400000,iat{dll}-0x400000')
for kind,num in [('ilt',4),('iat',5)]:
    p(f'.section .idata${num},"aw"')
    for dll,names in imports.items():
        p(f'{kind}{dll}:')
        for sym in names:p(f'{kind}_{sym}: .long sym_{sym}-0x400000,0')
        p('.quad 0')
p('.section .idata$6,"aw"')
for dll,names in imports.items():
    p(f'dll{dll}: .asciz "{dll}.dll"')
    for name in names:p(f'.align 2\nsym_{name}: .short 0\n.asciz "{name}"')
p('.text')
for names in imports.values():
    for sym in names:p(f'.global {sym}\n{sym}: jmp *iat_{sym}(%rip)')
# Group 1 remains the Brisa application mark. Use the same silhouette for
# compact shell states, with distinct symbols even in monochrome.
def rounded(x,y,l,t,r,b,rad):
    return max(l+rad-x,0,x-r+rad)**2+max(t+rad-y,0,y-b+rad)**2<=rad**2
def stroke(x,y,x0,y0,x1,y1,r=5):
    a,b=x1-x0,y1-y0
    f=max(0,min(1,((x-x0)*a+(y-y0)*b)/(a*a+b*b)))
    return (x-x0-a*f)**2+(y-y0-b*f)**2<=r*r
wind=(root/'src/glyphs.bin').read_bytes()[:4096]
def symbol(k,x,y):
    if k==1:
        if not (7<=x<57 and 7<=y<57):return False
        return wind[int((y-7)*64/50)*64+int((x-7)*64/50)]>120
    if k==2:return stroke(x,y,19,19,45,45) or stroke(x,y,19,45,45,19)
    if k==3:return stroke(x,y,15,32,27,44) or stroke(x,y,27,44,50,20)
    if k==4:return any((x-l)**2+(y-32)**2<=5.5**2 for l in (16,32,48))
    if k==5:return any(rounded(x,y,l,14,l+10,50,3) for l in (18,36))
    if k==6:return stroke(x,y,21,16,21,46) or stroke(x,y,21,46,45,46)
    if k==7:return stroke(x,y,32,15,32,33) or (x-32)**2+(y-48)**2<=5.5**2
    raise ValueError(k)
def icon(n,k):
    a=bytearray(struct.pack('<IiiHHIIiiII',40,n,n*2,1,32,0,n*n*4,0,0,0,0))
    mask=bytearray()
    color=[0,0x008273,0xff8796,0x64efbb,0xffcd66,0xffb765,0x87ccff,0xff756d][k]
    bg=[color>>s&255 for s in (0,8,16)]
    ink=(255,255,255) if k==1 else (57,37,16)
    for j in reversed(range(n)):
        row=0
        for i in range(n):
            on=bar=0
            samples=4 if n<=32 else 2
            for dy in range(samples):
                y=(j+(dy+.5)/samples)*64/n
                for dx in range(samples):
                    x=(i+(dx+.5)/samples)*64/n
                    if rounded(x,y,1,1,63,63,15):
                        on+=1;bar+=int(symbol(k,x,y))
            rgb=[(c*bar+b*(on-bar))//on if on else 0 for c,b in zip(ink,bg)]
            a.extend(bytes([*rgb,round(255*on/(samples*samples))]))
            row=(row<<1)+int(not on)
        size=((n+31)//32)*4
        mask.extend((row<<(8*size-n)).to_bytes(size,'big'))
    return a+mask
icons,groups={},{}
for k in range(1,2 if setup else 8):
    sizes=[16,32,48,64] if k==1 else [16,20,24,32,40,48]
    group=struct.pack('<HHH',0,1,len(sizes))
    for n in sizes:
        idx=len(icons)+1
        icons[idx]=icon(n,k)
        group+=struct.pack('<BBBBHHIH',n,n,0,0,1,32,len(icons[idx]),idx)
    groups[k]=group
entries={3:icons,14:groups,24:{1:(root/'src/manifest.xml').read_bytes()}}
if setup:entries[10]={101:(build/'BrisaDNS.exe').read_bytes()}
else:entries[10]={i+201:(root/'src'/(name+'.bin')).read_bytes() for i,name in enumerate(['dia','noite','glyphs'])}
entries=dict(sorted(entries.items()))
p('.section .rsrc,"a"\n.align 4\nresources:')
def directory(name,pairs):
    p(f'{name}: .long 0,0,0\n.short 0,{len(pairs)}')
    for k,v in pairs:p(f'.long {k},{v}-resources')
directory('rroot',[(k,f'0x80000000+rt{k}') for k in entries])
for k,v in entries.items():
    directory(f'rt{k}',[(i,f'0x80000000+ri{k}_{i}') for i in v])
    for i,b in v.items():
        directory(f'ri{k}_{i}',[(0,f're{k}_{i}')])
        p(f're{k}_{i}: .long rb{k}_{i}-0x400000,{len(b)},0,0')
for k,v in entries.items():
    for i,b in v.items():
        fn=f'build/res{k}_{i}.bin'
        (root/fn).write_bytes(b)
        p(f'.align 4\nrb{k}_{i}: .incbin "{fn}"')
(build/('setup-imports.s' if setup else 'imports.s')).write_text('\n'.join(lines)+'\n')
for name,symbols in imports.items():print(name,', '.join(symbols))
