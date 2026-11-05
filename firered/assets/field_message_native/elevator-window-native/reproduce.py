#!/usr/bin/env python3
"""Original DrawElevatorCurrentFloorWindow + RenderText + native glyph pixels."""
import argparse,hashlib,json,re,subprocess,sys
from pathlib import Path
P=Path(__file__).resolve().parent
A=P.parent.parent
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--reference',type=Path,required=True);ap.add_argument('--output',type=Path,required=True);a=ap.parse_args();assert not a.output.exists();a.output.mkdir()
 base=a.output/'base';subprocess.run([sys.executable,str(P.parent/'script-list-window-native/reproduce.py'),'--reference',str(a.reference),'--output',str(base)],check=True,capture_output=True)
 old=(base/'original.c').read_text();prefix=old[:old.index('int main(')];loads=old[old.index('#define FIELD'):old.index(' FILE*f=')]
 src=(a.reference/'src/field_specials.c').read_text();start=src.index('void DrawElevatorCurrentFloorWindow(void)\n{');end=src.index('\nvoid CloseElevatorCurrentFloorWindow',start);fn=src[start:end].rstrip()
 table=re.search(r'static const u8 \*const sFloorNamePointers\[\] = \{(.*?)\};',src,re.S).group(0);labels=re.findall(r'\bgText_\w+\b',table);assert len(labels)==16
 template=re.search(r'static const struct WindowTemplate sElevatorCurrentFloorWindowTemplate = \{.*?\};',src,re.S).group(0)
 data=json.loads((A/'field_message_native/templates.json').read_text())['templates']
 c=prefix+'\n#include <assert.h>\n'
 for name in labels+['gText_NowOn']:c+='static const u8 '+name+'[]={'+','.join(map(str,data[name]))+'};\n'
 c+='''struct WindowTemplate {u8 bg,tilemapLeft,tilemapTop,width,height,paletteNum;u16 baseBlock;};
static u16 gSpecialVar_0x8005;static u8 sElevatorCurrentFloorWindowId;
#define COPYWIN_FULL 3
#define QL_DestroyAbortedDisplay 0
#define BG_PLTT_ID(n) ((n)*16)
bool8 QL_AvoidDisplay(int x){return FALSE;}
u8 AddWindow(const struct WindowTemplate*t){assert(t->bg==0&&t->tilemapLeft==22&&t->tilemapTop==1&&t->width==7&&t->height==4&&t->paletteNum==15&&t->baseBlock==8);return 0;}
void LoadStdWindowGfx(u8 id,u16 tile,u16 pal){assert(id==0&&tile==0x21d&&pal==13*16);}
void DrawStdFrameWithCustomTileAndPalette(u8 id,bool8 copy,u16 tile,u16 pal){assert(!copy&&id==0&&tile==0x21d&&pal==13);memset(pixels,1,sizeof(pixels));}
s32 GetStringWidth(u8 font,const u8*raw,s16 spacing){assert(font==2&&spacing==0);u32 width=0;while(*raw!=255){assert(*raw<0xf7);width+=sFontNormalLatinGlyphWidths[*raw++];}return width;}
u16 AddTextPrinterParameterized(u8 id,u8 font,const u8*raw,u8 x,u8 y,u8 speed,void(*callback)(struct TextPrinterTemplate*,u16)){assert(!callback);const u8 colors[]={1,2,3};AddTextPrinterParameterized4(id,font,x,y,1,0,colors,speed,raw);return 0;}
void PutWindowTilemap(u8 id){assert(id==0);}
'''+template+'\n'+table+'\n'+fn+'\nint main(int argc,char**argv){if(argc!=3)return 1;\n'+loads+'''
 width=56;height=32;
 for(gSpecialVar_0x8005=0;gSpecialVar_0x8005<16;gSpecialVar_0x8005++){
  memset(pixels,9,sizeof(pixels));DrawElevatorCurrentFloorWindow();fwrite(pixels,1,width*height,stdout);
 }return ferror(stdout)?5:0;}
'''
 (a.output/'original.c').write_text(c);outputs=[]
 for opt in ['O0','O2']:
  exe=a.output/opt;r=subprocess.run(['cc','-std=gnu11','-'+opt,'-fwrapv','-w','-I'+str(base),str(a.output/'original.c'),'-o',str(exe)],capture_output=True,text=True);assert r.returncode==0,r.stderr
  r=subprocess.run([str(exe),str(A/'field_message_native/fonts'),str(A/'mailbox_native')],capture_output=True);assert r.returncode==0,r.stderr;outputs.append(r.stdout)
 assert outputs[0]==outputs[1];assert len(outputs[0])==16*56*32
 (a.output/'windows.bin').write_bytes(outputs[0])
 if(P/'windows.bin').exists():assert outputs[0]==(P/'windows.bin').read_bytes()
 report={'status':'pass','cases':16,'O0_O2_identical':True,'pin':json.loads((base/'report.json').read_text())['pin'],'function_sha256':hashlib.sha256(fn.encode()).hexdigest(),'windows_sha256':hashlib.sha256(outputs[0]).hexdigest(),'labels':labels,'scope':'Complete original DrawElevatorCurrentFloorWindow/RenderText and glyph decompression; indexed contents only. Typed window registration/copy/frame leaves validate template and frame parameters; simple NORMAL width leaf reads qualified original width table. No resource allocation/ABI/BG/DMA proof.'};(a.output/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps(report))
if __name__=='__main__':main()
