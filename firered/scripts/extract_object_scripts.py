#!/usr/bin/env python3
"""Compile the decomp's object scripts into a statement table (M565).

`data/maps/*/scripts.inc` (plus the shared `data/scripts/*.inc`) hold the
scripts behind every map object: a `Label::` line and a list of asm-macro
calls (`msgbox`, `applymovement`, `goto_if_set`, …). This pass

  * splits every label into statements — the command plus its comma-separated
    argument tokens, references (labels, `VAR_*`, `FLAG_*`, text labels) left
    as written,
  * resolves each object event's script label (the decomp's `map.json`),
  * walks the `call` / `goto` / `goto_if_*` / `call_if_*` closure and marks it
    `runnable` only when **every** command in that closure is in the port's
    supported set — a half-executed scene is worse than the hand-written line
    the port already shows, so anything else falls back wholesale.

  * expands the macros the *global* header defines but the map files only call
    (`switch`, `case`, `famechecker` — see `GLOBAL_MACROS` and `famechecker`),
  * copies the tail of the next label into a block that runs off its end: the
    assembler puts the two back to back, so stopping at the label line would be
    a half-executed scene of exactly the kind the `runnable` flag exists to
    prevent.

The supported set describes the runtime in `firered-app`. The closure includes
both paths of `goto_if_questlog`. Its original macro reads GetQuestLogState
into VAR_RESULT and branches when that value is 2 during Quest Log playback.

Usage:  python3 scripts/extract_object_scripts.py [decomp] [--check]
"""
import os
import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "scripts"
INDEX = OUT / "objects.json"
TRIGGERS = OUT / "triggers.json"
MAP_SCRIPTS = OUT / "map_scripts.json"
REFERENCES = OUT / "map_references.json"
SPECIALS_RESULT = OUT / "specials.json"
DEFAULT_DECOMP = os.environ.get("POKEFIRERED_DIR") or os.environ.get("POKEFIRERED_DECOMP") or str(Path(__file__).resolve().parents[2] / "tmp" / "pokefirered")

# The commands the runtime implements. Anything else makes a script fall back.
SUPPORTED = frozenset(
    """
    lock lockall faceplayer release releaseall
    msgbox message waitmessage closemessage normalmsg signmsg textcolor
    end return call goto
    goto_if_eq goto_if_ne goto_if_set goto_if_unset goto_if_ge goto_if_le
    goto_if_questlog
    call_if_eq call_if_ne call_if_set call_if_unset call_if_ge call_if_le
    setvar addvar subvar copyvar setorcopyvar
    setflag clearflag checkflag
    applymovement waitmovement
    delay delayvar
    playse waitse playfanfare waitfanfare playmoncry waitmoncry playbgm
    special specialvar
    giveitem giveitem_msg finditem checkitemspace
    trainerbattle_single trainerbattle_double trainerbattle_no_intro
    trainerbattle_rematch trainerbattle_rematch_double
    waitstate fadeout fadescreen fadescreenspeed animateflash setflashlevel
    random
    checkplayergender copyobjectxytoperm setwildbattle seteventmon dowildbattle
    addobject removeobject
    bufferspeciesname buffernumberstring bufferitemname bufferpartymonnick
    bufferboxname buffermovename bufferleadmonspeciesname bufferstdstring
    bufferitemnameplural checkitemtype
    waitbuttonpress pokemart
    incrementgamestat getgamestat
    checkpartymove setfieldeffectargument dofieldeffect waitfieldeffect
    multichoice multichoicegrid
    goto_if_lt goto_if_gt
    givemon giveegg getpartysize additem removeitem setmonmove
    setmetatile
    checkcoins addcoins removecoins
    showmonpic hidemonpic
    getplayerxy
    fadedefaultbgm
    checkitem msgreceiveditem putitemaway
    showmoneybox hidemoneybox updatemoneybox addmoney removemoney checkmoney
    showcoinsbox hidecoinsbox updatecoinsbox
    warp setwarp warpspinenter warphole setstepcallback
    opendoor closedoor waitdooranim
    goto_if_defeated goto_if_not_defeated
    call_if_defeated call_if_not_defeated
    setobjectxyperm setobjectxy
    playslotmachine
    braillemessage
    getbraillestringwidth
    setdynamicwarp
    trainerbattle_earlyrival
    settrainerflag cleartrainerflag
    setworldmapflag
    setrespawn
    setobjectmovementtype
    turnobject
    savebgm
    setweather
    doweather
    call_if_lt call_if_gt
    fadeoutbgm fadeinbgm fadenewbgm
    multichoicedefault
    messageautoscroll
    setescapewarp
    setmaplayoutindex
    erasebox
    hideobjectat trywondercardscript
    """.split()
)

