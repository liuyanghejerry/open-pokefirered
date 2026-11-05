#!/usr/bin/env python3
"""Verify literal original waitmovement registration and native return."""
from pathlib import Path
import subprocess
import tempfile
root = Path(__file__).resolve().parent
with tempfile.TemporaryDirectory(prefix="frlg-movement-predicate-") as tmp:
    for opt in ("-O0", "-O2"):
        binary = Path(tmp) / opt[1:]
        subprocess.run(["cc", opt, "-std=gnu11", "-Wall", "-Wextra", "-Werror",
                        str(root / "driver.c"), "-o", str(binary)], check=True)
        assert subprocess.check_output([str(binary)]) == (root / "expected.jsonl").read_bytes(), opt
print("Original waitmovement: 6 rows match at O0 and O2")
