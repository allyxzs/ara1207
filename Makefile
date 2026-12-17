.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo:
	./bin/ara1207 demo

grafico:
	./bin/ara1207 grafico assets/grafico.svg

serve:
	./bin/ara1207 serve

assets:
	python3 tools/make_assets.py

check: test
	./bin/ara1207 grafico /tmp/ara1207-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1207-grafico-check.svg
	./bin/ara1207 demo > /dev/null
	./bin/ara1207 report exemplo/metrics.json > /dev/null

clean:
	rm -rf target node_modules __pycache__ tools/__pycache__ bin/.ara1207-bin
	find . -name __pycache__ -type d -prune -exec rm -rf {} + 2>/dev/null || true
