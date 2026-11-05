#include <stdint.h>
#include <stdio.h>
typedef uint8_t u8;typedef uint16_t u16;typedef uint32_t u32;typedef u8 bool8;
#define LIST_HEADER -3
struct Item{int index;};struct Template{u16 totalItems,maxShowed;struct Item*items;};
struct ListMenu{struct Template template;u16 cursorPos,itemsAbove;};
#include "original-scroll.c"

int main(void){struct Item items[64]={0};
for(int mode=0;mode<2;mode++)for(int total=1;total<=32;total++){
 int shown=total<(mode?5:6)?total:(mode?5:6);
 for(int top=0;top<=total-shown;top++)for(int row=0;row<shown;row++)for(int down=0;down<2;down++){
  struct ListMenu list={{total,shown,items},top,row};
  int result=ListMenuUpdateSelectedRowIndexAndScrollOffset(&list,down);
  uint8_t out[]={mode,total,top,row,down,list.cursorPos,list.itemsAbove,result};
  fwrite(out,1,8,stdout);
 }}return 0;}
