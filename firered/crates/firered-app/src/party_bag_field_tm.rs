//! FieldUseFunc_TmCase and the saved Bag/field callback around the TM leaf.
use super::*;
use crate::fade::{FadeColor, PaletteFade};
use crate::party_bag_tm::{Mode, Outcome, TmContext};
use super::super::field_party_return::FieldReturn;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage { Entry, Active, StartTeaching(u16), Teaching, BagReturn, FieldReturn }

pub(super) struct FieldTm {
    stage: Stage,
    registered: bool,
    bag_menu: Option<Box<crate::battle::StartMenu>>,
    fade: Option<PaletteFade>,
    visible: (u8, u8),
    returning: Option<FieldReturn>,
}
impl FieldTm {
    pub(super) fn debug(&self) -> serde_json::Value {
        serde_json::json!({"stage":format!("{:?}",self.stage),"registered":self.registered,
            "fade_active":self.fade.as_ref().is_some_and(PaletteFade::active),"visible":[self.visible.0,self.visible.1]})
    }
}
pub(super) enum Transition { None, Owned, Finished }

impl PartyBagHost {
    pub(super) fn tick_field_tm_transition(&mut self, game: &mut FireRedGame) -> Transition {
        let Some(field) = &mut self.field_tm else { return Transition::None; };
        match field.stage {
            Stage::Entry => {
                let fade = field.fade.as_mut().expect("TM entry fade");
                // The exit task observes the old active flag before the
                // callback's UpdatePaletteFade tail, as in item_use.c.
                if fade.active() { fade.tick(); }
                else {
                    field.bag_menu = game.menu.take().map(Box::new);
                    game.menu = Some(game.new_start_menu());
                    let context = TmContext { mode:Mode::Field,
                        saved_callback:if field.registered {Callback::Host(9)} else {Callback::ReturnToBag},
                        allow_select_close:field.registered,position:game.bag_menu_memory.tm };
                    self.tm=Some(Box::new(super::super::party_bag_tm_game::GameTm::enter(game,context,0)));
                    field.fade=None;
                    field.stage=Stage::Active;
                }
                Transition::Owned
            }
            Stage::StartTeaching(item) => {
                field.stage=Stage::Teaching;
                game.begin_native_tm_learning(item);
                Transition::Owned
            }
            Stage::Teaching => Transition::Owned,
            Stage::BagReturn => {
                let fade=field.fade.as_mut().expect("Bag return fade");
                if fade.active() {fade.tick();Transition::Owned}
                else {game.help.set_context(9);Transition::Finished}
            }
            Stage::FieldReturn => {
                // Registered key items return without ContinueScript or a
                // shop prompt. Reuse only the common local-map reconstruction.
                if field.returning.as_mut().expect("TM field return").step_shop(game, |_| {}) {
                    Transition::Finished
                } else {Transition::Owned}
            }
            Stage::Active => Transition::None,
        }
    }
    pub(super) fn finish_field_tm(&mut self, game:&mut FireRedGame, outcome:Outcome) {
        if outcome==Outcome::Cancelled && self.field_bag.is_some(){
            self.tm=None;self.parked_tm=None;self.resources.tm_vblank_retained=false;self.field_tm=None;
            self.initialize_field_bag(game);return;
        }
        let field=self.field_tm.as_mut().expect("Field TM callback owner");
        match outcome {
            Outcome::Cancelled => {
                self.tm=None;
                self.parked_tm=None;
                self.resources.tm_vblank_retained=false;
                game.native_party_give_origin=None;
                game.native_party_bag_memory.origin=None;
                game.menu=field.bag_menu.take().map(|menu|*menu);
                if field.registered {
                    field.stage=Stage::FieldReturn;
                    field.returning=Some(FieldReturn::new());
                } else {
                    // The old START Bag still owns its layout; its native
                    // replacement will supply the loader around this callback.
                    field.stage=Stage::BagReturn;
                    field.fade=Some(PaletteFade::begin(0,16,0,FadeColor::Black,false));
                    field.visible=(16,16);
                }
            }
            Outcome::Selected(item) => {
                self.core.context.selected_item=item;
                self.core.context.origin=Some(GiveOrigin::NormalTmCase {
                    callback:self.tm.as_ref().unwrap().context().saved_callback });
                self.core.callback=Callback::ChooseMonToGiveItem;
                self.core.main_state=0;
                self.resources.tm_vblank_retained=true;
                self.parked_tm=self.tm.take();
            }
            Outcome::Use(item) => {
                self.core.context.selected_item=item;
                self.parked_tm=self.tm.take();
                field.stage=Stage::StartTeaching(item);
            }
        }
    }
    pub(super) fn field_tm_vblank(&mut self, game:&mut FireRedGame)->bool {
        let Some(field)=&mut self.field_tm else {return false;};
        match field.stage {
            Stage::Active|Stage::StartTeaching(_)=>false,
            Stage::Teaching=>true, // only the learning owner's video callback is alive
            _=>{
                if let Some(fade)=&field.fade {field.visible=(fade.bg_coeff(),fade.obj_coeff());}
                if let Some(returning)=&mut field.returning {returning.vblank(game);field.visible=returning.visible;}
                true
            }
        }
    }
}

impl FireRedGame {
    pub(in crate::game) fn begin_native_field_tm(&mut self) {
        if self.native_party_bag_parent.is_some() {return;}
        let context=self.give_parent_context();
        let mut host=Box::new(PartyBagHost::new(context,Screen::Bag,Action::None));
        // No parent menu action is waiting: carrying Some(Action::None)
        // would swallow the first real key after a later GIVE Party loader.
        host.resources.pending_action=None;
        let registered=self.menu.is_none();
        host.field_tm=Some(FieldTm {stage:Stage::Entry,registered,bag_menu:None,
            fade:Some(PaletteFade::begin(if registered {0}else{-2},0,16,FadeColor::Black,false)),visible:(0,0),returning:None});
        self.native_party_bag_parent=Some(host);
    }
    pub(in crate::game) fn resume_native_field_tm(&mut self) {
        let Some(mut host)=self.native_party_bag_parent.take() else {return;};
        if let Some(field)=&mut host.field_tm {
            let mut tm=host.parked_tm.take().expect("TM USE retained its reopening context");
            tm.reopen(self);
            host.tm=Some(tm);
            host.resources.tm_vblank_retained=false;
            field.stage=Stage::Active;
        }
        self.native_party_bag_parent=Some(host);
    }
    pub(super) fn draw_field_tm_transition(&mut self, fb:&mut FrameBuffer)->Option<bool> {
        let field=self.native_party_bag_parent.as_ref()?.field_tm.as_ref()?;
        match field.stage {
            Stage::Active|Stage::StartTeaching(_)=>None,
            Stage::Teaching=>Some(false),
            _=>{
                let visible=field.visible;
                let host=self.native_party_bag_parent.take();
                self.draw(fb);
                super::super::field_tutor_game::blend_field(fb,visible);
                self.native_party_bag_parent=host;
                Some(true)
            }
        }
    }
}

impl PartyBagHost {
    pub(super) fn begin_field_bag_tm(&mut self,game:&mut FireRedGame){
        self.field_tm=Some(FieldTm{stage:Stage::Active,registered:false,bag_menu:None,fade:None,visible:(0,0),returning:None});
        let context=TmContext{mode:Mode::Field,saved_callback:Callback::ReturnToBag,allow_select_close:false,position:game.bag_menu_memory.tm};
        self.tm=Some(Box::new(super::super::party_bag_tm_game::GameTm::enter(game,context,0)));
    }
}
