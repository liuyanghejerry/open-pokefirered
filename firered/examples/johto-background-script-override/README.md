# Editable background interactions

A scene draft defining Johto_Berry was ignored because the legacy berry reward
ran before authored scripts. The regression reproduces the missing custom flag
before the fix. Authored background scripts now dispatch before legacy berry,
Bill PC, record-sign and vending services, matching authored NPC priority.

After the fix the actual A interaction executes the draft, awards two potions,
and leaves ORAN_BERRY and the old picked marker unchanged. The legacy Johto
center/shop/berry/ledge test still passes when no authored override exists;
the existing authored clerk/nurse priority regression also passes.

This covers draft runtime and existing fallback behavior, not a real Codex job
or browser acceptance for this particular override. No player save was written.
