//! shop.c RecordItemTransaction and quest_log_events.c RecordEvent_*Item.
//! Two session entries, in first-transaction order; emitted only on shop exit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Buy, Sell }
impl Kind {
    fn native(self) -> u8 { match self { Self::Buy => 1, Self::Sell => 2 } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub total_money: u32,
    pub last_item: u16,
    pub quantity: u16,
    pub multiple_transactions: bool,
    pub kind: u8,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct History { entries: [Entry; 2] }
impl History {
    pub fn entries(&self) -> &[Entry; 2] { &self.entries }
    pub fn record(&mut self, kind: Kind, item: u16, quantity: u16, base_price: u16) {
        let id = kind.native();
        let index = self.entries.iter().position(|e| e.kind == id)
            .unwrap_or(if self.entries[0].kind == 0 { 0 } else { 1 });
        let e = &mut self.entries[index];
        e.kind = id;
        if e.last_item != 0 { e.multiple_transactions = true; }
        e.last_item = item;
        // The original compound assignment narrows back to u16 before capping.
        if e.quantity < 999 { e.quantity = e.quantity.wrapping_add(quantity).min(999); }
        if e.total_money < 999_999 {
            let unit = u32::from(base_price) >> (id - 1);
            e.total_money = e.total_money.wrapping_add(unit * u32::from(quantity)).min(999_999);
        }
    }
    /// This is the ten-byte event payload, not the twelve-byte C history struct.
    /// Bought events force byte9=TRUE even for a single transaction.
    pub fn events(&self, map_section: u8) -> Vec<(u16, [u8; 10])> {
        self.entries.iter().filter(|e| e.kind != 0).map(|e| {
            let mut p = [0; 10];
            p[..2].copy_from_slice(&e.last_item.to_le_bytes());
            p[2..4].copy_from_slice(&e.quantity.to_le_bytes());
            p[4..6].copy_from_slice(&((e.total_money >> 16) as u16).to_le_bytes());
            p[6..8].copy_from_slice(&(e.total_money as u16).to_le_bytes());
            p[8] = map_section;
            p[9] = u8::from(e.kind == 1 || e.multiple_transactions);
            (36 + u16::from(e.kind), p)
        }).collect()
    }
}

#[cfg(test)]
#[path = "quest_log_shop_tests.rs"]
mod tests;
