#!/bin/sh
set -eu
make recursos build/nucleo.o
gcc -O2 -fshort-wchar -ffunction-sections -fdata-sections -D_WIN32 -D_WIN64 -c tools/preview.c -o build/preview.o
opts=""
for i in SHGetFolderPathW Shell_NotifyIconW MultiByteToWideChar WideCharToMultiByte LoadIconW GetTickCount64 DrawFocusRect MessageBoxW SetFocus; do opts="$opts -Wl,--defsym,$i=noop"; done
gcc build/preview.o build/nucleo.o -Wl,--defsym,ExitProcess=badexit $opts -Wl,--gc-sections -l:libcairo.so.2 -o build/preview
build/preview
