void ChooseMonForMoveTutor(void)
{
    if (gSpecialVar_0x8005 < TUTOR_MOVE_COUNT)
    {
        InitPartyMenu(PARTY_MENU_TYPE_FIELD,
                      PARTY_LAYOUT_SINGLE,
                      PARTY_ACTION_MOVE_TUTOR,
                      FALSE,
                      PARTY_MSG_TEACH_WHICH_MON,
                      Task_HandleChooseMonInput,
                      CB2_ReturnToFieldContinueScriptPlayMapMusic);
    }
    else
    {
        InitPartyMenu(PARTY_MENU_TYPE_FIELD,
                      PARTY_LAYOUT_SINGLE,
                      PARTY_ACTION_MOVE_TUTOR,
                      FALSE,
                      PARTY_MSG_NONE,
                      TryTutorSelectedMon,
                      CB2_ReturnToFieldContinueScriptPlayMapMusic);
        gPartyMenu.slotId = gSpecialVar_0x8007;
    }
}