# `special` / `specialvar` only count for the ones the port implements (the
# rest would have to be faked, and a faked special is worse than the
# hand-written line the object shows today).
SPECIALS = frozenset(
    """
    CreateEnemyEventMon DoDeoxysTriangleInteraction SetDeoxysTrianglePalette
    ShowEasyChatScreen GetMartClerkObjectId ValidateSavedWonderCard ValidateEReaderTrainer
    SavePlayerParty LoadPlayerParty ReducePlayerPartyToThree
    BufferEReaderTrainerName BufferEReaderTrainerGreeting SetEReaderTrainerGfxId
    ShowPokemonJumpRecords ShowDodrioBerryPickingRecords
    SetIcefallCaveCrackedIceMetatiles
    UpdateLoreleiDollCollection
    DoSSAnneDepartureCutscene
    ShowEasyChatMessage
    BufferTMHMMoveName
    Script_FacePlayer
    Script_ClearHeldMovement
    QuestLog_CutRecording
    SampleResortGorgeousMonAndReward
    StickerManGetBragFlags
    UpdateTrainerCardPhotoIcons
    ShouldTryRematchBattle
    SetFlavorTextFlagFromSpecialVars
    HealPlayerParty
    TryFieldPoisonWhiteOut
    OverworldWhiteOutGetMoneyLoss
    SetCB2WhiteOut
    Script_FadeOutMapMusic
    SetUnlockedPokedexFlags
    EnableNationalPokedex
    SetPostgameFlags
    InitRoamer
    HasAllMons
    CapeBrinkGetMoveToTeachLeadPokemon
    HasLearnedAllMovesFromCapeBrinkTutor
    HasAllKantoMons
    ShowDiploma
    GetProfOaksRatingMessage
    CreatePCMenu ShowPokemonStorageSystemPC HallOfFamePCBeginFade
    BackupHelpContext
    RestoreHelpContext
    Script_SetHelpContext
    SetHelpContextForMap
    ShowBerryCrushRankings
    SetUsedPkmnCenterQuestLogEvent
    IsPlayerNotInTrainerTowerLobby
    BufferUnionRoomPlayerName
    DisableMsgBoxWalkaway
    SetWalkingIntoSignVars
    DoPicboxCancel
    ListMenu
    ReturnToListMenu
    WonderNews_GetRewardInfo
    DisplayBerryPowderVendorMenu
    RemoveBerryPowderVendorMenu
    PrintPlayerBerryPowderAmount
    Script_HasEnoughBerryPowder
    Script_TakeBerryPowder
    GetPartyMonSpecies
    BufferMonNickname
    GetLeadMonFriendship
    PlayerPartyContainsSpeciesWithPlayerID
    DaisyMassageServices
    ChoosePartyMon
    ChooseMonForMoveTutor
    UpdateTrainerCardPhotoIcons
    StickerManGetBragFlags
    SampleResortGorgeousMonAndReward
    ChooseMonForMoveRelearner
    TeachMoveRelearnerMove
    CapeBrinkGetMoveToTeachLeadPokemon
    HasLearnedAllMovesFromCapeBrinkTutor
    GetBattleOutcome
    GetInGameTradeSpeciesInfo
    CreateInGameTradePokemon
    DoInGameTradeScene
    GetTradeSpecies
    DrawSeagallopDestinationMenu
    GetSelectedSeagallopDestination
    GetSeagallopNumber
    IsPlayerLeftOfVermilionSailor
    DoSeagallopFerryScene
    UpdatePickStateFromSpecialVar8005
    SpawnCameraObject
    RemoveCameraObject
    LoopWingFlapSound
    AnimatePcTurnOn
    AnimatePcTurnOff
    BedroomPC
    PlayerPC
    AnimateTeleporterHousing
    AnimateTeleporterCable
    ChangePokemonNickname
    ChangeBoxPokemonNickname
    DrawWholeMapView
    Script_IsFanClubMemberFanOfPlayer
    Script_TryLoseFansFromPlayTime
    Script_UpdateTrainerFanClubGameClear
    Script_TryGainNewFanFromCounter
    GetStarterSpecies
    EnterHallOfFame
    DoCredits
    Script_BufferFanClubTrainerName
    Script_GetNumFansOfPlayerInTrainerFanClub
    GetPokedexCount
    CountPartyNonEggMons
    DoesPlayerPartyContainSpecies
    PlayerPartyContainsSpeciesWithPlayerID
    CalculatePlayerPartyCount
    ShouldShowBoxWasFullMessage
    GetPCBoxToSendMon
    StartLegendaryBattle
    StartMarowakBattle
    LoopWingFlapSound
    IsNationalPokedexEnabled
    CloseLink
    HelpSystem_Enable
    HelpSystem_Disable
    CallTrainerTowerFunc
    ReadTrainerTowerAndValidate
    ShowBattleRecords
    CheckAddCoins
    SetHiddenItemFlag
    SetSeenMon
    ShakeScreen
    SetVermilionTrashCans
    GetRandomSlotMachineId
    GetElevatorFloor
    DrawElevatorCurrentFloorWindow
    CloseElevatorCurrentFloorWindow
    InitElevatorFloorSelectMenuPos
    OpenMuseumFossilPic
    CloseMuseumFossilPic
    AnimateElevator
    BrailleCursorToggle
    StartOldManTutorialBattle
    DoPokemonLeagueLightingEffect
    ForcePlayerOntoBike
    ForcePlayerToStartSurfing
    SeafoamIslandsB4F_CurrentDumpsPlayerOnLand
    CountPartyNonEggMons
    CountPartyAliveNonEggMons_IgnoreVar0x8004Slot
    ChooseSendDaycareMon
    GetSelectedMonNicknameAndSpecies
    IsThereMonInRoute5Daycare
    PutMonInRoute5Daycare
    GetNumLevelsGainedForRoute5DaycareMon
    GetCostToWithdrawRoute5DaycareMon
    IsEnoughForCostInVar0x8005
    SubtractMoneyFromVar0x8005
    TakePokemonFromRoute5Daycare
    GetDaycareMonNicknames
    GetDaycareState
    GiveEggFromDaycare
    EggHatch
    ScriptHatchMon
    RejectEggFromDayCare
    SetDaycareCompatibilityString
    ShowFieldMessageStringVar4
    GetNumLevelsGainedFromDaycare
    GetDaycareCost
    StoreSelectedPokemonInDaycare
    TakePokemonFromDaycare
    ShowDaycareLevelMenu
    RockSmashWildEncounter
    CompareMagikarpSize
    CompareHeracrossSize
    GetMagikarpSizeRecordInfo
    GetHeracrossSizeRecordInfo
    IsMonOTIDNotPlayers
    IsMonOTNameNotPlayers
    NameRaterWasNicknameChanged
    GetNumMovesSelectedMonHas
    IsSelectedMonEgg
    SelectMoveDeleterMove
    BufferMoveDeleterNicknameAndMove
    MoveDeleterForgetMove
    EnterColosseumPlayerSpot
    GetPlayerFacingDirection
    EnterSafariMode
    SetIcefallCaveCrackedIceMetatiles
    IsThereRoomInAnyBoxForMorePokemon
    ExitSafariMode
    BufferBigGuyOrBigGirlString
    QuestLog_StartRecordingInputsAfterDeferredEvent
    Field_AskSaveTheGame
    IsWirelessAdapterConnected
    IsBadEggInParty
    DoesPartyHaveEnigmaBerry
    HasEnoughMonsForDoubleBattle
    TryTradeLinkup
    TryBattleLinkup
    IsPokemonJumpSpeciesInParty
    IsDodrioInParty
    ChooseMonForWirelessMinigame
    TryBecomeLinkLeader
    TryJoinLinkGroup
    SetCableClubWarp
    DoCableClubWarp
    LoadPlayerBag
    HasAtLeastOneBerry
    ChooseHalfPartyForBattle
    EnterTradeSeat
    Script_ResetUnionRoomTrade
    InitUnionRoom
    RunUnionRoom
    CleanupLinkRoomState
    ExitLinkRoom
    ReturnFromLinkRoom
    """.split()
)

# Macro invocations that are *not* commands: `msgbox` shorthands the maps
# define for themselves are expanded by `macros()` below.
#
# An invocation that carries **no comma at all** is split on whitespace
# instead, which is how the assembler reads it. The decomp leans on that:
# `call_if_not_defeated TRAINER_TEAM_ROCKET_GRUNT_12
# RocketHideout_B1F_EventScript_SetBarrier` (data/maps/RocketHideout_B1F/
# scripts.inc:7) has no comma and is still two arguments — the ROM itself says
# so (`60 6a 01` = `checktrainerflag 0x016a` then `07 00 33 12 16 08` =
# `call_if FALSE, 0x08161233`, that pointer being the barrier's own first
# `setmetatile`). Reading it as one argument is what kept B1F's barrier out of
# the port (M1038). `data/scripts/pkmn_center_nurse.inc:8` (`case 1
# EventScript_PkmnCenterNurse_Goodbye`) is the other such line the corpus has.
MACRO_ARG_SPLIT = re.compile(r",\s*")
MACRO_ARG_BLANKS = re.compile(r"\s+")


