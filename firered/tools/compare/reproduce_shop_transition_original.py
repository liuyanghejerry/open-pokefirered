#!/usr/bin/env python3
"""Execute fixed upstream shop callbacks and palette functions with host I/O.

No-delay DMA host; normal indoor weather; allocation succeeds. This does not
claim hardware/OAM or fault-injection fidelity. Paths and source hashes persist.
"""
import hashlib,json,re,subprocess
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
REF=Path('/tmp/open-pokefirered-audit-reference')
OUT=ROOT/'assets/shop_transition_native'
REV='037335f4c725d7c9aecdac87066f2002b4bd7e14'
assert subprocess.check_output(['git','-C',str(REF),'rev-parse','HEAD'],text=True).strip()==REV
def function(path,name):
    text=(REF/path).read_text()
    m=re.search(r'^[^\n;]*\b'+name+r'\([^;]*?\)\n\{',text,re.M)
    assert m,name
    i=m.end();depth=1
    while depth:
        depth+=(text[i]=='{')-(text[i]=='}');i+=1
    return text[m.start():i]+'\n'
groups=[('src/blend_palette.c',['BlendPalette']),('src/palette.c',
    ['IsSoftwarePaletteFadeFinishing','UpdateNormalPaletteFade','UpdatePaletteFade','BeginNormalPaletteFade','TransferPlttBuffer','BlendPalettes']),
    ('src/shop.c',['Task_HandleShopMenuBuy','Task_HandleShopMenuSell','Task_GoToBuyOrSellMenu',
        'CB2_InitBuyMenu','CB2_BuyMenu','VBlankCB_BuyMenu','Task_BuyMenu','ExitBuyMenu','Task_ExitBuyMenu'])]
manifest={'revision':REV,'functions':[]}
parts=[]
for path,names in groups:
    for name in names:
        src=function(path,name)
        (OUT/(name+'.inc')).write_text(src)
        manifest['functions'].append({'source':path,'name':name,'sha256':hashlib.sha256(src.encode()).hexdigest()})
        parts.append(src)
# Original task-pointer u32 cast is 32-bit GBA-specific. The sole host source
# adaptation preserves pointer width on Linux; stored original .inc is exact.
palette='\n'.join(parts[:7])
shop='\n'.join(parts[7:]).replace('(u32)CB2_','(uintptr_t)CB2_')
unit=(OUT/'host-prefix.h').read_text()+palette+(OUT/'shop-host.h').read_text()+shop+(OUT/'driver.c').read_text()
unit=unit.replace('static void BlendPalette(u16,u16,u8,u16);','void BlendPalette(u16,u16,u8,u16);')
(OUT/'oracle.c').write_text(unit)
subprocess.run(['cc','-std=c11','-O0','-fno-strict-aliasing',str(OUT/'oracle.c'),'-o','/tmp/firered-shop-transition-oracle'],check=True)
result=subprocess.check_output(['/tmp/firered-shop-transition-oracle'])
(OUT/'cases.csv').write_bytes(result)
manifest['cases_sha256']=hashlib.sha256(result).hexdigest()
(OUT/'provenance.json').write_text(json.dumps(manifest,indent=2)+'\n')
print(len(result.splitlines())-1,'original callback frames')
