#!/usr/bin/env python3
"""Compile the pinned original rule and print compact regression fingerprints."""
import argparse
import subprocess
import tempfile
from pathlib import Path
from PIL import Image

HEADER = r'''
#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;
enum { SPECIES_CASTFORM=385, ABILITY_FORECAST=59, TYPE_NORMAL=0, TYPE_FIRE=10,
 TYPE_WATER=11, TYPE_ICE=15, CASTFORM_NO_CHANGE=0, CASTFORM_TO_NORMAL=1,
 CASTFORM_TO_FIRE=2, CASTFORM_TO_WATER=3, CASTFORM_TO_ICE=4,
 B_WEATHER_RAIN=7, B_WEATHER_SUN=0x60, B_WEATHER_HAIL=0x80 };
struct {uint16_t species,hp;u8 ability,type1,type2;} gBattleMons[4];
static unsigned gBattleWeather, weather_effect;
#define WEATHER_HAS_EFFECT weather_effect
#define IS_BATTLER_OF_TYPE(b,t) (gBattleMons[b].type1==(t)||gBattleMons[b].type2==(t))
#define SET_BATTLER_TYPE(b,t) (gBattleMons[b].type1=gBattleMons[b].type2=(t))
'''
MAIN = r'''
int main(void) {
 uint64_t hash=UINT64_C(14695981039346656037);
 unsigned types[]={0,10,11,15,1};
 for(unsigned eligible=0;eligible<2;eligible++)for(weather_effect=0;weather_effect<2;weather_effect++)
 for(gBattleWeather=0;gBattleWeather<256;gBattleWeather++)for(unsigned a=0;a<5;a++)for(unsigned b=0;b<5;b++) {
  gBattleMons[0].species=eligible?SPECIES_CASTFORM:0;gBattleMons[0].ability=ABILITY_FORECAST;
  gBattleMons[0].hp=1;gBattleMons[0].type1=types[a];gBattleMons[0].type2=types[b];
  unsigned result=CastformDataTypeChange(0);
  unsigned bytes[]={result,gBattleMons[0].type1,gBattleMons[0].type2};
  for(unsigned i=0;i<3;i++)hash=(hash^bytes[i])*UINT64_C(1099511628211);
 }
 printf("rule fingerprint: 0x%016llx\n",(unsigned long long)hash);
}
'''


def fnv(data):
    h = 14695981039346656037
    for b in data:
        h = ((h ^ b) * 1099511628211) & ((1 << 64) - 1)
    return h


def main():
    p = argparse.ArgumentParser()
    p.add_argument("source", type=Path)
    root = p.parse_args().source
    text = (root / "src/battle_util.c").read_text()
    rule = text[text.index("u8 CastformDataTypeChange("):text.index("u8 AbilityBattleEffects(")]
    with tempfile.TemporaryDirectory(prefix="castform-original-") as tmp:
        source, exe = Path(tmp)/"rule.c", Path(tmp)/"rule"
        source.write_text(HEADER + rule + MAIN)
        subprocess.run(["cc", "-std=c99", "-O2", str(source), "-o", str(exe)], check=True)
        subprocess.run([str(exe)], check=True)
    hashes=[]
    for form in ("normal", "sunny", "rainy", "snowy"):
        base=root/"graphics/pokemon/castform"/form
        for face in ("front", "back"):
            im=Image.open(base/f"{face}.png")
            for color in ("normal", "shiny"):
                pal=[tuple(map(int,row.split())) for row in (base/f"{color}.pal").read_text().splitlines()[3:19]]
                rgba=bytearray()
                for idx in im.tobytes():
                    rgba.extend(((v>>3)<<3)|((v>>3)>>2) for v in pal[idx])
                    rgba.append(255 if idx else 0)
                hashes.append(f"0x{fnv(rgba):016x}")
    print("picture fingerprints:",", ".join(hashes))


if __name__=="__main__":main()