def split_args(rest: str):
    """`A, B, C` -> ['A', 'B', 'C'], and a comma-less `A B` -> ['A', 'B']
    (tokens only; the corpus puts no quoted string in an argument position, so
    nothing here has to keep a space or a comma inside one token)."""
    rest = rest.strip()
    if not rest:
        return []
    if "," not in rest:
        return [a for a in MACRO_ARG_BLANKS.split(rest) if a]
    return [a.strip() for a in MACRO_ARG_SPLIT.split(rest) if a.strip()]


# Macros the *global* header defines, which the map files call but do not
# spell out (`asm/macros/event.inc`). They are expanded here so the runtime only
# ever sees real commands:
#
#   * `switch VAR`     -> `copyvar VAR_0x8000, VAR`   (:1765-1767)
#   * `case COND, DEST`-> `compare VAR_0x8000, COND` + the `goto_if_eq DEST`
#     the macro emits (:1769-1772); the port's `goto_if_eq` takes the three
#     tokens the map files use, so the compare is folded in.
GLOBAL_MACROS = {
    "seteventmon": lambda a: [
        ["setvar", ["VAR_0x8004", a[0]]],
        ["setvar", ["VAR_0x8005", a[1]]],
        ["setvar", ["VAR_0x8006", a[2] if len(a) > 2 else "ITEM_NONE"]],
        ["special", ["CreateEnemyEventMon"]],
    ],
    "switch": lambda a: [["copyvar", ["VAR_0x8000", a[0]]]],
    "case": lambda a: case_macro(a),
}

# `asm/macros/trainer_tower.inc` — the whole tower is one `special`: each macro
# puts a `TRAINER_TOWER_FUNC_*` id in VAR_0x8004 and calls
# `CallTrainerTowerFunc`, which dispatches on it (src/trainer_tower.c:328-349,
# the `sTrainerTowerFunctions` table). Expanding them here (M579) is what makes
# the tower's object scripts real commands instead of one opaque macro.
TT_FUNCS = {
    "ttower_initfloor": 0,
    "ttower_getspeech": 1,
    "ttower_dobattle": 2,
    "ttower_getchallengetype": 3,
    "ttower_clearedfloor": 4,
    "ttower_isfloorcleared": 5,
    "ttower_startchallenge": 6,
    "ttower_getownerstate": 7,
    "ttower_giveprize": 8,
    "ttower_checkfinaltime": 9,
    "ttower_resumetimer": 10,
    "ttower_setlost": 11,
    "ttower_getchallengestatus": 12,
    "ttower_gettime": 13,
    "ttower_showresults": 14,
    "ttower_closeresults": 15,
    "ttower_checkdoubles": 16,
    "ttower_getnumfloors": 17,
    "ttower_shouldexit": 18,
    "ttower_encountermusic": 19,
    "ttower_getbeatchallenge": 20,
}


def ttower_macro(name, args):
    """One `ttower_*` invocation as its `setvar`s plus the dispatching
    `special`, read off `asm/macros/trainer_tower.inc`. The macros whose body
    carries extra arguments (`getspeech`'s speech/trainer, `dobattle`'s unused
    VAR_0x8005) spell them out; the rest is the two-statement shape."""
    func = TT_FUNCS.get(name)
    if func is None:
        return None
    call = ["special", ["CallTrainerTowerFunc"]]
    head = ["setvar", ["VAR_0x8004", str(func)]]
    if name == "ttower_getspeech":
        out = [head, ["setvar", ["VAR_0x8005", args[0]]]] if args else [head]
        # `.if \trainer >= VARS_START … copyvar … .elseif \trainer != 0xFF
        # setvar` (:10-15): a var name rides through, a literal is written —
        # and the default 0xFF means "leave VAR_0x8006 alone".
        if len(args) > 1 and args[1] != "0xFF":
            out.append(
                ["copyvar" if args[1].startswith("VAR_") else "setvar",
                 ["VAR_0x8006", args[1]]]
            )
        out.append(call)
        return out
    if name == "ttower_dobattle":
        return [head, ["setvar", ["VAR_0x8005", "0"]], call]
    if name == "ttower_getchallengetype":
        return [head, ["setvar", ["VAR_0x8005", "FALSE"]], call]
    return [head, call]


def fame_constants(decomp: Path):
    """`FAMECHECKER_BROCK` -> 2 (`include/constants/fame_checker.h`)."""
    out = {}
    path = decomp / "include" / "constants" / "fame_checker.h"
    if not path.exists():
        return out
    for line in source_text(path).split("\n"):
        m = re.match(r"\s*#define\s+((?:FAMECHECKER|FCPICKSTATE)_\w+)\s+(\d+)\s*$", line)
        if m:
            out[m.group(1)] = m.group(2)
    return out


def case_macro(args):
    """`case COND, DEST` (the reference's `compare` + `goto_if_eq` pair, folded
    into the port's three-token form). A malformed line (fewer than two
    arguments even after the whitespace split) is left alone, so the script
    stays out of the runnable set instead of jumping somewhere wrong."""
    parts = split_arity(args, 2)
    if len(parts) < 2:
        return []
    return [["goto_if_eq", ["VAR_0x8000", parts[0], parts[1]]]]


def split_arity(args, want: int):
    """Fold a multi-word argument back into one token, or split it, until the
    list has `want` entries. `split_args` already reads a comma-less
    invocation the way the assembler does (whitespace), so this is the safety
    net for a macro that arrives with too few or too many tokens."""
    out = []
    for a in args:
        parts = a.split(None, 1)
        out.extend(parts if len(parts) == 2 else [a])
    if len(out) > want:
        out = out[: want - 1] + [" ".join(out[want - 1 :])]
    return out


def famechecker(args, consts):
    """`famechecker PERSON, INDEX[, FUNCTION]` (:1824-1829) as its three
    statements: the macro's two `setvar`s into VAR_0x8004/VAR_0x8005 and the
    `special` they feed (the function defaults to the flavor-text one). The
    constants the person and the pick state are written with (`FAMECHECKER_*`)
    are resolved here — the runtime's vars are numbers."""
    if len(args) < 2 or args[0] not in consts:
        return None
    return [
        ["setvar", ["VAR_0x8004", consts[args[0]]]],
        ["setvar", ["VAR_0x8005", consts.get(args[1], args[1])]],
        ["special", [args[2] if len(args) > 2 else "SetFlavorTextFlagFromSpecialVars"]],
    ]


