/* Only host leaves below are adapters; original command/function bodies stay
 * byte-for-byte unchanged in this translation unit. */
static u16 OracleRandom(void){u16 v=NativeRandom();assert(random_len<8192);random_values[random_len++]=v;rng_calls++;if(strict_trap&&v%128==112){domain_gap=1;longjmp(domain_escape,1);}return v;}
/* Exact ROM window:336 original effectiveness bytes followed by observed
 * BPRE0 bytes200,201,204 from the NORMAL type-name string. Not a sentinel. */
#ifdef ADDRESS_DOMAIN
static u8 ReadTypeByte(unsigned off){u8 v;assert(off<=338);v=off<336?gTypeEffectiveness[off]:(const u8[]){200,201,204}[off-336];assert(table_read_count<8192);table_read_offsets[table_read_count]=off;table_read_values[table_read_count++]=v;if(off>=336)one_past_read_count++;return v;}
#undef TYPE_EFFECT_ATK_TYPE
#undef TYPE_EFFECT_DEF_TYPE
#undef TYPE_EFFECT_MULTIPLIER
#define TYPE_EFFECT_ATK_TYPE(i) ReadTypeByte((i)+0)
#define TYPE_EFFECT_DEF_TYPE(i) ReadTypeByte((i)+1)
#define TYPE_EFFECT_MULTIPLIER(i) ReadTypeByte((i)+2)
#endif
/* Preserve native byte decoding, map the declared32-bit script token to one
 * host pointer. No host-sized pointer or text buffer is silently substituted. */
static const u8 *ReadScriptPointer(const u8 *p){u32 address=T1_READ_32(p);assert(address==0x08001000);return script_fail;}
#define T1_READ_PTR(p) ReadScriptPointer(p)
static u8 GetBattlerSide(u8 id){assert(id<4);return id&BIT_SIDE;}
static bool8 HasNoMonsToSwitch(u8 id,u8 one,u8 two){assert(id<4&&one==PARTY_SIZE&&two==PARTY_SIZE);assert(leaf_len<32);leaf_calls[leaf_len++]=0x20+id;return no_mons_to_switch[id];}
static u8 AbilityBattleEffects(u8 code,u8 b,u8 ability,u8 special,u16 move){assert(b==0&&ability==0&&special==0&&move==0);assert(leaf_len<32);leaf_calls[leaf_len++]=code;if(effect_once==code){effect_once=0;return 1;}return 0;}
static u8 ItemBattleEffects(u8 code,u8 b,bool8 turn){assert(code==ITEMEFFECT_NORMAL&&b==0&&turn==TRUE);assert(leaf_len<32);leaf_calls[leaf_len++]=0x40+code;if(effect_once==0x40+code){effect_once=0;return 1;}return 0;}
