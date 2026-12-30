# Execute com PowerShell 7 e rustup stable-x86_64-pc-windows-msvc.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$target = 'x86_64-pc-windows-msvc'
New-Item -Type Directory -Force build | Out-Null
$env:CARGO_TARGET_DIR = Join-Path $PWD 'target'
$env:RUSTFLAGS = "-Ctarget-feature=+crt-static"
$bin = "target\$target\release"
function Invoke-BrisaCargo {
    & cargo build --locked --offline --release --target $target --message-format short @args
    if ($LASTEXITCODE -ne 0) { throw 'Falha na compilação' }
}
function Test-BrisaPrograma([string]$path) {
    $processo = Start-Process -FilePath $path -ArgumentList '--autoteste-ci' -PassThru
    if (-not $processo.WaitForExit(60000)) {
        $processo.Kill()
        throw "Autoteste esgotou o tempo em $path"
    }
    if ($processo.ExitCode -ne 0) { throw "Falha em $path ($($processo.ExitCode))" }
    Write-Output "Autoteste aprovado em $path"
}
try {
    Invoke-BrisaCargo --bin BrisaDNS
    Copy-Item "$bin\BrisaDNS.exe" 'build\BrisaDNS.exe' -Force
    $env:BRISA_CLIENTE = (Resolve-Path 'build\BrisaDNS.exe').Path
    Invoke-BrisaCargo --bin InstalarBrisaDNS --features instalador
    Copy-Item "$bin\InstalarBrisaDNS.exe" 'build\Instalar-BrisaDNS.exe' -Force
} finally {
    Remove-Item Env:BRISA_CLIENTE -ErrorAction SilentlyContinue
}
Test-BrisaPrograma '.\build\BrisaDNS.exe'
Test-BrisaPrograma '.\build\Instalar-BrisaDNS.exe'
Get-ChildItem -Path build\*.exe | Select-Object Name,Length
