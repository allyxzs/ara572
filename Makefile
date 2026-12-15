# ARA 572 — E-commerce
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara572 demo

serve: build
	./bin/ara572 serve

grafico: build
	./bin/ara572 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test grafico
	./bin/ara572 grafico /tmp/grafico-572.svg
	diff assets/grafico.svg /tmp/grafico-572.svg
	./bin/ara572 loja exemplo/loja.json --hoje 2026-12-15

clean:
	cargo clean