def expand_global(name, args, consts={}):
    """A global macro's statements, or None when it is not one."""
    if name == "famechecker":
        return famechecker(args, consts)
    if name in TT_FUNCS:
        return ttower_macro(name, args)
    if name == "set_gym_trainers":
        # `set_gym_trainers N` = `setvar VAR_0x8008, N` +
        # `call EventScript_SetGymTrainers` (:1831-1834), whose `switch` marks
        # the gym's own trainers as fought — the leader's defeat block calls it
        # so the gym's trainer flags land with the badge (M588).
        return [
            ["setvar", ["VAR_0x8008", args[0]]],
            ["call", ["EventScript_SetGymTrainers"]],
        ]
    if name == "braillemessage_wait":
        # `setvar VAR_0x8006, 0` + the braille box + the width into
        # VAR_0x8004 + the cursor-wait helper (asm/macros/event.inc:1845-1848).
        return [
            ["setvar", ["VAR_0x8006", "0"]],
            ["braillemessage", [args[0]]],
            ["getbraillestringwidth", [args[0]]],
            ["call", ["EventScript_BrailleCursorWaitButton"]],
        ]
    f = GLOBAL_MACROS.get(name)
    return f(args) if f else None


# `include/constants/coins.h:4` — the coin scripts branch on
# `(MAX_COINS + 1) - 10` style expressions, which the assembler folds.
ARITHMETIC_CONSTS = {"MAX_COINS": 9999, "PARTY_SIZE": 6, "NUM_TRAINER_FAN_CLUB_MEMBERS": 8}


def fold(token: str, equ: dict) -> str:
    """Constant-fold an argument the way the assembler does: `.equ`/.set names
    first, then the `MAX_COINS + 1` arithmetic some scripts spell out."""
    token = equ.get(token, token)
    if not any(op in token for op in "+-*/") or not token:
        return token
    expr = token
    for name, value in {**ARITHMETIC_CONSTS, **equ}.items():
        expr = re.sub(r"\b%s\b" % re.escape(name), str(value), expr)
    if not re.fullmatch(r"[0-9\s()+\-*/]+", expr):
        return token
    try:
        return str(int(eval(expr, {"__builtins__": {}}, {})))  # noqa: S307
    except Exception:
        return token


def load_metatile_labels(decomp: Path) -> dict:
    """`METATILE_*` (`include/constants/metatile_labels.h`) — `setmetatile`
    takes these numbers (M577)."""
    out = {}
    path = decomp / "include" / "constants" / "metatile_labels.h"
    if not path.exists():
        return out
    for line in source_text(path).split("\n"):
        m = re.match(r"#define\s+(METATILE_\w+)\s+(0x[0-9A-Fa-f]+|\d+)", line)
        if m:
            out[m.group(1)] = str(int(m.group(2), 0))
    return out


METATILE_LABELS: dict = {}


def firered_rev0_asm_source(source: str) -> str:
    """Resolve conditional assembly for BPRE rev0 before parsing opcodes.

    Both version branches contain valid commands, so checking command support
    cannot detect accidental concatenation (or two givemon calls).
    """
    output, stack, active = [], [], True
    symbols = {"FIRERED": True, "LEAFGREEN": False, "BUGFIX": False}
    for number, line in enumerate(source.splitlines(), 1):
        directive = re.fullmatch(r"\s*\.(ifdef|ifndef|if|elseif|else|endif)\b(.*)", line.split("@", 1)[0])
        if directive is None:
            if active:
                output.append(line)
            continue
        kind, argument = directive.group(1), directive.group(2).strip()
        if kind in ("ifdef", "ifndef") and argument in symbols:
            take = symbols[argument] if kind == "ifdef" else not symbols[argument]
            stack.append((active, take, False))
            active = active and take
        elif kind == "else" and not argument and stack and not stack[-1][2]:
            parent, taken, _ = stack[-1]
            active = parent and not taken
            stack[-1] = (parent, True, True)
        elif kind == "endif" and not argument and stack:
            active = stack.pop()[0]
        else:
            raise ValueError(f"Unsupported or malformed event condition at line {number}: {line}")
    if stack:
        raise ValueError("Unclosed event version/revision condition")
    return "\n".join(output)


def macros(path: Path):
    out = {}
    lines = firered_rev0_asm_source(source_text(path)).split("\n")
    for i, line in enumerate(lines):
        m = re.match(r"\s*\.macro\s+(\w+)", line)
        if not m:
            continue
        body = []
        for l in lines[i + 1:]:
            if re.match(r"\s*\.endm", l):
                break
            s = l.strip()
            if s and not s.startswith("@"):
                body.append(s)
        out[m.group(1)] = body
    return out


# `Label::` and the older `Label:` spelling both start a label (the `data/scripts`
# files use the single colon, the maps the double one).
LABEL = re.compile(r"^([A-Za-z_][A-Za-z0-9_]*):{1,2}\s*(?:@.*)?$")

# A block that ends with one of these never runs into the next label.
TERMINATORS = frozenset(("end", "return", "goto", "gotopostbattlescript", "step_end"))


