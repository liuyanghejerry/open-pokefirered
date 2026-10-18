The production reference is BPRE revision 0. `EnterHallOfFame.c` is the complete,
unmodified original function; `source.json` pins its source and body SHA256.

Reproduce both original revision branches, each twice:

```sh
python3 assets/recreation-story-coverage/oracle/hof/revision-policy-001/build.py \
  --out /tmp/firered-hof-revision-check \
  --reference-file /tmp/open-pokefirered-audit-reference/src/post_battle_event_funcs.c
```

The reference-file argument is optional: the pinned whole function is included.
The output directory must be new. The harness reuses the earlier 72 input cases
and controls the party, flags, bag, statistics, clock, heal call and callback
leaves. It does not execute port code or access game saves.

`entry-rev0.csv` is the product oracle. The existing `../attempt-003/entry-rev10.csv`
is retained only as a comparison for the later Switch revision: its ticket
distribution must not become the revision-0 production expectation. This checks
entry semantics; graphics, save media and full callback timing have other owners.
