#!/usr/bin/env python3
"""Dedicated FireRed (BPRE v1.0) Wireless Mystery Gift Sharing, Stamps & E-Reader Trainer Tower Suite (`mt01`–`mt10`).

Covers 2-instance wireless Mystery Gift friend sharing (`--link-dir` / `mg_wireless.json`),
Wonder Card shareability & one-hop `DisableWonderCardSending`, Stamp Wonder Cards (`MAX_STAMP_CARD_STAMPS = 7`)
with Trainer Card stamp surfacing, wireless Wonder News sharing & Berry Man rewards, Wonder Card Toss
confirmations, and E-Reader custom Trainer Tower floor cards (`ValidateTrainerTowerData`, partial floor
roof layout override, custom Single/Double/Knockout challenges, persistence across `.json` & `.sav`
Sectors 30–31, and Time Board interaction):

  mt01  Non-shareable Wonder Card (`sendType == 0` Aurora Ticket) omits/refuses `SEND`; `sendType == 1` disables resend on copy
  mt02  2-instance wireless Shareable Wonder Card + RAM Script `SEND` -> `RECEIVE`, save persistence, & live 2F NPC delivery
  mt03  Wireless `RECEIVE` duplicate (`AlreadyHadCard` / `OtherTrainerHasCard`) & overwrite prompt (`NO` cancel vs `YES` replace)
  mt04  Stamp Wonder Card (`maxStamps = 3`) wireless sharing across peers: unique `(species, tid)` stamps, idempotency, TrainerCard & reload
  mt05  2-instance wireless Wonder News `SEND` -> `RECEIVE`, CRC16 integrity, cold reload, & Cerulean Wonder News Berry Man reward
  mt06  Wonder Card `TOSS` confirmation (`NO` at 1st/2nd prompt preserves; `YES` wipes Wonder Card + `RamScript1004` + temp vars)
  mt07  E-Reader Trainer Tower `ValidateTrainerTowerData`: valid 4-floor / 8-floor accepted vs bad count / corrupt checksum stock fallback
  mt08  Custom E-Reader Trainer Tower 1-floor `SINGLE` end-to-end: Floor-1 notice, custom trainer/sprite/speech/Lv-scaled team, Roof swap, `CHOICE_BAND` & Elevator
  mt09  Custom E-Reader Trainer Tower 2-floor `DOUBLE` + `KNOCKOUT` challenge end-to-end: paired `dbattle` + 3-trainer chain + `SCOPE_LENS`
  mt10  Custom E-Reader Trainer Tower persistence across real `START -> SAVE` & cold reload (`.json` + `.sav` Sectors 30/31) + Time Board
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import struct
import subprocess
import sys
import time
from pathlib import Path

os.environ.setdefault("SDL_AUDIODRIVER", "dummy")

SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

from boot_intro_regression import STARTUP_BIN
from frlg import ROOT, Game, ensure_binary, new_run_dir, require
from mystery_gift_playthrough import ENABLED, Startup
import playthrough_frlg as p
from sapphire_playthrough import scene
from save_builder import SaveBuilder
from sidequests import talk_at
from trainer_tower_playthrough import LOBBY, ascend, begin, choose, save_with_menu

ARTIFACTS_DIR: Path | None = None
CASES: list[tuple[str, str, callable]] = []

AURORA_WC3 = (ROOT / "assets" / "recreation-mystery-gift" / "native" / "aurora-eng-us.wc3").read_bytes()
MYSTIC_WC3 = (ROOT / "assets" / "recreation-mystery-gift" / "native" / "mystic-eng-us.wc3").read_bytes()

# Easy Chat words (`include/constants/easy_chat.h`)
EC_WORD_I_CHOOSE_YOU = (1 << 9) | 0x00  # "I CHOOSE YOU"
EC_WORD_GOTCHA = (1 << 9) | 0x01        # "GOTCHA"
EC_WORD_TRADE = (1 << 9) | 0x02         # "TRADE"
EC_WORD_EVOLVE = (1 << 9) | 0x04        # "EVOLVE"
EC_WORD_LINK = (1 << 9) | 0x09          # "LINK"
EC_WORD_TOGETHER = (0x0A << 9) | 0x0B


def case(cid: str, desc: str):
    def _wrap(fn):
        CASES.append((cid, desc, fn))
        return fn
    return _wrap


def ensure_fresh_startup_binary() -> Path:
    newest_src = max(
        (f.stat().st_mtime for f in (ROOT / "crates").rglob("*.rs")),
        default=0.0,
    )
    if not STARTUP_BIN.is_file() or STARTUP_BIN.stat().st_mtime < newest_src:
        subprocess.run(
            [
                "cargo",
                "build",
                "--manifest-path",
                str(ROOT / "Cargo.toml"),
                "--release",
                "-p",
                "firered-app",
                "--example",
                "startup_playtest",
            ],
            check=True,
            env={**os.environ, "SDL_AUDIODRIVER": "dummy"},
        )
    return STARTUP_BIN


def _bpre_crc16(data: bytes) -> int:
    table = []
    for i in range(256):
        c = i
        for _ in range(8):
            c = (c >> 1) ^ 0x8408 if (c & 1) else (c >> 1)
        table.append(c & 0xFFFF)
    crc = 0x1121
    for b in data:
        high = (crc >> 8) & 0xFF
        crc ^= b
        crc = (high ^ table[crc & 0xFF]) & 0xFFFF
    return (~crc) & 0xFFFF


def _calc_byte_sum(data: bytes) -> int:
    return sum(data) & 0xFFFFFFFF


def _encode_gen3_ascii(text: str, length: int) -> bytes:
    cmap = {" ": 0x00, "!": 0xAB, "?": 0xAC, ".": 0xAD, "-": 0xAE}
    for i, ch in enumerate("0123456789"):
        cmap[ch] = 0xA1 + i
    for i, ch in enumerate("ABCDEFGHIJKLMNOPQRSTUVWXYZ"):
        cmap[ch] = 0xBB + i
    for i, ch in enumerate("abcdefghijklmnopqrstuvwxyz"):
        cmap[ch] = 0xD5 + i
    out = [0xFF] * length
    for idx, ch in enumerate(text[: max(0, length - 1)]):
        out[idx] = cmap.get(ch, 0x00)
    return bytes(out)


def _norm(s: str | None) -> str:
    return " ".join(
        (s or "")
        .replace(" | ", " ")
        .replace("|", " ")
        .replace("\u2019", "'")
        .replace("\u2018", "'")
        .replace("\u2025", "...")
        .replace("…", "...")
        .split()
    )


def _empty_mg_bank() -> list[int]:
    bank = [0] * 876
    for i, word in enumerate((0x0209, 0x140B, 0x1030, 0x102A)):
        bank[0x338 + 2 * i : 0x33A + 2 * i] = list(word.to_bytes(2, "little"))
    return bank


def _install_wc3_into_save(
    sb: SaveBuilder,
    wc3_bytes: bytes,
    *,
    send_type: int | None = None,
    card_type: int | None = None,
    max_stamps: int | None = None,
    icon_species: int | None = None,
) -> None:
    card = bytearray(wc3_bytes[4:336])
    script = bytearray(wc3_bytes[424:1419])
    cur_ct = card[8] & 3
    cur_bg = (card[8] >> 2) & 0xF
    cur_st = (card[8] >> 6) & 3
    if card_type is not None:
        cur_ct = card_type & 3
    if send_type is not None:
        cur_st = send_type & 3
    card[8] = cur_ct | (cur_bg << 2) | (cur_st << 6)
    if max_stamps is not None:
        card[9] = max_stamps
    if icon_species is not None:
        card[2:4] = icon_species.to_bytes(2, "little")

    bank = bytearray(_empty_mg_bank())
    card_crc = _bpre_crc16(bytes(card))
    bank[0x1C0:0x1C4] = struct.pack("<I", card_crc)
    bank[0x1C4:0x310] = card
    bank[0x31A:0x31C] = card[2:4]

    # RamScript1004 (`InitRamScript_NoObjectEvent`: magic 0x33 at [4], mapGroup/Num/objId 0xFF, script at [8..1003], CRC16 at [0..4])
    ram = bytearray(1004)
    ram[4] = 0x33
    ram[5] = 0xFF
    ram[6] = 0xFF
    ram[7] = 0xFF
    ram[8:1003] = script
    ram_crc = _bpre_crc16(bytes(ram[4:1003]))
    ram[0:4] = struct.pack("<I", ram_crc)

    sb.data["mystery_gift"] = list(bank)
    sb.data["ram_script"] = list(ram)


def _install_wonder_news_into_save(
    sb: SaveBuilder,
    *,
    news_id: int = 42,
    send_type: int = 1,
    title: str = "WIRELESS BERRY NEWS",
    berry_idx: int = 1,
) -> bytes:
    bank = bytearray(sb.data.get("mystery_gift") or _empty_mg_bank())
    news = bytearray(444)
    news[0:2] = news_id.to_bytes(2, "little")
    news[2] = send_type
    news[3] = 1
    news[4:44] = _encode_gen3_ascii(title, 40)
    for row in range(10):
        news[44 + row * 40 : 44 + (row + 1) * 40] = _encode_gen3_ascii(f"FRIEND NEWS LINE {row + 1}", 40)
    crc = _bpre_crc16(bytes(news))
    bank[0:4] = struct.pack("<I", crc)
    bank[4:0x1C0] = news
    bank[0x340] = 2  # WONDER_NEWS_RECV_WIRELESS
    bank[0x341] = berry_idx  # 1 = CHERI_BERRY
    sb.data["mystery_gift"] = list(bank)
    return bytes(news)


class WirelessStartup(Startup):
    """Silent production Root (`startup_playtest`) bound to a private save dir and `--link-dir`."""

    def __init__(self, directory: Path, link_dir: Path):
        self.directory = Path(directory).resolve()
        self.link_dir = Path(link_dir).resolve()
        self.link_dir.mkdir(parents=True, exist_ok=True)
        require((self.directory / "save.json").is_file(), "an ordinary private SAVE must already exist")
        self.log = open(self.directory / "startup.log", "a")
        self.proc = subprocess.Popen(
            [str(STARTUP_BIN.resolve()), "--link-dir", str(self.link_dir), str(self.directory)],
            cwd=self.directory,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=self.log,
            text=True,
            bufsize=1,
            env={**os.environ, "SDL_AUDIODRIVER": "dummy"},
        )


def _co_until(a: WirelessStartup, b: WirelessStartup, pred, budget: int = 2400):
    for _ in range(budget // 4):
        sa = a.state()
        sb = b.state()
        if pred(sa, sb):
            return sa, sb
        a.step(4)
        b.step(4)
    raise AssertionError(f"2-instance wireless condition timed out:\nA={a.state()}\nB={b.state()}")


def _mg_base_save(
    name: str,
    tid: int,
    lead_species: str = "PIKACHU",
    *,
    map_name: str = "VermilionCity_PokemonCenter_1F",
    pos: tuple[int, int] = (7, 4),
) -> SaveBuilder:
    sb = SaveBuilder().postgame()
    sb.data["player_name"] = name
    sb.data["trainer_id"] = tid
    sb.flag(ENABLED, True)
    sb.flag("FLAG_RECEIVED_AURORA_TICKET", False)
    sb.flag("FLAG_ENABLE_SHIP_BIRTH_ISLAND", False)
    sb.flag("FLAG_RECEIVED_MYSTIC_TICKET", False)
    sb.flag("FLAG_ENABLE_SHIP_NAVEL_ROCK", False)
    sb.data["party"] = []
    sb.party_add(lead_species, 30, moves=["THUNDERBOLT" if lead_species == "PIKACHU" else "TACKLE"])
    sb.position(map_name, pos[0], pos[1])
    sb.data["mystery_gift"] = _empty_mg_bank()
    return sb


def _bt_mon_bytes(species_id: int, move_id: int = 150, item_id: int = 0, nickname: str = "FOEMON") -> bytes:
    """Build exact 44-byte `struct BattleTowerPokemon` (`include/cereader_tool.h`, `battle_tower_pokemon.rs`)."""
    raw = bytearray(44)
    struct.pack_into("<H", raw, 0x00, species_id)
    struct.pack_into("<H", raw, 0x02, item_id)
    struct.pack_into("<H", raw, 0x04, move_id)  # 150 = SPLASH (harmless, deterministic)
    raw[0x0C] = 50
    raw[0x0E:0x14] = bytes([40, 40, 40, 40, 40, 40])
    struct.pack_into("<I", raw, 0x14, 0x12345678)
    packed_ivs = 0
    for s in range(6):
        packed_ivs |= 15 << (s * 5)
    struct.pack_into("<I", raw, 0x18, packed_ivs)
    struct.pack_into("<I", raw, 0x1C, 0x00000002)
    raw[0x20:0x2B] = _encode_gen3_ascii(nickname, 11)
    raw[0x2B] = 255
    return bytes(raw)


def _ec_words(*words: int) -> bytes:
    padded = list(words)[:6] + [0xFFFF] * max(0, 6 - len(words))
    return struct.pack("<6H", *padded)


def _ereader_trainer_bytes(
    name: str,
    facility_class: int,
    mons_species: list[int],
    *,
    before: tuple[int, ...] = (EC_WORD_I_CHOOSE_YOU,),
    win: tuple[int, ...] = (EC_WORD_GOTCHA,),
    lose: tuple[int, ...] = (EC_WORD_EVOLVE,),
    after: tuple[int, ...] = (EC_WORD_TRADE,),
) -> bytes:
    """Build exact 328-byte `struct TrainerTowerTrainer`."""
    tb = bytearray(328)
    tb[0x00:0x0B] = _encode_gen3_ascii(name, 11)
    tb[0x0B] = facility_class
    tb[0x0C] = 1
    tb[0x0E:0x1A] = _ec_words(*before)
    tb[0x1A:0x26] = _ec_words(*win)
    tb[0x26:0x32] = _ec_words(*lose)
    tb[0x32:0x3E] = _ec_words(*after)
    padded_sp = (list(mons_species) + [25] * 6)[:6]
    for i, sp in enumerate(padded_sp):
        tb[0x40 + i * 44 : 0x40 + (i + 1) * 44] = _bt_mon_bytes(sp, move_id=150, nickname=f"MON{i + 1}")
    return bytes(tb)


def _ereader_floor_bytes(
    floor_id: int,
    floor_idx: int,
    challenge_type: int,
    prize_idx: int,
    trainers: list[bytes],
) -> bytes:
    """Build exact 992-byte `struct TrainerTowerFloor` with valid `CalcByteArraySum` checksum."""
    fb = bytearray(992)
    fb[0] = floor_id
    fb[1] = floor_idx
    fb[2] = challenge_type  # 0=SINGLE, 1=DOUBLE, 2=KNOCKOUT
    fb[3] = prize_idx       # index into sPrizeList
    t_list = (list(trainers) + [_ereader_trainer_bytes("FILL", 88, [25] * 6)] * 3)[:3]
    for i, tb in enumerate(t_list):
        fb[4 + i * 328 : 4 + (i + 1) * 328] = tb
    struct.pack_into("<I", fb, 0x3DC, _calc_byte_sum(bytes(fb[:0x3DC])))
    return bytes(fb)


def _ereader_tower_set_bytes(floors: list[bytes], *, full_7944: bool = True) -> bytes:
    """Build exact `struct EReaderTrainerTowerSet` (`8 + numFloors * 992` or padded `7944` bytes)."""
    num = len(floors)
    body = b"".join(floors)
    top_csum = _calc_byte_sum(body)
    header = struct.pack("<BBHI", num, 0, 0, top_csum)
    out = header + body
    if full_7944 and len(out) < 7944:
        out += b"\x00" * (7944 - len(out))
    return out


def _tower_builder(
    *,
    map_name: str = LOBBY,
    pos: tuple[int, int] = (9, 8),
) -> SaveBuilder:
    sb = SaveBuilder().postgame()
    sb.data["party"] = []
    sb.money(50000)
    sb.position(map_name, pos[0], pos[1])
    sb.var("VAR_MAP_SCENE_TRAINER_TOWER", 0)
    return sb


def _close_game(g: Game | None, work: Path, cid: str | None = None):
    try:
        if g is not None:
            if cid and ARTIFACTS_DIR is not None:
                ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                g.cmd(cmd="capture_frame", path=str((ARTIFACTS_DIR / f"{cid}.png").resolve()))
            g.close()
            if getattr(g, "run_dir", None):
                shutil.rmtree(g.run_dir, ignore_errors=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)


# ──────────────────────────────────────────────────────────────────────────────
# Cases mt01 – mt06: Wireless Mystery Gift Distribution, Stamps & Toss
# ──────────────────────────────────────────────────────────────────────────────

@case("mt01-non-shareable-wonder-card-refuses-send-and-one-hop-disables-resend",
      "Non-shareable Wonder Card (sendType=0 Aurora Ticket) omits SEND; sendType=1 disables resend on recipient copy")
def mt01_non_shareable_wonder_card_refuses_send():
    w = new_run_dir("frlg-s63-mt01-")
    try:
        dir_a = w / "a"
        dir_b = w / "b"
        link_dir = w / "link"
        dir_a.mkdir()
        dir_b.mkdir()

        # 1. Receive stock AURORATICKET (`sendType == 0`): menu options MUST omit `SEND` (`['RECEIVE', 'TOSS', 'CANCEL']`)
        _mg_base_save("RED", 0x00011111).write(dir_a / "save.json")
        st = WirelessStartup(dir_a, link_dir)
        try:
            st.enter_gift()
            st.receive("aurora")
            st.tap("a")  # SaveResult -> Top
            st.gift("Top")
            st.tap("a")  # WONDER CARDS -> Card
            st.gift("Card")
            st.tap("a")  # Card -> CardOptions
            mg = st.gift("CardOptions")["mystery_gift"]
            require(
                mg["options"] == ["RECEIVE", "TOSS", "CANCEL"],
                f"sendType=0 Wonder Card must omit SEND: {mg['options']}",
            )
            # Pressing Down -> A selects TOSS (`DiscardConfirm`), never `Sending`, and writes no wireless offer
            st.tap("down")
            st.tap("a")
            require(
                st.gift("DiscardConfirm")["mystery_gift"]["phase"] == "DiscardConfirm",
                "Down -> A on non-shareable card must reach DiscardConfirm",
            )
            require(not (link_dir / "mg_wireless.json").exists(), "non-shareable card must never write mg_wireless.json")
            st.tap("b")
            st.gift("CardOptions")
        finally:
            if ARTIFACTS_DIR is not None:
                ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                st.cmd(cmd="shot", path=str((ARTIFACTS_DIR / "mt01.png").resolve()))
            st.close()

        # 2. One-hop `sendType == 1` (`SEND_TYPE_ALLOWED`): sender has `SEND`, recipient's copy has `DisableWonderCardSending` -> no `SEND`!
        sb_once = _mg_base_save("RED", 0x00011111)
        _install_wc3_into_save(sb_once, AURORA_WC3, send_type=1)
        sb_once.write(dir_a / "save.json")
        _mg_base_save("LEAF", 0x00022222).write(dir_b / "save.json")

        sa = WirelessStartup(dir_a, link_dir)
        sb = WirelessStartup(dir_b, link_dir)
        try:
            sa.enter_gift()
            sb.enter_gift()
            sa.tap("a")
            sa.gift("Card")
            sa.tap("a")
            opts_a = sa.gift("CardOptions")["mystery_gift"]["options"]
            require(opts_a == ["RECEIVE", "SEND", "TOSS", "CANCEL"], f"sendType=1 must include SEND: {opts_a}")
            sa.tap("down")
            sa.tap("a")
            sa.gift("Sending")

            sb.tap("a")
            sb.gift("NoGift")
            sb.tap("a")
            sb.gift("Source")
            sb.tap("down")  # FRIEND
            sb.tap("a")

            _co_until(
                sa,
                sb,
                lambda xa, xb: (xb.get("mystery_gift") or {}).get("phase") == "SaveResult"
                and (xa.get("mystery_gift") or {}).get("phase") == "Top",
            )
            sb.tap("a")
            sb.gift("Top")
            sb.tap("a")
            sb.gift("Card")
            sb.tap("a")
            opts_b = sb.gift("CardOptions")["mystery_gift"]["options"]
            require(
                opts_b == ["RECEIVE", "TOSS", "CANCEL"],
                f"DisableWonderCardSending must strip SEND on transmitted sendType=1 copy: {opts_b}",
            )
        finally:
            sa.close()
            sb.close()
    finally:
        shutil.rmtree(w, ignore_errors=True)


@case("mt02-wireless-shareable-wonder-card-send-receive-and-live-npc-delivery",
      "2-instance wireless Shareable Wonder Card + RAM Script SEND -> RECEIVE across --link-dir & live 2F NPC delivery")
def mt02_wireless_shareable_wonder_card_and_live_delivery():
    w = new_run_dir("frlg-s63-mt02-")
    g = None
    try:
        dir_a = w / "sender"
        dir_b = w / "receiver"
        link_dir = w / "link"
        dir_a.mkdir()
        dir_b.mkdir()

        sb_a = _mg_base_save("RED", 0x11112222)
        _install_wc3_into_save(sb_a, AURORA_WC3, send_type=2)
        sb_a.write(dir_a / "save.json")

        sb_b = _mg_base_save("LEAF", 0x33334444, map_name="VermilionCity_PokemonCenter_1F", pos=(7, 4))
        sb_b.write(dir_b / "save.json")

        sa = WirelessStartup(dir_a, link_dir)
        sb = WirelessStartup(dir_b, link_dir)
        try:
            sa.enter_gift()
            sb.enter_gift()

            # Instance A: WONDER CARDS -> Card -> CardOptions -> SEND
            sa.tap("a")
            sa.gift("Card")
            sa.tap("a")
            sa.gift("CardOptions")
            sa.tap("down")
            sa.tap("a")
            sa.gift("Sending")
            require((link_dir / "mg_wireless.json").is_file(), "sender must publish atomic mg_wireless.json offer")

            # Instance B: WONDER CARDS -> NoGift -> Source -> FRIEND -> RECEIVE
            sb.tap("a")
            sb.gift("NoGift")
            sb.tap("a")
            sb.gift("Source")
            sb.tap("down")
            sb.tap("a")

            _co_until(
                sa,
                sb,
                lambda xa, xb: (xb.get("mystery_gift") or {}).get("phase") == "SaveResult"
                and (xa.get("mystery_gift") or {}).get("phase") == "Top",
            )
            sb.tap("a")
            sb.gift("Top")
        finally:
            sa.close()
            sb.close()

        # Verify persisted save on recipient has valid Wonder Card & RamScript1004, then boot Game & claim from 2F Deliveryman!
        saved_b = json.loads((dir_b / "save.json").read_text())
        require(saved_b.get("mystery_gift") and saved_b.get("ram_script"), "recipient save must persist mystery_gift & ram_script")

        g = Game(save_path=dir_b / "save.json", cwd=dir_b)
        g.wait("control_ready", 400)
        require(g.bag_count("AURORA_TICKET") == 0, "recipient starts with 0 AURORA_TICKET before talking to Deliveryman")
        p.enter_warp(g, (1, 6), "left", expect_map="VermilionCity_PokemonCenter_2F")
        p.walk(g, 2, 6)
        p.walk(g, 2, 4)
        p.walk(g, 1, 4)
        g.face("up")
        g.tap("a")
        texts: list[str] = []
        scene(g, texts, [])
        require(g.bag_count("AURORA_TICKET") == 1, f"2F Deliveryman must deliver 1x AURORA_TICKET via wireless RAM script: {texts}")
        require(
            {"FLAG_RECEIVED_AURORA_TICKET", "FLAG_ENABLE_SHIP_BIRTH_ISLAND"}.issubset(g.st()["flags"]),
            "wireless RAM script must set receipt and Birth Island ship flags",
        )
    finally:
        _close_game(g, w, "mt02")


@case("mt03-wireless-duplicate-wonder-card-and-overwrite-decline-vs-accept",
      "Duplicate Wonder Card wireless rejection (AlreadyHadCard/OtherTrainerHasCard) & overwrite NO decline vs YES replace")
def mt03_wireless_duplicate_and_overwrite_prompts():
    w = new_run_dir("frlg-s63-mt03-")
    try:
        dir_a = w / "sender"
        dir_b = w / "receiver"
        link_dir = w / "link"
        dir_a.mkdir()
        dir_b.mkdir()

        sb_a = _mg_base_save("RED", 0x10101010)
        _install_wc3_into_save(sb_a, AURORA_WC3, send_type=2)
        sb_a.write(dir_a / "save.json")

        # Part 1: Recipient ALREADY holds the same Wonder Card (`flag_id == 1000` AURORA)
        sb_dup = _mg_base_save("LEAF", 0x20202020)
        _install_wc3_into_save(sb_dup, AURORA_WC3, send_type=0)
        sb_dup.write(dir_b / "save.json")

        sa = WirelessStartup(dir_a, link_dir)
        sb = WirelessStartup(dir_b, link_dir)
        try:
            sa.enter_gift()
            sb.enter_gift()
            sa.tap("a")
            sa.gift("Card")
            sa.tap("a")
            sa.gift("CardOptions")
            sa.tap("down")
            sa.tap("a")
            sa.gift("Sending")

            sb.tap("a")
            sb.gift("Card")
            sb.tap("a")
            sb.gift("CardOptions")
            sb.tap("a")  # RECEIVE
            sb.gift("Source")
            sb.tap("down")  # FRIEND
            sb.tap("a")

            sa_st, sb_st = _co_until(
                sa,
                sb,
                lambda xa, xb: (xa.get("mystery_gift") or {}).get("phase") == "NoGift"
                and (xb.get("mystery_gift") or {}).get("phase") == "NoGift",
            )
            require(
                sb_st["mystery_gift"]["notice"] == "gText_AlreadyHadCard",
                f"recipient must report gText_AlreadyHadCard: {sb_st['mystery_gift']}",
            )
            require(
                sa_st["mystery_gift"]["notice"] == "gText_OtherTrainerHasCard",
                f"sender must report gText_OtherTrainerHasCard: {sa_st['mystery_gift']}",
            )
        finally:
            sa.close()
            sb.close()

        # Part 2: Recipient holds unreceived MYSTIC_TICKET (`flag_id == 1001`); decline (`NO`) preserves, then `YES`+`YES` overwrites!
        sb_diff = _mg_base_save("LEAF", 0x20202020)
        _install_wc3_into_save(sb_diff, MYSTIC_WC3, send_type=0)
        sb_diff.write(dir_b / "save.json")

        sa = WirelessStartup(dir_a, link_dir)
        sb = WirelessStartup(dir_b, link_dir)
        try:
            sa.enter_gift()
            sb.enter_gift()

            # Attempt 1: Decline at `UnreceivedReplaceConfirm` (`NO`)
            sa.tap("a")
            sa.gift("Card")
            sa.tap("a")
            sa.gift("CardOptions")
            sa.tap("down")
            sa.tap("a")
            sa.gift("Sending")

            sb.tap("a")
            sb.gift("Card")
            sb.tap("a")
            sb.gift("CardOptions")
            sb.tap("a")  # RECEIVE
            sb.gift("Source")
            sb.tap("down")
            sb.tap("a")

            sb.gift("ReplaceConfirm")
            sb.tap("a")  # YES -> UnreceivedReplaceConfirm
            sb.gift("UnreceivedReplaceConfirm")
            sb.tap("down")  # NO
            sb.tap("a")

            sa_st, sb_st = _co_until(
                sa,
                sb,
                lambda xa, xb: (xa.get("mystery_gift") or {}).get("phase") == "NoGift"
                and (xb.get("mystery_gift") or {}).get("phase") == "NoGift",
            )
            require(
                sb_st["mystery_gift"]["notice"] == "gText_CommunicationCanceled",
                f"declining overwrite must show gText_CommunicationCanceled: {sb_st['mystery_gift']}",
            )
            require(
                sa_st["mystery_gift"]["notice"] == "gText_OtherTrainerCanceled",
                f"sender must see gText_OtherTrainerCanceled: {sa_st['mystery_gift']}",
            )
            still_mystic = json.loads((dir_b / "save.json").read_text())["mystery_gift"]
            require(
                int.from_bytes(bytes(still_mystic[0x1C4:0x1C6]), "little") == 1001,
                "declining wireless overwrite must preserve existing MYSTIC_TICKET Wonder Card",
            )

            # Attempt 2: Confirm both `ReplaceConfirm` (`YES`) and `UnreceivedReplaceConfirm` (`YES`)
            sa.tap("a")
            sa.gift("Top")
            sb.tap("a")
            sb.gift("Top")

            sa.tap("a")
            sa.gift("Card")
            sa.tap("a")
            sa.gift("CardOptions")
            sa.tap("down")
            sa.tap("a")
            sa.gift("Sending")

            sb.tap("a")
            sb.gift("Card")
            sb.tap("a")
            sb.gift("CardOptions")
            sb.tap("a")
            sb.gift("Source")
            sb.tap("down")
            sb.tap("a")

            sb.gift("ReplaceConfirm")
            sb.tap("a")
            sb.gift("UnreceivedReplaceConfirm")
            sb.tap("a")

            _co_until(
                sa,
                sb,
                lambda xa, xb: (xb.get("mystery_gift") or {}).get("phase") == "SaveResult"
                and (xa.get("mystery_gift") or {}).get("phase") == "Top",
            )
            replaced = json.loads((dir_b / "save.json").read_text())["mystery_gift"]
            require(
                int.from_bytes(bytes(replaced[0x1C4:0x1C6]), "little") == 1000,
                "confirming wireless overwrite must replace MYSTIC (1001) with AURORA (1000)",
            )
        finally:
            if ARTIFACTS_DIR is not None:
                ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                sb.cmd(cmd="shot", path=str((ARTIFACTS_DIR / "mt03.png").resolve()))
            sa.close()
            sb.close()
    finally:
        shutil.rmtree(w, ignore_errors=True)


@case("mt04-stamp-wonder-card-multi-peer-accumulation-idempotency-trainer-card-and-persistence",
      "Stamp Wonder Card (maxStamps=3) wireless sharing: unique (species, tid) stamps, duplicate idempotency, TrainerCard & reload")
def mt04_stamp_wonder_card_accumulation_and_trainer_card():
    w = new_run_dir("frlg-s63-mt04-")
    g = None
    try:
        dir_sender = w / "sender"
        link_dir = w / "link"
        dir_sender.mkdir()

        # Sender RED holds a STAMP Wonder Card (`card_type=1, send_type=2, max_stamps=3, icon_species=25`)
        sb_sender = _mg_base_save("RED", 0xAAAA0001)
        _install_wc3_into_save(sb_sender, AURORA_WC3, send_type=2, card_type=1, max_stamps=3, icon_species=25)
        sb_sender.write(dir_sender / "save.json")

        peers = [
            ("peer1", "LEAF", 0x00011111, "PIKACHU", (25, 0x1111)),
            ("peer1_dup", "LEAF", 0x00011111, "PIKACHU", (25, 0x1111)),  # duplicate (species, tid) -> idempotent!
            ("peer2", "BLUE", 0x00022222, "CHARIZARD", (6, 0x2222)),
            ("peer3", "MISTY", 0x00033333, "STARMIE", (121, 0x3333)),
        ]

        sa = WirelessStartup(dir_sender, link_dir)
        try:
            sa.enter_gift()
            for idx, (folder, pname, tid, lead_sp, _pair) in enumerate(peers):
                pdir = w / folder
                pdir.mkdir()
                _mg_base_save(pname, tid, lead_sp).write(pdir / "save.json")
                sb = WirelessStartup(pdir, link_dir)
                try:
                    sb.enter_gift()
                    sa.tap("a")
                    sa.gift("Card")
                    sa.tap("a")
                    sa.gift("CardOptions")
                    sa.tap("down")  # SEND
                    sa.tap("a")
                    sa.gift("Sending")

                    sb.tap("a")
                    sb.gift("NoGift")
                    sb.tap("a")
                    sb.gift("Source")
                    sb.tap("down")  # FRIEND
                    sb.tap("a")

                    if folder == "peer1_dup":
                        # Duplicate `(25, 0x1111)` stamp: recipient saves card, sender finishes SendSuccess -> Top without saving duplicate!
                        sa_st, _ = _co_until(
                            sa,
                            sb,
                            lambda xa, xb: (xa.get("mystery_gift") or {}).get("phase") == "Top"
                            and (xb.get("mystery_gift") or {}).get("phase") == "SaveResult",
                        )
                        require(
                            sa_st["mystery_gift"]["stamps"] == [{"species": 25, "trainer_id": 0x1111}],
                            f"duplicate peer stamp must be idempotent: {sa_st['mystery_gift']['stamps']}",
                        )
                    else:
                        _co_until(
                            sa,
                            sb,
                            lambda xa, xb: (xa.get("mystery_gift") or {}).get("phase") == "SaveResult"
                            and (xb.get("mystery_gift") or {}).get("phase") == "SaveResult",
                        )
                        sa.tap("a")
                        sa.gift("Top")
                finally:
                    sb.close()

            # Open Wonder Card on RED -> verify all 3 unique stamps & 4 sprites (1 header icon + 3 stamp icons)!
            sa.tap("a")
            mg_card = sa.gift("Card")["mystery_gift"]
            expected_stamps_json = [
                {"species": 25, "trainer_id": 0x1111},
                {"species": 6, "trainer_id": 0x2222},
                {"species": 121, "trainer_id": 0x3333},
            ]
            expected_stamps_pairs = [[25, 0x1111], [6, 0x2222], [121, 0x3333]]
            require(
                mg_card["stamps"] == expected_stamps_json and mg_card["max_stamps"] == 3,
                f"expected 3/3 unique stamps {expected_stamps_json}: {mg_card}",
            )
            require(
                mg_card["native_snapshot"]["card_sprite_count"] == 4,
                f"expected 4 sprites (1 card icon + 3 stamp icons): {mg_card['native_snapshot']}",
            )
        finally:
            sa.close()

        # Boot RED in `firered`, open `START -> RED` (`TrainerCard`), verify stamps surface on TrainerCard + survive SAVE & reload!
        from scenarios import _open_start_root
        from ui_cards_options_regression import _close_start_to_overworld
        g = Game(save_path=dir_sender / "save.json", cwd=dir_sender)
        g.wait("control_ready", 400)
        _open_start_root(g)
        g.menu_action_to("PLAYER")
        g.tap("a", gap=12)
        for _ in range(80):
            tc_poll = g.st().get("trainer_card") or {}
            if tc_poll.get("main_state") == 10:
                break
            g.step(4)
        tc = g.st().get("trainer_card") or {}
        require(
            tc.get("stamps") == expected_stamps_json and tc.get("max_stamps") == 3,
            f"TrainerCard must surface stamps {expected_stamps_json} & max_stamps=3: {tc}",
        )
        _close_start_to_overworld(g)
        save_with_menu(g)
        g.close()
        g = None

        # Cold reload and verify persisted stamp bank
        reloaded = json.loads((dir_sender / "save.json").read_text())["mystery_gift"]
        saved_pairs = [
            [
                int.from_bytes(bytes(reloaded[0x31C + 2 * i : 0x31E + 2 * i]), "little"),
                int.from_bytes(bytes(reloaded[0x32A + 2 * i : 0x32C + 2 * i]), "little"),
            ]
            for i in range(3)
        ]
        require(saved_pairs == expected_stamps_pairs, f"stamps must persist across in-game SAVE: {saved_pairs}")
    finally:
        _close_game(g, w, "mt04")


@case("mt05-wireless-wonder-news-send-receive-crc-and-berry-man-reward",
      "2-instance wireless Wonder News SEND -> RECEIVE, CRC16 integrity, cold reload, & Cerulean Wonder News Berry Man reward")
def mt05_wireless_wonder_news_and_berry_man():
    w = new_run_dir("frlg-s63-mt05-")
    g = None
    try:
        dir_a = w / "sender"
        dir_b = w / "receiver"
        link_dir = w / "link"
        dir_a.mkdir()
        dir_b.mkdir()

        sb_a = _mg_base_save("OAK", 0x55556666, map_name="CeruleanCity_House4", pos=(4, 3))
        sb_a.data["facing"] = 3
        raw_news = _install_wonder_news_into_save(sb_a, news_id=88, send_type=1, title="BERRY CRUSH WEEKLY")
        sb_a.write(dir_a / "save.json")

        sb_b = _mg_base_save("LEAF", 0x77778888, map_name="CeruleanCity_House4", pos=(4, 3))
        sb_b.data["facing"] = 3
        sb_b.write(dir_b / "save.json")

        sa = WirelessStartup(dir_a, link_dir)
        sb = WirelessStartup(dir_b, link_dir)
        try:
            sa.enter_gift()
            sb.enter_gift()

            # OAK: WONDER NEWS -> Card -> CardOptions -> SEND
            sa.tap("down")
            sa.tap("a")
            sa.gift("Card")
            sa.tap("a")
            opts_news = sa.gift("CardOptions")["mystery_gift"]["options"]
            require(opts_news == ["RECEIVE", "SEND", "CANCEL"], f"shareable Wonder News options must be RECEIVE/SEND/CANCEL: {opts_news}")
            sa.tap("down")  # SEND
            sa.tap("a")
            sa.gift("Sending")

            # LEAF: WONDER NEWS -> NoGift -> Source -> FRIEND -> RECEIVE
            sb.tap("down")
            sb.tap("a")
            sb.gift("NoGift")
            sb.tap("a")
            sb.gift("Source")
            sb.tap("down")  # FRIEND
            sb.tap("a")

            _co_until(
                sa,
                sb,
                lambda xa, xb: (xa.get("mystery_gift") or {}).get("phase") == "SaveResult"
                and (xb.get("mystery_gift") or {}).get("phase") == "SaveResult",
            )
            sa.tap("a")
            sa.gift("Top")
            sb.tap("a")
            sb.gift("Top")
        finally:
            sa.close()
            sb.close()

        # Check exact CRC16 & bytes on recipient's persisted save.json
        recv_bank = bytes(json.loads((dir_b / "save.json").read_text())["mystery_gift"])
        stored_crc = struct.unpack_from("<I", recv_bank, 0)[0]
        expected_crc = _bpre_crc16(raw_news)
        require(
            stored_crc == expected_crc and recv_bank[4:0x1C0] == raw_news,
            f"recipient Wonder News CRC16 ({stored_crc:#x} vs {expected_crc:#x}) and payload must match",
        )

        # Cold-reload recipient in `Startup` -> verify Wonder News opens & scrolls cleanly
        sb_check = WirelessStartup(dir_b, link_dir)
        try:
            sb_check.enter_gift()
            sb_check.tap("down")
            sb_check.tap("a")
            s0 = sb_check.gift("Card")["mystery_gift"]["native_snapshot"]
            sb_check.tap("down")
            sb_check.step(16)
            s1 = sb_check.gift("Card")["mystery_gift"]["native_snapshot"]
            require(s0["news_scroll_offset"] == 0 and s1["news_scroll_offset"] >= 1, "received Wonder News must scroll after cold reload")
        finally:
            sb_check.close()

        # Boot recipient in `CeruleanCity_House4` and claim Wonder News Berry reward from `WonderNewsBerryMan`!
        def _berry_total(game: Game) -> int:
            return sum(
                int(row.rpartition("x")[2])
                for row in game.st()["bag"]
                if "_BERRYx" in row
            )

        g = Game(save_path=dir_b / "save.json", cwd=dir_b)
        g.wait("control_ready", 400)
        total_before = _berry_total(g)
        talk_at(g, (4, 3), "right")
        total_after = _berry_total(g)
        require(total_after == total_before + 1, f"WonderNewsBerryMan must award 1 berry after wireless Wonder News receive: {g.st()['bag']}")
    finally:
        _close_game(g, w, "mt05")


@case("mt06-wonder-card-toss-confirmations-preserve-on-no-and-wipe-on-yes",
      "Wonder Card TOSS confirmation: NO at 1st/2nd prompt preserves; YES wipes Wonder Card + RamScript1004 + temp vars")
def mt06_wonder_card_toss_confirmation():
    w = new_run_dir("frlg-s63-mt06-")
    try:
        sb = _mg_base_save("RED", 0x99990000)
        _install_wc3_into_save(sb, AURORA_WC3, send_type=2)
        sb.flag("FLAG_MYSTERY_GIFT_DONE", True)
        sb.var("VAR_EVENT_PICHU_SLOT", 4)
        sb.write(w / "save.json")

        st = WirelessStartup(w, w / "link")
        try:
            st.enter_gift()
            st.tap("a")
            st.gift("Card")
            st.tap("a")
            st.gift("CardOptions")  # RECEIVE, SEND, TOSS, CANCEL

            # 1. Decline at 1st prompt (`DiscardConfirm` -> `NO`)
            st.tap("down")
            st.tap("down")  # TOSS
            st.tap("a")
            st.gift("DiscardConfirm")
            st.tap("down")  # NO
            st.tap("a")
            st.gift("CardOptions")

            # 2. Advance to 2nd prompt (`UnreceivedDiscardConfirm`) and decline (`NO`)
            st.tap("down")
            st.tap("down")  # TOSS
            st.tap("a")
            st.gift("DiscardConfirm")
            st.tap("a")  # YES -> UnreceivedDiscardConfirm
            st.gift("UnreceivedDiscardConfirm")
            st.tap("down")  # NO
            st.tap("a")
            st.gift("CardOptions")

            preserved = json.loads((w / "save.json").read_text())
            require(
                int.from_bytes(bytes(preserved["mystery_gift"][0x1C4:0x1C6]), "little") == 1000
                and preserved["ram_script"][4] == 0x33,
                "declining TOSS at either confirmation must preserve Wonder Card and RamScript1004",
            )

            # 3. Confirm `YES` + `YES` -> wipes Wonder Card, RamScript1004, and Mystery Gift temp flags/vars!
            st.tap("down")
            st.tap("down")  # TOSS
            st.tap("a")
            st.gift("DiscardConfirm")
            st.tap("a")
            st.gift("UnreceivedDiscardConfirm")
            st.tap("a")
            st.gift("SaveResult")
            st.tap("a")
            notice_st = st.gift("NoGift")["mystery_gift"]
            require(
                notice_st["notice"] == "gText_WonderCardThrownAway",
                f"expected gText_WonderCardThrownAway after TOSS: {notice_st}",
            )
        finally:
            if ARTIFACTS_DIR is not None:
                ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
                st.cmd(cmd="shot", path=str((ARTIFACTS_DIR / "mt06.png").resolve()))
            st.close()

        wiped = json.loads((w / "save.json").read_text())
        require(all(b == 0 for b in wiped["mystery_gift"][0x1C0:0x338]), "TOSS must zero Wonder Card + metadata region")
        require(all(b == 0 for b in wiped["ram_script"]), "TOSS must clear RamScript1004")
        require("FLAG_MYSTERY_GIFT_DONE" not in wiped["flags"], "TOSS must clear MYSTERY_GIFT_TEMP_FLAGS")
        require(dict(wiped["vars"]).get("VAR_EVENT_PICHU_SLOT") is None, "TOSS must clear MYSTERY_GIFT_TEMP_VARS")
    finally:
        shutil.rmtree(w, ignore_errors=True)


# ──────────────────────────────────────────────────────────────────────────────
# Cases mt07 – mt10: E-Reader Custom Trainer Tower Floor Data Cards
# ──────────────────────────────────────────────────────────────────────────────

@case("mt07-ereader-trainer-tower-binary-validation-and-corrupt-stock-fallback",
      "ValidateTrainerTowerData: valid 4-floor / 8-floor accepted vs invalid count (0, 9) / corrupt checksum stock 8-floor fallback")
def mt07_ereader_tower_validation_and_fallback():
    sb = _tower_builder()
    sb.party_add("MEWTWO", 70, moves=["PSYCHIC", "THUNDERBOLT", "ICE_BEAM", "RECOVER"])
    w = new_run_dir("frlg-s63-mt07-")
    sb.write(w / "save.json")
    g = Game(save_path=w / "save.json", cwd=w)
    try:
        g.wait("control_ready", 400)

        t_youngster = _ereader_trainer_bytes("JOEY", 88, [25, 26, 133, 134, 135, 136])
        floors_4 = [_ereader_floor_bytes(i + 1, 8, 0, 9, [t_youngster] * 3) for i in range(4)]
        floors_8 = [_ereader_floor_bytes(i + 1, 8, 0, 14, [t_youngster] * 3) for i in range(8)]
        valid_4 = _ereader_tower_set_bytes(floors_4)
        valid_8 = _ereader_tower_set_bytes(floors_8)

        # 1. Invalid `count == 0` and `count == 9` rejected
        bad_zero = bytearray(valid_4)
        bad_zero[0] = 0
        r0 = g.cmd(cmd="load_ereader_tower", hex=bytes(bad_zero).hex())
        require(not r0["ereader_scan"]["accepted"] and r0["ereader_tower"]["active_num_floors"] == 8, f"count=0 must be rejected: {r0['ereader_scan']}")

        bad_nine = bytearray(valid_8)
        bad_nine[0] = 9
        r9 = g.cmd(cmd="load_ereader_tower", hex=bytes(bad_nine).hex())
        require(not r9["ereader_scan"]["accepted"] and r9["ereader_tower"]["active_num_floors"] == 8, f"count=9 must be rejected: {r9['ereader_scan']}")

        # 2. Corrupt floor checksum and corrupt header checksum rejected
        bad_floor = bytearray(valid_4)
        bad_floor[8 + 32] ^= 0xFF
        rf = g.cmd(cmd="load_ereader_tower", hex=bytes(bad_floor).hex())
        require(not rf["ereader_scan"]["accepted"], "corrupt floor checksum must be rejected")

        bad_hdr = bytearray(valid_4)
        bad_hdr[4] ^= 0x01
        rh = g.cmd(cmd="load_ereader_tower", hex=bytes(bad_hdr).hex())
        require(not rh["ereader_scan"]["accepted"], "corrupt header checksum must be rejected")

        # 3. Valid 4-floor payload accepted (`active_num_floors == 4`, `prize == 'CHOICE_BAND'`)
        ok4 = g.cmd(cmd="load_ereader_tower", hex=valid_4.hex())
        require(
            ok4["ereader_scan"]["accepted"]
            and ok4["ereader_tower"]["valid"]
            and ok4["ereader_tower"]["active_num_floors"] == 4
            and ok4["ereader_tower"]["prize"] == "CHOICE_BAND",
            f"valid 4-floor payload must be accepted: {ok4['ereader_tower']}",
        )

        # 4. Valid 8-floor payload accepted (`active_num_floors == 8`, incremented `id == 2`)
        ok8 = g.cmd(cmd="load_ereader_tower", hex=valid_8.hex())
        require(
            ok8["ereader_scan"]["accepted"]
            and ok8["ereader_tower"]["valid"]
            and ok8["ereader_tower"]["active_num_floors"] == 8
            and ok8["ereader_tower"]["id"] == 2,
            f"valid 8-floor payload must be accepted with id=2: {ok8['ereader_tower']}",
        )

        # 5. Raw unvalidated corrupt image in save -> `ValidateTrainerTowerData` fails -> falls back to stock 8-floor (`FERALIGATR`)!
        rc = g.cmd(cmd="load_ereader_tower", hex=bytes(bad_floor).hex(), raw_unvalidated=True)
        require(
            not rc["ereader_tower"]["valid"] and rc["ereader_tower"]["active_num_floors"] == 8,
            f"corrupt saved sectors must report valid=False and active_num_floors=8: {rc['ereader_tower']}",
        )
        texts = begin(g, "SINGLE")
        require(
            any("eighth floor" in _norm(t) for t in texts),
            f"corrupt E-Reader tower must fall back to stock eighth-floor announcement: {texts}",
        )
        ascend(g, 1)
        foes_seen: list[str] = []
        p.walk(
            g,
            10,
            13,
            battle_handler=lambda game: p.road_battle(
                game,
                observe=lambda s: foes_seen.append((s.get("battle") or {}).get("foe"))
                if (s.get("battle") or {}).get("foe")
                else None,
            ),
        )
        for _ in range(4):
            scene(g, [], [], stop_when=lambda s: g.in_battle_chain(s))
            if not g.in_battle_chain():
                break
            p.road_battle(
                g,
                observe=lambda s: foes_seen.append((s.get("battle") or {}).get("foe"))
                if (s.get("battle") or {}).get("foe")
                else None,
            )
        require("FERALIGATR" in foes_seen, f"corrupt E-Reader data must fall back to stock SINGLE 1F FERALIGATR: {foes_seen}")
    finally:
        _close_game(g, w, "mt07")


@case("mt08-custom-ereader-tower-single-floor-speech-scaling-roof-swap-prize-and-elevator",
      "Custom 1-floor SINGLE E-Reader Tower: Floor-1 notice, custom trainer/class/Easy Chat/Lv67 party, 2F Roof swap, CHOICE_BAND & Elevator")
def mt08_custom_ereader_single_floor_end_to_end():
    sb = _tower_builder()
    sb.party_add("MEWTWO", 67, moves=["PSYCHIC", "RECOVER", "THUNDERBOLT", "ICE_BEAM"])
    w = new_run_dir("frlg-s63-mt08-")
    sb.write(w / "save.json")
    g = Game(save_path=w / "save.json", cwd=w)
    try:
        g.wait("control_ready", 400)

        # SINGLE Floor 1 picks mon indices `[0, 2]` -> slot 0 = TYRANITAR (248), slot 2 = DRAGONITE (149); prize 9 = CHOICE_BAND
        kai = _ereader_trainer_bytes(
            "KAI",
            116,  # COOLTRAINER_M
            [248, 25, 149, 25, 25, 25],
            before=(EC_WORD_I_CHOOSE_YOU,),
            lose=(EC_WORD_EVOLVE,),
            after=(EC_WORD_TRADE,),
        )
        f1 = _ereader_floor_bytes(1, 8, 0, 9, [kai, kai, kai])
        res = g.cmd(cmd="load_ereader_tower", hex=_ereader_tower_set_bytes([f1], full_7944=False).hex())
        require(res["ereader_scan"]["accepted"] and res["ereader_tower"]["active_num_floors"] == 1, f"1-floor scan failed: {res}")

        # 1. Receptionist announces `"only up to Floor 1"`!
        admit_texts = begin(g, "SINGLE")
        require(
            any("up to Floor 1" in _norm(t) for t in admit_texts),
            f"Lobby receptionist must announce 'only up to Floor 1': {admit_texts}",
        )

        # 2. Ascend to `1F`, trigger custom trainer `COOLTRAINER KAI`, verify Easy Chat intro, Lv67 `TYRANITAR` & `DRAGONITE`!
        ascend(g, 1)
        intro_texts: list[str] = []
        foes: list[tuple[str, int]] = []
        trainers: list[str] = []

        def _obs(s):
            b = s.get("battle") or {}
            if b.get("trainer") and b["trainer"] not in trainers:
                trainers.append(b["trainer"])
            if b.get("foe"):
                pair = (b["foe"], b["foe_lv"])
                if pair not in foes:
                    foes.append(pair)

        p.walk(g, 9, 13)
        g.d.press("right")
        g.step(24)
        scene(g, intro_texts, [], stop_when=lambda s: g.in_battle_chain(s))
        require(
            any("I CHOOSE YOU" in _norm(t) for t in intro_texts),
            f"custom Easy Chat intro 'I CHOOSE YOU' must print before battle: {intro_texts}",
        )
        require(g.in_battle_chain(), "custom SINGLE battle must open")
        p.road_battle(g, observe=_obs)
        scene(g, intro_texts, [])

        require(any("KAI" in tr and "COOLTRAINER" in tr for tr in trainers), f"expected COOLTRAINER KAI: {trainers}")
        require(foes == [("TYRANITAR", 67), ("DRAGONITE", 67)], f"expected Lv67 TYRANITAR & DRAGONITE: {foes}")
        require(g.st()["tower"]["floors_cleared"] == 1, "custom floor 1 must mark floors_cleared == 1")

        # 3. Talk to defeated trainer (player is at `(10, 13)` immediately left of `SinglesTrainer` at `(11, 13)`) -> custom `speechAfter` (`TRADE`)!
        npc_pos = next(
            ((n["x"], n["y"]) for n in g.st().get("npcs", []) if not n.get("hidden") and "SinglesTrainer" in (n.get("script") or "")),
            (11, 13),
        )
        p.walk(g, npc_pos[0] - 1, npc_pos[1])
        g.face("right")
        g.tap("a")
        after_texts: list[str] = []
        scene(g, after_texts, [])
        require(any("TRADE" in _norm(t) for t in after_texts), f"expected custom post-battle Easy Chat 'TRADE': {after_texts}")

        # 4. Climb `(15, 6)` stairs -> `TrainerTower_2F` with `LAYOUT_TRAINER_TOWER_ROOF` (`VAR_RESULT = 3`), talk to Owner at `(9, 7)`!
        p.enter_warp(g, (15, 6), "up", expect_map="TrainerTower_2F")
        before_bag = g.bag_count("CHOICE_BAND")
        p.walk(g, 9, 8)
        g.face("up")
        g.tap("a")
        roof_texts: list[str] = []
        scene(g, roof_texts, [])
        require(
            g.bag_count("CHOICE_BAND") == before_bag + 1,
            f"custom Rooftop Owner on swapped 2F must award 1x CHOICE_BAND: {roof_texts}",
        )

        # 5. Ride Elevator `(13, 5)` -> `B1F` back to `TrainerTower_Lobby`!
        p.enter_warp(g, (13, 5), "up", expect_map="TrainerTower_Elevator")
        p.walk(g, 0, 3)
        g.face("up")
        g.tap("a")
        elev_texts: list[str] = []
        choose(g, elev_texts, ("ROOFTOP", "B1F", "EXIT"), "B1F")
        for _ in range(240):
            scene(g, elev_texts, [])
            if g.pos() == (LOBBY, 17, 10) and not g.st().get("script") and not g.st().get("locked"):
                break
            g.step(1)
        require(g.pos() == (LOBBY, 17, 10), f"Elevator from swapped 2F Roof must return to Lobby (17, 10): {g.pos()}")
    finally:
        _close_game(g, w, "mt08")


@case("mt09-custom-ereader-tower-double-and-knockout-floors-end-to-end",
      "Custom 2-floor E-Reader Tower: Floor 1 DOUBLE paired dbattle + Floor 2 KNOCKOUT 3-trainer sequential chain + SCOPE_LENS")
def mt09_custom_ereader_double_and_knockout_end_to_end():
    sb = _tower_builder()
    sb.party_add("MEWTWO", 75, moves=["PSYCHIC", "THUNDERBOLT", "ICE_BEAM", "SHADOW_BALL"])
    sb.party_add("ZAPDOS", 75, moves=["THUNDERBOLT", "DRILL_PECK", "DETECT", "THUNDER"])
    w = new_run_dir("frlg-s63-mt09-")
    sb.write(w / "save.json")
    g = Game(save_path=w / "save.json", cwd=w)
    try:
        g.wait("control_ready", 400)

        # Floor 1 DOUBLE (`challenge_type = 1`): `DOUBLE_MON_IDX[0] = [0, 1]` -> trainer 0 slot 0 (`LAPRAS` 131) + trainer 1 slot 1 (`SNORLAX` 143)
        # Prize 11 = `SCOPE_LENS`
        twins_a = _ereader_trainer_bytes("AMY&LIV", 126, [131, 25, 25, 25, 25, 25], before=(EC_WORD_LINK,))
        twins_b = _ereader_trainer_bytes("AMY&LIV", 126, [25, 143, 25, 25, 25, 25], before=(EC_WORD_GOTCHA,))
        f1_double = _ereader_floor_bytes(1, 8, 1, 11, [twins_a, twins_b, twins_a])

        # Floor 2 KNOCKOUT (`challenge_type = 2`): `KNOCKOUT_MON_IDX[1] = [1, 3, 5]` -> SCIZOR (212), HERACROSS (214), KINGDRA (230)
        ko1 = _ereader_trainer_bytes("ACE1", 106, [25, 212, 25, 25, 25, 25])
        ko2 = _ereader_trainer_bytes("ACE2", 95, [25, 25, 25, 214, 25, 25])
        ko3 = _ereader_trainer_bytes("ACE3", 90, [25, 25, 25, 25, 25, 230])
        f2_knockout = _ereader_floor_bytes(2, 8, 2, 11, [ko1, ko2, ko3])

        res = g.cmd(cmd="load_ereader_tower", hex=_ereader_tower_set_bytes([f1_double, f2_knockout], full_7944=False).hex())
        require(res["ereader_scan"]["accepted"] and res["ereader_tower"]["active_num_floors"] == 2, f"2-floor scan failed: {res}")

        admit = begin(g, "MIXED")
        require(any("up to Floor 2" in _norm(t) for t in admit), f"expected 'only up to Floor 2': {admit}")

        # Floor 1: DOUBLE battle (`LAPRAS` + `SNORLAX` at Lv75 in `dbattle`)
        ascend(g, 1)
        d_foes: list[str] = []

        def _obs_double(s):
            db = s.get("dbattle")
            if db:
                for mon in db["foes"]:
                    require(mon["lv"] == 75, f"expected Lv75 double foe: {mon}")
                    if mon["sp"] not in d_foes:
                        d_foes.append(mon["sp"])

        p.walk(g, 9, 13, battle_handler=lambda game: p.road_battle(game, observe=_obs_double))
        for _ in range(4):
            scene(g, [], [], stop_when=lambda s: g.in_battle_chain(s))
            if not g.in_battle_chain():
                break
            p.road_battle(g, observe=_obs_double)
        require(d_foes == ["LAPRAS", "SNORLAX"], f"expected custom DOUBLE foes ['LAPRAS', 'SNORLAX']: {d_foes}")
        require(g.st()["tower"]["floors_cleared"] == 1, "Floor 1 DOUBLE must clear")

        # Floor 2: KNOCKOUT 3 sequential battles (`SCIZOR`, `HERACROSS`, `KINGDRA` at Lv75)
        p.enter_warp(g, (15, 6), "up", expect_map="TrainerTower_2F")
        ko_foes: list[str] = []
        ko_trainers: list[str] = []

        def _obs_ko(s):
            b = s.get("battle") or {}
            if b.get("trainer") and b["trainer"] not in ko_trainers:
                ko_trainers.append(b["trainer"])
            if b.get("foe") and b["foe"] not in ko_foes:
                require(b["foe_lv"] == 75, f"expected Lv75 knockout foe: {b}")
                ko_foes.append(b["foe"])

        p.walk(g, 10, 13, battle_handler=lambda game: p.road_battle(game, observe=_obs_ko))
        for _ in range(6):
            scene(g, [], [], stop_when=lambda s: g.in_battle_chain(s))
            if not g.in_battle_chain():
                break
            p.road_battle(g, observe=_obs_ko)
        require(
            ko_foes == ["SCIZOR", "HERACROSS", "KINGDRA"] and len(ko_trainers) == 3,
            f"expected 3 custom KNOCKOUT foes ['SCIZOR', 'HERACROSS', 'KINGDRA']: foes={ko_foes}, trainers={ko_trainers}",
        )
        require(g.st()["tower"]["floors_cleared"] == 2, "Floor 2 KNOCKOUT must clear")

        # Ascend to `3F` -> Roof swap -> claim `SCOPE_LENS`!
        p.enter_warp(g, (15, 6), "up", expect_map="TrainerTower_3F")
        before_lens = g.bag_count("SCOPE_LENS")
        p.walk(g, 9, 8)
        g.face("up")
        g.tap("a")
        scene(g, [], [])
        require(g.bag_count("SCOPE_LENS") == before_lens + 1, "custom 2-floor Owner must award 1x SCOPE_LENS")
    finally:
        _close_game(g, w, "mt09")


@case("mt10-custom-ereader-tower-save-cold-reload-sav-sectors-and-time-board",
      "Custom E-Reader Tower persistence across real START -> SAVE & cold reload (.json + .sav Sectors 30/31) + Time Board")
def mt10_custom_ereader_persistence_and_time_board():
    sb = _tower_builder()
    sb.party_add("MEWTWO", 80, moves=["PSYCHIC", "THUNDERBOLT", "ICE_BEAM", "RECOVER"])
    # Seed a stale stock record (`tower_unk9 == [0,0,0,0]`) to verify `ValidateOrResetCurTrainerTowerRecord` resets it on new E-Reader card!
    sb.data["tower_records"] = [[0, 99999]]
    sb.data["tower_prize_modes"] = [0]
    w = new_run_dir("frlg-s63-mt10-")
    sb.write(w / "save.json")
    g = Game(save_path=w / "save.json", cwd=w)
    try:
        g.wait("control_ready", 400)

        leo = _ereader_trainer_bytes("LEO", 116, [65, 25, 94, 25, 25, 25])  # ALAKAZAM (65), GENGAR (94); prize 10 = KINGS_ROCK
        f1 = _ereader_floor_bytes(1, 8, 0, 10, [leo, leo, leo])
        scan = g.cmd(cmd="load_ereader_tower", hex=_ereader_tower_set_bytes([f1], full_7944=False).hex())
        require(scan["ereader_scan"]["accepted"] and scan["ereader_tower"]["id"] == 1, f"scan failed: {scan}")

        # Complete the 1-floor challenge and record final time with the Owner!
        begin(g, "SINGLE")
        ascend(g, 1)
        p.walk(g, 10, 13, battle_handler=lambda game: p.road_battle(game))
        for _ in range(4):
            scene(g, [], [], stop_when=lambda s: g.in_battle_chain(s))
            if not g.in_battle_chain():
                break
            p.road_battle(g)
        p.enter_warp(g, (15, 6), "up", expect_map="TrainerTower_2F")
        p.walk(g, 9, 8)
        g.face("up")
        g.tap("a")
        scene(g, [], [])
        require(g.bag_count("KINGS_ROCK") == 1, "stale stock prize receipt must reset on new E-Reader tower id=1, awarding KINGS_ROCK")

        # Ride Elevator back to Lobby and `SAVE` through the real `START -> SAVE` menu!
        p.enter_warp(g, (13, 5), "up", expect_map="TrainerTower_Elevator")
        p.walk(g, 0, 3)
        g.face("up")
        g.tap("a")
        choose(g, [], ("ROOFTOP", "B1F", "EXIT"), "B1F")
        for _ in range(240):
            scene(g, [], [])
            if g.pos() == (LOBBY, 17, 10) and not g.st().get("script") and not g.st().get("locked"):
                break
            g.step(1)

        save_with_menu(g)
        g.close()
        g = None

        # Verify both `save.json` AND `save.sav` Sectors 30 & 31 (`0x0000B39D` sentinel) were written!
        saved_json = json.loads((w / "save.json").read_text())
        require(saved_json.get("ereader_trainer_tower"), "save.json must persist ereader_trainer_tower")
        records_dict = dict(saved_json.get("tower_records", []))
        require(0 in records_dict and records_dict[0] < 99999, f"new custom clear time must replace stale 99999: {records_dict}")
        sav_path = w / "save.sav"
        if sav_path.is_file():
            raw_sav = sav_path.read_bytes()
            sec30_sentinel = struct.unpack_from("<I", raw_sav, 30 * 4096)[0]
            sec31_sentinel = struct.unpack_from("<I", raw_sav, 31 * 4096)[0]
            require(
                sec30_sentinel == 0x0000B39D and sec31_sentinel == 0x0000B39D,
                f"save.sav Sectors 30 & 31 must carry SPECIAL_SECTOR_SENTINEL 0xB39D: {sec30_sentinel:#x}, {sec31_sentinel:#x}",
            )

        # Cold-boot a brand new `Game` process from persisted `save.json`!
        g = Game(save_path=w / "save.json", cwd=w)
        g.wait("control_ready", 400)
        ert_after = g.st()["ereader_tower"]
        require(
            ert_after["present"] and ert_after["valid"] and ert_after["active_num_floors"] == 1 and ert_after["id"] == 1,
            f"custom E-Reader tower must survive cold reload: {ert_after}",
        )

        # Walk out of Lobby and back in to clear `VAR_MAP_SCENE_TRAINER_TOWER`, then read Time Board sign at `(8, 10)`!
        p.enter_warp(g, (9, 15), "down", expect_map="SevenIsland_TrainerTower")
        p.enter_warp(g, (58, 7), "up", expect_map=LOBBY)

        p.walk(g, 8, 11)
        g.face("up")
        g.tap("a", gap=2)
        g.step(40)
        require(
            g.st().get("script") == "TrainerTower_Lobby_EventScript_ShowRecords"
            or (g.st().get("field_interaction") or {}).get("overlay") == "tower_records"
            or g.st().get("locked"),
            f"Time Board sign at (8, 10) must open ShowBattleRecords: {g.st()}",
        )
        if ARTIFACTS_DIR is not None:
            ARTIFACTS_DIR.mkdir(parents=True, exist_ok=True)
            g.cmd(cmd="capture_frame", path=str((ARTIFACTS_DIR / "mt10.png").resolve()))
        for _ in range(120):
            if g.st()["mode"] == "overworld" and not g.st().get("script") and not g.st().get("locked"):
                break
            g.tap("b", gap=4)
        require(
            g.st()["mode"] == "overworld" and not g.st().get("locked"),
            "Time Board records screen must close cleanly back to Lobby overworld",
        )

        # Verify re-entering challenge after cold reload STILL uses the persisted 1-floor E-Reader set!
        re_texts = begin(g, "SINGLE")
        require(any("up to Floor 1" in _norm(t) for t in re_texts), f"persisted E-Reader set must still report Floor 1 after reload: {re_texts}")
    finally:
        _close_game(g, w, None)


def run_selected(only: str | None = None, artifacts: Path | None = None) -> tuple[int, int]:
    global ARTIFACTS_DIR
    ARTIFACTS_DIR = artifacts.resolve() if artifacts is not None else None
    ensure_binary()
    ensure_fresh_startup_binary()
    wanted = {s.strip() for s in only.split(",") if s.strip()} if only else None
    passed = 0
    failed = 0
    t0 = time.monotonic()
    for cid, desc, fn in CASES:
        short = cid.split("-", 1)[0]
        if wanted and cid not in wanted and short not in wanted:
            continue
        print(f"== {cid}: {desc}", flush=True)
        c0 = time.monotonic()
        try:
            fn()
            print(f"   PASS ({time.monotonic() - c0:.1f}s)", flush=True)
            passed += 1
        except Exception as exc:
            print(f"   FAIL ({time.monotonic() - c0:.1f}s): {type(exc).__name__}: {exc}", flush=True)
            failed += 1
    total = passed + failed
    print(f"\nWIRELESS_MYSTERY_GIFT_EREADER_TOWER {passed}/{total} PASS in {time.monotonic() - t0:.1f}s", flush=True)
    return passed, failed


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--list", action="store_true", help="List all s63 Wireless Mystery Gift & E-Reader Trainer Tower cases")
    ap.add_argument("--only", help="Comma-separated case IDs or short prefixes (e.g. mt01,mt08)")
    ap.add_argument("--artifacts", type=Path, help="Optional directory to capture evidence screenshots")
    args = ap.parse_args()

    if args.list:
        for cid, desc, _ in CASES:
            print(f"{cid:76s} {desc}")
        return 0

    ensure_binary()
    ensure_fresh_startup_binary()
    _, failed = run_selected(args.only, args.artifacts)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
