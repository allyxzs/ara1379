.PHONY: build test demo grafico serve assets check clean
build:
	cargo build --release
test:
	cargo test
demo: build
	./bin/ara1379 demo
grafico: build
	./bin/ara1379 grafico assets/grafico.svg
serve: build
	./bin/ara1379 serve
assets:
	python3 tools/make_assets.py
check: test
	cargo build --release
	@tmp=$$(mktemp); ./bin/ara1379 grafico $$tmp && diff assets/grafico.svg $$tmp; rm -f $$tmp
	./bin/ara1379 demo > /dev/null
	./bin/ara1379 plan exemplo/projetos.json > /dev/null
clean:
	cargo clean
