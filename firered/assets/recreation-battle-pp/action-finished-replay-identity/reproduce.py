#!/usr/bin/env python3
"""Reproduce the frozen original command/MoveEnd identity attachment."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile

root = Path(__file__).resolve().parent
metadata = json.loads((root / "provenance.json").read_text())
source = (root / "oracle.c").read_bytes()
assert hashlib.sha256(source).hexdigest() == metadata["source_sha256"]
expected = (root / "trace.jsonl").read_bytes()
assert hashlib.sha256(expected).hexdigest() == metadata["trace_sha256"]
text = source.decode()
for item in metadata["literal_functions"]:
    match = re.search(r"^(?:static )?(?:void|u8|u16|bool8) " + re.escape(item["name"]) + r"\([^;\n]*\)[^\n]*\n\{", text, re.M)
    assert match, item["name"]
    depth = 0
    for end in range(text.index("{", match.start()), len(text)):
        if text[end] == "{":
            depth += 1
        elif text[end] == "}":
            depth -= 1
            if depth == 0:
                break
    assert hashlib.sha256(text[match.start():end + 1].encode()).hexdigest() == item["sha256"], item["name"]
with tempfile.TemporaryDirectory(prefix="firered-replay-identity-") as output:
    binary = Path(output) / "oracle"
    subprocess.run([os.environ.get("CC", "cc"), "-std=gnu11", "-O0", "-w", str(root / "oracle.c"), "-o", str(binary)], check=True)
    result = subprocess.run([str(binary)], check=True, stdout=subprocess.PIPE)
    assert result.stdout == expected
print(json.dumps({"status": "PASS", "rows": len(expected.splitlines()), "trace_sha256": metadata["trace_sha256"], "literal_functions": len(metadata["literal_functions"])}))
