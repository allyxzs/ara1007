# ARA 1007 - Forest Atlas
export PATH := $(HOME)/.cargo/bin:$(PATH)
.PHONY: build test demo grafico serve assets check clean

build:
	cargo build --release

test:
	cargo test

demo: build
	./bin/ara1007 demo

grafico: build
	./bin/ara1007 grafico assets/grafico.svg

serve: build
	./bin/ara1007 serve

assets:
	python3 tools/make_assets.py

check: test build
	./bin/ara1007 demo > /dev/null
	./bin/ara1007 atlas exemplo/atlas.json > /dev/null
	./bin/ara1007 --version
	./bin/ara1007 grafico /tmp/grafico-1007.svg
	diff assets/grafico.svg /tmp/grafico-1007.svg
	python3 -c "from PIL import Image; [print(p, Image.open(p).size, Image.open(p).format) for p in ('assets/print.png','assets/demo.gif')]"

clean:
	cargo clean
