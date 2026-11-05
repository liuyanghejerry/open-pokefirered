#!/usr/bin/env python3
"""Compile the preserved original predicate boundary without game state."""
from pathlib import Path
import subprocess
import tempfile
root = Path(__file__).resolve().parent
with tempfile.TemporaryDirectory(prefix="frlg-native-predicate-") as tmp:
    for opt in ("-O0", "-O2"):
        binary = Path(tmp) / opt[1:]
        subprocess.run(["cc", opt, "-std=gnu11", "-Wall", "-Wextra", "-Werror",
                        str(root / "driver.c"), "-o", str(binary)], check=True)
        actual = subprocess.check_output([str(binary)])
        assert actual == (root / "expected.jsonl").read_bytes(), opt
print("Original native predicate boundary: 4 rows match at O0 and O2")
