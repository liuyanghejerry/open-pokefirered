
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <assert.h>
typedef uint8_t u8;typedef uint16_t u16;typedef int16_t s16;typedef u8 bool8;
#define FALSE 0
#define TRUE 1
#define NUM_TASKS 16
#define NUM_TASK_DATA 16
#define HEAD_SENTINEL 0xFE
#define TAIL_SENTINEL 0xFF
#define REVISION 0
#define SE_M_WING_ATTACK 150
typedef void (*TaskFunc)(u8);
struct Task {TaskFunc func;bool8 isActive;u8 prev;u8 next;u8 priority;s16 data[16];};
struct Task gTasks[16];u16 gSpecialVar_0x8004,gSpecialVar_0x8005;
static void InsertTask(u8);static u8 FindFirstActiveTask();void TaskDummy(u8);
static void Task_WingFlapSound(u8);void LoopWingFlapSound(void);void DestroyTask(u8);
static const char *course;static int frame,phase,sounds,events;
static void PlaySE(u16 sound){assert(sound==150);sounds++;printf("{\"case\":\"%s\",\"frame\":%d,\"phase\":%d,\"event\":\"SE\",\"sequence\":%d,\"id\":%u}\n",course,frame,phase,events++,sound);}
void ResetTasks(void)
{
    u8 i;

    for (i = 0; i < NUM_TASKS; i++)
    {
        gTasks[i].isActive = FALSE;
        gTasks[i].func = TaskDummy;
        gTasks[i].prev = i;
        gTasks[i].next = i + 1;
        gTasks[i].priority = -1;
        memset(gTasks[i].data, 0, sizeof(gTasks[i].data));
    }

    gTasks[0].prev = HEAD_SENTINEL;
    gTasks[NUM_TASKS - 1].next = TAIL_SENTINEL;
}

u8 CreateTask(TaskFunc func, u8 priority)
{
    u8 i;

    for (i = 0; i < NUM_TASKS; i++)
    {
        if (!gTasks[i].isActive)
        {
            gTasks[i].func = func;
            gTasks[i].priority = priority;
            InsertTask(i);
            memset(gTasks[i].data, 0, sizeof(gTasks[i].data));
            gTasks[i].isActive = TRUE;
            return i;
        }
    }

    return 0;
}

static void InsertTask(u8 newTaskId)
{
    u8 taskId = FindFirstActiveTask();

    if (taskId == NUM_TASKS)
    {
        // The new task is the only task.
        gTasks[newTaskId].prev = HEAD_SENTINEL;
        gTasks[newTaskId].next = TAIL_SENTINEL;
        return;
    }

    while (1)
    {
        if (gTasks[newTaskId].priority < gTasks[taskId].priority)
        {
            // We've found a task with a higher priority value,
            // so we insert the new task before it.
            gTasks[newTaskId].prev = gTasks[taskId].prev;
            gTasks[newTaskId].next = taskId;
            if (gTasks[taskId].prev != HEAD_SENTINEL)
                gTasks[gTasks[taskId].prev].next = newTaskId;
            gTasks[taskId].prev = newTaskId;
            return;
        }
        if (gTasks[taskId].next == TAIL_SENTINEL)
        {
            // We've reached the end.
            gTasks[newTaskId].prev = taskId;
            gTasks[newTaskId].next = gTasks[taskId].next;
            gTasks[taskId].next = newTaskId;
            return;
        }
        taskId = gTasks[taskId].next;
    }
}

void DestroyTask(u8 taskId)
{
#if REVISION >= 0xA
    // Bounds check on the task ID.
    if (taskId >= NUM_TASKS) return;
#endif
    if (gTasks[taskId].isActive)
    {
        gTasks[taskId].isActive = FALSE;

        if (gTasks[taskId].prev == HEAD_SENTINEL)
        {
            if (gTasks[taskId].next != TAIL_SENTINEL)
                gTasks[gTasks[taskId].next].prev = HEAD_SENTINEL;
        }
        else
        {
            if (gTasks[taskId].next == TAIL_SENTINEL)
            {
                gTasks[gTasks[taskId].prev].next = TAIL_SENTINEL;
            }
            else
            {
                gTasks[gTasks[taskId].prev].next = gTasks[taskId].next;
                gTasks[gTasks[taskId].next].prev = gTasks[taskId].prev;
            }
        }
    }
}

void RunTasks(void)
{
    u8 taskId = FindFirstActiveTask();

    if (taskId != NUM_TASKS)
    {
        do
        {
            gTasks[taskId].func(taskId);
            taskId = gTasks[taskId].next;
        } while (taskId != TAIL_SENTINEL);
    }
}

