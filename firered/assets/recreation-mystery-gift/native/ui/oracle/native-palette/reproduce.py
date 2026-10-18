#!/usr/bin/env python3
"""Instrument API boundaries around unchanged original palette C bodies.

Wrapper instrumentation records top-level palette commands and C observations.
Nested Begin->Update is deliberately not replayed twice. Original CSV must be
byte-identical, proving instrumentation did not alter the control trace.
"""
from pathlib import Path
import argparse,hashlib,json,subprocess
ORACLE=Path(__file__).resolve().parent
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--output',type=Path,required=True)
args=parser.parse_args()
HERE=args.output.resolve()
if HERE==ORACLE or ORACLE in HERE.parents:raise ValueError('output must be outside preserved fixtures')
HERE.mkdir(parents=True,exist_ok=True)
source=(ORACLE/'oracle.c').read_text()
expected_sha='4667e1e36ed8f7b13476d3df65147b918b04996101006fd83c0c37405c870258'
assert hashlib.sha256(source.encode()).hexdigest()==expected_sha
prototypes='''
static unsigned h_palette_call_depth;
u8 UpdatePaletteFade(void);
bool8 BeginNormalPaletteFade(u32,s8,u8,u8,u16);
void LoadPalette(const void*,u16,u16);
void TransferPlttBuffer(void);
static uint64_t palette_hash(const u16 *bank) {
    uint64_t hash=UINT64_C(0xcbf29ce484222325);
    for(unsigned i=0;i<512;i++)for(unsigned shift=0;shift<16;shift+=8){hash^=(bank[i]>>shift)&255;hash*=UINT64_C(0x100000001b3);}
    return hash;
}
'''
# Rename definitions only. Calls inside original Begin continue through the
# wrapper, whose depth counter prevents duplicate top-level command replay.
for signature in ['u8 UpdatePaletteFade(void)','bool8 BeginNormalPaletteFade(u32 selectedPalettes, s8 delay, u8 startY, u8 targetY, u16 blendColor)','void TransferPlttBuffer(void)','void LoadPalette(const void *src, u16 offset, u16 size)']:
    name=signature.split('(')[0].split()[-1]
    assert source.count(signature+'\n{')==1,signature
    source=source.replace(signature+'\n{',signature.replace(name,'Original_'+name,1)+'\n{',1)
