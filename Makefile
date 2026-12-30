CC = gcc
RUSTC ?= rustc
RUST_EDITION = --edition=2021
RUST_FLAGS = $(RUST_EDITION) --crate-type=lib --emit=obj -C opt-level=2 -C codegen-units=1 -C panic=abort -C no-redzone=yes -C relocation-model=pic -C force-unwind-tables=no
RUST_SRC = rust/lib.rs rust/codec.rs rust/dns.rs
ASSETS = build/dia.brc build/noite.brc build/glyphs.brc
.DELETE_ON_ERROR:
WIN_FLAGS = -m64 -mabi=ms -mno-red-zone -maccumulate-outgoing-args -ffreestanding -fshort-wchar -fno-builtin -fpie -Os -fno-ident -fno-asynchronous-unwind-tables -fstack-clash-protection -fstack-protector-strong -mstack-protector-guard=global -fno-strict-aliasing -Wall -Wextra -D_WIN32 -D_WIN64
PE_FLAGS = -mi386pep --image-base 0x400000 --section-alignment 4096 --file-alignment 512 --subsystem windows:6.02 --no-insert-timestamp --dynamicbase --nxcompat --high-entropy-va --stack 0x300000,0x10000 -e start -s
HEADERS = $(wildcard src/*.h)
all: build/BrisaDNS.exe build/Instalar-BrisaDNS.exe
build:
	mkdir -p build
build/pack: tools/pack.rs rust/codec.rs | build
	$(RUSTC) $(RUST_EDITION) -O $< -o $@
build/%.brc: src/%.bin build/pack
	build/pack $< $@
recursos: $(ASSETS)
build/rust-raw.o: $(RUST_SRC) | build
	$(RUSTC) $(RUST_FLAGS) $< -o $@
build/nucleo.o: build/rust-raw.o tools/rust.ld
	ld -r -T tools/rust.ld -o $@ $<
	@if nm -u $@ | grep .; then echo "O núcleo Rust precisa ser independente de bibliotecas externas."; exit 1; fi
build/test-rust: $(RUST_SRC) rust/tests.rs | build
	$(RUSTC) $(RUST_EDITION) --test $< -o $@
build/app.o: build/app-c.o build/nucleo.o
	ld -r -o $@ $^
build/app-c.o: src/brisa.c $(HEADERS) | build
	$(CC) $(WIN_FLAGS) -c $< -o $@
build/imports.o: build/app.o tools/pe.py src/manifest.xml $(ASSETS) src/glyphs.bin
	python3 tools/pe.py
	as --64 build/imports.s -o $@
build/%-pe.o: build/%.o tools/pe-sections.ld
	ld -r -T tools/pe-sections.ld -o $@ $<
build/BrisaDNS.exe: build/app-pe.o build/imports.o
	ld $(PE_FLAGS) -o $@ $^
	python3 tools/validate.py $@
build/setup.o: src/setup.c $(HEADERS) | build
	$(CC) $(WIN_FLAGS) -Wno-unused-function -c $< -o $@
build/setup-imports.o: build/setup.o build/BrisaDNS.exe tools/pe.py src/manifest.xml
	python3 tools/pe.py --setup
	as --64 build/setup-imports.s -o $@
build/Instalar-BrisaDNS.exe: build/setup-pe.o build/setup-imports.o
	ld $(PE_FLAGS) -o $@ $^
	python3 tools/validate.py $@
build/probe: tests/probe.c $(HEADERS) build/nucleo.o | build
	$(CC) -Wall -Wextra -O2 tests/probe.c build/nucleo.o -o $@ -lssl -lcrypto
ANALYTIC_FLAGS = -Wall -Wextra -Wno-unused-function -Wno-unused-variable -fshort-wchar -ffunction-sections -Wl,--gc-sections
build/analytics: tests/analytics.c $(HEADERS) build/nucleo.o | build
	$(CC) $(ANALYTIC_FLAGS) -O2 $< build/nucleo.o -o $@ -lssl -lcrypto
build/game: tests/game.c $(HEADERS) build/nucleo.o | build
	$(CC) $(ANALYTIC_FLAGS) -O2 $< build/nucleo.o -o $@ -lssl -lcrypto
test: all build/test-rust build/probe build/analytics build/policy build/install build/game
	build/test-rust
	build/game
	build/install
	build/policy
	build/analytics
	python3 tests/loop.py
	python3 tests/mocks.py
clean:
	rm -rf build
.PHONY: all test clean recursos pacote
pacote: test tools/pacote.py
	python3 tools/pacote.py

sanitize: build/nucleo.o | build
	$(CC) -Wall -Wextra -O1 -g -fsanitize=address,undefined -fno-omit-frame-pointer -no-pie tests/probe.c build/nucleo.o -o build/probe-sanitize -lssl -lcrypto
	ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 PROBE_BINARY=probe-sanitize python3 tests/loop.py
	$(CC) $(ANALYTIC_FLAGS) -O1 -g -fsanitize=address,undefined -fno-omit-frame-pointer -no-pie tests/analytics.c build/nucleo.o -o build/analytics-sanitize -lssl -lcrypto
	ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 build/analytics-sanitize
	$(CC) $(ANALYTIC_FLAGS) -O1 -g -fsanitize=address,undefined -fno-omit-frame-pointer -no-pie tests/policy.c build/nucleo.o -o build/policy-sanitize
	ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 build/policy-sanitize
	$(CC) $(ANALYTIC_FLAGS) -O1 -g -fsanitize=address,undefined -fno-omit-frame-pointer -no-pie tests/game.c build/nucleo.o -o build/game-sanitize -lssl -lcrypto
	ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 build/game-sanitize
.PHONY: sanitize

build/policy: tests/policy.c $(HEADERS) build/nucleo.o | build
	$(CC) $(ANALYTIC_FLAGS) -O2 $< build/nucleo.o -o $@
build/install: tests/install.c src/setup.c $(HEADERS) | build
	$(CC) $(ANALYTIC_FLAGS) -O2 $< -o $@
