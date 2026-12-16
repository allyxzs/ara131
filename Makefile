# ARA 131 — Aprender a Aprender
.PHONY: build test demo serve grafico assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara131 demo

serve: build
	./bin/ara131 serve

grafico: build
	./bin/ara131 grafico assets/grafico.svg

assets:
	python3 tools/make_assets.py

check: test
	cargo build --release
	./bin/ara131 grafico /tmp/ara131-grafico-check.svg
	diff assets/grafico.svg /tmp/ara131-grafico-check.svg
	./bin/ara131 demo > /dev/null
	./bin/ara131 avaliar exemplo/respostas.json > /dev/null

clean:
	cargo clean
