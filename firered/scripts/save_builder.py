#!/usr/bin/env python3
"""Construct engine-valid FireRed JSON save snapshots for fast scenario setup.

Modeled on open-pokered's scripts/save_builder.py. Mutates a canonical
engine-produced save template so every SaveData field not touched by the
builder keeps valid engine defaults, while allowing instant setup of:
- map, tile position, facing, last_heal, escape_warp
- wallet money, Game Corner coins, badges (0x00..0xFF)
- flags + story_flags, script vars, defeated_trainers
- bag items (auto-including TM_CASE / BERRY_POUCH containers when needed)
- Kanto & Sevii Fly destination flags (from assets/fly_map_native/data.json)
- Pokédex seen/caught lists, Kanto 150 / National 380 diploma presets, National Dex unlock
- Party and PC box Pokémon with exact Gen-3 stat calculation, PP, OT, friendship, and Egg state
- Champion (1st clear) and Postgame (Sevii Network Machine complete /二周目) presets

Usage (module):
    from save_builder import SaveBuilder
    sb = SaveBuilder().postgame()
    sb.position("SaffronCity", 24, 39)
    sb.write("/tmp/postgame.json")

Usage (CLI):
    python3 scripts/save_builder.py -o ../tmp/postgame.json --preset postgame
    python3 scripts/save_builder.py -o ../tmp/state.json \
        --party CHARIZARD:65 --money 80000 --flag FLAG_BADGE01_GET \
        --item ULTRA_BALL:30 --map PalletTown:6,8
"""

import argparse
import copy
import json
import re
import sys
from functools import lru_cache
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
from frlg import Game, m01_boot, new_run_dir  # noqa: E402


@lru_cache(maxsize=1)
def _pokedex_db():
    return json.loads((ROOT / "assets" / "pokedex.json").read_text())


@lru_cache(maxsize=1)
def _items_db():
    rows = json.loads((ROOT / "assets" / "items.json").read_text())
    by_exact = {r["name"]: r for r in rows}
    by_compact = {r["name"].replace("_", ""): r["name"] for r in rows}
    return by_exact, by_compact


@lru_cache(maxsize=1)
def _species_lookup():
    db = _pokedex_db()
    by_exact = {}
    by_compact = {}
    for idx, sp in enumerate(db["species"]):
        name = sp["name"]
        if name == "NONE" or sp.get("base_hp", 0) <= 0:
            continue
        by_exact[name] = (idx, sp)
        by_compact[name.replace("_", "")] = name
    return by_exact, by_compact


@lru_cache(maxsize=1)
def _moves_lookup():
    db = _pokedex_db()
    by_exact = {}
    by_compact = {}
    for mv in db["moves"]:
        name = mv["name"]
        by_exact[name] = mv
        by_compact[name.replace("_", "")] = name
    return by_exact, by_compact


@lru_cache(maxsize=1)
def _fly_sections():
    return json.loads((ROOT / "assets" / "fly_map_native" / "data.json").read_text())["sections"]


def resolve_species(raw: str) -> str:
    s = raw.strip().upper().replace(" ", "_").replace("-", "_").replace("'", "").replace(".", "")
    by_exact, by_compact = _species_lookup()
    if s in by_exact:
        return s
    compact = s.replace("_", "")
    if compact in by_compact:
        return by_compact[compact]
    raise KeyError(f"unknown species {raw!r}")


def resolve_move(raw: str) -> str:
    # Accept both SNAKE_CASE ("RAZOR_LEAF") and CamelCase ("RazorLeaf")
    snake = re.sub(r"(?<!^)(?=[A-Z])", "_", raw.strip()).upper() if any(c.islower() for c in raw) else raw.strip().upper()
    snake = re.sub(r"[\s\-]+", "_", snake)
    by_exact, by_compact = _moves_lookup()
    if snake in by_exact:
        return snake
    compact = snake.replace("_", "")
    if compact in by_compact:
        return by_compact[compact]
    raise KeyError(f"unknown move {raw!r}")


def resolve_item(raw: str) -> str:
    snake = re.sub(r"(?<!^)(?=[A-Z])", "_", raw.strip()).upper() if any(c.islower() for c in raw) else raw.strip().upper()
    snake = re.sub(r"[\s\-]+", "_", snake)
    by_exact, by_compact = _items_db()
    if snake in by_exact:
        return snake
    compact = snake.replace("_", "")
    if compact in by_compact:
        return by_compact[compact]
    raise KeyError(f"unknown item {raw!r}")


def kanto_150_species() -> list[str]:
    db = _pokedex_db()
    return [sp["name"] for sp in db["species"][1:151] if sp.get("base_hp", 0) > 0]


def national_380_species() -> list[str]:
    """Every species required by `HasAllMons` (`pokedex.c:123` / `whiteout.rs:65`):
    excludes event mythicals/legendaries MEW, LUGIA, HO_OH, CELEBI, JIRACHI, DEOXYS."""
    excluded = {"NONE", "MEW", "LUGIA", "HO_OH", "CELEBI", "JIRACHI", "DEOXYS"}
    out = []
    for sp in _pokedex_db()["species"]:
        name = sp["name"]
        if sp.get("base_hp", 0) <= 0 or name in excluded or name.startswith("OLD_UNOWN"):
            continue
        out.append(name)
    return out


