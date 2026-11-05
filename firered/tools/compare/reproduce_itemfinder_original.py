#!/usr/bin/env python3
"""Run verbatim itemfinder.c searches/tasks/sprite callbacks with explicit services.

The host supplies map records, flags, printer readiness and sprite allocation.
It does not emulate ARM, full OAM allocation, audio mixing or the text printer.
"""
import argparse, ast, hashlib, json, random, re, subprocess, tempfile
from pathlib import Path
from PIL import Image
from reproduce_tm_field_context_original import COMMIT, function

PREFIX=r'''
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
typedef uint8_t u8; typedef uint16_t u16; typedef uint32_t u32;
typedef int16_t s16; typedef int32_t s32; typedef u8 bool8; typedef int bool32;
typedef void (*TaskFunc)(u8);
#define TRUE 1
#define FALSE 0
#define FONT_NORMAL 2
#define SE_ITEMFINDER 1
#define DIR_NONE 0
#define DIR_SOUTH 1
#define DIR_NORTH 2
#define DIR_WEST 3
#define DIR_EAST 4
#define CONNECTION_SOUTH 1
#define CONNECTION_NORTH 2
#define CONNECTION_WEST 3
#define CONNECTION_EAST 4
#define CONNECTION_DIVE 5
#define CONNECTION_EMERGE 6
#define MAP_OFFSET 7
#define HIDDEN_ITEM_FLAG 0
#define HIDDEN_ITEM_ITEM 1
#define HIDDEN_ITEM_UNDERFOOT 2
#define ARROW_TILE_TAG 2000
struct BgEvent {s16 x,y;u8 kind;union {u32 hiddenItem;} bgUnion;};
struct MapEvents {u8 bgEventCount;struct BgEvent *bgEvents;};
struct MapLayout {s32 width,height;};
struct MapConnection {u8 direction; s32 offset;u8 map;};
struct MapConnections {s32 count;struct MapConnection *connections;};
struct MapHeader {struct MapEvents *events;struct MapLayout *mapLayout;struct MapConnections *connections;};
static struct MapHeader gMapHeader,maps[8];
static struct MapEvents events[8];static struct MapLayout layouts[8];
static struct BgEvent spots[8][32];static struct MapConnections connections;
static struct MapConnection conns[7];
static struct {u16 flag,item,underfoot;} attrs[256];
static u8 flags[65536];static unsigned attr_count;
static s16 playerX,playerY;static u8 facing;
static struct {s16 data[16];TaskFunc func;} gTasks[1];
struct Sprite {s16 x,y,data[8];struct {u8 paletteNum;} oam;u8 active,anim,angle;void (*callback)(struct Sprite*);};
static struct Sprite gSprites[8];
static u16 gSpecialVar_0x8004,gSpecialVar_0x8005,gSpecialVar_0x8006;
static const u8 gText_NopeTheresNoResponse[]={0},gText_ItemfinderResponding[]={1},gText_ItemfinderShakingWildly[]={2};
static const int sArrowAndStarSpriteSheet=0,sSpriteTemplate_ArrowAndStar=0,EventScript_ItemfinderDigUpUnderfootItem[]={0};
static unsigned loaded,message,sounds,cleared,unlocked,script,alive,busy;
static TaskFunc follow;
static void Wait(u8 task){if(!busy)follow(task);}
static void PlayerGetDestCoords(s16*x,s16*y){*x=playerX+7;*y=playerY+7;}
static bool8 FlagGet(u16 n){return flags[n];}
static u16 GetHiddenItemAttr(u32 n,u8 attr){return attr==0?attrs[n].flag:attr==1?attrs[n].item:attrs[n].underfoot;}
static void TV_PrintIntToStringVar(int a,int b){}
static const struct MapHeader *GetMapHeaderFromConnection(const struct MapConnection*c){return maps+c->map;}
static void DisplayItemMessageOnField(u8 t,int font,const u8*text,TaskFunc next){message=text[0];follow=next;gTasks[t].func=Wait;}
static void ClearDialogWindowAndFrame(int a,int b){cleared++;}
static void ClearPlayerHeldMovementAndUnfreezeObjectEvents(void){}
static void UnlockPlayerFieldControls(void){unlocked++;}
static void DestroyTask(u8 t){alive=0;}
static void LockPlayerFieldControls(void){}
static void ScriptContext_SetupScript(const int*p){script++;}
static void PlaySE(int n){sounds++;}
static void LoadSpriteSheet(const int*p){loaded=1;}
static void FreeSpriteTilesByTag(int n){loaded=0;}
static u8 GetPlayerFacingDirection(void){return facing;}
static u8 CreateSprite(const int*p,s16 x,s16 y,int priority){for(int i=0;i<8;i++)if(!gSprites[i].active){gSprites[i]=(struct Sprite){.x=x,.y=y,.active=1};return i;}abort();}
static void StartSpriteAnim(struct Sprite*s,u8 n){s->anim=n;}
static void StartSpriteAffineAnim(struct Sprite*s,u8 n){s->angle=n;}
static void FreeSpriteOamMatrix(struct Sprite*s){}
static void DestroySprite(struct Sprite*s){s->active=0;}
'''
MAIN=r'''
static void readarea(int n){
 int w,h,count;if(scanf("%d%d%d",&w,&h,&count)!=3)abort();layouts[n]=(struct MapLayout){w,h};events[n]=(struct MapEvents){count,spots[n]};maps[n]=(struct MapHeader){events+n,layouts+n,NULL};
 for(int i=0;i<count;i++){int x,y,taken,under,flag,item;if(scanf("%d%d%d%d%d%d",&x,&y,&taken,&under,&flag,&item)!=6)abort();unsigned a=attr_count++;attrs[a].flag=flag;attrs[a].item=item;attrs[a].underfoot=under;flags[flag]=taken;spots[n][i]=(struct BgEvent){.x=x,.y=y,.kind=7,.bgUnion.hiddenItem=a};}
}
static int phase(void){TaskFunc f=gTasks[0].func;if(!alive)return 6;if(f==Task_ItemfinderResponseSoundsAndAnims)return 1;if(f==Task_ItemfinderUnderfootSoundsAndAnims)return 2;if(f==Task_ItemfinderResponsePrintMessage)return 3;if(f==Task_ItemfinderUnderfootPrintMessage)return 4;if(f==Wait)return 5;return 0;}
static void trace(void){printf("[%d,%d,%d,%d,%u,%u,%u,%u,%u,%u,[",phase(),gTasks[0].data[3],gTasks[0].data[4],gTasks[0].data[5],loaded,message,sounds,cleared,unlocked,script);
 for(int i=0;i<8;i++){if(i)putchar(',');struct Sprite*s=gSprites+i;if(!s->active){printf("null");continue;}printf("[%d,%d,%d,%d,%d,%d,%d,%d,%d]",s->x,s->y,s->data[1],s->data[2],s->data[3],s->data[4],s->anim,s->angle,s->callback==SpriteCallback_DestroyArrow||s->callback==SpriteCallback_DestroyStar);}
 printf("]]");}
int main(void){int count;if(scanf("%d",&count)!=1)abort();printf("[");for(int k=0;k<count;k++){
 memset(gTasks,0,sizeof(gTasks));memset(gSprites,0,sizeof(gSprites));memset(flags,0,sizeof(flags));attr_count=loaded=message=sounds=cleared=unlocked=script=0;alive=1;gSpecialVar_0x8004=gSpecialVar_0x8005=gSpecialVar_0x8006=0;
 int x,y,face,nconn,timeline;if(scanf("%d%d%d%d%d",&x,&y,&face,&nconn,&timeline)!=5)abort();playerX=x;playerY=y;facing=face;
 readarea(0);for(int i=0;i<nconn;i++){int d,o;if(scanf("%d%d",&d,&o)!=2)abort();conns[i]=(struct MapConnection){d,o,i+1};readarea(i+1);}connections=(struct MapConnections){nconn,conns};maps[0].connections=&connections;gMapHeader=maps[0];
 ItemUseOnFieldCB_Itemfinder(0);if(k)putchar(',');printf("{\"search\":[%d,%d,%d,%d,%d,%d,%d,%d,%d],\"frames\":[",gTasks[0].data[2],gTasks[0].data[0],gTasks[0].data[1],gTasks[0].data[4],gTasks[0].data[6],gSpecialVar_0x8004,gSpecialVar_0x8005,gSpecialVar_0x8006,GetPlayerDirectionTowardsHiddenItem(gTasks[0].data[0],gTasks[0].data[1]));
 if(timeline){trace();for(int f=0;f<150&&alive;f++){
 busy=f<135;gTasks[0].func(0);
 // CreateSprite installs template callback before StartSpriteAnim. Model that
 // assignment here for fresh arrows, before the same AnimateSprites pass.
 for(int i=0;i<8;i++)if(gSprites[i].active){if(!gSprites[i].callback)gSprites[i].callback=SpriteCallback_Arrow;gSprites[i].callback(gSprites+i);}
 putchar(',');trace();}}
 printf("]}");}printf("]\n");}
'''

