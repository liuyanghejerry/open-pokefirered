# Native Present command and prefix evidence

Reference: `pret/pokefirered` commit
`037335f4c725d7c9aecdac87066f2002b4bd7e14`, FireRed U BPRE revision 0.

```sh
python3 /absolute/path/to/present-branch-native-004/reproduce.py
python3 /absolute/path/to/present-branch-native-004/prefix/reproduce.py
```

Both runners compile complete original C functions in fresh system temporary
directories. They require Python 3 and `cc`, with no ROM, checkout, network,
Cargo or repository writes. Each module retains literal-body hashes and exact
admitted inputs in its provenance file.

The chooser module reproduces 16,608 rows: all 256 native random low bytes,
both battlers, HP and result-bit boundaries, and separate full original
typecalc→chooser controls. Accuracy, PP, animation, HP application and MoveEnd
are outside this module. The six HP profiles include explicit integer-domain
boundaries; these are not all naturally attainable Pokémon HP values.

The prefix module reproduces 6,672 rows using original accuracy commands and
helpers, attackstring, PP, typecalc and chooser. Canceller admission, renderer
completion and permanent-PP controller acknowledgements are declared host
events. Protect and semi-invulnerability bypass the accuracy draw; Lock-On
retains its own bypass. The module does not execute Metronome's caller or a
complete original battle VM, Main, IRQ or PPU.

Both prove native command boundaries, not an entire natural Present turn.
