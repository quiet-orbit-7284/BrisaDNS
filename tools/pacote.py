"""Monta o pacote de distribuição e compara os executáveis com a versão 0.22."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

build = Path("build")
previous = {"BrisaDNS.exe": 1_910_784, "Instalar-BrisaDNS.exe": 1_954_304}
files = {name: (build / name).read_bytes() for name in previous}
report = ["## Tamanho dos executáveis", "",
          "| Arquivo | 0.22.0 (bytes) | 0.23.0 (bytes) | Variação |",
          "| --- | ---: | ---: | ---: |"]
for name, old in previous.items():
    size = len(files[name])
    assert (build / "anterior" / name).stat().st_size == old
    percent = f"{(size - old) / old:+.1%}".replace(".", ",")
    report.append(f"| {name} | {old} | {size} | {percent} |")
print("\n".join(report))
notes = Path("NOTAS.md").read_text(encoding="utf-8").rstrip()
for name in ("DESEMPENHO.md", "medicoes.csv"):
    files[name] = (build / name).read_bytes()
    assert len(files[name]) > 100
notes += "\n\n" + files["DESEMPENHO.md"].decode("utf8").strip()
notes += "\n\n" + "\n".join(report) + "\n"
(build / "NOTAS.md").write_text(notes, encoding="utf-8")
files["NOTAS.md"] = notes.encode()
files["LEIA-ME.txt"] = Path("docs/MANUAL.md").read_bytes()
for name in ("Autoteste.cmd", "JOGOS.txt", "X-VPN.txt"):
    files[name] = Path(name).read_bytes().replace(b"\r\n", b"\n").replace(b"\n", b"\r\n")
files["SHA256.txt"] = "".join(
    f"{sha256(data).hexdigest()}  {name}\n" for name, data in files.items()
).encode("utf-8")

package = build / "BrisaDNS-0.23.0-beta-Windows-x64.zip"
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
(build / "SHA256.txt").write_bytes(checksum.encode("ascii"))
print(checksum, end="")
