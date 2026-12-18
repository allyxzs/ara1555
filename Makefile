.PHONY: build test demo serve grafico assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1555 demo
serve: build
	./bin/ara1555 serve
grafico: build
	./bin/ara1555 grafico assets/grafico.svg
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1555 grafico /tmp/ara1555-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1555-grafico-check.svg
	./bin/ara1555 demo > /dev/null
	./bin/ara1555 plan exemplo/hearing.json > /dev/null
clean:
	cargo clean