def statements(path: Path, consts: dict = {}):
    """`Label::` / `Label:` -> [[cmd, [args]], …], map-local macros inlined.

    Two things the plain line-by-line reading gets wrong, and both of them turn
    into a half-executed scene (see the caller's `runnable` flag):

      * a label does not end a script — the assembler puts the next byte right
        after the last one, so a block that runs off its end keeps going at the
        next label. The tail is copied in here, terminator-checked;
      * the map files' own `.macro` bodies are movement data, not statements of
        whatever label happens to precede them.
    """
    blocks: dict[str, list] = {}
    order: list[str] = []
    code: set = set()
    data: set = set()
    local = macros(path)
    lines = firered_rev0_asm_source(source_text(path)).split("\n")
    # `.equ NAME, VALUE` is the assembler's own constant table, per file: the
    # map scripts use it for things like `PLAYER_STARTER_SPECIES  VAR_TEMP_2`
    # (PalletTown_ProfessorOaksLab/scripts.inc:2), and the token has to resolve
    # to what the assembler would emit (M577).
    equ: dict[str, str] = dict(METATILE_LABELS)
    for line in lines:
        m = re.match(r"\s*\.(?:equ|set)\s+(\w+)\s*,\s*(\S+)", line)
        if m:
            equ[m.group(1)] = m.group(2)
    for _ in range(4):  # an .equ may name another one
        changed = False
        for k, v in list(equ.items()):
            if v in equ and equ[v] != v:
                equ[k] = equ[v]
                changed = True
        if not changed:
            break

    def resolve(args):
        return [fold(a, equ) for a in args]
    cur = None
    in_macro = False
    for line in lines:
        s = line.strip()
        if not s or s.startswith("@"):
            continue
        if re.match(r"\.macro\b", s):
            in_macro = True
            continue
        if s.startswith("."):
            if re.match(r"\.endm\b", s):
                in_macro = False
            elif cur is not None and not in_macro:
                data.add(cur)
            continue
        if in_macro:
            continue
        m = LABEL.match(s) if line[:1].strip() else None
        if m:
            cur = m.group(1)
            if cur not in blocks:
                order.append(cur)
            blocks[cur] = []
            continue
        if cur is None:
            continue
        # Inline comments ride the same line as the statement
        # (`call Foo  @ Player only has starter`): drop them before splitting.
        if " @" in s:
            s = s.split(" @", 1)[0].rstrip()
            if not s:
                continue
        code.add(cur)
        if s in local:
            for sub in local[s]:
                parts = sub.split(None, 1)
                sub_args = resolve(split_args(parts[1] if len(parts) > 1 else ""))
                expanded = expand_global(parts[0], sub_args, consts)
                if expanded:
                    blocks[cur].extend(expanded)
                else:
                    blocks[cur].append([parts[0], sub_args])
            continue
        parts = s.split(None, 1)
        if not parts:
            continue
        args = resolve(split_args(parts[1] if len(parts) > 1 else ""))
        expanded = expand_global(parts[0], args, consts)
        if expanded:
            blocks[cur].extend(expanded)
            continue
        blocks[cur].append([parts[0], args])

    fall_into: dict[str, str] = {}
    for i, label in enumerate(order[:-1]):
        body = blocks[label]
        if body and body[-1][0] in TERMINATORS:
            continue
        if label not in code and label in data:
            continue  # a text/movement table, not a script that runs on
        fall_into[label] = order[i + 1]

    out: dict[str, list] = {}
    for label in order:
        if label in out:
            continue
        chain = []
        seen: set = set()
        walk: "str | None" = label
        while walk is not None and walk not in out and walk not in seen:
            seen.add(walk)
            chain.append(walk)
            walk = fall_into.get(walk)
        tail = out[walk] if walk in out else []
        for link in reversed(chain):
            tail = list(blocks[link]) + tail
            out[link] = tail
    return {label: out[label] for label in order}


def control_targets(cmd: str, args):
    """The labels a statement can jump to."""
    if cmd in ("call", "goto"):
        return args[:1]
    if cmd.startswith(("goto_if_", "call_if_")):
        # The destination is the last argument — and the assembler splits
        # macro arguments on whitespace as well as commas, so a line that
        # writes `call_if_not_defeated TRAINER_X Dest` without the comma
        # (RocketHideout_B1F/scripts.inc:7) still ends with the label.
        return args[-1].split()[-1:]
    # `map_script_2 VAR, VALUE, DEST` (asm/macros/map.inc:18-22) is a *table
    # row*: the runtime runs DEST when the two values match, so the target's
    # statements have to be in the same compiled table (M586).
    if cmd == "map_script_2":
        return args[2:]
    # The `trainerbattle_*` macros' event script (asm/macros/event.inc:739-758):
    # a *won* battle resumes there (`gotobeatenscript`,
    # data/scripts/trainer_battle.inc:117-127), so its block has to be in the
    # closure too — that is where the gym leaders set their badge flag (M588).
    if cmd in ("trainerbattle_single", "trainerbattle_double",
               "trainerbattle_no_intro"):
        idx = 4 if cmd == "trainerbattle_double" else 3
        if len(args) > idx and args[idx] not in ("FALSE", "TRUE", ""):
            return args[idx : idx + 1]
    # The item macros are `setorcopyvar VAR_0x8000/1` + `callstd STD_…`
    # (asm/macros/event.inc:1787-1799), and the STD table
    # (data/event_scripts.s:77-88) names the label they call: `giveitem` runs
    # `Std_ObtainItem`, `finditem` `Std_FindItem`. Their own closures — the
    # fanfare, the "Obtained the X!" / "put it in the … pocket" rows, the
    # no-room rows — have to be in the caller's table for the runtime to run
    # them (M745).
    # Both received-item macros call STD_RECEIVED_ITEM after loading their
    # message pointer and arguments; giveitem_msg additionally adds the item.
    if cmd in ("giveitem_msg", "msgreceiveditem"):
        return ["Std_ReceivedItem"]
    if cmd == "putitemaway":
        return ["Std_PutItemAway"]
    if cmd == "giveitem":
        return ["Std_ObtainItem"]
    if cmd == "finditem":
        return ["Std_FindItem"]
    return []


# The specials whose own C function stores its answer in `gSpecialVar_Result`
# (`IsSelectedMonEgg`, `IsMonOTIDNotPlayers`, `GetNumMovesSelectedMonHas`, …):
# a *plain* `special X` has to write VAR_RESULT for those, while the ones that
# only fill strings or other vars (`BufferMonNickname`, `GetDaycareCost`) must
# not touch it (`ScrCmd_special` itself stores nothing — src/scrcmd.c:1350-1360).
def special_result_writers(decomp: Path):
    names = []
    for path in sorted((decomp / "src").glob("*.c")):
        text = source_text(path)
        current = None
        for line in text.split("\n"):
            m = re.match(r"^[A-Za-z_][\w \*]*\b(\w+)\s*\(", line)
            if m and "{" not in line and not line.startswith(" "):
                current = m.group(1)
            if current and "gSpecialVar_Result" in line and "=" in line:
                names.append(current)
    return sorted(set(names))


