# Original rotation task boundary witness

The two complete original C functions at pinned pret/pokefirered commit
`037335f4c725d7c9aecdac87066f2002b4bd7e14` execute unchanged. The driver
records calls to geometry services, task words and task lifetime for both
battler sides, all three rotation programs used by Safari, and modes 0/1/2.
The 338 rows match at `cc -O0` and `cc -O2`.

Prepare/Reset/SetSpriteRotScale/Y-offset helpers are boundary recorders here;
this fixture does not prove BIOS matrices, Sprite affine/image processing,
GPU output, sound or the full General script. Product tests separately run
actual shared Sprite/task/OBJ/palette services for all reaction branches.

```
python3 reproduce.py --reference /path/to/pinned/pokefirered --output /fresh/result.json
```
