# Original Present message bytes

The12 literal C strings come verbatim from pinned`037335f4c725d7c9aecdac87066f2002b4bd7e14`, `src/battle_message.c`. The original `charmap.txt` maps characters to native bytes. Provenance records each literal and input-file hash. Run `python3 reproduce.py --output /absolute/fresh/path` to rebuild and compare12 records.

Placeholder strings are declared ASCII test inputs (including actual foe prefix and item label), and PRESENT's English exclamation suffix is admitted. The complete native placeholder/grammar functions are source references only; this generator does not execute them. Expected bytes do not use the Rust encoder or production formatting. The runtime tests obtain bytes from the actual Message produced by the real queued action.
