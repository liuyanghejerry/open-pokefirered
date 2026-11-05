# Script-list scroll arrow callback witness

`trace.csv` contains 8,200 rows from the complete original
`SpriteCallback_ScrollIndicatorArrow` and `Task_ScrollIndicatorArrowPair` C
bodies at commit `037335f4c725d7c9aecdac87066f2002b4bd7e14`.
The sine table, direction parameters and callback aliases are copied literally;
`source.json` records their bytes and hashes. `-O0` and `-O2` outputs match.

Inputs cover all six scroll offsets, hidden sprite animation, pair recreation
and signed phase wrap. Creation rows are sampled after the sprites' state-zero
callback but before the priority-zero visibility task first runs.

Reproduce without changing the fixture:

```sh
python3 reproduce.py --reference /path/to/pokefirered --output /new/output
```

The host harness supplies typed Sprite/Task leaves and a StartSpriteAnim stub.
This proves callback motion and visibility; it does not prove the native ABI,
tag allocation, GPU/OAM resource ownership or the whole script-list Task8
lifecycle.