at=source.index('static bool8 IsSoftwarePaletteFadeFinishing(void)\n{')
source=source[:at]+prototypes+source[at:]
wrappers=r'''
u8 UpdatePaletteFade(void){
    if(h_palette_call_depth==0)fprintf(stderr,"{\"op\":\"update\"}\n");
    h_palette_call_depth++;u8 result=Original_UpdatePaletteFade();h_palette_call_depth--;return result;
}
bool8 BeginNormalPaletteFade(u32 selected,s8 delay,u8 start,u8 target,u16 color){
    if(h_palette_call_depth==0)fprintf(stderr,"{\"op\":\"begin\",\"selected\":%u,\"delay\":%d,\"start\":%u,\"target\":%u,\"color\":%u}\n",selected,delay,start,target,color);
    h_palette_call_depth++;bool8 result=Original_BeginNormalPaletteFade(selected,delay,start,target,color);h_palette_call_depth--;return result;
}
void TransferPlttBuffer(void){
    if(h_palette_call_depth==0)fprintf(stderr,"{\"op\":\"transfer\"}\n");
    h_palette_call_depth++;Original_TransferPlttBuffer();h_palette_call_depth--;
}
void LoadPalette(const void *src,u16 offset,u16 size){
    if(h_palette_call_depth==0){fprintf(stderr,"{\"op\":\"load\",\"offset\":%u,\"bytes\":\"",offset);for(unsigned i=0;i<size;i++)fprintf(stderr,"%02x",((const u8*)src)[i]);fprintf(stderr,"\"}\n");}
    h_palette_call_depth++;Original_LoadPalette(src,offset,size);h_palette_call_depth--;
}
'''
at=source.index('#define MAX_DMA_REQUESTS')
source=source[:at]+wrappers+source[at:]
# External test harness Reset and observations are not original algorithm bodies.
source=source.replace('static void reset(void){','static void base_reset(void){',1)
at=source.index('static unsigned queued(void)')
reset=r'''
static void reset(void){base_reset();fprintf(stderr,"{\"op\":\"reset\",\"bank\":\"");for(unsigned i=0;i<512;i++)fprintf(stderr,"%02x%02x",gPlttBufferUnfaded[i]&255,gPlttBufferUnfaded[i]>>8);fprintf(stderr,"\"}\n");}
'''
source=source[:at]+reset+source[at:]
source=source.replace('static void row(const char*name,const char*stage,unsigned before){','static void base_row(const char*name,const char*stage,unsigned before){',1)
at=source.index('static void frame(const char*name,int hold_dma)')
observation=r'''
static void row(const char*name,const char*stage,unsigned before){
    base_row(name,stage,before);
    // Follow explicit leaf changes (e.g. main's transfer-disabled test), without
    // treating those as palette-algorithm outputs inferred from active state.
    fprintf(stderr,"{\"op\":\"observe\",\"case\":\"%s\",\"frame\":%u,\"stage\":\"%s\",\"active\":%u,\"y\":%u,\"obj\":%u,\"pending\":%u,\"finishing\":%u,\"finish_count\":%u,\"disabled\":%u,\"unfaded_hash\":\"%016llx\",\"faded_hash\":\"%016llx\",\"hardware_hash\":\"%016llx\"}\n",name,h_tick,stage,gPaletteFade.active,gPaletteFade.y,gPaletteFade.objPaletteToggle,sPlttBufferTransferPending,gPaletteFade.softwareFadeFinishing,gPaletteFade.softwareFadeFinishingCounter,gPaletteFade.bufferTransferDisabled,(unsigned long long)palette_hash(gPlttBufferUnfaded),(unsigned long long)palette_hash(gPlttBufferFaded),(unsigned long long)palette_hash(h_pltt));
}
'''
source=source[:at]+observation+source[at:]
# Host harness writes this state directly; record it as a command at exactly
# that boundary instead of smuggling it through a synthesized timed update.
source=source.replace('gPaletteFade.bufferTransferDisabled=1;h_events[0]=0;', 'gPaletteFade.bufferTransferDisabled=1;fprintf(stderr,"{\\\"op\\\":\\\"disabled\\\",\\\"value\\\":true}\\n");h_events[0]=0;')
source=source.replace('gPaletteFade.bufferTransferDisabled=0;VBlankCB_MysteryGiftEReader();', 'gPaletteFade.bufferTransferDisabled=0;fprintf(stderr,"{\\\"op\\\":\\\"disabled\\\",\\\"value\\\":false}\\n");VBlankCB_MysteryGiftEReader();')
# Case3 writes the transfer gate directly; reset wrappers preserve that leaf.
source=source.replace('gPaletteFade.bufferTransferDisabled = TRUE;', 'gPaletteFade.bufferTransferDisabled = TRUE;fprintf(stderr,"{\\\"op\\\":\\\"disabled\\\",\\\"value\\\":true}\\n");')
source=source.replace('gPaletteFade.bufferTransferDisabled = FALSE;\n            CreateCardSprites();', 'gPaletteFade.bufferTransferDisabled = FALSE;fprintf(stderr,"{\\\"op\\\":\\\"disabled\\\",\\\"value\\\":false}\\n");\n            CreateCardSprites();')
path=HERE/'palette-instrumented.original.c';path.write_text(source)
binary=HERE/'palette-instrumented-original'
subprocess.run(['cc','-std=c11','-O2','-Wall','-Wextra',str(path),'-o',str(binary)],check=True)
result=subprocess.run([str(binary)],check=True,capture_output=True)
assert result.stdout==(ORACLE/'trace.csv').read_bytes(),'instrumentation changed original trace'
commands=[json.loads(line) for line in result.stderr.decode().splitlines()]
assert sum(c['op']=='observe' for c in commands)==315
assert result.stderr==(ORACLE/'palette-commands.original.jsonl').read_bytes(),'original C command fixture differs'
(HERE/'palette-commands.original.jsonl').write_bytes(result.stderr)
summary={'source_original_c_sha256':expected_sha,'instrumented_c_sha256':hashlib.sha256(path.read_bytes()).hexdigest(),'original_csv_unchanged':True,'observations':315,'commands':len(commands),'palette_bank_width_words':512,'fixture_sha256':hashlib.sha256(result.stderr).hexdigest(),'scope':'Top-level palette API commands wrap unchanged original algorithm bodies; observations hash all512 u16 words in each unfaded/faded/PLTT bank. Render leaves remain stubbed.'}
(HERE/'palette-command-provenance.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
