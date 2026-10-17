//! Exact source-order sStandardBattleWindowTemplates, excluding DUMMY terminator.
pub const WINDOWS:&[[u16;7]]=&[
    [0, 1, 15, 28, 4, 0, 144], // B_WIN_MSG
    [0, 1, 35, 14, 4, 0, 448], // B_WIN_ACTION_PROMPT
    [0, 17, 35, 12, 4, 5, 400], // B_WIN_ACTION_MENU
    [0, 2, 55, 8, 2, 5, 768], // B_WIN_MOVE_NAME_1
    [0, 11, 55, 8, 2, 5, 784], // B_WIN_MOVE_NAME_2
    [0, 2, 57, 8, 2, 5, 800], // B_WIN_MOVE_NAME_3
    [0, 11, 57, 8, 2, 5, 816], // B_WIN_MOVE_NAME_4
    [0, 21, 55, 3, 2, 5, 656], // B_WIN_PP
    [0, 21, 57, 8, 2, 5, 662], // B_WIN_MOVE_TYPE
    [0, 24, 55, 5, 2, 5, 678], // B_WIN_PP_REMAINING
    [0, 25, 57, 0, 0, 5, 688], // B_WIN_DUMMY
    [0, 21, 55, 8, 4, 5, 688], // B_WIN_SWITCH_PROMPT
    [1, 19, 8, 10, 11, 5, 256], // B_WIN_LEVEL_UP_BOX
    [2, 18, 0, 12, 3, 6, 366], // B_WIN_LEVEL_UP_BANNER
    [0, 25, 9, 4, 4, 5, 256], // B_WIN_YESNO
    [1, 2, 3, 7, 2, 5, 32], // B_WIN_VS_PLAYER
    [2, 2, 3, 7, 2, 5, 64], // B_WIN_VS_OPPONENT
    [1, 2, 2, 7, 2, 5, 32], // B_WIN_VS_MULTI_PLAYER_1
    [2, 2, 2, 7, 2, 5, 64], // B_WIN_VS_MULTI_PLAYER_2
    [1, 2, 6, 7, 2, 5, 96], // B_WIN_VS_MULTI_PLAYER_3
    [2, 2, 6, 7, 2, 5, 128], // B_WIN_VS_MULTI_PLAYER_4
    [0, 11, 2, 8, 2, 0, 160], // B_WIN_VS_OUTCOME_DRAW
    [0, 4, 2, 8, 2, 0, 160], // B_WIN_VS_OUTCOME_LEFT
    [0, 19, 2, 8, 2, 0, 176], // B_WIN_VS_OUTCOME_RIGHT
    [0, 2, 15, 26, 4, 7, 144], // B_WIN_OAK_OLD_MAN
];
