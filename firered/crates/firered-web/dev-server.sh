#!/bin/bash
# Quick development server for firered-web: debug build + local static server.
set -e

echo "Building firered-web (debug)..."
./build-web.sh debug

echo ""
echo "Starting local server..."
echo "Open http://127.0.0.1:8080 in your browser"
echo ""
cd web/pkg
python3 -m http.server 8080 --bind 127.0.0.1
