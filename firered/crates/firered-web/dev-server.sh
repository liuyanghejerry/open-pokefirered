#!/bin/bash
# Quick development server for firered-web: debug build + local game/editor server.
set -e

echo "Building firered-web (debug)..."
./build-web.sh debug

echo ""
echo "Starting local server..."
echo "Open http://127.0.0.1:8080 in your browser"
echo ""
exec python3 ../../tools/johto_map_editor.py serve
