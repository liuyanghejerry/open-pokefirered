//! Decisions from compiled, verbatim original C; host window services are
//! stubs in that oracle, so these cases make no pixel or transition claim.
use super::*;

#[derive(serde::Deserialize, Debug)]
struct Case {restricted:u8,cursor:u8,item:u16,party:i32,busy:i32,keys:u16,after_cursor:u8,outcome:u8,sounds:usize}
struct Fixture<'a> {case:&'a Case,effects:Vec<Effect>}
impl Services for Fixture<'_> {
    fn effect(&mut self,effect:Effect) {self.effects.push(effect);}
    fn query(&mut self,query:Query)->i32 {
        match query {
            Query::PartyCount=>self.case.party,
            Query::IsActiveOverworldLinkBusy=>self.case.busy,
            Query::TextSpeed=>2,
            _=>panic!("unexpected context service {query:?}"),
        }
    }
}

#[test]
fn field_context_matches_840_original_c_input_and_action_cases() {
    let cases:Vec<Case>=serde_json::from_str(include_str!("../../../assets/tm_case_field_native/cases.json")).unwrap();
    assert_eq!(cases.len(),840);
    for case in cases {
        let mut leaf=TmCaseLeaf::new(TmContext {mode:Mode::Field,saved_callback:ParentCallback::ReturnToBag,
            allow_select_close:false,position:BagPosition::default()});
        leaf.rows=vec![BagRow {item_id:case.item,quantity:2}];
        leaf.callback=Callback::Run;leaf.task=Task::FieldContext;leaf.selected_item=case.item;
        leaf.field_context=Some(render::tm_context::Context {cursor:case.cursor,restricted:case.restricted!=0});
        leaf.text_speed=2;
        let mut services=Fixture {case:&case,effects:Vec::new()};
        leaf.run_task(Input {new_keys:case.keys,repeated_keys:0xffff,held_keys:case.keys},&mut services);
        let outcome=if services.effects.contains(&Effect::SetTmHmUseCallback) {1}
            else if services.effects.contains(&Effect::SetExitOverride(ParentCallback::ChooseMonToGiveItem)) {2}
            else if services.effects.contains(&Effect::PrintErrorNoPokemon) {3}
            else if services.effects.contains(&Effect::PrintErrorItemCantBeHeld(case.item)) {4}
            else if leaf.task==Task::ListInput {5}else {0};
        assert_eq!(outcome,case.outcome,"{case:?}: {:?}",services.effects);
        assert_eq!(leaf.field_context.map_or(case.cursor,|c|c.cursor),case.after_cursor,"{case:?}");
        assert_eq!(services.effects.iter().filter(|e|**e==Effect::PlaySelect).count(),case.sounds,"{case:?}");
        assert!(leaf.failure().is_none(),"{case:?}: {:?}",leaf.failure());
    }
}
