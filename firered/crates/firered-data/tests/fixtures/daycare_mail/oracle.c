// Service boundary harness: original Day-Care/mail functions are in original.inc.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
typedef uint8_t u8;
typedef uint16_t u16;
typedef uint32_t u32;
typedef int32_t s32;
typedef u8 bool8;
#define TRUE 1
#define FALSE 0
#define EOS 255
#define CHAR_SPACE 0
#define PARTY_SIZE 6
#define PLAYER_NAME_LENGTH 7
#define POKEMON_NAME_LENGTH 10
#define MAIL_WORDS_COUNT 9
#define SPECIES_BULBASAUR 1
#define SPECIES_UNOWN 201
#define ITEM_NONE 0
#define MAX_LEVEL 100
#define UNOWN_OFFSET 30000
enum { MON_DATA_SPECIES, MON_DATA_PERSONALITY, MON_DATA_HELD_ITEM,
       MON_DATA_MAIL, MON_DATA_NICKNAME, MON_DATA_LEVEL, MON_DATA_EXP };
struct Mail { u16 words[9]; u8 playerName[8], trainerId[4]; u16 species, itemId; };
struct BoxPokemon { u16 species, heldItem; u32 personality, exp; u8 nickname[20]; };
struct Pokemon { struct BoxPokemon box; u8 mailId, level; };
struct DayCareMail { struct Mail message; u8 OT_name[8], monName[11]; u8 gameLanguage:4, monLanguage:4; };
struct DaycareMon { struct BoxPokemon mon; struct DayCareMail mail; u32 steps; };
static struct { struct Mail mail[16]; } sb1, *gSaveBlock1Ptr = &sb1;
static struct { u8 playerName[8], playerTrainerId[4]; } sb2, *gSaveBlock2Ptr = &sb2;
static struct Pokemon gPlayerParty[6];
static u8 gStringVar1[20];
static u32 GetBoxMonData(struct BoxPokemon *box, int field, ...) {
    switch (field) {
    case MON_DATA_SPECIES: return box->species;
    case MON_DATA_PERSONALITY: return box->personality;
    case MON_DATA_HELD_ITEM: return box->heldItem;
    case MON_DATA_EXP: return box->exp;
    case MON_DATA_NICKNAME: {
        va_list args; va_start(args, field); u8 *out = va_arg(args, u8 *); va_end(args);
        memcpy(out, box->nickname, 20); return 0;
    }
    default: abort();
    }
}
static u32 GetMonData(struct Pokemon *mon, int field, ...) {
    if (field == MON_DATA_MAIL) return mon->mailId;
    if (field == MON_DATA_LEVEL) return mon->level;
    if (field == MON_DATA_NICKNAME) {
        va_list args; va_start(args, field); u8 *out = va_arg(args, u8 *); va_end(args);
        return GetBoxMonData(&mon->box, field, out);
    }
    return GetBoxMonData(&mon->box, field);
}
static void SetMonData(struct Pokemon *mon, int field, const void *value) {
    const u8 *bytes = value;
    if (field == MON_DATA_MAIL) mon->mailId = bytes[0];
    else if (field == MON_DATA_HELD_ITEM) mon->box.heldItem = bytes[0] | bytes[1] << 8;
    else if (field == MON_DATA_EXP) memcpy(&mon->box.exp, value, 4);
    else abort();
}
static bool8 ItemIsMail(u16 item) { return item >= 121 && item <= 132; }
static u32 GetUnownLetterByPersonality(u32 personality) { (void)personality; abort(); }
static u8 *StringCopy(u8 *to, const u8 *from) { while ((*to = *from++) != EOS) to++; return to; }
static void ZeroMonData(struct Pokemon *mon) { memset(mon, 0, sizeof(*mon)); }
static void ZeroBoxMonData(struct BoxPokemon *mon) { memset(mon, 0, sizeof(*mon)); }
static void BoxMonRestorePP(struct BoxPokemon *mon) { (void)mon; }
static void CompactPartySlots(void) {}
static void CalculatePlayerPartyCount(void) {}
static void ApplyDaycareExperience(struct Pokemon *mon) { (void)mon; abort(); }
static void BoxMonToMon(struct BoxPokemon *box, struct Pokemon *mon) {
    memset(mon, 0, sizeof(*mon)); mon->box = *box; mon->level = 100; mon->mailId = 255;
}
static void ClearDaycareMonMail(struct DayCareMail *mail);
u16 SpeciesToMailSpecies(u16 species, u32 personality);
#include "original.inc"

static uint64_t hash_bytes(uint64_t hash, const void *bytes, size_t size) {
    const u8 *data = bytes;
    for (size_t i = 0; i < size; i++) hash = (hash ^ data[i]) * UINT64_C(1099511628211);
    return hash;
}
static uint64_t hash_state(struct DaycareMon *slot) {
    uint64_t hash = UINT64_C(14695981039346656037);
    hash = hash_bytes(hash, sb1.mail, sizeof(sb1.mail));
    hash = hash_bytes(hash, &slot->mail.message, 34);
    hash = hash_bytes(hash, slot->mail.OT_name, 8);
    hash = hash_bytes(hash, slot->mail.monName, 11);
    u8 languages = slot->mail.gameLanguage | slot->mail.monLanguage << 4;
    return hash_bytes(hash, &languages, 1);
}
static void seed_bank(void) {
    for (unsigned i = 0; i < 16; i++) {
        u8 *bytes = (u8 *)&sb1.mail[i];
        for (unsigned j = 0; j < 34; j++) bytes[j] = i * 43 + j * 29 + 37;
    }
}
int main(void) {
    _Static_assert(sizeof(struct Mail) == 34, "native mail byte width");
    for (unsigned item = 121; item <= 132; item++) for (unsigned old = 0; old < 6; old++) for (unsigned free = 0; free <= 6; free++) {
        seed_bank();
        struct DaycareMon slot = {0};
        ClearDaycareMonMail(&slot.mail);
        const u8 owner[8] = {0xbb, 0xbc, 255, 0x99, 0x88, 0x77, 0x66, 255};
        memcpy(sb2.playerName, owner, 8);
        const u8 tid[4] = {1, 2, 3, 4}; memcpy(sb2.playerTrainerId, tid, 4);
        memset(gPlayerParty, 0, sizeof(gPlayerParty));
        struct Pokemon *mon = &gPlayerParty[0];
        mon->box.species = 25; mon->box.personality = 999;
        mon->box.heldItem = item; mon->mailId = old; mon->level = 100;
        memset(mon->box.nickname, 255, 20);
        mon->box.nickname[0] = 0xbc; mon->box.nickname[1] = 0xbd;
        sb1.mail[old].itemId = item;
        StorePokemonInDaycare(mon, &slot);
        uint64_t stored = hash_state(&slot);
        seed_bank();
        for (unsigned i = 0; i < 6; i++) sb1.mail[i].itemId = i == free ? 0 : 121;
        (void)TakeSelectedPokemonFromDaycare(&slot);
        uint64_t taken = hash_state(&slot);
        const u8 result[3] = {gPlayerParty[5].box.heldItem & 255, gPlayerParty[5].box.heldItem >> 8, gPlayerParty[5].mailId};
        taken = hash_bytes(taken, result, 3);
        printf("%u,%u,%u,%016llx,%016llx\n", item, old, free, (unsigned long long)stored, (unsigned long long)taken);
    }
}
