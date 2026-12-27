.PHONY: build release debug serve audio-check deploy deploy-check clean help

help:
	@echo "Pokémon FireRed Web Build Commands"
	@echo ""
	@echo "  make build      - Build optimized WASM SPA (release) into web/pkg/"
	@echo "  make release    - Same as build"
	@echo "  make debug      - Build WASM SPA with debug info"
	@echo "  make serve      - Debug build + local server on :8080"
	@echo "  make audio-check - Build release and check WASM audio in muted Chromium"
	@echo "  make deploy     - Build, publish to GitHub Pages, verify online artifacts"
	@echo "  make deploy-check - Build and validate without publishing"
	@echo "  make clean      - Remove build artifacts"
	@echo ""

build: release

release:
	@./build-web.sh release

debug:
	@./build-web.sh debug

serve:
	@./dev-server.sh

audio-check: release
	@python3 -B ../../scripts/web_runtime_regression.py --skip-build --audio-only

deploy:
	@python3 deploy-pages.py

deploy-check:
	@python3 deploy-pages.py --dry-run

clean:
	@rm -rf web/pkg
	@echo "Build artifacts removed"
