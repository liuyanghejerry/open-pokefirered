# Native script Random bound

Original `ScrCmd_random` reads one `VarGet(ScriptReadHalfword(ctx))` bound,
then stores `Random() % max` in `VAR_RESULT`. Game formerly interpreted that
argument as the lower end of a lower/upper interval. All four imported callers
use bounds three or four and branch on results starting at zero; the former
implementation normally skipped their intended branches.

Game now resolves the single argument through the native variable table or
as an immediate constant, including hexadecimal constants and numeric variable
aliases. It consumes one shared Random. BPRE's actual unsigned remainder
helper returns zero for a zero divisor after Random still executes; this is
verified original binary behavior, not a claim about portable C division by
zero. A maximum of 65535 is supplied through a variable: encoding 65535 as a
literal would be interpreted as a variable ID by native VarGet.

## Original CPU evidence

`tools/compare/verify_script_random_rom.py` executes original BPRE rev0
`ScrCmd_random` at `0x0806a5dc`, including its original bytecode halfword reader,
VarGet, Random at `0x08044ec8`, and unsigned remainder helper at `0x081e4684`.
Result address is `0x020370d0`; RNG is `0x03005000`. ROM instructions are not
patched. Unicorn RAM contains a controlled ScriptContext and saved/special
variable values; this is not an emulator field scheduler or VBlank trace.

Twenty immediate/variable/result-variable inputs and 22 raw seeds yield 440
rows. Forced Random outputs include zero through fifteen, 65534 and 65535.
Every row checks result, original RNG transition, exactly one Random entry,
exactly two script bytes consumed and command return zero. Zero, one, three,
four, hexadecimal limits and variable maxima through 65535 are covered. Two
complete runs repeat byte-identically and match the fixed fixture SHA256
`c161fb6eb6ba6158bc97709202bb795931b2570ae7423a55e8e9f2c7984c1d77`.
The verifier does not overwrite the fixture.

```sh
PYTHONPATH=/tmp/firered-intro-rng-deps \
python3 firered/tools/compare/verify_script_random_rom.py \
  --rom assets/recreation-naming-return/rom/rom.gba \
  --output assets/recreation-script-random/original-verified
```

## Game and conversation coverage

Game compares all 440 original rows through the real statement dispatcher.
The statement helper runs four updates: one VBlank before the original Random
and three afterward. Tests account for all five shared calls. Variable names,
hexadecimal aliases, decimal aliases, a bound read from VAR_RESULT itself and
zero behavior are checked. The existing multi-NPC shared-stream regression now
uses the original single variable argument rather than a synthetic interval.

Thirteen branch choices run the actual imported statement closures from
post-greeting ScriptContext checkpoints on their respective maps:

| Caller | Choices |
| --- | --- |
| Cerulean Lass commanding Slowbro | Sonicboom, Punch, Withdraw |
| Cerulean Slowbro | Snooze, loafing, turned away, ignored orders |
| S.S. Anne Chef 4 | Salmon, eels, beefsteak |
| Celio after scene 7 | Bill's Abra, Goldenrod, milk |

Each branch compares the displayed full dialogue with its original corpus
label and checks VAR_RESULT/copyvar. Celio also checks Bill topic 13 and fact
index three/four/five. These are selector checkpoints, not complete greetings
or naturally achieved postgame progression. Scene 7 prevents Celio's native
scene-zero OnFrame first meeting from replacing the checkpoint.

Final full app regression: 2,540 passed, zero failed, 11 ignored (208.47s).
Linux build and Web wasm check passed. A private v57 save copy then used real
A-button NPC interaction, greeting, random branch and release for all four
callers. Observed choices were Withdraw, Slowbro turned away, salmon and Bill's
Abra. Celio scene 7 was an explicit private fixture. Four first-page-ready
screenshots were visually inspected. This native run observes one choice per
caller; exhaustive 13-choice coverage belongs to the checkpoint tests.
The original save was unchanged. Evidence: `assets/recreation-script-random`.

No browser visual, complete original renderer, natural world traversal or
complete random scheduler parity is claimed. BattleScene's separate RNG,
timer event phase and other broader recreation requirements remain pending.
