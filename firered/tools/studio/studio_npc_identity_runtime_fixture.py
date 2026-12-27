"""Verify stable object identity separately from the future deletion UI."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json

def plan(op):
    return dict(operations=[op('map.create','Custom_Identity',template='PalletTown',width=12,height=10,fill=0x3001),
        op('text.create','Identity_Text',value='Still here.$'),op('script.dialogue','Identity_Script',text='Identity_Text'),
        *[op('npc.create','Custom_Identity',local_id='LOCALID_IDENTITY_'+name,graphics_id='OBJ_EVENT_GFX_BOY',x=x,y=4,script='Identity_Script') for name,x in [('FIRST',2),('SECOND',5),('THIRD',8)]]])

def prepare(studio,output):
    # Deliberately sparse IDs exercise the loader without pretending the editor
    # already supports deletion or arbitrary ID changes. Only the isolated copy changes.
    layout=studio.studio_layouts.entry(studio.ROOT,'Custom_Identity')
    events=json.loads(layout['events_json'])
    for event,number in zip(events['objects'],(11,27,42)):event['object_id']=number
    layout['events_json']=json.dumps(events)
    studio.studio_layouts.put(studio.ROOT,'Custom_Identity',layout)
    (output/'identity-source.json').write_text(json.dumps(events,indent=2))

TEST=r'''
#[cfg(test)] mod studio_authored_dialogue_runtime {
 use super::*;
 #[test] fn authored_ids_survive_runtime_list_changes(){
  let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
  let mut game=FireRedGame::new("Custom_Identity").unwrap();
  assert_eq!(game.npcs.iter().map(|n|n.local_id_num).collect::<Vec<_>>(),vec![11,27,42]);
  assert_eq!(game.token_value("LOCALID_IDENTITY_SECOND"),27);
  game.vars.set("VAR_TEMP_4",27);
  assert_eq!(game.script_handle("VAR_TEMP_4",None),"LOCALID_IDENTITY_SECOND");
  assert!(matches!(game.script_object_arg("VAR_TEMP_4",None),ScriptObject::Npc(1)));
  game.npcs.remove(0);game.npcs.reverse();
  assert_eq!(game.scene_object("27"),Some(1));
  assert_eq!(game.scene_object("LOCALID_IDENTITY_SECOND"),Some(1));
  assert_eq!(game.npc_by_local_id_number(27),Some(1));
  assert_eq!(game.local_id_name("27").as_deref(),Some("LOCALID_IDENTITY_SECOND"));
  assert_eq!(game.script_handle("VAR_LAST_TALKED",Some(1)),"27");
  assert!(matches!(game.script_object_arg("VAR_TEMP_4",None),ScriptObject::Npc(1)));
  assert_eq!(game.scene_object("11"),None);
  assert_eq!(game.npc_by_local_id_number(11),None);
  // Normal persisted map loading retains explicit IDs too.
  let save=output.join("identity-save.json");game.save_to_file(&save).unwrap();
  let mut restored=FireRedGame::load_from_file(&save).unwrap();
  assert_eq!(restored.npcs.iter().map(|n|n.local_id_num).collect::<Vec<_>>(),vec![11,27,42]);
  crate::debug_proto::run_script(&mut restored,"teleport 5,5\ntap UP\ntap A\nstep 160\n").unwrap();
  assert!(restored.dialogue.is_some());
  crate::debug_proto::run_script(&mut restored,"tap A\nstep 40\n").unwrap();assert!(!restored.script_lock);
  // Native maps keep header-compatible one-based numbering.
  let mut native=FireRedGame::new("Route23").unwrap();
  let guard=firered_data::local_ids::number_of("LOCALID_CASCADE_BADGE_GUARD").unwrap();
  native.vars.set("VAR_TEMP_4",guard);
  match native.script_object_arg("VAR_TEMP_4",None){ScriptObject::Npc(i)=>assert_eq!(native.npcs[i].local_id.as_deref(),Some("LOCALID_CASCADE_BADGE_GUARD")),_=>panic!("native guard reference lost")};
 }
}
'''
