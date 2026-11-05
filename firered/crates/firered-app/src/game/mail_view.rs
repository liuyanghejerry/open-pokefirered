use super::*;

/// The MAIL view's own state (`ReadMail`, src/mail.c): the stationery, what
/// it shows and the fade it opens and closes with.
pub(crate) struct MailView {
    /// The stationery item the mail is written on (`ItemIsMail`).
    pub(crate) item: String,
    /// `messageExists`: the BAG's own read passes false — the stationery
    /// alone — while the party page's READ passes true.
    pub(crate) message: bool,
    /// The mail's easy-chat words (`gSaveBlock1Ptr->mail[id].words`).
    pub(crate) words: Vec<String>,
    /// The sender the "From" line names (`mail->playerName`).
    pub(super) author: String,
    /// The holder whose icon a BEAD / DREAM mail prints.
    pub(super) holder: Option<String>,
    pub(super) female: bool,
    pub(super) stage: MailStage,
    /// Where A/B hands the screen back to.
    pub(super) back: MailBack,
}

/// The screen's own flow (`ShowMailCB_*`, src/mail.c:701): it fades in, waits
/// for a press and fades out into its saved callback.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum MailStage {
    FadeIn(u8),
    Shown,
    FadeOut(u8),
}

/// `ReadMail`'s `savedCallback`: the BAG's own read returns to the bag page
/// (`CB2_BagMenuFromStartMenu`), the party page's READ to the party page
/// (`CB2_ReturnToPartyMenuFromReadingMail`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum MailBack {
    Bag,
    Party,
    Mailbox,
}

impl MailView {
    /// `ReadMail`'s own setup: the bag's read of a loose mail (no message —
    /// `CB2_CheckMail` passes FALSE, src/item_use.c:250) and the party page's
    /// READ of a written one.
    pub(super) fn new(
        item: &str,
        message: bool,
        words: Vec<String>,
        author: &str,
        holder: Option<&str>,
        female: bool,
        back: MailBack,
    ) -> Self {
        Self {
            item: item.to_string(),
            message,
            words,
            author: author.to_string(),
            holder: holder.map(|h| h.to_string()),
            female,
            stage: MailStage::FadeIn(16),
            back,
        }
    }

    /// The palette fade's own level (16 = black, 0 = fully shown).
    pub(super) fn fade(&self) -> u8 {
        match self.stage {
            MailStage::FadeIn(f) | MailStage::FadeOut(f) => f,
            MailStage::Shown => 0,
        }
    }

    /// One frame: the ROM's `ShowMailCB_WaitFadeIn` steps the fade down 16
    /// frames, `ShowMailCB_WaitButton` takes A or B and fades back out over
    /// 16 (`BeginNormalPaletteFade(PALETTES_ALL, 0, 16, 0, RGB_BLACK)`).
    /// Returns false when the screen is done and the caller takes over.
    pub(super) fn update(&mut self, input: &InputState) -> bool {
        match self.stage {
            MailStage::FadeIn(f) => {
                self.stage = if f <= 1 { MailStage::Shown } else { MailStage::FadeIn(f - 1) };
                true
            }
            MailStage::Shown => {
                if input.is_just_pressed(GbButton::A) || input.is_just_pressed(GbButton::B) {
                    self.stage = MailStage::FadeOut(16);
                }
                true
            }
            MailStage::FadeOut(f) => {
                if f <= 1 {
                    return false;
                }
                self.stage = MailStage::FadeOut(f - 1);
                true
            }
        }
    }

    /// The stage's own name (the tests read it).
    #[cfg(test)]
    pub(super) fn stage_name(&self) -> &'static str {
        match self.stage {
            MailStage::FadeIn(_) => "fade-in",
            MailStage::Shown => "shown",
            MailStage::FadeOut(_) => "fade-out",
        }
    }

    pub(super) fn screen(&self) -> crate::mail_view::MailScreen<'_> {
        crate::mail_view::MailScreen {
            item: &self.item,
            message: self.message,
            words: &self.words,
            author: &self.author,
            holder: self.holder.as_deref(),
            female: self.female,
        }
    }
}

/// The EASY CHAT write-mail screen, if it is up (`DoEasyChatScreen` from
/// `CB2_WriteMailToGiveMon` / `CB2_WriteMailToGiveMonFromBag`).
pub(crate) struct MailWrite {
    pub(crate) screen: crate::easy_chat::EasyChat,
    /// `gPartyMenu.slotId`: the member the mail is being written for.
    pub(super) mon: usize,
    /// The stationery (`gSpecialVar_ItemId`), which goes back to the bag when
    /// the player backs out (`sPartyMenuItemId` is the item it replaced).
    pub(super) item: String,
    /// Whether the flow came from the bag's give (the cancel/return paths and
    /// the landing page differ, src/party_menu.c:3546/5564).
    pub(super) from_bag: bool,
    /// Only a real raw-bank reference is authoritative for native writes.
    pub(super) native_id: Option<u8>,
    /// `sPartyMenuItemId`: cancellation restores the item that was swapped.
    pub(super) previous_item: Option<String>,
    pub(super) copy_applied: bool,
}
