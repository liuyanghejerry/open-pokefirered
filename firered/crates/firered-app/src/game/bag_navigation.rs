//! Module-static gBagMenuState / TM CASE / Berry Pouch cursor positions.
//! Screen owners borrow positions; callbacks/origins stay with each owner.
use super::*;
use crate::party_bag_parent::Context;
use crate::storage_item_bag::BagPosition;

impl FireRedGame {
    pub(super) fn native_bag_context(&self)->Context {
        let mut context=self.native_party_bag_memory;
        let memory=&self.bag_menu_memory;
        context.bag.pocket=memory.pocket;
        context.bag.bag_open=memory.bag_open;
        for p in 0..3 {
            context.bag.cursor[p]=memory.main[p].row;
            context.bag.scroll[p]=memory.main[p].scroll;
        }
        context.pouch.row=memory.berry.row;
        context.pouch.scroll=memory.berry.scroll;
        context
    }
    pub(super) fn remember_native_bag_context(&mut self,context:Context) {
        let memory=&mut self.bag_menu_memory;
        memory.pocket=context.bag.pocket;
        memory.bag_open=context.bag.bag_open;
        memory.main=std::array::from_fn(|p|BagPosition {row:context.bag.cursor[p],scroll:context.bag.scroll[p]});
        memory.berry=BagPosition {row:context.pouch.row,scroll:context.pouch.scroll};
        // Only navigation is global. A shop callback/location must not leak
        // into a later normal Party/Pouch caller's control metadata.
    }
}
