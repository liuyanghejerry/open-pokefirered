# Original shop history oracle

`original.c` and `original-struct.h` are verbatim extractions from the fixed
pret/pokefirered commit in provenance.json: RecordItemTransaction,
RecordTransactionForQuestLog, RecordEvent_BoughtItem, RecordEvent_SoldItem and
QuestLogEvent_Shop. SHA256SUMS protects those inputs and the harness.

The C harness supplies only item prices and event-header/storage services. It
executes 64 sessions × 49 snapshots (including empty), checks both session slots
and emits the native ten-byte bought/sold payloads. Legal transaction quantities
are 1–99; prices include odd unit prices, zero and the native u16 maximum.
The Rust test compares every state field and emitted byte, including limits,
first-type order, repeated identical items and the bought event's forced flag.

Run from firered:

    cargo test -p firered-data --lib quest_log::shop::

This oracle does not cover scene-start admission, gameplay commit timing or
save/replay behavior. Game-level and genuine-save evidence lives under
`docs/regression-shop-audit/README.md`.
