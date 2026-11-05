#!/usr/bin/env python3
"""Compile literal list/text/font callbacks; emit indexed script-list windows."""
import argparse, hashlib, json, re, struct, subprocess
from pathlib import Path
P=Path(__file__).resolve().parent
A=P.parent.parent
PIN='037335f4c725d7c9aecdac87066f2002b4bd7e14'
def sha(b):return hashlib.sha256(b).hexdigest()
def function(s,name):
 m=re.search(r'^(?:static )?[^\n;{}]*\b'+name+r'\([^;{}]*\)\s*\n\{',s,re.M);assert m,name
 b=s.index('{',m.start());depth=1;i=b+1
 while depth:
  depth+=(s[i]=='{')-(s[i]=='}');i+=1
 return s[m.start():i]
def decl(s,name):
 start=s.index('struct '+name+'\n{');end=s.index('\n};',start)+3;return s[start:end]
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--reference',type=Path,required=True);ap.add_argument('--output',type=Path,required=True);a=ap.parse_args();assert not a.output.exists();a.output.mkdir()
 assert subprocess.check_output(['git','-C',str(a.reference),'rev-parse','HEAD'],text=True).strip()==PIN
 records=[]
 def original(path,name):
  body=function((a.reference/path).read_text(),name);records.append({'source':path,'name':name,'sha256':sha(body.encode())});return body
 # Existing qualified font harness supplies real original decompression, not Rust pixels.
 fp=A/'field_message_native/font-oracle/glyph.original.c';font=fp.read_text();prov=json.loads(fp.with_name('provenance.json').read_text());assert sha(fp.read_bytes())==prov['oracle_sha256']
 for rel,h in prov['input_sha256'].items():assert sha((A/Path(rel).relative_to('firered/assets')).read_bytes())==h
 font=font[font.index('static u16 sFontHalfRowLookupTable'):font.index('static void load(')]
 terminal=A/'field_message_native/terminal-eos-native'
 for name in ['text.h','global.h','characters.h','quest_log_constants.h']:(a.output/name).write_bytes((terminal/name).read_bytes())
 driver=(terminal/'driver.c').read_text().split('#include "script.h"')[0]
 driver=re.sub(r'static void leafglyph.*?void TextPrinterDrawDownArrow',font+'\nvoid DecompressGlyph_NormalCopy1(u16 c,bool32 j){DecompressGlyph_Normal(c,j);}\nvoid DecompressGlyph_NormalCopy2(u16 c,bool32 j){DecompressGlyph_Normal(c,j);}\nvoid TextPrinterDrawDownArrow',driver,flags=re.S)
 driver=driver.replace('void GenerateFontHalfRowLookupTable(u8 a,u8 b,u8 c){}','')
 driver=driver.replace('void CopyGlyphToWindow(struct TextPrinter*p){}','''static u8 pixels[240*160];static int width,height;
void CopyGlyphToWindow(struct TextPrinter*p){
 for(int y=0;y<gGlyphInfo.height;y++)for(int x=0;x<gGlyphInfo.width;x++){
  int xx=p->printerTemplate.currentX+x,yy=p->printerTemplate.currentY+y;
  unsigned at=(y/8)*64+(x/8)*32+(y%8)*4+x/2%4;
  u8 q=(gGlyphInfo.pixels[at]>>((x&1)*4))&15;
  if(q&&xx<width&&yy<height)pixels[yy*width+xx]=q;
 }
}''')
 driver+='\n'+ '\n'.join(original('src/text.c',n)for n in ['TextPrinterInitDownArrowCounters','TextPrinterWaitAutoMode','TextPrinterWaitWithDownArrow','TextPrinterWait','RenderText','FontFunc_Normal'])
 lm=(a.reference/'src/list_menu.c').read_text();hdr=(a.reference/'include/list_menu.h').read_text()
 driver+='\n'+ '\n'.join(decl(hdr,n)for n in ['ListMenuItem','ListMenuTemplate','ListMenu'])+'\n'+decl(lm,'ListMenuOverride')+'\n'
 driver+='''struct ListMenuOverride gListMenuOverride;const u8 gText_SelectorArrow2[]={0xef,255};
#define LIST_HEADER -3
#define TAIL_SENTINEL 255
#define NULL ((void*)0)
u8 GetFontAttribute(u8 f,u8 attr){if(f!=2||attr!=FONTATTR_MAX_LETTER_HEIGHT)abort();return 14;}
u8 GetWindowAttribute(u8 id,u8 a){abort();}
u8 ListMenuAddCursorObject(struct ListMenu*l,u32 k){abort();}
void ListMenuUpdateCursorObject(u8 a,int b,int c,int d){abort();}
#define WINDOW_TILEMAP_LEFT 0
#define WINDOW_TILEMAP_TOP 1
void AddTextPrinterParameterized4(u8 id,u8 font,u8 x,u8 y,u8 ls,u8 lines,const u8*colors,u8 speed,const u8*raw){
 if(font!=2||speed!=255)abort();struct TextPrinter p={0};
 p.printerTemplate=(struct TextPrinterTemplate){.currentChar=raw,.fontId=font,.x=x,.y=y,.currentX=x,.currentY=y,.letterSpacing=ls,.lineSpacing=lines,.fgColor=colors[1],.bgColor=colors[0],.shadowColor=colors[2]};
 GenerateFontHalfRowLookupTable(colors[1],colors[0],colors[2]);
 for(int i=0;i<1024;i++){u16 r=FontFunc_Normal(&p);if(r==RENDER_FINISH)return;if(r!=RENDER_PRINT&&r!=RENDER_REPEAT)abort();}abort();
}
'''
 driver+='\n'+ '\n'.join(original('src/list_menu.c',n)for n in ['ListMenuPrint','ListMenuPrintEntries','ListMenuDrawCursor'])
 loader=fp.read_text();loader=loader[loader.index('static void load('):loader.index('int main(')]
 loads=fp.read_text().split('#define FIELD')[1].split('int fonts[]')[0];loads='#define FIELD'+loads
 driver+='\n'+loader+'''int main(int argc,char**argv){if(argc!=4)return 1;
'''+loads+'''
 FILE*f=fopen(argv[3],"rb");if(!f)return 2;u8 header[8];unsigned count=0;
 while(fread(header,1,8,f)==8){width=header[0]+256*header[1];height=header[2]+256*header[3];
 struct ListMenuItem items[7];u8 text[7][256];for(int i=0;i<header[7];i++){int n=fgetc(f);if(n<1||fread(text[i],1,n,f)!=n)return 3;items[i]=(struct ListMenuItem){text[i],i};}
 memset(pixels,1,sizeof(pixels));struct ListMenu list={0};list.template=(struct ListMenuTemplate){.items=items,.item_X=8,.cursor_X=0,.cursorPal=2,.fillValue=1,.cursorShadowPal=3,.lettersSpacing=1,.fontId=2,.maxShowed=header[7]};list.itemsAbove=header[6];
 ListMenuPrintEntries(&list,0,0,header[7]);ListMenuDrawCursor(&list);
 fwrite(header,1,8,stdout);fwrite(pixels,1,width*height,stdout);count++;
 }if(count!=66||!feof(f))return 4;return ferror(stdout)?5:0;}
'''
 (a.output/'original.c').write_text(driver)
 data=json.loads((A/'field_message_native/templates.json').read_text())['templates']
 badge=['gText_'+n+'Badge'for n in ['Boulder','Cascade','Thunder','Rainbow','Soul','Marsh','Volcano','Earth']]+['gOtherText_Exit']
 powder=['gText_'+n for n in ['Energypowder_50','EnergyRoot_80','HealPowder_50','RevivalHerb_300','Protein_1000','Iron_1000','Carbos_1000','Calcium_1000','Zinc_1000','HpUp_1000','PpUp_3000']]+['gOtherText_Exit']
 normal=(A/'mailbox_native/latin-normal.widths').read_bytes();small=(A/'field_message_native/fonts/latin_small.widths').read_bytes()
 def textwidth(raw):
  x=0;font=2;at=0
  while raw[at]!=255:
   q=raw[at];at+=1
   if q==252:
    c,v=raw[at:at+2];at+=2
    if c==6:font=v
    elif c==19:x=max(x,v)
    else:raise ValueError(c)
   else:x+=(small if font==0 else normal)[q]
  return x
 inp=bytearray()
 for id,labels,shown,h in [(0,badge,4,56),(5,powder,7,96)]:
  width=((max(textwidth(data[n])for n in labels)+9)//8+1)*8
  for top in range(6):
   for cursor in range(shown):
    inp.extend(struct.pack('<HHBBBB',width,h,id,top,cursor,shown))
    for n in labels[top:top+shown]:raw=bytes(data[n]);inp.extend(bytes([len(raw)]));inp.extend(raw)
 (a.output/'inputs.bin').write_bytes(inp);outputs=[]
 for opt in ['O0','O2']:
  c=subprocess.run(['cc','-std=gnu11','-'+opt,'-fwrapv','-w',str(a.output/'original.c'),'-o',str(a.output/opt)],capture_output=True,text=True);assert c.returncode==0,c.stderr
  r=subprocess.run([str(a.output/opt),str(A/'field_message_native/fonts'),str(A/'mailbox_native'),str(a.output/'inputs.bin')],capture_output=True);assert r.returncode==0,(r.returncode,r.stderr);outputs.append(r.stdout)
 assert outputs[0]==outputs[1]
 for name,raw in [('windows.bin',outputs[0]),('inputs.bin',bytes(inp))]:
  (a.output/name).write_bytes(raw)
  if(P/name).exists():assert raw==(P/name).read_bytes(),name
 report={'status':'pass','pin':PIN,'cases':66,'O0_O2_identical':True,'windows_sha256':sha(outputs[0]),'inputs_sha256':sha(bytes(inp)),'literal_functions':records,'scope':'Indexed contents only: literal original ListMenuPrint/PrintEntries/DrawCursor and RenderText plus original glyph decompression. AddTextPrinterParameterized4 immediate registration and CopyGlyphToWindow are typed host leaves; no allocator/ABI/Task8/BG/OAM/VBlank proof.'}
 (a.output/'report.json').write_text(json.dumps(report,indent=2));print(json.dumps({k:report[k]for k in ['status','cases','windows_sha256']}))
if __name__=='__main__':main()