def disconnected_cable_program(scripts):
    """Reachability with no RFU adapter or cable partner. For admission only:
    the runtime still executes the unchanged original statements."""
    program = dict(scripts)
    if scripts["EventScript_RestorePrevTextColor"] != [
        ["copyvar", ["VAR_TEXT_COLOR", "VAR_PREV_TEXT_COLOR"]], ["return", []]
    ]:
        raise ValueError("changed text-color callback before cable result dispatch")
    for label in ("CableClub_EventScript_DirectCornerAttendant", "CableClub_EventScript_UnionRoomAttendant"):
        body = scripts[label]
        check = body.index(["specialvar", ["VAR_RESULT", "IsWirelessAdapterConnected"]])
        op, args = body[check + 1]
        if op != "goto_if_eq" or args[:2] != ["VAR_RESULT", "FALSE"]:
            raise ValueError(f"changed adapter check in {label}")
        program[label] = body[:check + 1] + [["goto", [args[2]]]]
    for label, special in (("CableClub_EventScript_TradeCenter", "TryTradeLinkup"),
                           ("CableClub_EventScript_TryEnterColosseum", "TryBattleLinkup")):
        body = scripts[label]
        wait = body.index(["special", [special]]) + 1
        if body[wait:wait + 2] != [["waitstate", []], ["call", ["EventScript_RestorePrevTextColor"]]]:
            raise ValueError(f"changed link wait in {label}")
        # A lone player can wait indefinitely or cancel with B. The latter
        # returns LINKUP_FAILED before the ROM's dispatch of link outcomes.
        for op, args in body[wait + 2:]:
            if op != "goto_if_eq" or args[0] != "VAR_RESULT":
                raise ValueError(f"changed link result dispatch in {label}")
            if args[1] == "LINKUP_FAILED":
                program[label] = body[:wait + 2] + [["goto", [args[2]]]]
                break
        else:
            raise ValueError(f"missing cable cancellation in {label}")
    return program


def source_text(path):
    # Keep the packaged event IDs stable across upstream's Quiz1 typo fix.
    # Existing native map assets reference Quz1; symbol spelling has no effect
    # on the retail script bytes. Normalize definitions and references together.
    return path.read_text(encoding="utf-8", errors="replace").replace(
        "CinnabarIsland_Gym_EventScript_Quiz1", "CinnabarIsland_Gym_EventScript_Quz1")


