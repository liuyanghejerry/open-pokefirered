static void CB2_Field(void){RunTasks();AnimateSprites();BuildOamBuffer();UpdatePaletteFade();}
static int phase(void) {
    if(h_main==CB2_Field)return 1;
    if(h_main==CB2_InitBuyMenu)return 2;
    if(h_main==CB2_BuyMenu)return gTasks[0].func==Task_ExitBuyMenu?4:3;
    return 5;
}
int main(void) {
    puts("frame,phase,init,active,cpu_bg,cpu_obj,visible_bg,visible_obj,resources,input_reads,window_frees");
    for(unsigned i=0;i<512;i++)gPlttBufferUnfaded[i]=gPlttBufferFaded[i]=h_pltt[i]=32767;
    h_main=CB2_Field;h_vblank=TransferPlttBuffer;gTasks[0].func=Task_HandleShopMenuBuy;
    for(unsigned frame=0;frame<120;frame++) {
        if(h_vblank)h_vblank();
        h_main();
        printf("%u,%d,%u,%u,%u,%u,%u,%u,%d,%d,%d\n",frame,phase(),gMain.state,
            gPaletteFade.active,gPlttBufferFaded[0]&31,gPlttBufferFaded[256]&31,
            h_pltt[0]&31,h_pltt[256]&31,h_resources,h_input,h_frees);
        if(h_input)h_exit=1;
        if(h_main==CB2_ReturnToField)break;
    }
    return 0;
}
