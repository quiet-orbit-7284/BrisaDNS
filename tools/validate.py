"""Verify entry point, relocation, imports, permissions, resources and image size."""
import sys,struct
from pathlib import Path
from xml.etree import ElementTree
b=Path(sys.argv[1]).read_bytes()
def v(fmt,pos):return struct.unpack_from('<'+fmt,b,pos)
def u(pos):return v('I',pos)[0]
pe=u(60)
assert b[:2]==b'MZ' and b[pe:pe+4]==b'PE\0\0'
cpu,n=v('HH',pe+4)
opt=pe+24
assert cpu==0x8664 and v('H',opt)==(523,) and v('HH',opt+68)==(2,352)
align,raw_align=v('II',opt+32)
assert (align,raw_align)==(4096,512)
headers=u(opt+60)
assert headers>=opt+240+n*40 and headers%raw_align==0
assert 1<=n<=96 and u(opt+56)%align==0
expected=(headers+align-1)//align*align
sections=[]
executable=False
print('PE32+ image:',sys.argv[1],hex(u(opt+56)), 'entry',hex(u(opt+16)))
for i in range(n):
    a=opt+240+i*40
    name,size,rva,length,start=v('8sIIII',a)
    flags=u(a+36)
    print('  ',name.rstrip(b'\0'),hex(rva),hex(size),hex(start),hex(length),hex(flags))
    assert rva==expected and size>0
    assert not length or (start>=headers and start%raw_align==0 and length%raw_align==0)
    expected=rva+((max(size,length)+align-1)//align)*align
    if rva<=u(opt+16)<rva+min(size,length):executable=bool(flags&0x20000000)
    assert flags&0xa0000000 != 0xa0000000
    assert start+length<=len(b) and rva+size<=u(opt+56)
    assert all(rva>=prev+sz for prev,sz,_,_ in sections)
    sections.append((rva,size,start,length))
assert expected==u(opt+56) and executable
def offset(rva):
    for pos,size,start,length in sections:
        if pos<=rva<pos+min(size,length):return start+rva-pos
    raise ValueError(hex(rva))
def directory(idx):
    rva,size=v('II',opt+112+8*idx)
    assert size>0
    return offset(rva)
def string(p):return b[p:b.index(0,p)].decode('ascii')
entry=offset(u(opt+16))
imp=directory(1)
dlls={};syms=set()
while u(imp):
    ilt,_,__,dll,iat=v('IIIII',imp)
    lib=string(offset(dll))
    names=[]
    while u(offset(ilt)):
        assert v('Q',offset(ilt))==v('Q',offset(iat))
        sym=string(offset(u(offset(ilt)))+2)
        assert sym not in syms and sym.isidentifier()
        names.append(sym);syms.add(sym);ilt+=8;iat+=8
    dlls[lib]=names;imp+=20
setup=Path(sys.argv[1]).name.startswith('Instalar-')
if not setup:
    assert 'inet_pton' in dlls['WS2_32.dll'] and 'InitializeSecurityContextA' in dlls['SECUR32.dll']
    assert 'SetInterfaceDnsSettings' in dlls['IPHLPAPI.dll'] and len(syms)>150
    assert 'DnsQueryEx' in dlls['DNSAPI.dll'] and 'WinHttpGetIEProxyConfigForCurrentUser' in dlls['WINHTTP.dll']
    assert 'WinHttpSetDefaultProxyConfiguration' not in syms
    assert 'FwpmFilterAdd0' in dlls['FWPUCLNT.dll'] and 'DnsQuery_W' in dlls['DNSAPI.dll']
else:
    assert 'CoCreateInstance' in dlls['OLE32.dll'] and 'SetInterfaceDnsSettings' not in syms
rel=directory(5)
assert v('H',rel+8)[0]>>12==10
rs=directory(2)
def resources(d):
    return {u(d+16+8*i):rs+(u(d+20+8*i)&0x7fffffff) for i in range(v('H',d+14)[0])}
def payload(kind,num):
    info=resources(resources(resources(rs)[kind])[num])[0]
    a=offset(u(info))
    return b[a:a+u(info+4)]
if setup:assert payload(10,101)==Path(sys.argv[1]).with_name("BrisaDNS.exe").read_bytes()
assert len(payload(3,1))>1024
if not setup:
    for i,name in enumerate(('dia','noite','glyphs'),201):
        packed=payload(10,i)
        assert packed==Path(sys.argv[1]).with_name(name+'.brc').read_bytes()
        assert 0<len(packed)<(31*64*64 if i==203 else 1624*432*3)
    assert payload(10,201)!=payload(10,202)
    assert 'StretchDIBits' in dlls['GDI32.dll'] and 'SetWindowSubclass' in dlls['COMCTL32.dll']
    assert 'Shell_NotifyIconW' in dlls['SHELL32.dll']
    assert {'GetComputerNameExW','WideCharToMultiByte','MultiByteToWideChar'}<=set(dlls['KERNEL32.dll'])
    assert set(resources(resources(rs)[14]))==set(range(1,8))
    # Confirm that each tray symbol has distinct pixels in the packaged PE.
    marks=set()
    for kind in range(2,8):
        group=payload(14,kind)
        assert struct.unpack_from('<HHH',group)==(0,1,6)
        for j,size in enumerate((16,20,24,32,40,48)):
            x,y,_,_,planes,bpp,sz,idx=struct.unpack_from('<BBBBHHIH',group,6+j*14)
            data=payload(3,idx)
            assert x==y==size and planes==1 and bpp==32 and sz==len(data)
            assert struct.unpack_from('<Iii',data)==(40,size,size*2)
            if size==16:
                glyph=tuple(data[i+3]>128 and data[i+2]<100 for i in range(40,40+16*16*4,4))
                assert 10<sum(glyph)<145
                marks.add(glyph)
    assert len(marks)==6
ElementTree.fromstring(payload(24,1))
print('PE32+ checked:',len(b),'bytes,',len(syms),'imports,',len(dlls),'libraries,',n,'sections')
