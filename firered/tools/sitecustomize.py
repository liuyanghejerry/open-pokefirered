"""Expose organized tools/ subdirectories whenever PYTHONPATH points at firered/tools."""
from pathlib import Path
import sys

_TOOLS = Path(__file__).resolve().parent
for _sub in (_TOOLS, _TOOLS / "studio", _TOOLS / "checks", _TOOLS / "tests"):
    _s = str(_sub)
    if _s not in sys.path:
        sys.path.insert(0, _s)
