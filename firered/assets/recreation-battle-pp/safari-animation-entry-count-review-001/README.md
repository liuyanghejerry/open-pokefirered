# Safari animation original-C entry-count correction

The old `safari-animation-native-001` fixture and its source/trace/provenance are
unchanged. Its 53 literal fragments comprise 34 compiled complete functions,
11 compiled data/declaration/macro fragments, and 8 source-only fragments.
The description “34 actually executed functions” was too broad.

This external attachment includes the old driver and all complete function
bodies byte-identically. GCC `-finstrument-functions` records function entries
in a separate observer array. The observer never changes game carriers or
calls original callbacks. A fresh wrapper invokes the original driver and
prints counts on stderr, leaving stdout as the original 1214-row trace.
Instrumentation adds host work and is not retail CPU-cycle evidence.

Actual O0 and O2 builds/runs both exit0, have identical entry counts, and retain
the exact original trace bytes (SHA256
`8d430b2780f2e8f01647ecd108ebe34f6a42609aabdec2f785ab71b87d405257`).
**29 original functions are entered; 5 are compiled but never entered:**

- `AnimCmd_jump`
- `AnimCmd_loop`
- `BeginAnimLoop`
- `ContinueAnimLoop`
- `JumpToTopOfAnimLoop`

Those five branches need separate input programs to claim behavioral
execution; this review does not invent such programs or expand the old
fixture. The finite Red/Leaf throw, idle and rock programs, projectile arc,
Sway, side/reaction queries and resource leaves remain the executed domain.
`instrumentation-result.json` records each of the 34 counts independently.

The 8 source-only fragments remain source-only: Safari bait/rock templates,
Anger affine table/template/initializer, and the three General script bodies.
The C fixture still does not execute the whole General animation VM,
interpolate the Anger affine animation, emulate GPU/alloc/image-copy leaves,
or prove whole-scene pixels/audio/cycles. These are evidence-scope corrections,
not observed product failures.

Normal local reproduction (no Cargo/game/browser launch):

```
python3 reproduce.py --reference /tmp/open-pokefirered-audit-reference --output FRESH.json
```

All 53 supplied literal fragments are optionally checked byte-for-byte against
the pinned original checkout `037335f4c725d7c9aecdac87066f2002b4bd7e14`.
Without the checkout, copied input hashes and O0/O2 executions remain self-contained.
