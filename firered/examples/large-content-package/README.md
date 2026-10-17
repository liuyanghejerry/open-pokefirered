# Large content transactions and packages

The shared authoring/package limit is now 4096 final content operations (formerly
100). The schema exposes transaction_limits.max_operations; AI content.batch
uses the same contract. Outer assistant tool-call and multi-target save limits
remain unchanged. HTTP/storage size limits still apply.

- tests.log: six package tests pass. A 129-operation linked NPC/script/text package
  merges with existing draft, matches AI content.batch projection, saves through
  the real transaction in an isolated fixture, and rejects an invalid last record
  without source-file changes. Boundary tests cover combined draft overflow,
  export/import, fingerprint conflicts and preservation.
- boundary.json: actual 4096-text operation plan accepted in about12 seconds;
  4097 rejected. This is validation only, not a claim of UI/render speed for4096 maps.
- browser.log: 129-operation real import, one-step undo/redo, lossless export,
  refresh recovery and duplicate conflict preservation. No content-save requests.
- preview.png: import review inspected; scrollable operations and apply control.

The first browser attempt ran before restarted service readiness; second exposed
a stale synchronous undo assertion. Test now waits for the existing async undo
completion rather than changing application behavior.

No production content or player saves were changed. Large mixed media packages
remain constrained by their byte size, and the whole-game objective remains open.
