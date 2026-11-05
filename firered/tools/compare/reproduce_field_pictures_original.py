#!/usr/bin/env python3
"""Execute unchanged picture services/tasks from the pinned original C source.

Resource APIs are recording stubs, not a VRAM/OAM emulator. The fixture proves
command returns, shared task states and resource release order. Game tests
separately exercise frame publication, input and script continuation.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]


def function(source, name):
    match = re.search(r"^[^\n]*\b" + name + r"\([^\n]*\n\{", source, re.M)
    if not match:
        raise ValueError(name)
    start = match.start()
    depth = 0
    for i in range(source.index("{", start), len(source)):
        depth += (source[i] == "{") - (source[i] == "}")
        if depth == 0:
            return source[start:i + 1]
    raise ValueError(name)


STUB = r'''
#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
typedef uint8_t u8; typedef uint16_t u16; typedef int16_t s16; typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define TASK_NONE 255
#define GFXTAG_FOSSIL 7000
#define FOSSIL_PIC_PAL_NUM 13
#define SPECIES_KABUTOPS 141
#define SPECIES_AERODACTYL 142
#define OBJ_PLTT_ID(n) (n)
#define tState data[0]
#define tSpecies data[1]
#define tSpriteId data[2]
#define tWindowId data[5]
struct Task { void (*func)(u8); s16 data[16]; } gTasks[16];
struct Sprite { void (*callback)(void); struct {u8 priority,paletteNum;} oam; int live,kind;} gSprites[64];
struct WindowTemplate {u8 bg,left,top,width,height,palette;u16 base;};
int windows[32],monSprite,monWindow,fossilSprite,fossilWindow,loadingKind,avoid;
int cries;
struct ScriptContext {const u8 *ptr;bool8 (*native)(void);};
u8 ScriptReadByte(struct ScriptContext*c){return *c->ptr++;}
u16 ScriptReadHalfword(struct ScriptContext*c){u16 a=ScriptReadByte(c);return a|(ScriptReadByte(c)<<8);}
u16 VarGet(u16 v){return v;}
#define CRY_MODE_NORMAL 0
void PlayCry_Script(u16 species,u8 mode){assert(mode==0);cries++;}
void SetupNativeScript(struct ScriptContext*c,bool8(*f)(void)){c->native=f;}
char events[512];
u16 gSpecialVar_0x8004,gSpecialVar_0x8005,gSpecialVar_0x8006;
const u8 sMuseumKabutopsSprSheets[1]={0},sMuseumAerodactylSprSheets[1]={0},sMuseumKabutopsSprPalette[32]={0},sMuseumAerodactylSprPalette[32]={0},sMuseumFossilSprTemplate[1]={0};
void event(const char *s){strcat(events,s);}
void QL_DestroyAbortedDisplay(void){}
bool8 QL_AvoidDisplay(void(*cb)(void)){return avoid;}
void SpriteCallbackDummy(void){}
u8 FindTaskIdByFunc(void(*f)(u8)){for(u8 i=0;i<16;i++)if(gTasks[i].func==f)return i;return TASK_NONE;}
u8 CreateTask(void(*f)(u8),u8 priority){assert(priority==80);for(u8 i=0;i<16;i++)if(!gTasks[i].func){memset(&gTasks[i],0,sizeof(gTasks[i]));gTasks[i].func=f;event("T+");return i;}assert(0);return 0;}
void DestroyTask(u8 i){gTasks[i].func=NULL;event("T-");}
u8 CreateSprite(const void*t,s16 x,s16 y,u8 sub){for(u8 i=0;i<64;i++)if(!gSprites[i].live){gSprites[i].live=1;gSprites[i].kind=loadingKind;if(loadingKind)fossilSprite=1;else monSprite=1;event("S+");return i;}assert(0);return 64;}
u8 CreateMonSprite_PicBox(u16 species,s16 x,s16 y,u8 sub){loadingKind=0;return CreateSprite(NULL,x,y,sub);}
void DestroySprite(struct Sprite*s){assert(s->live);s->live=0;if(s->kind)fossilSprite=0;else monSprite=0;event("S-");}
void FreeResourcesAndDestroySprite(struct Sprite*s,u8 id){DestroySprite(s);}
void FreeSpriteTilesByTag(u16 tag){assert(tag==GFXTAG_FOSSIL);}
void LoadSpriteSheets(const void*s){loadingKind=1;}
void LoadPalette(const void*p,u16 offset,u16 count){assert(offset==13&&count==32);}
struct WindowTemplate SetWindowTemplateFields(u8 bg,u8 x,u8 y,u8 w,u8 h,u8 pal,u16 base){return(struct WindowTemplate){bg,x,y,w,h,pal,base};}
u8 AddWindow(const struct WindowTemplate*t){assert(t->bg==0&&t->width==8&&t->height==8&&t->palette==15&&t->base==0x38);for(u8 i=1;i<32;i++)if(!windows[i]){windows[i]=loadingKind+1;if(loadingKind)fossilWindow=1;else monWindow=1;event("W+");return i;}assert(0);return 255;}
void PutWindowTilemap(u8 id){}
void SetStdWindowBorderStyle(u8 id,bool8 copy){assert(copy);}
void ScheduleBgCopyTilemapToVram(u8 bg){assert(bg==0);}
void ClearWindowTilemap(u8 id){}
void ClearStdWindowAndFrameToTransparent(u8 id,bool8 copy){assert(copy);}
void RemoveWindow(u8 id){assert(windows[id]);if(windows[id]==2)fossilWindow=0;else monWindow=0;windows[id]=0;event("W-");}
static bool8 PicboxWait(void);
static u8 CreateWindowFromRect(u8,u8,u8,u8);
static void DestroyScriptMenuWindow(u8);
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("reference", type=Path)
    parser.add_argument("--output", type=Path,
        default=ROOT / "crates/firered-app/tests/fixtures/field_pictures")
    args = parser.parse_args()
    source = (args.reference / "src/script_menu.c").read_text()
    commands = (args.reference / "src/scrcmd.c").read_text()
    names = ["Task_ScriptShowMonPic", "ScriptMenu_ShowPokemonPic",
             "ScriptMenu_HidePokemonPic", "PicboxWait", "PicboxCancel",
             "Task_WaitMuseumFossilPic", "OpenMuseumFossilPic",
             "CloseMuseumFossilPic", "CreateWindowFromRect", "DestroyScriptMenuWindow"]
    body = STUB + "\n" + "\n".join(function(source, name) for name in names)
    body += "\n" + function(commands, "ScrCmd_showmonpic") + "\n" + function(commands, "ScrCmd_hidemonpic")
    # Every operation is a real C service, not a predicted host result.
    cases = [
        ["show", "tick", "hide", "tick", "tick", "tick"],
        ["hide", "close_fossil", "cancel"],
        ["show", "show", "tick", "show", "hide", "tick", "show", "tick", "show"],
        ["show", "hide", "tick", "tick", "hide", "tick", "tick"],
        ["invalid_fossil", "fossil", "fossil", "tick", "close_fossil", "tick", "tick"],
        ["show", "fossil", "tick", "cancel", "close_fossil", "tick", "tick"],
    ]
    for hides in range(5):
        cases.append(["show", "tick"] + ["hide"] * hides + ["cancel", "tick"])
    cases += [["show", "cancel"], ["show", "tick", "hide", "tick", "cancel"]]
    cases += [["hide_command", "show_command", "show_command", "tick", "hide_command", "tick", "tick", "hide_command"]]
    dispatch = {
        "show": "answer=ScriptMenu_ShowPokemonPic(133,10,3);",
        "hide": "answer=ScriptMenu_HidePokemonPic()!=NULL;",
        "fossil": "gSpecialVar_0x8004=SPECIES_AERODACTYL;answer=OpenMuseumFossilPic();",
        "invalid_fossil": "gSpecialVar_0x8004=1;answer=OpenMuseumFossilPic();",
        "close_fossil": "answer=CloseMuseumFossilPic();",
        "cancel": "PicboxCancel();",
        "tick": "for(u8 i=0;i<16;i++)if(gTasks[i].func)gTasks[i].func(i);",
        "show_command": "const u8 args[]={133,0,10,3};struct ScriptContext c={args,NULL};answer=ScrCmd_showmonpic(&c);",
        "hide_command": "struct ScriptContext c={NULL,NULL};answer=ScrCmd_hidemonpic(&c);assert((c.native!=NULL)==answer);",
    }
    body += r'''
void snapshot(int answer){u8 m=FindTaskIdByFunc(Task_ScriptShowMonPic),f=FindTaskIdByFunc(Task_WaitMuseumFossilPic);
printf("{\"answer\":%d,\"mon_state\":%d,\"fossil_state\":%d,\"mon_sprite\":%d,\"mon_window\":%d,\"fossil_sprite\":%d,\"fossil_window\":%d,\"wait\":%d,\"events\":\"%s\",\"cries\":%d}\n",answer,m==255?-1:gTasks[m].tState,f==255?-1:gTasks[f].tState,monSprite,monWindow,fossilSprite,fossilWindow,PicboxWait(),events,cries);}
int main(void){
'''
    for operations in cases:
        body += "memset(gTasks,0,sizeof(gTasks));memset(gSprites,0,sizeof(gSprites));memset(windows,0,sizeof(windows));monSprite=monWindow=fossilSprite=fossilWindow=cries=0;gSpecialVar_0x8005=10;gSpecialVar_0x8006=3;\n"
        for op in operations:
            body += "{int answer=-1;events[0]=0;" + dispatch[op] + "snapshot(answer);}\n"
    body += "}\n"
    with tempfile.TemporaryDirectory(prefix="firered-picture-oracle-") as tmp:
        c = Path(tmp) / "probe.c"
        exe = Path(tmp) / "probe"
        c.write_text(body)
        subprocess.run(["cc", "-std=c99", "-O0", str(c), "-o", str(exe)], check=True)
        rows = iter(json.loads(line) for line in subprocess.check_output([str(exe)], text=True).splitlines())
        result = [{"operations": operations, "states": [next(rows) for _ in operations]} for operations in cases]
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / "cases.json").write_text(json.dumps(result, indent=2) + "\n")
    (args.output / "provenance.json").write_text(json.dumps({
        "reference_commit": subprocess.check_output(["git", "-C", str(args.reference), "rev-parse", "HEAD"], text=True).strip(),
        "script_menu_sha256": hashlib.sha256(source.encode()).hexdigest(),
        "scrcmd_sha256": hashlib.sha256(commands.encode()).hexdigest(),
        "commands": ["ScrCmd_showmonpic", "ScrCmd_hidemonpic"],
        "functions": names,
        "boundary": "Original C service/task code; recording stubs for tasks, sprites, windows, palette and QL. Not a ROM frame or VRAM oracle.",
    }, indent=2) + "\n")
    print(f"{len(result)} cases, {sum(len(c['states']) for c in result)} service/task observations")


if __name__ == "__main__":
    main()
