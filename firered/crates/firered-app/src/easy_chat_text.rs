//! Exact source/charmap/ROM-qualified encoded strings.
pub(crate) fn native_text(symbol: &str) -> &'static [u8] {
    match symbol {
        "gText_AllTextBeingEditedWill" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_AllTextBeingEditedWill.bin")
        }
        "gText_AndFillOutTheQuestionnaire" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_AndFillOutTheQuestionnaire.bin")
        }
        "gText_AndImproveTheBardsSong" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_AndImproveTheBardsSong.bin")
        }
        "gText_AndMakeAMessage" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_AndMakeAMessage.bin")
        }
        "gText_AndMakeATrendySaying" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_AndMakeATrendySaying.bin")
        }
        "gText_AndMakeYourProfile" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_AndMakeYourProfile.bin")
        }
        "gText_AtTheBattlesStart" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_AtTheBattlesStart.bin")
        }
        "gText_BeDeletedThatOkay" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_BeDeletedThatOkay.bin")
        }
        "gText_ChangeJustOneWordOrPhrase" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_ChangeJustOneWordOrPhrase.bin")
        }
        "gText_CombineFourWordsOrPhrases" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_CombineFourWordsOrPhrases.bin")
        }
        "gText_CombineNineWordsOrPhrases" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_CombineNineWordsOrPhrases.bin")
        }
        "gText_CombineTwoWordsOrPhrases" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_CombineTwoWordsOrPhrases.bin")
        }
        "gText_DelAllCancelOk" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_DelAllCancelOk.bin")
        }
        "gText_FeelingsRightNow" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_FeelingsRightNow.bin")
        }
        "gText_FindWordsThatDescribeYour" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_FindWordsThatDescribeYour.bin")
        }
        "gText_Interview" => include_bytes!("../../../assets/easy_chat_owner/gText_Interview.bin"),
        "gText_IsAsShownOkay" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_IsAsShownOkay.bin")
        }
        "gText_MakeMessageSixPhrases" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_MakeMessageSixPhrases.bin")
        }
        "gText_MaxTwoTwelveLetterPhrases" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_MaxTwoTwelveLetterPhrases.bin")
        }
        "gText_Profile" => include_bytes!("../../../assets/easy_chat_owner/gText_Profile.bin"),
        "gText_Questionnaire" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_Questionnaire.bin")
        }
        "gText_QuitEditing" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_QuitEditing.bin")
        }
        "gText_StopGivingPkmnMail" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_StopGivingPkmnMail.bin")
        }
        "gText_TheAnswer" => include_bytes!("../../../assets/easy_chat_owner/gText_TheAnswer.bin"),
        "gText_TheBardsSong" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_TheBardsSong.bin")
        }
        "gText_TheMailMessage" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_TheMailMessage.bin")
        }
        "gText_TheNewSong" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_TheNewSong.bin")
        }
        "gText_TheTrendySaying" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_TheTrendySaying.bin")
        }
        "gText_UponLosingABattle" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_UponLosingABattle.bin")
        }
        "gText_UponWinningABattle" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_UponWinningABattle.bin")
        }
        "gText_WhatYouSayIfYouLose" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_WhatYouSayIfYouLose.bin")
        }
        "gText_WhatYouSayIfYouWin" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_WhatYouSayIfYouWin.bin")
        }
        "gText_WhatsHipAndHappening" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_WhatsHipAndHappening.bin")
        }
        "gText_YesNo" => include_bytes!("../../../assets/easy_chat_owner/gText_YesNo.bin"),
        "gText_YourFeelingAtTheBattlesStart" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_YourFeelingAtTheBattlesStart.bin")
        }
        "gText_YourProfile" => {
            include_bytes!("../../../assets/easy_chat_owner/gText_YourProfile.bin")
        }
        _ => panic!("unknown native Easy Chat text symbol"),
    }
}