def main():
    parser = argparse.ArgumentParser(description="Extract FireRed map and shared event scripts")
    parser.add_argument("decomp", nargs="?", type=Path, default=Path(DEFAULT_DECOMP))
    parser.add_argument("--check", action="store_true", help="Verify generated assets without writing")
    args = parser.parse_args()
    decomp = args.decomp
    if not (decomp / "data/maps").is_dir() or not (decomp / "src/field_control_avatar.c").is_file():
        parser.error(f"not a pokefirered source tree: {decomp}")

    # Every script label of every map and shared file, last one wins (the
    # decomp has no duplicates across these files).
    consts = fame_constants(decomp)
    global METATILE_LABELS
    METATILE_LABELS = load_metatile_labels(decomp)
    scripts: dict[str, list] = {}
    for path in sorted((decomp / "data" / "maps").glob("*/scripts.inc")):
        scripts.update(statements(path, consts))
    for path in sorted((decomp / "data" / "scripts").glob("*.inc")):
        scripts.update(statements(path, consts))
    # `data/event_scripts.s` holds the shared fragments the maps `call`
    # (`EventScript_ReleaseEnd`, the message-box helpers, …).
    shared = decomp / "data" / "event_scripts.s"
    if shared.exists():
        scripts.update(statements(shared, consts))

    # Object event scripts (the decomp's own map.json). The per-map lists ride
    # along (M741): a *shared* label (`Common_EventScript_*`, `EventScript_*`)
    # is only in scope for an audit that knows which map points at it, which no
    # label-prefix rule can see.
    objects = []
    references: dict[str, list[str]] = {}
    for path in sorted((decomp / "data" / "maps").glob("*/map.json")):
        data = json.loads(source_text(path))
        map_name = path.parent.name
        labels: list[str] = []
        for o in data.get("object_events", []):
            label = o.get("script") or ""
            if label and label not in ("0", "0x0"):
                objects.append(label)
                labels.append(label)
        for row in data.get("coord_events", []) + data.get("bg_events", []):
            label = row.get("script") or ""
            if label and label not in ("0", "0x0"):
                labels.append(label)
        for tag in data.get("map_scripts") or []:
            label = tag.get("script") or ""
            if label and label not in ("0", "0x0"):
                labels.append(label)
        if labels:
            references[map_name] = sorted(set(labels))

    # M566: a control target that is **not** in the table would be silently
    # dropped by the runtime, i.e. a half-executed scene. Count those scripts
    # out here, at extraction time.
    missing_targets: dict[str, set] = {}

    def closed(label: str, seen: set, missing: set, program):
        """The labels reachable from `label` through the control flow; any
        target the table does not carry lands in `missing`."""
        if label in seen:
            return seen
        seen.add(label)
        for cmd, cargs in program.get(label, []):
            for target in control_targets(cmd, cargs):
                if target in program:
                    closed(target, seen, missing, program)
                elif target:
                    missing.add(target)
        return seen

    def compile_labels(labels, program=scripts) -> tuple[dict, int]:
        """The `runnable` closure of every label: the port may only take a
        script over when every command — and every `special` — in it is one it
        implements."""
        kept: dict = {}
        runnable = 0
        for label in sorted(set(labels)):
            if label not in scripts:
                continue
            missing: set = set()
            reach = closed(label, set(), missing, program)
            if missing:
                missing_targets[label] = missing
            # Why a script stays out of the runnable set: the first blocking
            # gap, so the port can report what it owes instead of a bare
            # `false` (the audit prints these).
            gap = f"missing target {sorted(missing)[0]}" if missing else None
            ok = not missing
            # `reach` is a set: walk it sorted so the recorded `gap` (the
            # first blocking command) is the same on every run.
            for r in sorted(reach):
                for index, (cmd, cargs) in enumerate(program[r]):
                    if cmd == "map_script_2":
                        continue  # a table row: data the runtime reads (M586)
                    if cmd not in SUPPORTED:
                        ok = False
                        gap = gap or f"command {cmd}"
                        break
                    if cmd == "setstepcallback" and (len(cargs) != 1 or cargs[0] not in ("STEP_CB_ICE", "STEP_CB_DUMMY", "4", "0")):
                        ok = False
                        gap = gap or "unsupported step callback"
                        break
                    if cmd == "warphole" and (len(cargs) != 1 or cargs[0] == "MAP_UNDEFINED"):
                        ok = False
                        gap = gap or "unsupported fixed hole warp"
                        break
                    # FRLG uses an explicit destination for Icefall Cave.
                    # The unused shared hole script needs fixed-hole/last-warp
                    # state; do not advertise that operand as runnable yet.
                    if cmd == "warphole" and cargs == ["MAP_UNDEFINED"]:
                        ok = False
                        gap = gap or "warphole MAP_UNDEFINED"
                        break
                    # ShowBattleRecords also serves the link-records screen.
                    # Only the tower sign's closure, with its native explicit
                    # setvar VAR_0x8004,1, is implemented at this stage.
                    tower_records = (label == "TrainerTower_Lobby_EventScript_ShowRecords"
                                     and r == label
                                     and cmd == "special" and cargs == ["ShowBattleRecords"]
                                     and scripts[r][:4] == [
                                         ["lockall", []], ["fadescreen", ["FADE_TO_BLACK"]],
                                         ["setvar", ["VAR_0x8004", "1"]],
                                         ["special", ["ShowBattleRecords"]]])
                    visiting_trainer = (
                        cmd == "special" and (
                            r == "SevenIsland_House_Room1_EventScript_ChooseParty"
                            and cargs == ["ChooseHalfPartyForBattle"]
                            or label == "SevenIsland_House_Room2_OnFrame"
                            and cargs == ["StartSpecialBattle"]
                            and scripts[r][index-2:index] == [
                                ["setvar", ["VAR_0x8004", "2"]],
                                ["setvar", ["VAR_0x8005", "0"]]]
                        )
                    )
                    if cmd in ("special", "specialvar") and (not cargs or cargs[-1] not in SPECIALS) and not (tower_records or visiting_trainer):
                        ok = False
                        gap = gap or f"special {cargs[-1] if cargs else '?'}"
                        break
                if not ok:
                    break
            stmts = {r: scripts[r] for r in reach}
            kept[label] = {"runnable": ok, "gap": None if ok else gap, "stmts": stmts}
            if ok:
                runnable += 1
        return kept, runnable

    # M586: every map's own `<Map>_MapScripts::` block
    # (`map_script TAG, LABEL` rows, `.byte 0` terminator; table tags instead
    # point at a label whose body is `map_script_2 VAR, VALUE, DEST` rows —
    # asm/macros/map.inc:10-22). The labels are compiled with the same rules
    # as the object/trigger scripts and share their runtime table.
    map_tags: dict[str, dict[str, str]] = {}
    tag_names = {
        "MAP_SCRIPT_ON_LOAD": "on_load",
        "MAP_SCRIPT_ON_FRAME_TABLE": "on_frame",
        "MAP_SCRIPT_ON_TRANSITION": "on_transition",
        "MAP_SCRIPT_ON_WARP_INTO_MAP_TABLE": "on_warp_into_map",
        "MAP_SCRIPT_ON_RESUME": "on_resume",
        "MAP_SCRIPT_ON_DIVE_WARP": "on_dive_warp",
        "MAP_SCRIPT_ON_RETURN_TO_FIELD": "on_return_to_field",
    }
    for path in sorted((decomp / "data" / "maps").glob("*/scripts.inc")):
        text = source_text(path)
        m = re.search(r"^(\w+)_MapScripts::(.*?)^\s*\.byte 0", text, re.S | re.M)
        if not m:
            continue
        entries: dict[str, str] = {}
        for line in m.group(2).split("\n"):
            mt = re.match(r"\s*map_script\s+(MAP_SCRIPT_\w+),\s*(\w+)", line)
            if mt:
                entries[tag_names.get(mt.group(1), mt.group(1))] = mt.group(2)
        if entries:
            map_tags[path.parent.name] = entries
    map_script_labels = sorted({label for tags in map_tags.values() for label in tags.values()})
    map_table, map_runnable = compile_labels(map_script_labels)

    kept, runnable = compile_labels(objects)
    counters = ("Common_EventScript_DirectCornerAttendant", "Common_EventScript_UnionRoomAttendant")
    disconnected, _ = compile_labels(counters, disconnected_cable_program(scripts))

    # M706/M708: the scripts the *engine* starts — C code calls
    # `ScriptContext_SetupScript` with them, so no map data references them and
    # the closure above (which walks out of the map's own object events) never
    # reaches them. The whiteout wake-up scene is the first pair the port runs:
    # the nurse's, and MOM's when the player wakes up at home
    # (src/field_screen_effect.c:441/:448).
    engine_table, engine_runnable = compile_labels(
        [
            "EventScript_AfterWhiteOutHeal",
            "SafariZone_EventScript_RetirePrompt",
            "EventScript_AfterWhiteOutMomHeal",
            # M710: the field-poison chain (`field_control_avatar.c:667` runs it
            # when a step's poison faints someone).
            "EventScript_FieldPoison",
            # ShouldEggHatch hands the ready party slot to this field script.
            "EventScript_EggHatch",
            # UpdateRepelCounter owns the step when the last repel step expires.
            "EventScript_RepelWoreOff",
            # UseRegisteredKeyItemOnField's empty/stale SELECT registration.
            "EventScript_BagItemCanBeRegistered",
            # FieldControlAvatar's metatile signs and cancellation context.
            "EventScript_PokecenterSign",
            "EventScript_PokemartSign",
            "EventScript_Indigo_UltimateGoal",
            "EventScript_Indigo_HighestAuthority",
            "EventScript_TestSignpostMsg",
            "EventScript_CancelMessageBox",
            "EventScript_HiddenItemScript",
            "EventScript_ItemfinderDigUpUnderfootItem",
            # Field PC entry owns the first-Sevii-visit disabled branch,
            # including Quest Log suppression and lockall before its message.
            "EventScript_PC",
            # M809: the field moves the *party menu* starts. `CursorCB_FieldMove`
            # (src/party_menu.c:3905-3990) ends in `gPostMenuFieldCallback` →
            # `ScriptContext_SetupScript(EventScript_FldEff…)`
            # (src/fldeff_cut.c:180, fldeff_rocksmash.c:120,
            # fldeff_strength.c:31, fldeff_flash.c:189) — the map data never
            # names them, so the closure above cannot see them either.
            "EventScript_FldEffCut",
            "EventScript_FldEffRockSmash",
            "EventScript_FldEffStrength",
            "EventScript_FldEffFlash",
            "EventScript_FailSweetScent",
            # Water interaction scripts started by field_control_avatar.c.
            "EventScript_UseSurf",
            "EventScript_CurrentTooFast",
            "EventScript_Waterfall",
            "EventScript_CantUseWaterfall",
            # M1054: what the Safari Zone's step counter starts. `SafariZone
            # TakeStep` calls `ScriptContext_SetupScript` with it on the step
            # that empties the 600 (src/safari_zone.c:42-53), so no map data
            # names it either.
            "SafariZone_EventScript_TimesUp",
            "SafariZone_EventScript_OutOfBalls",
            "SafariZone_EventScript_OutOfBallsMidBattle",
            # Metatile/C/RAM entry points absent from map object references.
            "EventScript_Questionnaire",
            "CableClub_OnTransition",
            "CableClub_EventScript_MysteryGiftMan",
            "TradeCenter_ConfirmLeaveRoom",
            "CableClub_EventScript_DoLinkRoomExit",
            "CableClub_EventScript_ShowBattleRecords",
            "Std_ObtainItem",
            "Std_ReceivedItem",
        ]
    )

    # M579: the coord-event (trigger) and bg-event (sign) scripts, in their own
    # table. A coord event runs by the label its own map data carries
    # (`GetCoordEventScriptAtPosition`, src/field_control_avatar.c:1044-1062),
    # so the port needs the compiled form to run the Trainer Tower's lobby
    # entry trigger and its floor battle rows. The object-script numbers above
    # stay the headline; this file is the second table.
    triggers = []
    for path in sorted((decomp / "data" / "maps").glob("*/map.json")):
        data = json.loads(source_text(path))
        for c in data.get("coord_events", []) + data.get("bg_events", []):
            label = c.get("script") or ""
            if label and label not in ("0", "0x0"):
                triggers.append(label)
    trigger_table, trigger_runnable = compile_labels(triggers)

    data = {
        "source": "pret/pokefirered data/maps/*/scripts.inc + data/scripts/*.inc",
        "out_of_table_calls": {k: sorted(v) for k, v in sorted(missing_targets.items())},
        "supported": sorted(SUPPORTED),
        "objects": len(set(objects)),
        "compiled": len(kept),
        "disconnected_counters": sorted(label for label, script in disconnected.items() if script["runnable"]),
        "runnable": runnable,
        "engine": {
            "labels": sorted([
                "EventScript_AfterWhiteOutHeal",
                "EventScript_AfterWhiteOutMomHeal",
                "EventScript_FieldPoison",
                "EventScript_EggHatch",
                "EventScript_RepelWoreOff",
                "EventScript_BagItemCanBeRegistered",
                "EventScript_PokecenterSign",
                "EventScript_PokemartSign",
                "EventScript_Indigo_UltimateGoal",
                "EventScript_Indigo_HighestAuthority",
                "EventScript_TestSignpostMsg",
                "EventScript_CancelMessageBox",
                "EventScript_HiddenItemScript",
                "EventScript_ItemfinderDigUpUnderfootItem",
                "EventScript_PC",
                "EventScript_FldEffCut",
                "EventScript_FldEffRockSmash",
                "EventScript_FldEffStrength",
                "EventScript_FldEffFlash",
                "EventScript_FailSweetScent",
                "SafariZone_EventScript_TimesUp",
                "SafariZone_EventScript_OutOfBalls",
                "SafariZone_EventScript_OutOfBallsMidBattle",
                "EventScript_Questionnaire",
                "CableClub_OnTransition",
                "CableClub_EventScript_MysteryGiftMan",
                "TradeCenter_ConfirmLeaveRoom",
                "CableClub_EventScript_DoLinkRoomExit",
                "CableClub_EventScript_ShowBattleRecords",
                "Std_ObtainItem",
                "Std_ReceivedItem",
            ]),
            "compiled": len(engine_table),
            "runnable": engine_runnable,
            "scripts": engine_table,
        },
        "scripts": kept,
    }
    text = json.dumps(data, indent=1, ensure_ascii=False, sort_keys=True)
    trigger_data = {
        "source": "pret/pokefirered data/maps/*/map.json coord_events + bg_events",
        "triggers": len(set(triggers)),
        "compiled": len(trigger_table),
        "runnable": trigger_runnable,
        "scripts": trigger_table,
    }
    trigger_text = json.dumps(trigger_data, indent=1, ensure_ascii=False, sort_keys=True)
    map_data = {
        "source": "pret/pokefirered data/maps/*/scripts.inc <Map>_MapScripts blocks",
        "maps": map_tags,
        "maps_seen": len(map_tags),
        "compiled": len(map_table),
        "runnable": map_runnable,
        "scripts": map_table,
    }
    map_text = json.dumps(map_data, indent=1, ensure_ascii=False, sort_keys=True)
    refs_text = json.dumps(
        {
            "source": "pret/pokefirered data/maps/*/map.json (objects + coord/bg events + map_script rows)",
            "maps": len(references),
            "labels": len({l for v in references.values() for l in v}),
            "references": references,
        },
        indent=1,
        ensure_ascii=False,
        sort_keys=True,
    )

    specials_text = json.dumps(
        {
            "source": "pret/pokefirered src/*.c — functions that assign gSpecialVar_Result",
            "specials": special_result_writers(decomp),
        },
        indent=1,
        ensure_ascii=False,
        sort_keys=True,
    )

    if args.check:
        have = INDEX.read_text(encoding="utf-8") if INDEX.exists() else ""
        if have.strip() != text.strip():
            print("object scripts are stale — re-run without --check")
            return 1
        have_t = TRIGGERS.read_text(encoding="utf-8") if TRIGGERS.exists() else ""
        if have_t.strip() != trigger_text.strip():
            print("trigger scripts are stale — re-run without --check")
            return 1
        have_r = REFERENCES.read_text(encoding="utf-8") if REFERENCES.exists() else ""
        if have_r.strip() != refs_text.strip():
            print("map references are stale — re-run without --check")
            return 1
        have_m = MAP_SCRIPTS.read_text(encoding="utf-8") if MAP_SCRIPTS.exists() else ""
        if have_m.strip() != map_text.strip():
            print("map scripts are stale — re-run without --check")
            return 1
        have_s = SPECIALS_RESULT.read_text(encoding="utf-8") if SPECIALS_RESULT.exists() else ""
        if have_s.strip() != specials_text.strip():
            print("special-result table is stale — re-run without --check")
            return 1
        print("object scripts are up to date")
        return 0
    OUT.mkdir(parents=True, exist_ok=True)
    INDEX.write_text(text + "\n", encoding="utf-8")
    TRIGGERS.write_text(trigger_text + "\n", encoding="utf-8")
    MAP_SCRIPTS.write_text(map_text + "\n", encoding="utf-8")
    REFERENCES.write_text(refs_text + "\n", encoding="utf-8")
    SPECIALS_RESULT.write_text(specials_text + "\n", encoding="utf-8")
    print(
        "wrote %s: %d object scripts, %d runnable (%d compiled labels, "
        "%d scripts declined for out-of-table call/goto targets)"
        % (
            INDEX.name,
            len(kept),
            runnable,
            sum(len(v["stmts"]) for v in kept.values()),
            len(missing_targets),
        )
    )
    print(
        "wrote %s: %d trigger scripts, %d runnable (%d compiled labels)"
        % (TRIGGERS.name, len(set(triggers)), trigger_runnable, len(trigger_table))
    )
    per_tag: dict[str, int] = {}
    for tags in map_tags.values():
        for tag in tags:
            per_tag[tag] = per_tag.get(tag, 0) + 1
    print(
        "wrote %s: %d maps with a script table, %d labels, %d runnable (%s)"
        % (
            MAP_SCRIPTS.name,
            len(map_tags),
            len(map_table),
            map_runnable,
            ", ".join("%s=%d" % (k, v) for k, v in sorted(per_tag.items())),
        )
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
