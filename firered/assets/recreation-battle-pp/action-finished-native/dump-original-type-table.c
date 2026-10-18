#define main OriginalOracleMain
#include "oracle.c"
#undef main
int main(void) { return fwrite(gTypeEffectiveness, 1, sizeof(gTypeEffectiveness), stdout) == sizeof(gTypeEffectiveness) ? 0 : 1; }
