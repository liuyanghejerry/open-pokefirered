static void Task_LearnNextMoveOrClosePartyMenu(u8 taskId)
{
    if (IsFanfareTaskInactive() && ((gMain.newKeys & A_BUTTON) || (gMain.newKeys & B_BUTTON)))
    {
        if (gPartyMenu.learnMoveMethod == LEARN_VIA_LEVEL_UP)
            Task_TryLearningNextMove(taskId);
        else
        {
            if (gPartyMenu.learnMoveMethod == LEARN_VIA_TUTOR)
                gSpecialVar_Result = TRUE;
            Task_ClosePartyMenu(taskId);
        }
    }
}