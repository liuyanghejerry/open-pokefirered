use super::*;

impl FireRedGame {
    /// AddBagItem's pouch flag belongs to the game event bank, not the bag
    /// catalog. The native function may install a pouch before discovering
    /// that the target berry pocket is full, so preserve that partial effect.
    pub(crate) fn add_bag_item(&mut self, name: &str, quantity: u16) -> bool {
        let existing = self.bag.slots.iter().any(|(item, _)| item == name);
        let pouches = self.bag.slots.iter().filter(|(item, _)| item == "BERRY_POUCH").count();
        let added = self.bag.add_with_items(&self.items, name, quantity);
        let pouch_inserted = self.bag.slots.iter()
            .filter(|(item, _)| item == "BERRY_POUCH").count() > pouches;
        if !existing && (name == "BERRY_POUCH" || pouch_inserted) {
            self.flags.set("FLAG_SYS_GOT_BERRY_POUCH");
        }
        added
    }
}
