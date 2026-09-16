.PHONY: build release debug serve clean help

help:
	@echo "Pokémon FireRed Web Build Commands"
	@echo ""
	@echo "  make build      - Build optimized WASM SPA (release) into web/pkg/"
	@echo "  make release    - Same as build"
	@echo "  make debug      - Build WASM SPA with debug info"
	@echo "  make serve      - Debug build + local server on :8080"
	@echo "  make clean      - Remove build artifacts"
	@echo ""

build: release

release:
	@./build-web.sh release

debug:
	@./build-web.sh debug

serve:
	@./dev-server.sh

clean:
	@rm -rf web/pkg
	@echo "Build artifacts removed"
