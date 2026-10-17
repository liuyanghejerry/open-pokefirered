/* Harness protocol and declared caller boundaries, NOT original game code. */
#include <ctype.h>
#include <errno.h>
#include <limits.h>

struct Field { char key[48], string[64]; long values[8]; int count, type; };
static struct Field fields[32];
static int field_count;
static unsigned long last_seq;
static int initialized, finished;
static const char *phase = "uninitialized", *parked_outcome = "continue";

static void fail(const char *message) {
    fprintf(stderr, "stream protocol: %s\n", message);
    printf("{\"ok\":false,\"error\":\"%s\"}\n", message);
    fflush(stdout);
    exit(2);
}
static void spaces(char **p) { while (isspace((unsigned char)**p)) ++*p; }
static void string(char **p, char *out, size_t size) {
    spaces(p); if (*(*p)++ != '"') fail("expected string");
    size_t n=0;
    while (**p && **p != '"') {
        if (**p == '\\' || (unsigned char)**p < 32 || n+1 >= size) fail("invalid string");
        out[n++]=*(*p)++;
    }
    if (*(*p)++ != '"') fail("unterminated string"); out[n]=0;
}
static long number(char **p) {
    spaces(p); errno=0; char *end;
    if (!isdigit((unsigned char)**p) && **p!='-') fail("expected integer");
    long value=strtol(*p,&end,10);
    if (errno || end==*p) fail("integer range"); *p=end; return value;
}
static struct Field *field(const char *key) {
    for(int i=0;i<field_count;i++) if(!strcmp(fields[i].key,key)) return &fields[i];
    fail("missing field"); return NULL;
}
static long integer(const char *key, long min, long max) {
    struct Field *f=field(key);
    if(f->type!=2 || f->count!=1 || f->values[0]<min || f->values[0]>max) fail("invalid scalar");
    return f->values[0];
}
static void parse(char *line) {
    field_count=0; memset(fields,0,sizeof(fields)); char *p=line; spaces(&p);
    if(*p++!='{') fail("expected object"); spaces(&p);
    while(*p!='}') {
        if(field_count==32)fail("too many fields");
        struct Field *f=&fields[field_count]; string(&p,f->key,sizeof(f->key));
        for(int i=0;i<field_count;i++) if(!strcmp(fields[i].key,f->key))fail("duplicate key");
        spaces(&p);if(*p++!=':')fail("expected colon");spaces(&p);
        if(*p=='"'){f->type=1;string(&p,f->string,sizeof(f->string));}
        else if(*p=='['){
            f->type=3;p++;spaces(&p);
            while(*p!=']'){
                if(f->count==8)fail("array too long");f->values[f->count++]=number(&p);spaces(&p);
                if(*p==','){p++;spaces(&p);if(*p==']')fail("trailing array comma");continue;}if(*p!=']')fail("expected array delimiter");
            }p++;
        }else{
            f->type=2;f->count=1;
            if(!strncmp(p,"true",4)){f->values[0]=1;p+=4;}
            else if(!strncmp(p,"false",5)){f->values[0]=0;p+=5;}
            else f->values[0]=number(&p);
        }
        field_count++;spaces(&p);if(*p==','){p++;spaces(&p);if(*p=='}')fail("trailing object comma");continue;}if(*p!='}')fail("expected object delimiter");
    }
    p++;spaces(&p);if(*p)fail("trailing input");
}
static void allow_fields(const char *allowed) {
    for(int i=0;i<field_count;i++){
        char token[52];snprintf(token,sizeof(token),"|%s|",fields[i].key);
        if(!strstr(allowed,token))fail("unexpected field for event");
    }
}
static void vector(const char *key, int bytes) {
    struct Field *f=field(key); if(f->type!=3 || f->count!=4)fail("expected four slots");
    struct BoxPokemon *m=&gPlayerParty[0].box;
    for(int i=0;i<4;i++){
        if(f->values[i]<0 || f->values[i]>(bytes?255:354))fail("invalid slot value");
        if(bytes)m->pp[i]=(u8)f->values[i];else m->moves[i]=(u16)f->values[i];
    }
}
static void emit_stream(const char *event, const char *task_before, unsigned long seq, u16 before_result) {
    struct BoxPokemon *m=&gPlayerParty[gPartyMenu.slotId].box;
    printf("{\"ok\":true,\"event\":\"%s\",\"seq\":%lu,\"phase\":\"%s\",\"task_before\":\"%s\",\"task_after\":\"%s\",\"outcome\":\"%s\",\"result_before\":%u,\"result\":%u,\"tutor_var\":%u,\"party_slot\":%u,\"move\":%d,\"method\":%d,\"mon\":{\"species\":%u,\"moves\":[%u,%u,%u,%u],\"pp\":[%u,%u,%u,%u],\"pp_bonus\":%u},\"yes_no_cursor\":%u,\"yes_no_open\":%s,\"calls\":[%s]}\n",
      event,seq,phase,task_before,task_name(active_task()),parked_outcome,before_result,gSpecialVar_Result,
      gSpecialVar_0x8005,gPartyMenu.slotId,gPartyMenu.learnMoveId,gPartyMenu.learnMoveMethod,
      m->species,m->moves[0],m->moves[1],m->moves[2],m->moves[3],m->pp[0],m->pp[1],m->pp[2],m->pp[3],m->pp_bonus,
      sMenu.cursorPos,yes_no_open?"true":"false",events);
    fflush(stdout);
}
static void init_stream(void) {
    if(initialized)fail("init only once");
    memset(gPlayerParty,0,sizeof(gPlayerParty));memset(&gPartyMenu,0,sizeof(gPartyMenu));
    memset(&summary,0,sizeof(summary));memset(&internal,0,sizeof(internal));ResetTasks();
    /* These four physical courses intentionally use one eligible Charizard. */
    if(integer("species",6,6)!=6 || integer("tutor",16,16)!=16 || integer("party_slot",0,0)!=0)fail("unsupported fixture");
    gPlayerPartyCount=1;gPlayerParty[0].box.species=6;gPlayerParty[0].box.friendship=255;
    vector("moves",0);vector("pp",1);gPlayerParty[0].box.pp_bonus=(u8)integer("pp_bonus",0,255);
    gSpecialVar_0x8005=16;gSpecialVar_0x8007=0;gSpecialVar_Result=(u16)integer("initial_result",1,1);
    gSpecialVar_ItemId=ITEM_HM01;compatibility=(int)integer("compatibility",0,3);
    ChooseMonForMoveTutor();initialized=1;phase="loader";
}
static void request(char *line) {
    parse(line);struct Field *e=field("event");if(e->type!=1)fail("invalid event");
    const char *event=e->string;const char *before=task_name(active_task());u16 prior=gSpecialVar_Result;
    unsigned long seq=last_seq;clear_events();
    if(!strcmp(event,"init")){
        allow_fields("|event||species||tutor||initial_result||party_slot||moves||pp||pp_bonus||compatibility|");
        init_stream();
    }
    else{
        if(!initialized || finished)fail("uninitialized or finished");
        if(!strcmp(event,"party_loader_complete")){
            allow_fields("|event|");
            if(strcmp(phase,"loader"))fail("loader out of phase");
            complete_loader();phase="active";parked_outcome="continue";
        }else if(!strcmp(event,"callback")){
            allow_fields("|event||seq||new_keys||held_keys||repeated_keys||button_mode||fade_active||printer_active||fanfare_active|");
            if(strcmp(phase,"active"))fail("callback outside active task");
            seq=(unsigned long)integer("seq",1,LONG_MAX);if(seq<=last_seq)fail("nonincreasing callback seq");last_seq=seq;
            gMain.newKeys=(u16)integer("new_keys",0,1023);gMain.heldKeys=(u16)integer("held_keys",0,1023);
            (void)integer("repeated_keys",0,1023);(void)integer("button_mode",0,2);
            gPaletteFade.active=(u8)integer("fade_active",0,1);printer_active=(int)integer("printer_active",0,1);
            fanfare_inactive=!(int)integer("fanfare_active",0,1);
            /* Actual persistent original RunTasks invokes the actual C task. */
            oracle_party_callback();
            if(active_task()==Task_ClosePartyMenuAndSetCB2){
                parked_outcome=internal.exitCallback==CB2_ShowSummaryScreenToForgetMove?"close_summary":"close_field";
                phase="caller";
            }
        }else if(!strcmp(event,"summary_return")){
            allow_fields("|event||index|");
            if(strcmp(phase,"caller") || strcmp(parked_outcome,"close_summary"))fail("unexpected Summary return");
            /* Explicit external Summary service answer, not a C expected reset.
               Summary's own original input task is outside this leaf runner. */
            sMoveSwapCursorPos=(u8)integer("index",0,4);gSpecialVar_0x8005=sMoveSwapCursorPos;
            op("CONTROLLED:Summary-return:%u",sMoveSwapCursorPos);
            CB2_ReturnToPartyMenuWhileLearningMove();phase="loader";parked_outcome="continue";
        }else if(!strcmp(event,"query")){
            allow_fields("|event|");
            /* No task execution or state resynchronization. */
        }else if(!strcmp(event,"finish")){
            allow_fields("|event|");
            if(strcmp(phase,"caller") || strcmp(parked_outcome,"close_field"))fail("course did not reach field close");
            finished=1;
        }else fail("unknown event");
    }
    emit_stream(event,before,seq,prior);
}
int main(void) {
    char line[8192];
    while(fgets(line,sizeof(line),stdin)){
        if(!strchr(line,'\n') && !feof(stdin))fail("line too long");request(line);
        if(finished)break;
    }
    if(ferror(stdin))fail("stdin read error");if(!finished)fail("EOF before finish");return 0;
}
