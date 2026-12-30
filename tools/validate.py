"""Verifica a distribuição final e compara recursos com a 0.22 de referência."""
from pathlib import Path
from struct import unpack_from
from xml.etree import ElementTree


class Executable:
    def __init__(self, file):
        self.data = file.read_bytes()
        assert self.data[:2] == b"MZ"
        pe = self.u32(60)
        assert self.data[pe:pe+4] == b"PE\0\0"
        arch, count = self.read("HH", pe+4)
        opt = pe+24
        assert arch == 0x8664 and self.read("H", opt)[0] == 0x20B
        subsystem, flags = self.read("HH", opt+68)
        assert subsystem == 2 and flags & 0x160 == 0x160
        self.sections = []
        start = opt + self.read("H", pe+20)[0]
        for i in range(count):
            p = start + 40*i
            va, size, offset = self.read("III", p+12)
            assert self.u32(p+36) & 0xA0000000 != 0xA0000000
            assert offset+size <= len(self.data)
            self.sections.append((va, size, offset))
        self.rs = self.offset(self.u32(opt+112+2*8))
        table = self.offset(self.u32(opt+112+8))
        self.dlls = set()
        while self.u32(table+12):
            i = self.offset(self.u32(table+12))
            self.dlls.add(self.data[i:self.data.index(0,i)].decode("ascii").lower())
            table += 20
        assert not any(s.startswith(("libgcc", "libwinpthread", "libstdc++", "vcruntime140", "msvcp140")) for s in self.dlls)
        print(file, len(self.data), "bytes", len(self.dlls), "DLLs")

    def read(self, fmt, at):
        return unpack_from("<"+fmt, self.data, at)

    def u32(self, at):
        return self.read("I", at)[0]

    def offset(self, rva):
        for va, length, offset in self.sections:
            if va <= rva < va+length:
                return offset+rva-va
        raise ValueError(hex(rva))

    def children(self, pos):
        count = sum(self.read("HH",pos+12))
        return {self.u32(pos+16+i*8): self.rs+(self.u32(pos+20+i*8)&0x7fffffff)
                for i in range(count)}

    def fetch(self, kind, ident):
        group = self.children(self.rs)[kind]
        languages = self.children(self.children(group)[ident])
        assert len(languages) == 1
        pos = next(iter(languages.values()))
        start, size = self.read("II", pos)
        i = self.offset(start)
        return self.data[i:i+size]


def unpack(src, size):
    out = bytearray()
    i = 0
    while i < len(src):
        tag = src[i]
        i += 1
        if tag < 128:
            assert i+tag+1 <= len(src)
            out += src[i:i+tag+1]
            i += tag+1
        else:
            d = unpack_from("<H", src, i)[0]
            i += 2
            assert 0 < d <= len(out)
            for _ in range(3+(tag & 127)):
                out.append(out[-d])
        assert len(out) <= size
    assert len(out) == size
    return out


def main():
    root = Path("build")
    app = Executable(root/"BrisaDNS.exe")
    setup = Executable(root/"Instalar-BrisaDNS.exe")
    old = Executable(root/"anterior"/"BrisaDNS.exe")
    assert setup.fetch(10,101) == app.data
    assert {"dnsapi.dll","iphlpapi.dll","secur32.dll","ws2_32.dll","fwpuclnt.dll"} <= app.dlls
    assert "ole32.dll" in setup.dlls
    for pe in (app,setup):
        manifest = ElementTree.fromstring(pe.fetch(24,1))
        assert manifest.find("{*}assemblyIdentity").get("version") == "0.23.0.0"
    for i, name in enumerate(("dia","noite","glyphs"),201):
        original = Path("src",name+".bin").read_bytes()
        assert unpack(app.fetch(10,i),len(original)) == original
        assert unpack(old.fetch(10,i),len(original)) == original
    for group in range(1,8):
        assert app.fetch(14,group) == old.fetch(14,group)
        if group == 1:
            assert setup.fetch(14,1) == app.fetch(14,1)
    for icon in range(1,41):
        assert app.fetch(3,icon) == old.fetch(3,icon), icon
        if icon <= 4:
            assert setup.fetch(3,icon) == app.fetch(3,icon)
    print("Verificados os dois temas, os 31 símbolos, os sete grupos de ícones e o conteúdo do instalador.")


if __name__ == "__main__":
    main()
