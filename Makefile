.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1879 demo
grafico: build
	./bin/ara1879 grafico assets/grafico.svg
serve: build
	./bin/ara1879 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	./bin/ara1879 grafico /tmp/ara1879-grafico-check.svg
	diff assets/grafico.svg /tmp/ara1879-grafico-check.svg
	./bin/ara1879 demo > /dev/null
	./bin/ara1879 plan exemplo/chargers.json > /dev/null
clean:
	cargo clean
