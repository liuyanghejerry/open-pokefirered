//! Original encoded mailbox GIVE text, including its native controls and EOS.
//!
//! Source/charmap extraction and complete supplied-ROM matches are recorded in
//! `assets/party_mail_give_native/manifest.json`.

/// The standard PARTY_MSG_GIVE_TO_WHICH_MON prompt.
pub fn give_to_which_message() -> &'static [u8] {
    include_bytes!("../../../assets/party_mail_give_native/gText_GiveToWhichPokemon.bin")
}

/// The original refusal when the selected Pokémon already holds any item.
pub fn holding_item_message() -> &'static [u8] {
    include_bytes!("../../../assets/party_mail_give_native/gText_PkmnHoldingItemCantHoldMail.bin")
}

/// The original success message after GiveMailToMon2 and ClearMailStruct.
pub fn transferred_message() -> &'static [u8] {
    include_bytes!("../../../assets/party_mail_give_native/gText_MailTransferredFromMailbox.bin")
}