static u8 FindFirstActiveTask()
{
    u8 taskId;

    for (taskId = 0; taskId < NUM_TASKS; taskId++)
        if (gTasks[taskId].isActive == TRUE && gTasks[taskId].prev == HEAD_SENTINEL)
            break;

    return taskId;
}

void TaskDummy(u8 taskId)
{
}

void LoopWingFlapSound(void)
{
    // 8004 = Num flaps
    // 8005 = Frame delay between flaps
    CreateTask(Task_WingFlapSound, 8);
    PlaySE(SE_M_WING_ATTACK);
}

static void Task_WingFlapSound(u8 taskId)
{
    s16 *data = gTasks[taskId].data;
    data[1]++;
    if (data[1] == gSpecialVar_0x8005)
    {
        data[0]++;
        data[1] = 0;
        PlaySE(SE_M_WING_ATTACK);
    }
    if (data[0] == gSpecialVar_0x8004 - 1)
        DestroyTask(taskId);
}

static void Marker(u8 id){printf("{\"case\":\"%s\",\"frame\":%d,\"phase\":%d,\"event\":\"marker\",\"sequence\":%d,\"id\":%u,\"priority\":%u}\n",course,frame,phase,events++,id,gTasks[id].priority);if(gTasks[id].data[5]==3 && !gTasks[id].data[6] && frame==2){gTasks[id].data[6]=1;LoopWingFlapSound();}}
static void snapshot(void){printf("{\"case\":\"%s\",\"frame\":%d,\"phase\":%d,\"event\":\"state\",\"vars\":[%u,%u],\"sounds\":%d,\"tasks\":[",course,frame,phase,gSpecialVar_0x8004,gSpecialVar_0x8005,sounds);for(int i=0;i<16;i++){if(i)putchar(',');struct Task *t=&gTasks[i];printf("{\"id\":%d,\"active\":%u,\"kind\":\"%s\",\"priority\":%u,\"prev\":%u,\"next\":%u,\"data\":[",i,t->isActive,t->func==Task_WingFlapSound?"wing":t->func==Marker?"marker":"dummy",t->priority,t->prev,t->next);for(int d=0;d<16;d++){if(d)putchar(',');printf("%d",t->data[d]);}printf("]}");}printf("]}\n");}
struct Case {const char *name;u16 count,delay;int frames,mode;};
static const struct Case cases[]={
{"canonical_5x3",5,3,20,0},{"one_1x0",1,0,4,0},{"zero_count",0,1,64,0},{"zero_delay",5,0,64,0},{"max_count",65535,1,64,0},{"max_delay",5,65535,64,0},{"live_delay_up",5,3,30,1},{"live_delay_down_missed",5,3,30,2},{"live_count",8,2,12,3},{"priority_owners",4,2,12,4},{"spawn_from_early_task",4,2,12,5},{"spawn_from_late_task",4,2,12,6},{"full_pool",4,2,12,7},{"reset_tasks",8,3,12,8},{"duplicate_tasks",5,3,18,9},{"signed_delay_wrap",2,0,4,10},{"signed_count_wrap",0,1,4,11}};
int main(void){for(unsigned c=0;c<sizeof(cases)/sizeof(*cases);c++){const struct Case *p=&cases[c];course=p->name;frame=0;phase=0;sounds=events=0;ResetTasks();gSpecialVar_0x8004=p->count;gSpecialVar_0x8005=p->delay;
 if(p->mode==4){CreateTask(Marker,80);CreateTask(Marker,50);CreateTask(Marker,8);CreateTask(Marker,0);}
 if(p->mode==5 || p->mode==6){u8 id=CreateTask(Marker,p->mode==5?0:80);gTasks[id].data[5]=3;}
 if(p->mode==7)for(int i=0;i<16;i++)CreateTask(TaskDummy,80);
 if(p->mode!=5 && p->mode!=6)LoopWingFlapSound();
 if(p->mode==10)gTasks[0].data[1]=-2;
 if(p->mode==11)gTasks[0].data[0]=-2;
 snapshot();for(frame=1;frame<=p->frames;frame++){phase=0;
 if(p->mode==1 && frame==2)gSpecialVar_0x8005=5;
 if(p->mode==2 && frame==2)gSpecialVar_0x8005=1;
 if(p->mode==3 && frame==5)gSpecialVar_0x8004=3;
 if(p->mode==8 && frame==5)ResetTasks();
 if(p->mode==9 && frame==3)LoopWingFlapSound();
 phase=1;RunTasks();snapshot();}}
 return 0;}
