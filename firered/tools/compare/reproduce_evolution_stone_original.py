#!/usr/bin/env python3
"""Execute original stone eligibility, Party descriptions and can't-evolve PSA tasks."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

from reproduce_tm_field_context_original import COMMIT, function
from reproduce_tm_learning_tasks_original import FACADE


def read_original(root, name):
    data = (root / name).read_bytes()
    if data != subprocess.check_output(["git", "show", f"{COMMIT}:{name}"], cwd=root):
        raise ValueError(f"Modified original source: {name}")
    return data


def execute(directory, source):
    (directory / "host-oracle.c").write_text(source)
    with tempfile.TemporaryDirectory(prefix="stone-original-c-") as tmp:
        exe = Path(tmp) / "oracle"
        subprocess.run(["cc", "-std=c99", "-O2", str(directory / "host-oracle.c"), "-o", str(exe)], check=True)
        rows = json.loads(subprocess.check_output([str(exe)]))
    (directory / "cases.json").write_text(json.dumps(rows, separators=(",", ":")) + "\n")
    return len(rows)


def parent(root, output):
    directory = output / "parent"
    directory.mkdir(exist_ok=True)
    source = read_original(root, "src/pokemon_special_anim.c")
    constants = read_original(root, "include/constants/pokemon_special_anim.h")
    names = ["SetUseItemAnimCallback", "Task_EvoStone_CantEvolve", "Task_CleanUp"]
    (directory / "original-functions.c").write_text("\n\n".join(function(source.decode(), n) for n in names) + "\n")
    (directory / "original-constants.h").write_bytes(constants)
    head = FACADE.split('#include "original-functions.c"')[0]
    replacements = [
        ("#define B_BUTTON 2", "#define A_BUTTON 1\n#define B_BUTTON 2\n#define JOY_HELD(n) (held&(n))"),
        ("int cancelDisabled,field_00a4,itemId,animType;", "int cancelDisabled,field_00a4,itemId,animType,closeness;"),
        ("sCancelDisabled,keys,bits", "sCancelDisabled,keys,held,bits"),
        ("if(n!=3)", "if(n!=0)"),
        ("{emit(1);}", "{emit(end==16?6:1);}"),
        ("PSA_ShowMessageWindow(void){emit(2);}", "PSA_ShowMessageWindow(void){emit(4);}"),
        ("PSA_PrintMessage(int id){emit(100+id);}", "PSA_PrintMessage(int id){if(id!=PSA_TEXT_HUH)__builtin_trap();emit(5);}"),
        ("PSA_IsMessagePrintTaskActive(void){return query(2);}", "PSA_IsMessagePrintTaskActive(void){return query(5);}"),
        ("emit(10);", "emit(8);"),
        ("emit(work.cancelDisabled?13:12);", "emit(9);"),
    ]
    for old, new in replacements:
        if head.count(old) != 1:
            raise ValueError(f"Changed facade anchor: {old}")
        head = head.replace(old, new)
    extra = r'''
static void Task_EvoStone_CantEvolve(u8);
static void PSA_SetUpZoomAnim(u8 n){emit(10+n);}
static void PSA_SetUpItemUseOnMonAnim(int item,int close,int yes){
 if(item!=work.itemId || close!=work.closeness || yes!=FALSE)__builtin_trap();emit(2);
}
static int PSA_IsItemUseOnMonAnimActive(void){return query(4);}
#include "original-functions.c"
int main(void){TaskFunc funcs[]={Task_EvoStone_CantEvolve,Task_CleanUp};int states[]={10,2};int masks[]={0,1,2,4,8,16,32};int first=1;
 puts("[");for(int t=0;t<2;t++)for(int state=0;state<states[t];state++)for(int cancel=0;cancel<2;cancel++)for(keys=0;keys<4;keys++)for(held=0;held<4;held++)for(int c=0;c<4;c++)for(int m=0;m<7;m++){
 work.state=state;work.delayTimer=31;work.cancelDisabled=cancel;work.field_00a4=0;work.itemId=93;work.closeness=c;bits=masks[m];gPaletteFade.active=(bits>>1)&1;gTasks[0].func=funcs[t];logn=0;funcs[t](0);
 printf("%s[%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,%d,[",first?"":",\n",t,state,cancel,keys,held,c,bits,gTasks[0].func==Task_CleanUp,work.state,work.delayTimer,work.cancelDisabled);first=0;
 for(int i=0;i<logn;i++)printf("%s%d",i?",":"",logs[i]);printf("]]");}puts("\n]");}
'''
    count = execute(directory, head + extra)
    return {"functions": names, "cases": count, "source_sha256": hashlib.sha256(source).hexdigest(),
            "constants_sha256": hashlib.sha256(constants).hexdigest(),
            "scope": "Original parent state transitions, held/new keys and ordered service effects. Loading, allocation, video, child animation and audio are service boundaries."}


def targets(root, output):
    directory = output / "targets"
    directory.mkdir(exist_ok=True)
    hashes = {}
    for name in ["pokemon", "species", "items", "hold_effects", "pokedex"]:
        path = "include/constants/" + name + ".h"
        data = read_original(root, path)
        (directory / (name + ".h")).write_bytes(data)
        hashes[path] = hashlib.sha256(data).hexdigest()
    sources = {}
    for name in ["src/pokemon.c", "src/party_menu.c", "src/data/pokemon/evolution.h"]:
        data = read_original(root, name)
        sources[name] = data.decode()
        hashes[name] = hashlib.sha256(data).hexdigest()
    (directory / "evolution.h").write_text(sources["src/data/pokemon/evolution.h"])
    functions = function(sources["src/pokemon.c"], "GetEvolutionTargetSpecies")
    names = ["MonCanEvolve", "DisplayPartyPokemonDataForMoveTutorOrEvolutionItem"]
    functions += "\n\n" + "\n\n".join(function(sources["src/party_menu.c"], n) for n in names)
    (directory / "original-functions.c").write_text(functions + "\n")
    facade = r'''
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int bool8;
#define FALSE 0
#define TRUE 1
#include "pokemon.h"
#include "species.h"
#include "items.h"
#include "hold_effects.h"
#include "pokedex.h"
struct Evolution {u16 method,param,targetSpecies;};
#include "evolution.h"
struct Pokemon {u16 species,held;u8 egg;};
static struct Pokemon gPlayerParty[6];
static struct {int action,slotId;} gPartyMenu;
static struct {struct {u8 holdEffect;} enigmaBerry;} save,*gSaveBlock1Ptr=&save;
static int national,description;static u16 gSpecialVar_ItemId,gSpecialVar_Result,gSpecialVar_0x8005;
static u32 GetMonData(struct Pokemon *p,int key,...){switch(key){
 case MON_DATA_SPECIES:return p->species;case MON_DATA_HELD_ITEM:return p->held;case MON_DATA_IS_EGG:return p->egg;
 case MON_DATA_PERSONALITY:case MON_DATA_BEAUTY:return 0;default:__builtin_trap();}}
static void SetMonData(struct Pokemon*p,int key,void*value){__builtin_trap();}
static int ItemId_GetHoldEffect(int item){return item==ITEM_EVERSTONE?HOLD_EFFECT_PREVENT_EVOLVE:0;}
static int IsNationalPokedexEnabled(void){return national;}
#define PARTY_ACTION_MOVE_TUTOR 1000
#define PARTY_ACTION_USE_ITEM 1001
#define TUTOR_MOVE_COUNT 15
#define PARTYBOX_DESC_NO_USE 1002
static int CheckIfItemIsTMHMOrEvolutionStone(int item){return 2;}
static void DisplayPartyPokemonDataToTeachMove(int slot,int item,int move){__builtin_trap();}
static void DisplayPartyPokemonDescriptionData(int slot,int desc){if(desc!=PARTYBOX_DESC_NO_USE)__builtin_trap();description=1;}
#include "original-functions.c"
int main(void){int stones[]={ITEM_SUN_STONE,ITEM_MOON_STONE,ITEM_FIRE_STONE,ITEM_THUNDER_STONE,ITEM_WATER_STONE,ITEM_LEAF_STONE};int first=1;
 gPartyMenu.action=PARTY_ACTION_USE_ITEM;puts("[");
 for(int species=1;species<NUM_SPECIES;species++){if(species>=SPECIES_OLD_UNOWN_B&&species<=SPECIES_OLD_UNOWN_Z)continue;
 for(int item=0;item<6;item++)for(int held=0;held<2;held++)for(int egg=0;egg<2;egg++)for(national=0;national<2;national++){
 gPlayerParty[0]=(struct Pokemon){species,held?ITEM_EVERSTONE:ITEM_NONE,egg};gSpecialVar_ItemId=stones[item];
 int use=GetEvolutionTargetSpecies(gPlayerParty,EVO_MODE_ITEM_USE,gSpecialVar_ItemId);
 int check=GetEvolutionTargetSpecies(gPlayerParty,EVO_MODE_ITEM_CHECK,gSpecialVar_ItemId);
 int allowed=MonCanEvolve();description=0;int result=DisplayPartyPokemonDataForMoveTutorOrEvolutionItem(0);
 if(result!=description)__builtin_trap();
 printf("%s[%d,%d,%d,%d,%d,%d,%d,%d,%d]",first?"":",\n",species,stones[item],held,egg,national,use,check,allowed,description);first=0;
 }}puts("\n]");}
'''
    count = execute(directory, facade)
    return {"functions": ["GetEvolutionTargetSpecies", *names], "cases": count, "source_sha256": hashes,
            "scope": "386 native species, six stones, no held item/Everstone, egg display and both National Dex states. Only ITEM_USE/CHECK are called; custom Enigma Berry effects and other evolution modes are not covered."}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--decomp", type=Path, default=Path("/tmp/open-pokefirered-audit-reference"))
    parser.add_argument("--out", type=Path, default=Path(__file__).resolve().parents[2] / "assets/evolution_stone_native")
    args = parser.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    manifest = {"upstream_commit": COMMIT, "parent": parent(args.decomp, args.out), "targets": targets(args.decomp, args.out)}
    (args.out / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print({name: manifest[name]["cases"] for name in ["parent", "targets"]})


if __name__ == "__main__":
    main()
