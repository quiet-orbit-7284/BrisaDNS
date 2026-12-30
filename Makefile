# No Windows, use diretamente os scripts em tools/ ou estes atalhos com GNU Make.
.PHONY: all test pacote clean
all:
	pwsh -NoProfile -File tools/compilar.ps1

# Ubuntu x86-64 com GCC, binutils, Python 3 e Rust estável.
test:
	cargo test --locked --lib --bin BrisaDNS
	cargo check --locked --bins
	python3 tests/mocks.py

# Somente em conta de testes limpa no Windows.
pacote: all
	pwsh -NoProfile -File tools/medir.ps1
	python tools/validate.py
	python tools/pacote.py

clean:
	cargo clean
	python -c "import shutil; shutil.rmtree('build', ignore_errors=True)"
