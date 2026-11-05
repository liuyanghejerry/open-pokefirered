#!/usr/bin/env python3
"""Original CreateBattleTowerMon/stat/Deoxys functions over native source tables.

Storage I/O and CreateMon's unrelated metadata/encryption are host adapters.
Original functions calculate both initial and final stats, levels, nature and
move PP. This is not a whole encrypted Pokemon/ARM battle emulator.
"""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile
from reproduce_battle_tower_pokemon_original import body

ROOT = Path(__file__).resolve().parents[2]


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference",type=Path)
    parser.add_argument("--output",type=Path,default=ROOT/"assets/battle_tower_stats_native")
    args=parser.parse_args();source=(args.reference/"src/pokemon.c").read_text()
    header=(args.reference/"include/pokemon.h").read_text()
    species_source=(args.reference/"src/data/pokemon/species_info.h").read_text()
    fields=["baseHP","baseAttack","baseDefense","baseSpeed","baseSpAttack","baseSpDefense","growthRate"]
    rows=["[SPECIES_NONE]={0}"];ids=["SPECIES_NONE"]
    for match in re.finditer(r"\[(SPECIES_\w+)\]\s*=\s*\{([^{}]*(?:\{[^{}]*\}[^{}]*)*)\}",species_source):
        name,raw=match.groups();values=[]
        for field in fields:
            value=re.search(r"\."+field+r"\s*=\s*([^,]+)",raw)
            if value is None:break
            values.append(value.group(1))
        if len(values)!=len(fields):continue
        rows.append("["+name+"]={"+",".join(values)+"}");ids.append(name)
    assert len(ids)==387,len(ids)
    moves=[]
    for name,raw in re.findall(r"\[(MOVE_\w+)\]\s*=\s*\{([^{}]*)\}",(args.reference/"src/data/battle_moves.h").read_text()):
        pp=re.search(r"\.pp\s*=\s*(\d+)",raw)
        if pp:moves.append("["+name+"]={"+pp.group(1)+"}")
    assert len(moves)==355,len(moves)
    names=["CreateBattleTowerMon","SetMonMoveSlot","CalculateMonStats","GetLevelFromMonExp","GetNature","ModifyStatByNature","GetDeoxysStat"]
    functions={name:body(source,r"^(?:static )?(?:void|u8|u16) "+name+r"\([^\n]*\)\s*\{") for name in names}
    macro=source[source.index("#define CALC_STAT("):source.index("void CalculateMonStats(")]
    nature=body(source,r"^static const s8 sNatureStatTable[^\n]*\s*=\s*\{")+";"
    deoxys=body(source,r"^static const u16 sDeoxysBaseStats\[\]\s*=\s*\{")+";"
    record=body(header,r"^struct BattleTowerPokemon\s*\{")+";"
    harness=r'''
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "constants/pokemon.h"
#include "constants/species.h"
#include "constants/moves.h"
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef int32_t s32;typedef int8_t s8;
#define TRUE 1
#define MAX_MON_MOVES 4
#define POKEMON_NAME_LENGTH 10
#define MAX_LEVEL 100
#define BATTLE_TYPE_LINK_IN_BATTLE 1
u32 gBattleTypeFlags;
struct {s32 levelUpHP;} gBattleScripting;
struct Pokemon {u32 value[100];u8 level;u8 nickname[10];};
struct Species {u8 baseHP,baseAttack,baseDefense,baseSpeed,baseSpAttack,baseSpDefense,growthRate;};
'''
    harness+="static const struct Species gSpeciesInfo[NUM_SPECIES+1]={"+",".join(rows)+"};\n"
    harness+="static const u16 speciesIds[]={"+",".join(ids)+"};\n"
    harness+="static const struct {u8 pp;} gBattleMoves[MOVES_COUNT]={"+",".join(moves)+"};\n"
    harness+=record+"\n"+nature+"\n"+deoxys+"\n"+(args.reference/"src/data/pokemon/experience_tables.h").read_text()
    harness+=r'''
static u16 GetDeoxysStat(struct Pokemon *,s32);
static u16 ModifyStatByNature(u8,u16,u8);
static u8 GetLevelFromMonExp(struct Pokemon *);
u8 GetNature(struct Pokemon *);
void CalculateMonStats(struct Pokemon *);
void SetMonMoveSlot(struct Pokemon *,u16,u8);
u32 GetMonData(struct Pokemon *m,s32 field,void *unused) {
    (void)unused;
    if(field>=MON_DATA_ATK && field<=MON_DATA_SPDEF) {
        u16 n=GetDeoxysStat(m,field-MON_DATA_ATK+STAT_ATK);if(n)return n;
    }
    return m->value[field];
}
void SetMonData(struct Pokemon *m,s32 field,const void *raw) {
    const u8 *p=raw;unsigned width=1;
    if(field==MON_DATA_NICKNAME){memcpy(m->nickname,p,10);return;}
    if(field==MON_DATA_PERSONALITY||field==MON_DATA_OT_ID||field==MON_DATA_EXP)width=4;
    if(field==MON_DATA_HELD_ITEM||field==MON_DATA_SPECIES||(field>=MON_DATA_MOVE1&&field<=MON_DATA_MOVE4)||(field>=MON_DATA_HP&&field<=MON_DATA_SPDEF))width=2;
    u32 n=0;for(unsigned i=0;i<width;++i)n|=(u32)p[i]<<(8*i);m->value[field]=n;
    if(field==MON_DATA_LEVEL)m->level=n;
}
void CreateMon(struct Pokemon *m,u16 species,u8 level,u8 fixedIV,u8 fixed,u32 personality,u8 otType,u32 otId) {
    if(fixedIV||!fixed||otType!=OT_ID_PRESET)abort();
    memset(m,0,sizeof(*m));m->value[MON_DATA_SPECIES]=species;
    m->value[MON_DATA_PERSONALITY]=personality;m->value[MON_DATA_OT_ID]=otId;
    m->value[MON_DATA_EXP]=gExperienceTables[gSpeciesInfo[species].growthRate][level];
    m->level=level;m->value[MON_DATA_LEVEL]=level;CalculateMonStats(m);
}
'''
    harness+=macro+"\n"+"\n".join(functions.values())
    harness+=r'''
void byte(unsigned n){putchar(n&255);}void half(unsigned n){byte(n);byte(n>>8);}void word(u32 n){half(n);half(n>>16);}
int main(int argc,char **argv) {
    if(argc!=2)return 1;
    FILE *exp=fopen(argv[1],"wb");if(!exp)return 2;fwrite(gExperienceTables,1,sizeof(gExperienceTables),exp);fclose(exp);
    const unsigned levels[]={0,1,5,50,100};
    unsigned count=sizeof(speciesIds)/sizeof(speciesIds[0])*25*5*2;
    fwrite("BTS1",1,4,stdout);word(count);
    for(unsigned s=0;s<sizeof(speciesIds)/sizeof(speciesIds[0]);++s)
    for(unsigned nature=0;nature<25;++nature)for(unsigned l=0;l<5;++l)for(unsigned profile=0;profile<2;++profile) {
        struct BattleTowerPokemon src={0};struct Pokemon mon;
        src.species=speciesIds[s];src.level=levels[l];src.personality=0x12345678/25*25+nature;src.otId=0x12345678;
        src.moves[0]=MOVE_TACKLE;src.moves[1]=MOVE_GROWL;src.moves[2]=MOVE_SURF;src.moves[3]=MOVE_NONE;
        src.ppBonuses=profile?255:0;src.heldItem=profile?200:0;src.friendship=profile?255:0;
        src.hpEV=src.attackEV=src.defenseEV=src.speedEV=src.spAttackEV=src.spDefenseEV=profile?255:0;
        src.hpIV=src.attackIV=src.defenseIV=src.speedIV=src.spAttackIV=src.spDefenseIV=profile?31:0;
        src.abilityNum=1-(src.personality&1);
        const u8 nick[11]={0xfc,0x15,0xbb,255,0xbc,0,0xfd,0xfe,0xfa,0x16,0x7e};memcpy(src.nickname,nick,11);
        CreateBattleTowerMon(&mon,&src);fwrite(&src,1,sizeof(src),stdout);
        byte(mon.level);word(mon.value[MON_DATA_EXP]);
        half(mon.value[MON_DATA_MAX_HP]);for(unsigned i=0;i<5;++i)half(mon.value[MON_DATA_ATK+i]);half(mon.value[MON_DATA_HP]);
        half(GetMonData(&mon,MON_DATA_MAX_HP,NULL));for(unsigned i=0;i<5;++i)half(GetMonData(&mon,MON_DATA_ATK+i,NULL));
        for(unsigned i=0;i<4;++i)byte(mon.value[MON_DATA_PP1+i]);byte(mon.value[MON_DATA_ABILITY_NUM]);byte(mon.value[MON_DATA_FRIENDSHIP]);
        for(unsigned i=0;i<6;++i)byte(mon.value[MON_DATA_HP_IV+i]);for(unsigned i=0;i<6;++i)byte(mon.value[MON_DATA_HP_EV+i]);fwrite(mon.nickname,1,10,stdout);
    }
    return ferror(stdout);
}
'''
    args.output.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory() as directory:
        c=Path(directory)/"oracle.c";binary=Path(directory)/"oracle";c.write_text(harness)
        subprocess.run(["cc","-std=c11","-O2","-I",str(args.reference/"include"),str(c),"-o",str(binary)],check=True)
        raw=subprocess.check_output([str(binary),str(args.output/"experience.bin")])
    count=int.from_bytes(raw[4:8],"little");assert count==96750 and len(raw)==8+count*103,(count,len(raw))
    compressed=gzip.compress(raw,mtime=0);(args.output/"cases.bin.gz").write_bytes(compressed)
    sha=lambda value:hashlib.sha256(value).hexdigest()
    provenance={"reference_commit":subprocess.check_output(["git","rev-parse","HEAD"],cwd=args.reference,text=True).strip(),
        "sources":{name:sha((args.reference/name).read_bytes()) for name in ["src/pokemon.c","include/pokemon.h","include/constants/pokemon.h","include/constants/species.h","src/data/pokemon/species_info.h","src/data/pokemon/experience_tables.h","src/data/battle_moves.h"]},
        "functions":{name:sha(value.encode()) for name,value in functions.items()},"cases":count,"species":387,"natures":25,"levels":[0,1,5,50,100],"profiles":2,
        "raw_sha256":sha(raw),"compressed_sha256":sha(compressed),"experience_sha256":sha((args.output/"experience.bin").read_bytes()),
        "scope":"Original final and initial CalculateMonStats, GetLevelFromMonExp, nature including unpatched u16 arithmetic, FireRed Deoxys getter, SetMonMoveSlot and CreateBattleTowerMon. Native source tables. Metadata/encryption/CreateMon wrapper I/O are adapters; no battle/field callback claim."}
    (args.output/"provenance.json").write_text(json.dumps(provenance,indent=2)+"\n");print(json.dumps(provenance))


if __name__=="__main__":main()
