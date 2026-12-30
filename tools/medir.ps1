# Usar em uma conta de teste limpa do Windows x64, sem perfil do Brisa.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
if ((Test-Path 'HKCU:\Software\BrisaDNS') -or (Get-Process BrisaDNS -ErrorAction SilentlyContinue)) {
    throw 'A comparação exige uma conta de teste sem o Brisa em execução ou configurado.'
}
$archive = 'BrisaDNS-0.22.0-beta-Windows-x64.zip'
$url = "https://github.com/quiet-orbit-7284/BrisaDNS/releases/download/v0.22.0-beta/$archive"
Invoke-WebRequest -Uri $url -OutFile "build\$archive"
if ((Get-FileHash "build\$archive" -Algorithm SHA256).Hash -ne 'e2f49a61c4befb1fc503b4d092d39263431bfc33ca89394c80815be7b95c1d72') {
    throw 'O SHA-256 do pacote de referência 0.22.0 não confere.'
}
Expand-Archive "build\$archive" -DestinationPath build\anterior -Force
if ($env:GITHUB_ACTIONS -eq 'true') {
    rustc --edition=2021 -O tests/instalacao.rs -o build\instalacao.exe
    if ($LASTEXITCODE) {throw 'Falha ao compilar o teste de instalação'}
    & .\build\instalacao.exe
    if ($LASTEXITCODE) {throw 'Falha no teste de instalação'}
}
rustc --edition=2021 -O tests/medir.rs -o build\medir.exe
if ($LASTEXITCODE) {throw 'Falha ao compilar o teste de desempenho'}
& .\build\medir.exe
if ($LASTEXITCODE) {throw 'Falha ao medir o desempenho'}
