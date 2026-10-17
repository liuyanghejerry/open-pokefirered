#!/usr/bin/env python3
"""Copy the native credits closing tilemaps from a local pret/pokefirered tree."""
import argparse
from pathlib import Path

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--ref',type=Path,required=True)
    parser.add_argument('--output',type=Path,default=Path(__file__).resolve().parents[1]/'assets')
    args=parser.parse_args()
    for name,count in [('the_end',14),('copyright',77)]:
        raw=(args.ref/'graphics/credits'/f'{name}.bin').read_bytes()
        if len(raw)!=2048 or any((int.from_bytes(raw[i:i+2],'little')&1023)>=count for i in range(0,len(raw),2)):
            raise ValueError(f'{name}: unexpected native tilemap')
        args.output.mkdir(parents=True,exist_ok=True)
        (args.output/f'credits_{name}_map.bin').write_bytes(raw)

if __name__=='__main__':main()
