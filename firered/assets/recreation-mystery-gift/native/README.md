# Native Mystery Gift evidence

These are the preserved English US FireRed/LeafGreen AuroraTicket and
MysticTicket receive packets, original C validation expectations, and small
BPRE revision 0 script slices. `provenance.json` pins the original source, ROM
hash, byte ranges and semantic authority; `community-card-provenance.json`
pins the preservation repository commit and original packet hashes.

The `.wc3` files are 1420-byte container exports, not 876-byte native
`MysteryGiftSave` banks. Their donor RAM CRCs fail the original C checksum of
999-byte `RamScriptData`: the preservation tool checksums 1000 bytes. Raw
restore must keep those invalid bytes. Explicit receive uses the original
`SaveWonderCard` and `InitRamScript_NoObjectEvent` lifecycle on the card and
995-byte script; it does not copy donor statistics, IDs, checksum or padding.

`*-native-receive-ram.original-c.bin` comes from the frozen original C
functions in `original_validation.c`. `*-native-receive-gift-bank.bin` is the
documented native layout reconstruction after `SaveWonderCard` on a new bank,
including the four `FFFF` questionnaire words. It is not a full GBA execution
claim. The two retail slices differ from the received script prefixes only in
the decoded virtual pointer operands; stale bytes after reached code and text
are retained as opaque data.

Run `python3 reproduce.py --output /tmp/gift-oracle` to verify all file hashes
and rerun the host C oracle. Add `--rom /path/to/FireRed.gba` to re-extract and
compare the two retail slices. The script performs no network access and never
reads or writes a personal save. No ROM is included.