@lru_cache(maxsize=1)
def _growth_db() -> dict:
    return json.loads((ROOT / "assets" / "growth.json").read_text())


def gen3_exp_for_level(species: str, level: int) -> int:
    """Exact Gen-3 `gExperienceTables` (`src/data/pokemon/experience_tables.h`)."""
    n = max(1, min(100, int(level)))
    if n <= 1:
        return 0
    rate = _growth_db().get("growth_rate", {}).get(species, "GROWTH_MEDIUM_FAST")
    if rate == "GROWTH_FAST":
        return (4 * n * n * n) // 5
    if rate == "GROWTH_SLOW":
        return (5 * n * n * n) // 4
    if rate == "GROWTH_MEDIUM_SLOW":
        return (6 * n * n * n) // 5 - 15 * n * n + 100 * n - 140
    if rate == "GROWTH_ERRATIC":
        if n <= 50:
            return (n * n * n * (100 - n)) // 50
        if n <= 68:
            return (n * n * n * (150 - n)) // 100
        if n <= 98:
            return (n * n * n * ((1911 - 10 * n) // 3)) // 500
        return (n * n * n * (160 - n)) // 100
    if rate == "GROWTH_FLUCTUATING":
        if n <= 15:
            return (n * n * n * (((n + 1) // 3) + 24)) // 50
        if n <= 36:
            return (n * n * n * (n + 14)) // 50
        return (n * n * n * ((n // 2) + 32)) // 50
    return n * n * n


def calc_gen3_stats(sp_entry: dict, level: int, ivs: list[int], evs: list[int], nature: int = 0) -> dict:
    """Gen-3 stat formula (`src/pokemon.c:CalculateMonStats`).
    Stat order in ivs/evs: [HP, Attack, Defense, Speed, SpAtk, SpDef].
    Nature boost/drop order: 0=Atk, 1=Def, 2=Speed, 3=SpAtk, 4=SpDef.
    """
    is_deoxys = sp_entry["name"] == "DEOXYS"
    base_hp = 50 if is_deoxys else sp_entry["base_hp"]
    if sp_entry["name"] == "SHEDINJA":
        max_hp = 1
    else:
        max_hp = ((2 * base_hp + ivs[0] + evs[0] // 4) * level) // 100 + level + 10

    inc, dec = divmod(nature % 25, 5)
    bases = (
        [180, 20, 150, 180, 20]
        if is_deoxys
        else [
            sp_entry["base_atk"],
            sp_entry["base_def"],
            sp_entry["base_speed"],
            sp_entry["base_spatk"],
            sp_entry["base_spdef"],
        ]
    )
    computed = []
    for i, base in enumerate(bases):
        val = ((2 * base + ivs[i + 1] + evs[i + 1] // 4) * level) // 100 + 5
        if inc != dec:
            if i == inc:
                val = (val * 110) // 100
            elif i == dec:
                val = (val * 90) // 100
        computed.append(val)
    return {
        "max_hp": max_hp,
        "attack": computed[0],
        "defense": computed[1],
        "speed": computed[2],
        "sp_atk": computed[3],
        "sp_def": computed[4],
    }


@lru_cache(maxsize=1)
def _base_template() -> dict:
    ckpt = ROOT / "scripts" / "playthrough-checkpoints" / "m01_boot.json"
    if ckpt.is_file():
        return json.loads(ckpt.read_text())
    run_dir = new_run_dir("frlg-save-template-")
    sav = run_dir / "template.json"
    g = Game(save_path=sav, cwd=run_dir)
    try:
        m01_boot(g)
        g.save()
        return json.loads(sav.read_text())
    finally:
        g.close()


CHAMPION_FLAGS = [
    "FLAG_SYS_POKEMON_GET",
    "FLAG_SYS_POKEDEX_GET",
    "FLAG_SYS_B_DASH",
    "FLAG_SYS_GAME_CLEAR",
    "FLAG_OAK_SAW_DEX_COMPLETION",
    "FLAG_HIDE_OAK_IN_PALLET_TOWN",
    "FLAG_HIDE_OAK_IN_HIS_LAB",
    "FLAG_GOT_POKEBALLS_FROM_OAK_AFTER_22_RIVAL",
    "FLAG_BEAT_RIVAL_IN_OAKS_LAB",
    "FLAG_GOT_SS_TICKET",
    "FLAG_GOT_HM01",
    "FLAG_GOT_HM03",
    "FLAG_GOT_HM04",
    "FLAG_GOT_POKE_FLUTE",
    "FLAG_RESCUED_MR_FUJI",
    "FLAG_HIDE_POKEMON_TOWER_ROCKET_1",
    "FLAG_HIDE_POKEMON_TOWER_ROCKET_2",
    "FLAG_HIDE_POKEMON_TOWER_ROCKET_3",
    "FLAG_HIDE_SILPH_ROCKETS",
    "FLAG_HIDE_SAFFRON_ROCKETS",
    "FLAG_HIDE_SAFFRON_CIVILIANS",
    "FLAG_HIDE_CELADON_ROCKETS",
    "FLAG_CSR_MAP_SECRET_KEY_TAKEN",
    "FLAG_UNLOCKED_CINNABAR_GYM",
    "FLAG_HIDE_VICTORY_ROAD_2F_BOULDER",
    "FLAG_HIDE_VICTORY_ROAD_3F_BOULDER",
    "FLAG_HIDE_TOWN_MAP",
    *[f"FLAG_BADGE0{i}_GET" for i in range(1, 9)],
    "FLAG_WORLD_MAP_PALLET_TOWN",
    "FLAG_WORLD_MAP_VIRIDIAN_CITY",
    "FLAG_WORLD_MAP_PEWTER_CITY",
    "FLAG_WORLD_MAP_CERULEAN_CITY",
    "FLAG_WORLD_MAP_VERMILION_CITY",
    "FLAG_WORLD_MAP_LAVENDER_TOWN",
    "FLAG_WORLD_MAP_CELADON_CITY",
    "FLAG_WORLD_MAP_FUCHSIA_CITY",
    "FLAG_WORLD_MAP_SAFFRON_CITY",
    "FLAG_WORLD_MAP_CINNABAR_ISLAND",
    "FLAG_WORLD_MAP_INDIGO_PLATEAU_EXTERIOR",
    "FLAG_WORLD_MAP_ROUTE4_POKEMON_CENTER_1F",
    "FLAG_WORLD_MAP_ROUTE10_POKEMON_CENTER_1F",
]

CHAMPION_VARS = {
    "VAR_MAP_SCENE_PALLET_TOWN_OAK": 1,
    "VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB": 6,
    "VAR_MAP_SCENE_PALLET_TOWN_RIVALS_HOUSE": 2,
    "VAR_MAP_SCENE_PALLET_TOWN_SIGN_LADY": 1,
    "VAR_MAP_SCENE_VIRIDIAN_CITY_OLD_MAN": 2,
    "VAR_MAP_SCENE_VIRIDIAN_CITY_MART": 2,
    "VAR_MAP_SCENE_PEWTER_CITY": 2,
    "VAR_MAP_SCENE_CERULEAN_CITY_RIVAL": 1,
    "VAR_MAP_SCENE_CERULEAN_CITY_ROCKET": 1,
    "VAR_MAP_SCENE_ROUTE24": 1,
    "VAR_MAP_SCENE_VERMILION_CITY": 3,
    "VAR_MAP_SCENE_SS_ANNE_2F_CORRIDOR": 1,
    "VAR_MAP_SCENE_ROCKET_HIDEOUT_B4F": 1,
    "VAR_MAP_SCENE_POKEMON_TOWER_2F": 1,
    "VAR_MAP_SCENE_POKEMON_TOWER_6F": 1,
    "VAR_MAP_SCENE_SILPH_CO_11F": 1,
    "VAR_MAP_SCENE_SAFFRON_CITY_POKEMON_TRAINER_FAN_CLUB": 1,
    "VAR_FANCLUB_FAN_COUNTER": 0x0780,
    "VAR_MAP_SCENE_ROUTE5_ROUTE6_ROUTE7_ROUTE8_GATES": 1,
    "VAR_MAP_SCENE_CINNABAR_ISLAND": 2,
    "VAR_MAP_SCENE_ROUTE22": 3,
    "VAR_MAP_SCENE_ROUTE23": 8,
    "VAR_MAP_SCENE_VICTORY_ROAD_1F": 1,
    "VAR_MAP_SCENE_VICTORY_ROAD_2F_BOULDER1": 100,
    "VAR_MAP_SCENE_VICTORY_ROAD_2F_BOULDER2": 100,
    "VAR_MAP_SCENE_VICTORY_ROAD_3F": 100,
    "VAR_MAP_SCENE_POKEMON_LEAGUE": 0,
}

CHAMPION_DEFAULT_TEAM = [
    ("CHARIZARD", 68, ["FLAMETHROWER", "WING_ATTACK", "CUT", "STRENGTH"]),
    ("LAPRAS", 65, ["SURF", "ICE_BEAM", "THUNDERBOLT", "PSYCHIC"]),
    ("ZAPDOS", 65, ["THUNDERBOLT", "DRILL_PECK", "THUNDER_WAVE", "FLY"]),
    ("SNORLAX", 62, ["BODY_SLAM", "SHADOW_BALL", "BRICK_BREAK", "REST"]),
    ("NIDOKING", 62, ["EARTHQUAKE", "SLUDGE_BOMB", "MEGAHORN", "ROCK_SMASH"]),
    ("ALAKAZAM", 64, ["PSYCHIC", "CALM_MIND", "RECOVER", "SHOCK_WAVE"]),
]


class SaveBuilder:
    def __init__(
        self,
        *,
        player_name: str = "RED",
        rival_name: str = "BLUE",
        trainer_id: int = 3932295394,
        player_female: bool = False,
    ):
        d = copy.deepcopy(_base_template())
        d.pop("auxiliary_objects", None)
        d.pop("field_objects", None)
        d["map"] = "PalletTown"
        d["x"] = 6
        d["y"] = 8
        d["facing"] = 0
        d["player_name"] = player_name
        d["rival_name"] = rival_name
        d["trainer_id"] = trainer_id
        d["player_female"] = bool(player_female)
        d["party"] = []
        d["bag"] = {"slots": [["TOWN_MAP", 1], ["TM_CASE", 1], ["BERRY_POUCH", 1], ["FAME_CHECKER", 1], ["TEACHY_TV", 1]], "kind": "Field"}
        d["defeated_trainers"] = []
        d["picked_items"] = []
        d["money"] = 3000
        d["coins"] = 0
        d["got_bike"] = False
        d["running_shoes"] = True
        d["safari_active"] = False
        d["safari_steps"] = 0
        d["daycare"] = None
        d["daycare2"] = None
        d["daycare_egg"] = None
        d["hall_of_fame"] = []
        d["dex_seen"] = []
        d["dex_caught"] = []
        d["flags"] = []
        d["story_flags"] = []
        d["vars"] = []
        d["repel_steps"] = 0
        d["boulder_moves"] = []
        d["smashed_rocks"] = []
        d["cut_trees"] = []
        d["pc_mons"] = []
        d["pc_boxes"] = [{"name": f"BOX{i}", "wallpaper": (i - 1) % 4, "mons": []} for i in range(1, 15)]
        d["pc_items"] = {"slots": [], "kind": "Pc"}
        d["last_heal"] = ["PalletTown_PlayersHouse_1F", 8, 6]
        d["escape_warp"] = ["PalletTown", 6, 8]
        d["roamer"] = None
        d["vs_seeker_steps"] = 100
        d["rematch_wins"] = []
        d["tower_records"] = []
        self.data = d
        self.flag("FLAG_SYS_B_DASH", True)

    def position(self, map_name: str, x: int, y: int, facing: int = 0):
        self.data["map"] = map_name
        self.data["x"] = int(x)
        self.data["y"] = int(y)
        self.data["facing"] = int(facing)
        return self

    def female(self, value: bool = True, *, player_name: str | None = None):
        old_name = self.data["player_name"]
        is_fem = bool(value)
        self.data["player_female"] = is_fem
        self.data.pop("auxiliary_objects", None)
        self.data.pop("field_objects", None)
        if player_name is not None:
            self.data["player_name"] = player_name
        new_name = self.data["player_name"]
        tid = self.data["trainer_id"]
        for mon in self.data.get("party", []):
            if not mon.get("traded") and mon.get("ot_id") == tid and mon.get("ot_name") == old_name:
                mon["ot_female"] = is_fem
                mon["ot_name"] = new_name
        for box in self.data.get("pc_boxes", []):
            for mon in box.get("mons", []):
                if not mon.get("traded") and mon.get("ot_id") == tid and mon.get("ot_name") == old_name:
                    mon["ot_female"] = is_fem
                    mon["ot_name"] = new_name
        return self

    def last_heal(self, map_name: str, x: int, y: int):
        self.data["last_heal"] = [map_name, int(x), int(y)]
        return self

    def money(self, amount: int):
        self.data["money"] = max(0, min(999999, int(amount)))
        return self

    def coins(self, amount: int):
        self.data["coins"] = max(0, min(9999, int(amount)))
        return self

    def flag(self, name: str, value: bool = True):
        for key in ("flags", "story_flags"):
            lst = self.data[key]
            if value:
                if name not in lst:
                    lst.append(name)
            else:
                while name in lst:
                    lst.remove(name)
        if name == "FLAG_SYS_B_DASH":
            self.data["running_shoes"] = bool(value)
        elif name == "FLAG_GOT_BICYCLE":
            self.data["got_bike"] = bool(value)
        return self

    def badges(self, mask: int = 0xFF):
        for i in range(8):
            self.flag(f"FLAG_BADGE0{i + 1}_GET", bool((mask >> i) & 1))
        return self

    def var(self, name: str, value: int):
        rows = [row for row in self.data["vars"] if row[0] != name]
        rows.append([name, int(value)])
        self.data["vars"] = rows
        return self

    def game_stat(self, name: str, value: int):
        stats = [row for row in self.data.get("game_stats", []) if row[0] != name]
        stats.append([name, int(value)])
        self.data["game_stats"] = stats
        if name == "GAME_STAT_HATCHED_EGGS":
            self.data["hatched_eggs"] = int(value)
        return self

    def defeat_trainer(self, trainer_id: str):
        if trainer_id not in self.data["defeated_trainers"]:
            self.data["defeated_trainers"].append(trainer_id)
        return self

    def give_item(self, item: str, qty: int = 1):
        name = resolve_item(item)
        qty = int(qty)
        if qty <= 0:
            return self
        by_exact, _ = _items_db()
        pocket = by_exact[name].get("pocket", "ITEMS")
        slots = self.data["bag"]["slots"]
        if pocket == "TM_CASE" and not any(k == "TM_CASE" for k, _ in slots):
            slots.append(["TM_CASE", 1])
        elif pocket == "BERRY_POUCH" and not any(k == "BERRY_POUCH" for k, _ in slots):
            slots.append(["BERRY_POUCH", 1])
        for row in slots:
            if row[0] == name:
                row[1] += qty
                if name == "BICYCLE":
                    self.data["got_bike"] = True
                return self
        slots.append([name, qty])
        if name == "BICYCLE":
            self.data["got_bike"] = True
        return self

    def remove_item(self, item: str):
        name = resolve_item(item)
        self.data["bag"]["slots"] = [r for r in self.data["bag"]["slots"] if r[0] != name]
        return self

    def visited_towns(self, sections=None):
        fly_map = _fly_sections()
        if sections is None:
            for meta in fly_map.values():
                if meta.get("visit"):
                    self.flag(meta["visit"], True)
            return self
        for sec in sections:
            key = re.sub(r"(?<!^)(?=[A-Z])", "_", sec).upper() if any(c.islower() for c in sec) else sec.upper()
            if key in fly_map:
                self.flag(fly_map[key]["visit"], True)
            elif sec.startswith("FLAG_WORLD_MAP_"):
                self.flag(sec, True)
            else:
                raise KeyError(f"unknown fly section {sec!r}")
        return self

    def dex_seen(self, species_list):
        self.flag("FLAG_SYS_POKEDEX_GET", True)
        seen = set(self.data["dex_seen"])
        for raw in species_list:
            sp = resolve_species(raw)
            if sp not in seen:
                self.data["dex_seen"].append(sp)
                seen.add(sp)
        return self

    def dex_caught(self, species_list):
        self.dex_seen(species_list)
        caught = set(self.data["dex_caught"])
        for raw in species_list:
            sp = resolve_species(raw)
            if sp not in caught:
                self.data["dex_caught"].append(sp)
                caught.add(sp)
        return self

    def dex_kanto_complete(self):
        return self.dex_caught(kanto_150_species())

    def enable_national_dex(self):
        self.flag("FLAG_SYS_POKEDEX_GET", True)
        self.flag("FLAG_SYS_NATIONAL_DEX", True)
        self.data["national_dex_magic"] = 0xB9
        self.var("VAR_NATIONAL_DEX", 0x6258)
        return self

    def dex_national_complete(self):
        self.enable_national_dex()
        return self.dex_caught(national_380_species())

    def _build_mon(
        self,
        species: str,
        level: int,
        *,
        moves=None,
        pp=None,
        pp_ups=None,
        hp: int | None = None,
        status=None,
        ivs=None,
        evs=None,
        nature: int = 0,
        friendship: int | None = None,
        held_item: str | None = None,
        pokeball: int = 4,
        met_place: str = "PALLET TOWN",
        met_location: int | None = None,
        met_level: int | None = None,
        met_game: int = 4,
        exp: int | None = None,
        ot_name: str | None = None,
        ot_id: int | None = None,
        ot_female: bool | None = None,
        nickname: str = "",
        traded: bool = False,
        is_egg: bool = False,
        egg_steps: int = 0,
        champion_ribbon: bool = False,
        ribbons: dict | None = None,
        modern_fateful_encounter: bool = False,
        ability: str | None = None,
        ability_slot: int | None = None,
        female: bool | None = None,
        personality: int | None = None,
        shiny: bool | None = None,
        markings: int = 0,
        mail: dict | None = None,
        pokerus: int = 0,
    ) -> dict:
        sp_name = resolve_species(species)
        by_exact, _ = _species_lookup()
        _, sp_entry = by_exact[sp_name]
        types_map = _pokedex_db()["types"]
        moves_map, _ = _moves_lookup()

        level = max(1, min(100, int(level)))
        ivs = list(ivs) if ivs is not None else [31, 31, 31, 31, 31, 31]
        evs = list(evs) if evs is not None else [0, 0, 0, 0, 0, 0]
        nat = int(nature) % 25 if personality is None else int(personality) % 25
        stats = calc_gen3_stats(sp_entry, level, ivs, evs, nat)

        ups_arr = [0, 0, 0, 0]
        if pp_ups is not None:
            for idx, val in enumerate(list(pp_ups)[:4]):
                ups_arr[idx] = max(0, min(3, int(val)))

        move_names = [resolve_move(m) for m in (moves or ["TACKLE"])][:4]
        move_pairs = []
        for idx, m in enumerate(move_names):
            base_pp = int(moves_map[m]["pp"])
            max_pp = base_pp + (base_pp * 20 * ups_arr[idx]) // 100
            cur_pp = int(pp[idx]) if (pp is not None and idx < len(pp)) else max_pp
            move_pairs.append([m, cur_pp])
        t_names = sp_entry.get("types") or ["TYPE_NORMAL"]
        t0 = types_map[t_names[0]]
        t1 = types_map[t_names[1]] if len(t_names) > 1 else t0
        raw_abilities = list(sp_entry.get("abilities") or ["NONE", "NONE"])
        while len(raw_abilities) < 2:
            raw_abilities.append("NONE")
        gr = sp_entry.get("gender_ratio", 127)

        actual_ot_id = self.data["trainer_id"] if ot_id is None else int(ot_id)
        actual_ot_name = self.data["player_name"] if ot_name is None else ot_name

        if personality is not None:
            pid = int(personality) & 0xFFFFFFFF
            slot_bit = pid & 1
            low_byte = pid & 0xFF
            actual_female = None if gr == 255 else (True if gr == 254 else (False if gr == 0 else (low_byte < gr)))
            if female is not None and gr not in (0, 254, 255):
                actual_female = bool(female)
        else:
            if ability_slot is not None:
                slot_bit = int(ability_slot) & 1
            elif ability is not None and raw_abilities[1] == ability and raw_abilities[0] != ability:
                slot_bit = 1
            else:
                slot_bit = 0

            if gr == 255:
                actual_female = None
                low_byte = 128 | slot_bit
            elif gr == 254:
                actual_female = True
                low_byte = 2 | slot_bit
            elif gr == 0:
                actual_female = False
                low_byte = 128 | slot_bit
            else:
                actual_female = bool(female) if female is not None else False
                if actual_female:
                    cand = (gr - 1) if ((gr - 1) & 1) == slot_bit else max(0, gr - 2)
                    low_byte = cand if (cand & 1) == slot_bit else slot_bit
                else:
                    cand = gr if (gr & 1) == slot_bit else min(255, gr + 1)
                    low_byte = cand

            base_h = (((actual_ot_id ^ (level * 2654435761)) & 0xFFFFFFFF) >> 8) & 0xFFFFFF
            rem_h = ((nat - low_byte) * 21) % 25
            h = base_h - (base_h % 25) + rem_h
            if h >= (1 << 24):
                h -= 25
            pid = ((h << 8) | low_byte) & 0xFFFFFFFF
            ot_xor = ((actual_ot_id >> 16) ^ (actual_ot_id & 0xFFFF)) & 0xFFFF
            if shiny is True:
                # Solve pid_high so (ot_xor ^ pid_high ^ pid_low) < 8 while preserving pid % 25 == nat.
                found = None
                for sv in range(8):
                    for high_lo8 in range(256):
                        pid_low16 = ((high_lo8 << 8) | low_byte) & 0xFFFF
                        pid_high16 = ot_xor ^ pid_low16 ^ sv
                        cand_pid = ((pid_high16 << 16) | pid_low16) & 0xFFFFFFFF
                        if cand_pid % 25 == nat:
                            found = cand_pid
                            break
                    if found is not None:
                        break
                pid = found if found is not None else (((ot_xor ^ low_byte) << 16) | low_byte) & 0xFFFFFFFF
            elif (((actual_ot_id ^ pid) >> 16) ^ ((actual_ot_id ^ pid) & 0xFFFF)) < 8:
                h = (h + 25) if (h + 25) < (1 << 24) else (h - 25)
                pid = ((h << 8) | low_byte) & 0xFFFFFFFF

        if ability is not None:
            actual_ability = ability
        elif slot_bit == 1 and raw_abilities[1] != "NONE":
            actual_ability = raw_abilities[1]
        else:
            actual_ability = raw_abilities[0] if raw_abilities[0] != "NONE" else "NONE"

        if not is_egg:
            self.flag("FLAG_SYS_POKEMON_GET", True)
            self.dex_caught([sp_name])

        actual_hp = stats["max_hp"] if hp is None else max(0, min(stats["max_hp"], int(hp)))

        actual_shiny = ((((actual_ot_id ^ pid) >> 16) ^ ((actual_ot_id ^ pid) & 0xFFFF)) & 0xFFFF) < 8
        if shiny is not None:
            actual_shiny = bool(shiny)

        out = {
            "species": sp_name,
            "level": level,
            "max_hp": stats["max_hp"],
            "hp": actual_hp,
            "attack": stats["attack"],
            "defense": stats["defense"],
            "speed": stats["speed"],
            "sp_atk": stats["sp_atk"],
            "sp_def": stats["sp_def"],
            "type_ids": [t0, t1],
            "moves": move_pairs,
            "status": status,
            "exp": gen3_exp_for_level(sp_name, level) if exp is None else int(exp),
            "known_moves": move_names[:],
            "shiny": actual_shiny,
            "ability": actual_ability,
            "female": actual_female,
            "held_item": resolve_item(held_item) if held_item else None,
            "champion_ribbon": bool(champion_ribbon),
            "modern_fateful_encounter": bool(modern_fateful_encounter),
            "friendship": int(sp_entry.get("base_friendship", 70) if friendship is None else friendship),
            "ivs": ivs,
            "traded": bool(traded or actual_ot_id != self.data["trainer_id"] or actual_ot_name != self.data["player_name"]),
            "personality": int(pid & 0xFFFFFFFF),
            "ot_id": actual_ot_id,
            "ot_name": actual_ot_name,
            "ot_female": bool(self.data["player_female"]) if ot_female is None else bool(ot_female),
            "nickname": nickname,
            "pokeball": int(pokeball),
            "met_game": int(met_game),
            "met_place": met_place,
            "met_level": level if met_level is None else int(met_level),
            "beauty": 0,
            "is_egg": bool(is_egg),
            "egg_steps": int(egg_steps),
            "evs": evs,
            "pp_ups": ups_arr,
            "nature": int(nat % 25),
            "markings": int(markings) & 0x0F,
            "mail": mail,
            "pokerus": int(pokerus) & 0xFF,
        }
        if met_location is not None:
            out["met_location"] = int(met_location) & 0xFF
        if ribbons:
            out["ribbons"] = dict(ribbons)
        return out

    def enigma_berry(
        self,
        name: str = "NUTPEA",
        *,
        hold_effect: int = 1,
        hold_effect_param: int = 45,
        valid: bool = True,
    ):
        charmap = {" ": 0x00, "!": 0xAB, "?": 0xAC, ".": 0xAD, "-": 0xAE}
        for i, ch in enumerate("0123456789"):
            charmap[ch] = 0xA1 + i
        for i, ch in enumerate("ABCDEFGHIJKLMNOPQRSTUVWXYZ"):
            charmap[ch] = 0xBB + i
        for i, ch in enumerate("abcdefghijklmnopqrstuvwxyz"):
            charmap[ch] = 0xD5 + i
        raw = bytearray(48)
        raw[0:7] = b"\xff" * 7
        for idx, ch in enumerate(name[:6]):
            raw[idx] = charmap.get(ch, 0x00)
        raw[7] = 1
        raw[8:10] = (155).to_bytes(2, "little")
        raw[10] = 2
        raw[11] = 1
        raw[20] = 24
        raw[21:26] = bytes([10, 10, 10, 10, 10])
        raw[26] = 40
        raw[46] = int(hold_effect) & 0xFF
        raw[47] = int(hold_effect_param) & 0xFF
        chk = sum(raw) & 0xFFFFFFFF
        if not valid:
            chk ^= 0xDEAD
        self.data["enigma_berry"] = {
            "name": name[:6],
            "firmness": 1,
            "size": 155,
            "max_yield": 2,
            "min_yield": 1,
            "stage_duration": 24,
            "spicy": 10,
            "dry": 10,
            "sweet": 10,
            "bitter": 10,
            "sour": 10,
            "smoothness": 40,
            "item_effect": [0] * 18,
            "hold_effect": int(hold_effect) & 0xFF,
            "hold_effect_param": int(hold_effect_param) & 0xFF,
            "checksum": chk,
        }
        return self

    def ereader_trainer(
        self,
        rows=((129, 5, 150), (129, 5, 150), (129, 5, 150)),
        *,
        valid: bool = True,
    ):
        raw = bytearray(188)
        raw[1] = 88  # FACILITY_CLASS_YOUNGSTER
        raw[4:9] = bytes([0xBB, 0xBD, 0xBF, 0xFF, 0xFF])  # "ACE"
        for off, word in ((0x10, 1), (0x1C, 4), (0x28, 7)):
            for i in range(6):
                raw[off + 2 * i : off + 2 * i + 2] = int(word).to_bytes(2, "little")
        for slot, (sp, lv, mv) in enumerate(rows[:3]):
            p = 0x34 + slot * 0x2C
            raw[p : p + 2] = int(sp).to_bytes(2, "little")
            raw[p + 4 : p + 6] = int(mv).to_bytes(2, "little")
            raw[p + 12] = int(lv) & 0xFF
            raw[p + 32 : p + 43] = b"\xff" * 11
            raw[p + 32] = 0xBB + slot
            raw[p + 43] = 70
        chk = sum(int.from_bytes(raw[i : i + 4], "little") for i in range(0, 184, 4)) & 0xFFFFFFFF
        if not valid:
            chk ^= 0x12345678
        raw[184:188] = chk.to_bytes(4, "little")
        self.data["ereader_trainer"] = list(raw)
        return self

    def party_add(self, species: str, level: int, **kwargs):
        if len(self.data["party"]) >= 6:
            raise ValueError("party already has 6 Pokémon")
        self.data["party"].append(self._build_mon(species, level, **kwargs))
        return self

    def box_add(self, species: str, level: int, *, box: int = 0, **kwargs):
        mons = self.data["pc_boxes"][box]["mons"]
        if len(mons) >= 30:
            raise ValueError(f"PC box {box + 1} is full")
        mons.append(self._build_mon(species, level, **kwargs))
        return self

    def pc_box_add(self, box_idx: int, species: str, level: int, **kwargs):
        return self.box_add(species, level, box=box_idx, **kwargs)

    def pc_item_add(self, item: str, qty: int = 1):
        name = resolve_item(item)
        qty = int(qty)
        if qty <= 0:
            return self
        slots = self.data["pc_items"]["slots"]
        for row in slots:
            if row[0] == name:
                row[1] = min(999, row[1] + qty)
                return self
        if len(slots) >= 30:
            raise ValueError("PC item storage already has 30 stacks")
        slots.append([name, min(999, qty)])
        return self

    def set_roamer(self, species: str = "SUICUNE", level: int = 50, map_name: str = "Route1", hp: int | None = None):
        sp_name = resolve_species(species)
        _, sp_entry = _species_lookup()[0][sp_name]
        ivs = [15, 15, 15, 15, 15, 15]
        stats = calc_gen3_stats(sp_entry, level, ivs, [0] * 6, 0)
        self.data["roamer"] = {
            "species": sp_name,
            "level": int(level),
            "ivs": ivs,
            "hp": int(stats["max_hp"] if hp is None else hp),
            "personality": 0x12345678,
            "status": None,
            "active": True,
            "location": map_name,
            "history": ["", "", ""],
        }
        return self

    def champion(self, team=None, *, starter: str = "CHARMANDER"):
        starter_idx = {"BULBASAUR": 0, "SQUIRTLE": 1, "CHARMANDER": 2}[resolve_species(starter)]
        for f in CHAMPION_FLAGS:
            self.flag(f, True)
        for k, v in CHAMPION_VARS.items():
            self.var(k, v)
        self.var("VAR_STARTER_MON", starter_idx)
        self.money(250000)
        for item, qty in (("HM01", 1), ("HM02", 1), ("HM03", 1), ("HM04", 1), ("POKE_FLUTE", 1), ("VS_SEEKER", 1)):
            self.give_item(item, qty)
        chosen_team = team if team is not None else CHAMPION_DEFAULT_TEAM
        self.data["party"] = []
        for sp, lv, mvs in chosen_team:
            self.party_add(sp, lv, moves=mvs, champion_ribbon=True)
        self.data["hall_of_fame"] = [[[m["species"], m["level"]] for m in self.data["party"]]]
        self.dex_caught(kanto_150_species()[:65])
        self.position("PalletTown", 6, 8)
        return self

    def postgame(self, team=None, *, starter: str = "CHARMANDER", sapphire_done: bool = True):
        self.champion(team=team, starter=starter)
        self.enable_national_dex()
        self.var("VAR_MAP_SCENE_PALLET_TOWN_PROFESSOR_OAKS_LAB", 8)
        self.visited_towns()
        for f in (
            "FLAG_SYS_SEVII_MAP_123",
            "FLAG_SYS_SEVII_MAP_4567",
            "FLAG_WORLD_MAP_ONE_ISLAND",
            "FLAG_WORLD_MAP_TWO_ISLAND",
            "FLAG_WORLD_MAP_THREE_ISLAND",
            "FLAG_WORLD_MAP_FOUR_ISLAND",
            "FLAG_WORLD_MAP_FIVE_ISLAND",
            "FLAG_WORLD_MAP_SIX_ISLAND",
            "FLAG_WORLD_MAP_SEVEN_ISLAND",
            "FLAG_GOT_RUBY",
            "FLAG_LEARNED_GOLDEEN_NEED_LOG",
            "FLAG_HIDE_MT_EMBER_EXTERIOR_ROCKETS",
            "FLAG_RESCUED_LOSTELLE",
            "FLAG_SEVII_DETOUR_FINISHED",
        ):
            self.flag(f, True)
        self.give_item("RAINBOW_PASS", 1)
        self.give_item("HM06", 1)
        self.give_item("HM07", 1)
        self.var("VAR_MAP_SCENE_ONE_ISLAND_HARBOR", 3)
        self.var("VAR_MAP_SCENE_MT_EMBER_EXTERIOR", 2)
        if sapphire_done:
            for f in (
                "FLAG_LEARNED_YES_NAH_CHANSEY",
                "FLAG_UNLOCKED_ROCKET_WAREHOUSE",
                "FLAG_DEFEATED_ROCKETS_IN_WAREHOUSE",
                "FLAG_HIDE_FIVE_ISLAND_ROCKETS",
                "FLAG_RECOVERED_SAPPHIRE",
                "FLAG_SYS_CAN_LINK_WITH_RS",
                "FLAG_HIDE_CERULEAN_CAVE_GUARD",
                "FLAG_HIDE_LORELEI_IN_HER_HOUSE",
                "FLAG_HIDE_RUIN_VALLEY_SCIENTIST",
                "FLAG_USED_CUT_ON_RUIN_VALLEY_BRAILLE",
            ):
                self.flag(f, True)
            self.var("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 6)
            self.var("VAR_MAP_SCENE_ICEFALL_CAVE_BACK", 1)
            self.var("VAR_MAP_SCENE_ROCKET_WAREHOUSE", 1)
        else:
            self.var("VAR_MAP_SCENE_ONE_ISLAND_POKEMON_CENTER_1F", 5)
        return self

    def write(self, path: str | Path) -> Path:
        out = Path(path)
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(self.data, indent=2) + "\n")
        return out


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("-o", "--output", type=Path, required=True)
    ap.add_argument("--preset", choices=("champion", "postgame"), default=None)
    ap.add_argument("--party", action="append", default=[], help="SPECIES:LEVEL[:MOVE1,MOVE2,...]")
    ap.add_argument("--money", type=int, default=None)
    ap.add_argument("--coins", type=int, default=None)
    ap.add_argument("--flag", action="append", default=[])
    ap.add_argument("--var", action="append", default=[], help="VAR_NAME=VALUE")
    ap.add_argument("--item", action="append", default=[], help="ITEM[:QTY]")
    ap.add_argument("--map", dest="map_spec", default=None, help="MapName:X,Y")
    ap.add_argument("--dex-kanto", action="store_true")
    ap.add_argument("--dex-national", action="store_true")
    ap.add_argument("--female", action="store_true", help="Set protagonist gender to FEMALE (Leaf)")
    args = ap.parse_args()

    sb = SaveBuilder(player_female=args.female)
    if args.preset == "champion":
        sb.champion()
    elif args.preset == "postgame":
        sb.postgame()
    if args.female:
        sb.female(True)
    if args.party:
        sb.data["party"] = []
        for spec in args.party:
            parts = spec.split(":")
            sp, lv = parts[0], int(parts[1])
            mvs = parts[2].split(",") if len(parts) > 2 and parts[2] else None
            sb.party_add(sp, lv, moves=mvs)
    if args.money is not None:
        sb.money(args.money)
    if args.coins is not None:
        sb.coins(args.coins)
    for f in args.flag:
        sb.flag(f, True)
    for v in args.var:
        k, val = v.split("=", 1)
        sb.var(k, int(val, 0))
    for it in args.item:
        if ":" in it:
            name, q = it.split(":", 1)
            sb.give_item(name, int(q))
        else:
            sb.give_item(it, 1)
    if args.dex_kanto:
        sb.dex_kanto_complete()
    if args.dex_national:
        sb.dex_national_complete()
    if args.map_spec:
        mname, coords = args.map_spec.split(":", 1)
        x_s, y_s = coords.split(",", 1)
        sb.position(mname, int(x_s), int(y_s))
    sb.write(args.output)
    print(f"Wrote {args.output} ({args.output.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