def spot(x,y,underfoot=False,taken=False,flag=100,item=45):
    return dict(x=x,y=y,underfoot=underfoot,taken=taken,flag=flag,item=item)
def cases():
    out=[]
    def add(spots,x=10,y=10,connections=None,timeline=False,face=1,width=24,height=24):
        out.append(dict(x=x,y=y,facing=face,timeline=timeline,world=dict(area=dict(width=width,height=height,spots=spots),connections=connections or [])))
    for u in (False,True):
        for t in (False,True):
            for x in range(-9,10):
                for y in range(-7,8):add([spot(10+x,10+y,u,t)])
    rng=random.Random(20261024)
    for _ in range(600):
        add([spot(10+rng.randrange(-8,9),10+rng.randrange(-6,7),rng.randrange(12)==0,rng.randrange(8)==0,100+i) for i in range(rng.randrange(2,9))])
    for direction in range(1,5):
        for offset in (-5,0,4):
            for x,y in [(0,0),(1,1),(12,12),(6,0),(0,6),(6,12),(12,6)]:
                for u in (False,True):
                    conn=dict(direction=direction,offset=offset,area=dict(width=13,height=13,spots=[spot(i%13,i//13,u,flag=100+i) for i in range(26)]))
                    add([],x,y,[conn],width=13,height=13)
    # Matching connection order, duplicate event early return, and opposite ties.
    for reverse in (False,True):
        cc=[dict(direction=2,offset=0,area=dict(width=13,height=13,spots=[spot(6,12,False,True),spot(6,12,flag=101)])),dict(direction=2,offset=0,area=dict(width=13,height=13,spots=[spot(6,12,flag=102)]))]
        add([],6,0,cc[::-1] if reverse else cc,width=13,height=13)
        for a,b in [((-2,0),(2,0)),((0,-2),(0,2)),((1,1),(2,0)),((-1,2),(2,1))]:
            ss=[spot(10+a[0],10+a[1]),spot(10+b[0],10+b[1],flag=101)];add(ss[::-1] if reverse else ss)
    for x,y in [(0,0),(-1,0),(1,0),(0,-1),(0,1),(7,5),(-7,-5),(8,0)]:
        for face in range(1,5):add([spot(10+x,10+y)],timeline=True,face=face)
    add([spot(10,10,True)],timeline=True)
    return out

def main():
    ap=argparse.ArgumentParser();ap.add_argument('--decomp',type=Path,required=True);ap.add_argument('--out',type=Path,required=True);a=ap.parse_args();a.out.mkdir(parents=True,exist_ok=True)
    paths=['src/itemfinder.c','src/fieldmap.c','src/strings.c','charmap.txt','graphics/itemfinder/spr_tiles.png','data/scripts/itemfinder.inc','data/scripts/obtain_item.inc','src/item_use.c']
    sources={p:(a.decomp/p).read_bytes() for p in paths}
    for p,raw in sources.items():assert raw==subprocess.check_output(['git','show',f'{COMMIT}:{p}'],cwd=a.decomp),p
    src=sources['src/itemfinder.c'].decode();fm=sources['src/fieldmap.c'].decode()
    names=re.findall(r'^(?:static )?(?:void|bool8|u8) (\w+)\([^;\n]*\)\n\{',src,re.M)
    bodies='\n\n'.join(function(src,n) for n in names)
    decls='\n'.join(function(src,n).split('\n{',1)[0]+';' for n in names)
    macros='\n'.join(l for l in src.splitlines() if l.startswith('#define t') or l.startswith('#define sp'))
    connecting='\n\n'.join(function(fm,n) for n in ['IsCoordInConnectingMap','IsPosInConnectingMap','GetMapConnectionAtPos'])
    (a.out/'original-functions.c').write_text(bodies+'\n'+connecting+'\n')
    (a.out/'host-oracle.c').write_text(PREFIX+decls+'\n'+macros+'\n'+connecting+'\n'+bodies+MAIN)
    cc=cases();data=[str(len(cc))]
    def area(v):
        data.extend(map(str,[v['width'],v['height'],len(v['spots'])]));
        for s in v['spots']:data.extend(str(int(s[k])) for k in ['x','y','taken','underfoot','flag','item'])
    for c in cc:
        w=c['world'];data.extend(map(str,[c['x'],c['y'],c['facing'],len(w['connections']),int(c['timeline'])]));area(w['area'])
        for con in w['connections']:data.extend(map(str,[con['direction'],con['offset']]));area(con['area'])
    stdin=(' '.join(data)+'\n').encode();results=[]
    with tempfile.TemporaryDirectory(prefix='firered-itemfinder-original-') as t:
        for opts in [['-O0'],['-O2'],['-O1','-g','-fsanitize=address,undefined','-fno-omit-frame-pointer']]:
            exe=Path(t)/str(len(results));subprocess.run(['cc','-std=c99',*opts,str(a.out/'host-oracle.c'),'-o',str(exe)],check=True)
            r=subprocess.run([str(exe)],input=stdin,capture_output=True,check=True);assert not r.stderr,r.stderr;results.append(r.stdout)
    assert len(set(results))==1
    expected=json.loads(results[0]);(a.out/'cases.json').write_text(json.dumps([dict(c,expected=e) for c,e in zip(cc,expected)],separators=(',',':'))+'\n')
    charmap=sources['charmap.txt'].decode();chars={m[1].replace(r"\'","'"):bytes.fromhex(m[2]) for m in re.finditer(r"^'(.*)'\s*=\s*([A-F0-9]{2}(?: [A-F0-9]{2})*)\b",charmap,re.M)}
    controls={m[1]:bytes.fromhex(m[2]) for m in re.finditer(r'^([A-Z_0-9]+)\s*=\s*([A-F0-9]{2}(?: [A-F0-9]{2})*)\b',charmap,re.M)}
    for name,label in [('NoResponse','gText_NopeTheresNoResponse'),('Responding','gText_ItemfinderResponding'),('Underfoot','gText_ItemfinderShakingWildly')]:
        lit=re.search(r'const u8 '+label+r'\[\] = _\((".*?")\);',sources['src/strings.c'].decode())[1]
        text=ast.literal_eval(lit.replace(r'\p',r'\u00fb').replace(r'\l',r'\u00fa'))
        raw=b''.join(controls[c] if c else {"\n":b'\xfe',"\xfb":b'\xfb',"\xfa":b'\xfa'}.get(ch,chars.get(ch)) for c,ch in re.findall(r'\{([^}]+)\}|([^{}])',text))+b'\xff';(a.out/(name+'.bin')).write_bytes(raw)
    im=Image.open(a.decomp/'graphics/itemfinder/spr_tiles.png');assert im.mode=='P' and im.size==(16,80);(a.out/'sprites.bin').write_bytes(im.tobytes())
    metadata=dict(commit=COMMIT,cases=len(cc),timeline_cases=sum(bool(c['timeline']) for c in cc),frames=sum(len(e['frames']) for e in expected),O0_O2_equal=True,ASan_UBSan_diagnostics=[],scope=__doc__,sources={p:hashlib.sha256(raw).hexdigest() for p,raw in sources.items()},sha256={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(a.out.iterdir()) if p.name!='manifest.json'})
    (a.out/'manifest.json').write_text(json.dumps(metadata,indent=2)+'\n');print(json.dumps({k:metadata[k] for k in ['cases','timeline_cases','frames','O0_O2_equal']}))
if __name__=='__main__':main()
