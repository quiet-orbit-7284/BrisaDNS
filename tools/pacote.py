"""Monta o pacote de distribuição e compara os executáveis com a versão 0.21."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

build = Path("build")
previous = {"BrisaDNS.exe": 4_780_544, "Instalar-BrisaDNS.exe": 4_824_576}
files = {name: (build / name).read_bytes() for name in previous}
report = ["## Tamanho dos executáveis", "",
          "| Arquivo | 0.21.0 (bytes) | 0.22.0 (bytes) | Redução |",
          "| --- | ---: | ---: | ---: |"]
for name, old in previous.items():
    size = len(files[name])
    if size >= old:
        raise SystemExit(f"{name} não ficou menor do que a versão 0.21")
    percent = f"{(old - size) / old:.1%}".replace(".", ",")
    report.append(f"| {name} | {old} | {size} | {percent} |")
print("\n".join(report))
notes = Path("NOTAS.md").read_text(encoding="utf-8").rstrip()
notes += "\n\n" + "\n".join(report) + "\n"
(build / "NOTAS.md").write_text(notes, encoding="utf-8")
files["NOTAS.md"] = notes.encode()
files["LEIA-ME.txt"] = Path("docs/MANUAL.md").read_bytes()
for name in ("Autoteste.cmd", "JOGOS.txt", "X-VPN.txt"):
    files[name] = Path(name).read_bytes().replace(b"\r\n", b"\n").replace(b"\n", b"\r\n")
files["SHA256.txt"] = "".join(
    f"{sha256(data).hexdigest()}  {name}\n" for name, data in files.items()
).encode("utf-8")

package = build / "BrisaDNS-0.22.0-beta-Windows-x64.zip"
with ZipFile(package, "w") as archive:
    for name, data in files.items():
        entry = ZipInfo(name)
        entry.create_system = 0
        entry.external_attr = 0x20
        archive.writestr(entry, data, compress_type=ZIP_DEFLATED, compresslevel=9)
with ZipFile(package) as archive:
    if archive.testzip() is not None or any(archive.read(n) != data for n, data in files.items()):
        raise SystemExit("Falha na verificação do ZIP")
checksum = f"{sha256(package.read_bytes()).hexdigest()}  {package.name}\n"
(build / "SHA256.txt").write_text(checksum, encoding="ascii")
print(checksum, end="")
