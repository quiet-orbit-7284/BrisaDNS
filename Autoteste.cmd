@echo off
setlocal
if not exist "%~dp0BrisaDNS.exe" (
  echo Extraia todos os arquivos do ZIP antes de testar.
  pause
  exit /b 1
)
start "" /wait "%~dp0BrisaDNS.exe" --autoteste
if errorlevel 1 (
  echo Falha no autoteste. Consulte o guia LEIA-ME.txt.
  pause
  exit /b 1
)
exit /b 0
