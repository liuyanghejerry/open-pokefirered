#!/usr/bin/env python3
"""Save an NPC dialogue in a disposable project and execute it in the real engine."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import firered_studio as studio
import studio_content_tools as content

TEST = r'''
#[cfg(test)]
mod studio_authored_dialogue_runtime {
    use super::*;
    #[test]
    fn saved_dialogue_runs_and_releases_player() {
        let output=std::path::PathBuf::from(std::env::var("STUDIO_DIALOGUE_OUTPUT").unwrap());
        let mut game=FireRedGame::new("PalletTown").unwrap();
        let trace=crate::debug_proto::run_script(&mut game,"teleport 4,10\ntap LEFT\ntap A\nstep 160\n").unwrap();
        let text=game.dialogue.as_ref().expect("new NPC dialogue must open").pages.iter()
            .flat_map(|p|p.iter().cloned()).collect::<Vec<_>>().join(" ");
        assert_eq!(text,"Studio runtime proof.");
        assert!(game.script_lock,"dialogue owns the interaction lock");
        let npc=game.npcs.iter().find(|n|n.script=="Custom_Studio_Runtime_Script").unwrap();
        assert!(matches!(npc.facing,Direction::Right),"NPC faces the player to its right");
        crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("dialogue.png").display())).unwrap();
        std::fs::write(output.join("opened.json"),serde_json::to_string_pretty(&trace).unwrap()).unwrap();
        crate::debug_proto::run_script(&mut game,"tap A\nstep 40\n").unwrap();
        assert!(game.dialogue.is_none(),"dialogue closes");
        assert!(game.script_run.is_none(),"script ends");
        assert!(!game.script_lock,"script releases player control");
        let before=game.actor.tile();
        crate::debug_proto::run_script(&mut game,"hold DOWN 16\nstep 20\n").unwrap();
        assert_ne!(game.actor.tile(),before,"player can walk after dialogue");
        crate::debug_proto::run_script(&mut game,&format!("shot {}\n",output.join("released.png").display())).unwrap();
        std::fs::write(output.join("released.json"),serde_json::to_string_pretty(&game.debug_state()).unwrap()).unwrap();
    }
}
'''

def main():
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument('--output',type=Path,required=True);parser.add_argument('--new-npc',action='store_true');parser.add_argument('--update-npc',action='store_true');parser.add_argument('--custom-ow',action='store_true');parser.add_argument('--small-ow',action='store_true');parser.add_argument('--wide-ow',action='store_true');parser.add_argument('--ow-plan',type=Path);parser.add_argument('--shop',action='store_true');parser.add_argument('--tutors',action='store_true');parser.add_argument('--trades',action='store_true');parser.add_argument('--trade-binding',action='store_true');parser.add_argument('--menu',action='store_true');parser.add_argument('--long-menu',action='store_true');parser.add_argument('--new-trade',action='store_true');parser.add_argument('--tutor-plan',type=Path);parser.add_argument('--shop-plan',type=Path);parser.add_argument('--trainer-battle',action='store_true');parser.add_argument('--trainer-art',action='store_true');parser.add_argument('--trainer-name',action='store_true');parser.add_argument('--native-move',action='store_true');parser.add_argument('--battle-return',action='store_true');parser.add_argument('--trainer-sight',action='store_true');parser.add_argument('--trainer-double',action='store_true');parser.add_argument('--custom-move',action='store_true');parser.add_argument('--custom-item',action='store_true');parser.add_argument('--custom-species',action='store_true');parser.add_argument('--species-art',action='store_true');parser.add_argument('--species-growth',action='store_true');parser.add_argument('--connected-map',action='store_true');parser.add_argument('--wild-map',action='store_true');parser.add_argument('--movement-sequence',action='store_true');parser.add_argument('--field-encounters',action='store_true');parser.add_argument('--gift-npc',action='store_true');parser.add_argument('--choice-npc',action='store_true');parser.add_argument('--npc-movement',action='store_true');parser.add_argument('--map-conditions',action='store_true');parser.add_argument('--map-bindings',action='store_true');parser.add_argument('--script-flow',action='store_true');parser.add_argument('--script-flow-plan',type=Path);parser.add_argument('--map-settings-plan',type=Path);parser.add_argument('--record-removal',action='store_true');parser.add_argument('--map-removal',action='store_true');parser.add_argument('--text-rename',action='store_true');parser.add_argument('--script-rename',action='store_true');parser.add_argument('--script-rename-plan',type=Path);parser.add_argument('--text-rename-plan',type=Path);parser.add_argument('--trainer-removal',action='store_true');parser.add_argument('--map-shift',action='store_true');parser.add_argument('--hidden-items',action='store_true');parser.add_argument('--warp-removal',action='store_true');parser.add_argument('--npc-removal',action='store_true');parser.add_argument('--npc-identity',action='store_true');parser.add_argument('--npc-visibility',action='store_true');parser.add_argument('--ai-story-plan',type=Path);parser.add_argument('--ai-plan',type=Path,help='Actual assistant result.json from check_studio_assistant_batch; executes its fixed acceptance scenario');parser.add_argument('--new-mail',action='store_true');parser.add_argument('--starter',action='store_true');parser.add_argument('--battle-art',action='store_true');parser.add_argument('--sprite-prefab-plan',type=Path);parser.add_argument('--ability-text-plan',type=Path);parser.add_argument('--evolution-item-plan',type=Path);parser.add_argument('--movement-removal-plan',type=Path);parser.add_argument('--player-art',action='store_true');parser.add_argument('--window-art',action='store_true');parser.add_argument('--item-retirement',action='store_true');parser.add_argument('--move-retirement',action='store_true');parser.add_argument('--species-retirement',action='store_true');parser.add_argument('--stat-moves',action='store_true');parser.add_argument('--learn-move-art-plan',type=Path);parser.add_argument('--trainer-card-plan',type=Path);parser.add_argument('--ui-tiles-plan',type=Path);parser.add_argument('--ui-art-plan',type=Path);parser.add_argument('--intro-art-plan',type=Path);parser.add_argument('--title-art-plan',type=Path);parser.add_argument('--screen-art-plan',type=Path);parser.add_argument('--storage-art-plan',type=Path);parser.add_argument('--battle-ui-art-plan',type=Path);parser.add_argument('--dynamic-battle-art-plan',type=Path);parser.add_argument('--move-backgrounds-plan',type=Path);parser.add_argument('--credits-timeline-plan',type=Path);parser.add_argument('--credits-scenes-plan',type=Path);parser.add_argument('--credits-plan',type=Path);parser.add_argument('--credits-art-plan',type=Path);parser.add_argument('--ferry-art-plan',type=Path);parser.add_argument('--hatch-art-plan',type=Path);parser.add_argument('--field-art-plan',type=Path);parser.add_argument('--ball-art-plan',type=Path);parser.add_argument('--double-animation-plan',type=Path);parser.add_argument('--ability-plan',type=Path);parser.add_argument('--ability-species');parser.add_argument('--ability-retirement',action='store_true');parser.add_argument('--ability-heal',action='store_true');parser.add_argument('--ability-turn-end',action='store_true');args=parser.parse_args()
    if args.ability_species:
        if not args.ability_plan or args.ability_retirement:parser.error('--ability-species requires --ability-plan without retirement')
        studio.studio_species.identifier(args.ability_species)
    if args.ability_heal and not args.ability_plan:parser.error('--ability-heal requires --ability-plan')
    if args.ability_turn_end and not args.ability_plan:parser.error('--ability-turn-end requires --ability-plan')
    if args.ability_retirement and not args.ability_plan:parser.error('--ability-retirement requires --ability-plan')
    if args.item_retirement:args.custom_item=True
    if args.battle_art:args.trainer_battle=True
    if args.ow_plan:args.wide_ow=True
    if args.small_ow or args.wide_ow:args.custom_ow=True
    if args.shop_plan:args.shop=True
    if args.tutor_plan:args.tutors=True
    if args.long_menu:args.menu=True
    if args.new_mail:args.trades=True
    if args.new_trade:args.trades=True
    if args.native_move:
        if any(v for k,v in vars(args).items() if k not in ('output','native_move')):parser.error('--native-move is a standalone fixture')
        args.trainer_battle=True
    if args.trainer_name:
        if any(v for k,v in vars(args).items() if k not in ('output','trainer_name')):parser.error('--trainer-name is a standalone fixture')
        args.trainer_battle=True
    if args.movement_sequence and any(v for k,v in vars(args).items() if k not in ('output','movement_sequence')):parser.error('--movement-sequence is a standalone fixture')
    if args.battle_return:
        if any(v for k,v in vars(args).items() if k not in ('output','battle_return','trainer_double')):parser.error('--battle-return accepts only --trainer-double')
        args.trainer_battle=True
    if args.field_encounters and any(v for k,v in vars(args).items() if k not in ('output','field_encounters')):parser.error('--field-encounters is a standalone fixture')
    if args.script_rename_plan:args.script_rename=True
    if args.script_rename and any(v for k,v in vars(args).items() if k not in ('output','script_rename','script_rename_plan')):parser.error('--script-rename is a standalone fixture')
    if args.text_rename_plan:args.text_rename=True
    if args.text_rename and any(v for k,v in vars(args).items() if k not in ('output','text_rename','text_rename_plan')):parser.error('--text-rename is a standalone fixture')
    if args.trainer_removal:
        if any(v for k,v in vars(args).items() if k not in ('output','trainer_removal')):parser.error('--trainer-removal is a standalone fixture')
        args.trainer_battle=True
    if args.script_flow_plan:args.script_flow=True
    if args.species_art or args.species_growth:args.custom_species=True
    if args.custom_species:args.trainer_battle=True
    if args.custom_species and (args.custom_item or args.trainer_double or args.trainer_sight):parser.error('--custom-species is a standalone battle fixture')
    if args.trainer_art:args.trainer_battle=True
    if args.custom_move:args.trainer_battle=True
    if args.custom_move and (args.trainer_double or args.trainer_sight):parser.error('--custom-move is a standalone battle fixture')
    if args.trainer_double:args.trainer_battle=True
    if args.trainer_sight:args.trainer_battle=True
    if args.trainer_battle and (args.new_npc or args.update_npc or args.custom_ow):parser.error('--trainer-battle is a standalone fixture')
    if args.connected_map and any((args.new_npc,args.update_npc,args.custom_ow,args.trainer_battle,args.custom_item)):parser.error('--connected-map is a standalone fixture')
    if args.wild_map and any((args.connected_map,args.new_npc,args.update_npc,args.custom_ow,args.trainer_battle,args.custom_item)):parser.error('--wild-map is a standalone fixture')
    if args.gift_npc and any((args.wild_map,args.connected_map,args.new_npc,args.update_npc,args.custom_ow,args.trainer_battle,args.custom_item)):parser.error('--gift-npc is a standalone fixture')
    if args.map_conditions and any(v for k,v in vars(args).items() if k not in ('output','map_conditions')):parser.error('--map-conditions is a standalone fixture')
    if args.map_bindings and any(v for k,v in vars(args).items() if k not in ('output','map_bindings')):parser.error('--map-bindings is a standalone fixture')
    if args.script_flow and any(v for k,v in vars(args).items() if k not in ('output','script_flow','script_flow_plan')):parser.error('--script-flow is a standalone fixture')
    if args.map_shift and any(v for k,v in vars(args).items() if k not in ('output','map_shift')):parser.error('--map-shift is a standalone fixture')
    if args.hidden_items and any(v for k,v in vars(args).items() if k not in ('output','hidden_items')):parser.error('--hidden-items is a standalone fixture')
    if args.warp_removal and any(v for k,v in vars(args).items() if k not in ('output','warp_removal')):parser.error('--warp-removal is a standalone fixture')
    if args.npc_removal and any(v for k,v in vars(args).items() if k not in ('output','npc_removal')):parser.error('--npc-removal is a standalone fixture')
    if args.npc_identity and any(v for k,v in vars(args).items() if k not in ('output','npc_identity')):parser.error('--npc-identity is a standalone fixture')
    if args.npc_visibility and any(v for k,v in vars(args).items() if k not in ('output','npc_visibility')):parser.error('--npc-visibility is a standalone fixture')
    if args.npc_movement and any(v for k,v in vars(args).items() if k not in ('output','npc_movement')):parser.error('--npc-movement is a standalone fixture')
    if args.choice_npc and any(v for k,v in vars(args).items() if k not in ('output','choice_npc')):parser.error('--choice-npc is a standalone fixture')
    if args.ai_story_plan and any(v for k,v in vars(args).items() if k not in ('output','ai_story_plan')):parser.error('--ai-story-plan is a standalone fixture')
    if args.ai_plan and any(v for k,v in vars(args).items() if k not in ('output','ai_plan')):parser.error('--ai-plan is a standalone fixture')
    if args.map_settings_plan and any(v for k,v in vars(args).items() if k not in ('output','map_settings_plan')):parser.error('--map-settings-plan is a standalone fixture')
    if args.map_removal and any(v for k,v in vars(args).items() if k not in ('output','map_removal')):parser.error('--map-removal is a standalone fixture')
    if args.record_removal and any(v for k,v in vars(args).items() if k not in ('output','record_removal')):parser.error('--record-removal is a standalone fixture')
    output=args.output.resolve();output.mkdir(parents=True,exist_ok=False)
    original=studio.ROOT
    sources=[original/'assets/editor/abilities.json',original/'assets/ingame_trade_mail.json',original/'assets/multichoice.json',original/'assets/ingame_trades.json',original/'assets/text/lines.json',original/'assets/scripts/objects.json',studio.map_info('PalletTown')['events']]
    sources.append(original/'assets/credits_timeline.json')
    sources.append(original/'assets/credits_scenes.bin')
    sources.append(original/'assets/credits_playback.json')
    sources.append(original/'assets/credits.json')
    sources.append(original/'assets/editor/tilesets.json')
    sources.append(original/'assets/summary/ability_text.json')
    sources.append(original/'assets/trainers.json')
    sources.append(original/'assets/movements.json')
    sources.append(original/'assets/encounters.json')
    sources.extend(original/'assets/scripts'/name for name in ('map_scripts.json','triggers.json'))
    sources.extend([original/'assets/pokedex.json',original/'assets/move_anims.json',original/'assets/items.json',original/'assets/item_icons.json'])
    sources.extend(original/'assets'/name for name in studio.studio_species.FILES if original/'assets'/name not in sources)
    region_path=original/'assets/editor/regions.json'
    sources.append(region_path)
    layout=original/'assets/editor/map-layouts.json'
    sources.append(layout)
    sources.append(original/'assets/editor/map-settings.json')
    sources.append(original/'assets/editor/world-maps.json')
    before={str(p):hashlib.sha256(p.read_bytes()).hexdigest() if p.exists() else None for p in sources}
    with tempfile.TemporaryDirectory(prefix='studio-dialogue-runtime-') as temporary:
        root=Path(temporary)/'firered';root.mkdir();(root/'crates').mkdir();(root/'assets').mkdir()
        for crate in ('firered-app','firered-data'):shutil.copytree(original/'crates'/crate,root/'crates'/crate)
        manifest=(original/'Cargo.toml').read_text()
        (root/'Cargo.toml').write_text('[workspace]\nresolver="2"\nmembers=["crates/firered-app","crates/firered-data"]\n\n[workspace.package]'+manifest.split('[workspace.package]',1)[1])
        shutil.copy2(original/'Cargo.lock',root/'Cargo.lock')
        for source in (original/'assets').iterdir():
            target=root/'assets'/source.name
            if source.name in ('credits_timeline.json','credits_playback.json','credits.json','summary','text','scripts','maps','editor','encounters.json','trainers.json','multichoice.json','ingame_trades.json','ingame_trade_mail.json','movements.json','pokedex.json','move_anims.json','items.json','item_icons.json',*studio.studio_species.FILES):shutil.copytree(source,target) if source.is_dir() else shutil.copy2(source,target)
            else:target.symlink_to(source)
        for name in ('docs','tools','scripts'):(root/name).symlink_to(original/name)
        studio.ROOT=root
        def op(tool,selector,**args):return dict(tool=tool,target=selector,args_json=json.dumps(args))
        proposal_plan=dict(summary='Isolated runtime dialogue proof',operations=[
            op('text.create','Custom_Studio_Runtime_Text',value='Studio runtime proof.$'),
            op('script.dialogue','Custom_Studio_Runtime_Script',text='Custom_Studio_Runtime_Text'),
            op('npc.create','PalletTown',local_id='LOCALID_STUDIO_RUNTIME',graphics_id='OBJ_EVENT_GFX_WOMAN_1',x=4,y=11,script='Custom_Studio_Runtime_Script') if args.new_npc else
            op('npc.bind-script','PalletTown',local_id='LOCALID_PALLET_SIGN_LADY',script='Custom_Studio_Runtime_Script')],notes=[])
        if args.starter:
            import studio_starter_runtime_fixture as starter_fixture
            proposal_plan=starter_fixture.plan(op,studio)
        if args.trades:
            import studio_trade_runtime_fixture as trade_fixture
            proposal_plan=trade_fixture.plan(op,args.new_trade,args.new_mail)
        if args.menu:
            import studio_menu_runtime_fixture as menu_fixture
            proposal_plan=menu_fixture.long_plan(op) if args.long_menu else menu_fixture.plan(op)
        if args.trade_binding:
            import studio_trade_binding_runtime_fixture as trade_binding_fixture
            proposal_plan=trade_binding_fixture.plan(op)
        if args.tutors:
            tutor_value=studio.read_record('growth','BULBASAUR')['value'];tutor_value['tutors']=[0,15]
            proposal_plan=dict(operations=[op('growth.replace','BULBASAUR',value=tutor_value)])
            if args.tutor_plan:
                supplied=json.loads(args.tutor_plan.read_text());proposal_plan=supplied.get('plan',supplied)
        if args.shop:
            import studio_shop_runtime_fixture as shop_fixture
            proposal_plan=shop_fixture.plan(op)
            if args.shop_plan:
                supplied=json.loads(args.shop_plan.read_text());proposal_plan=supplied.get("plan",supplied)
                if supplied.get("seed_plan"):
                    content.save_batch(content.preview(supplied["seed_plan"])["drafts"])
                    (output/"seed-plan.json").write_text(json.dumps(supplied["seed_plan"],indent=2))
        if args.trainer_battle:
            import studio_battle_runtime_fixture as battle_fixture
            proposal_plan=battle_fixture.plan(op,3 if args.trainer_sight else 0,args.trainer_double)
        if args.ability_plan:
            import studio_ability_runtime_fixture as ability_fixture
            supplied=json.loads(args.ability_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.stat_moves:
            import studio_stat_runtime_fixture as stat_fixture
            proposal_plan['operations']+=stat_fixture.operations(op)
        if args.learn_move_art_plan:
            import studio_learn_move_runtime_fixture as learn_fixture
            supplied=json.loads(args.learn_move_art_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.trainer_card_plan:
            import studio_trainer_card_runtime_fixture as card_fixture
            supplied=json.loads(args.trainer_card_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.ui_tiles_plan:
            import studio_ui_tiles_runtime_fixture as ui_tiles_fixture
            supplied=json.loads(args.ui_tiles_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.ui_art_plan:
            import studio_ui_art_runtime_fixture as ui_art_fixture
            supplied=json.loads(args.ui_art_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.intro_art_plan:
            import studio_intro_art_runtime_fixture as intro_art_fixture
            supplied=json.loads(args.intro_art_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.credits_timeline_plan:
            import studio_credits_timeline_runtime_fixture as timeline_fixture
            supplied=json.loads(args.credits_timeline_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.credits_scenes_plan:
            import studio_credits_scenes_runtime_fixture as credits_scenes_fixture
            supplied=json.loads(args.credits_scenes_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.credits_plan:
            import studio_credits_runtime_fixture as credits_fixture
            supplied=json.loads(args.credits_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        # Staff-only legacy compatibility scenarios own an explicitly disabled
        # timeline. Integrated timeline scenarios retain their actual proposal.
        if args.credits_plan and not args.credits_timeline_plan:
            proposal_plan['operations'].append(dict(tool='credits.timeline',target='overview',args_json=json.dumps(dict(enabled=False,commands=[]))))
        if args.credits_art_plan:
            import studio_credits_art_runtime_fixture as credits_art_fixture
            supplied=json.loads(args.credits_art_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.ferry_art_plan:
            import studio_ferry_art_runtime_fixture as ferry_art_fixture
            supplied=json.loads(args.ferry_art_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.hatch_art_plan:
            import studio_hatch_art_runtime_fixture as hatch_art_fixture
            supplied=json.loads(args.hatch_art_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.field_art_plan:
            import studio_field_art_runtime_fixture as field_art_fixture
            supplied=json.loads(args.field_art_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.ball_art_plan:
            import studio_ball_art_runtime_fixture as ball_art_fixture
            supplied=json.loads(args.ball_art_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.double_animation_plan:
            import studio_double_animation_runtime_fixture as double_anim_fixture
            supplied=json.loads(args.double_animation_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.move_backgrounds_plan:
            import studio_move_backgrounds_runtime_fixture as move_bg_fixture
            supplied=json.loads(args.move_backgrounds_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.dynamic_battle_art_plan:
            import studio_dynamic_battle_art_runtime_fixture as dynamic_art_fixture
            supplied=json.loads(args.dynamic_battle_art_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.battle_ui_art_plan:
            import studio_battle_ui_art_runtime_fixture as battle_ui_fixture
            supplied=json.loads(args.battle_ui_art_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.storage_art_plan:
            import studio_storage_art_runtime_fixture as storage_art_fixture
            supplied=json.loads(args.storage_art_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.screen_art_plan:
            import studio_screen_art_runtime_fixture as screen_art_fixture
            supplied=json.loads(args.screen_art_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.title_art_plan:
            import studio_title_art_runtime_fixture as title_art_fixture
            supplied=json.loads(args.title_art_plan.read_text());proposal_plan['operations']+=supplied.get('plan',supplied)['operations']
        if args.window_art:
            import studio_window_art_runtime_fixture as window_art_fixture
            proposal_plan['operations']+=window_art_fixture.operations(studio,output,op)
        if args.player_art:
            import studio_player_art_runtime_fixture as player_art_fixture
            proposal_plan['operations']+=player_art_fixture.operations(studio,output,op)
        if args.battle_art:
            import studio_battle_art_runtime_fixture as battle_art_fixture
            proposal_plan['operations']+=battle_art_fixture.operations(studio,output,op)
        if args.native_move:
            import studio_native_move_runtime_fixture as native_move_fixture
            proposal_plan=native_move_fixture.plan(op,battle_fixture)
        if args.trainer_name:
            import studio_trainer_name_runtime_fixture as trainer_name_fixture
            proposal_plan=trainer_name_fixture.plan(op,battle_fixture)
        if args.trainer_art:
            import studio_trainer_art_runtime_fixture as trainer_art_fixture
            proposal_plan['operations']+=trainer_art_fixture.operations(root,output,op)
        if args.custom_move:
            proposal_plan['operations'].insert(0,op('move.create','CUSTOM_RUNTIME_STRIKE',template='TACKLE',changes=dict(power=80,accuracy=100)))
            for operation in proposal_plan['operations']:
                if operation['tool']=='trainer.create':
                    payload=json.loads(operation['args_json']);payload['party'][0]['moves']=['CUSTOM_RUNTIME_STRIKE'];operation['args_json']=json.dumps(payload)
        if args.custom_item:
            proposal_plan=dict(operations=[
                op('assets.copy-resource','runtime_bag_art',table='items',id='POTION',card=0,sprite='icon'),
                op('assets.recolor','runtime_bag_art',colors={'1':'#245070','3':'#88c8d0'}),
                op('item.create','CUSTOM_RUNTIME_POTION',template='POTION',changes=dict(heal=35,display='Studio Potion',description='A custom medicine.\nRestores 35 HP.')),
                op('item.bind-art','CUSTOM_RUNTIME_POTION',asset='runtime_bag_art',sprite='icon'),
                op('item.create','CUSTOM_RUNTIME_REPEL',template='SUPER_REPEL'),
                op('item.create','CUSTOM_RUNTIME_BALL',template='MASTER_BALL'),
                op('item.create','CUSTOM_RUNTIME_GUARD',template='GUARD_SPEC'),
                op('item.create','CUSTOM_RUNTIME_LEFTOVERS',template='LEFTOVERS'),
                op('item.create','CUSTOM_RUNTIME_BERRY',template='ORAN_BERRY'),
                op('item.create','CUSTOM_RUNTIME_CHESTO',template='CHESTO_BERRY'),
                op('item.create','CUSTOM_RUNTIME_CHARCOAL',template='CHARCOAL'),
                op('item.create','CUSTOM_RUNTIME_LIGHT_BALL',template='LIGHT_BALL'),
                op('item.create','CUSTOM_RUNTIME_CHOICE_BAND',template='CHOICE_BAND'),
                op('item.create','CUSTOM_RUNTIME_EXP_SHARE',template='EXP_SHARE'),
                op('item.create','CUSTOM_RUNTIME_LUCKY_EGG',template='LUCKY_EGG'),
                op('item.create','CUSTOM_RUNTIME_EVERSTONE',template='EVERSTONE'),
                op('item.create','CUSTOM_RUNTIME_LAX_INCENSE',template='LAX_INCENSE'),
                op('item.create','CUSTOM_RUNTIME_BRIGHT_POWDER',template='BRIGHT_POWDER'),
                op('item.create','CUSTOM_RUNTIME_SCOPE_LENS',template='SCOPE_LENS'),
                op('item.create','CUSTOM_RUNTIME_LUCKY_PUNCH',template='LUCKY_PUNCH'),
                op('item.create','CUSTOM_RUNTIME_STICK',template='STICK'),
                op('item.create','CUSTOM_RUNTIME_HM',template='HM01',changes=dict(display='Studio Cut')),
                op('item.create','CUSTOM_RUNTIME_TM',template='TM09',changes=dict(teach='THUNDERBOLT',display='Studio Bolt')),
                op('item.create','CUSTOM_RUNTIME_SEA_INCENSE',template='SEA_INCENSE'),
                op('item.create','CUSTOM_RUNTIME_SOOTHE_BELL',template='SOOTHE_BELL'),
                op('item.create','CUSTOM_RUNTIME_MACHO_BRACE',template='MACHO_BRACE'),
                op('item.create','CUSTOM_RUNTIME_METAL_COAT',template='METAL_COAT'),
                op('item.create','CUSTOM_RUNTIME_THUNDERSTONE',template='THUNDER_STONE'),
                op('item.create','CUSTOM_RUNTIME_CURE',template='ANTIDOTE',changes=dict(cures='BURN'))])
        if args.custom_species:
            proposal_plan['operations'].insert(0,op('species.create','CUSTOM_RUNTIME_MOUSE',template='PIKACHU',changes=dict(base_hp=70,display='SPARK',cry='RAICHU')))
            for operation in proposal_plan['operations']:
                if operation['tool']=='trainer.create':
                    payload=json.loads(operation['args_json']);payload['party'][0]['species']='CUSTOM_RUNTIME_MOUSE';operation['args_json']=json.dumps(payload)
        if args.species_art:
            import studio_species_art_runtime_fixture as art_fixture
            bundles,bindings=art_fixture.assets(root,output)
            proposal_plan['operations'][0:0]=[op('assets.replace',bundle['id'],value=bundle) for bundle in bundles]
            for operation in proposal_plan['operations']:
                if operation['tool']=='species.create':
                    payload=json.loads(operation['args_json']);payload['changes'].update(bindings);operation['args_json']=json.dumps(payload)
        if args.connected_map:
            import studio_map_runtime_fixture as map_fixture
            proposal_plan=map_fixture.plan(op)
        if args.wild_map:
            import studio_encounter_runtime_fixture as encounter_fixture
            proposal_plan=encounter_fixture.plan(op,studio)
        if args.gift_npc:
            import studio_gift_runtime_fixture as gift_fixture
            proposal_plan=gift_fixture.plan(op)
        if args.choice_npc:
            import studio_choice_runtime_fixture as choice_fixture
            proposal_plan=choice_fixture.plan(op)
        if args.npc_movement:
            import studio_npc_movement_runtime_fixture as npc_movement_fixture
            proposal_plan=npc_movement_fixture.plan(op)
        if args.map_shift:
            import studio_map_shift_runtime_fixture as shift_fixture
            proposal_plan=shift_fixture.plan(op)
        if args.hidden_items:
            import studio_hidden_items_runtime_fixture as hidden_fixture
            proposal_plan=hidden_fixture.plan(op)
        if args.warp_removal:
            import studio_warp_removal_runtime_fixture as warp_removal_fixture
            proposal_plan=warp_removal_fixture.plan(op)
        if args.npc_removal:
            import studio_npc_removal_runtime_fixture as removal_fixture
            proposal_plan=removal_fixture.plan(op)
        if args.npc_identity:
            import studio_npc_identity_runtime_fixture as identity_fixture
            proposal_plan=identity_fixture.plan(op)
        if args.npc_visibility:
            import studio_npc_visibility_runtime_fixture as visibility_fixture
            proposal_plan=visibility_fixture.plan(op)
        if args.map_conditions:
            import studio_map_conditions_runtime_fixture as conditions_fixture
            proposal_plan=conditions_fixture.plan(op)
        if args.map_bindings:
            import studio_map_bindings_runtime_fixture as binding_fixture
            proposal_plan=binding_fixture.plan(op)
        if args.script_flow:
            import studio_script_flow_runtime_fixture as flow_fixture
            proposal_plan=flow_fixture.plan(op)
        if args.map_settings_plan:proposal_plan=json.loads(args.map_settings_plan.read_text())['plan']
        if args.script_flow_plan:proposal_plan=json.loads(args.script_flow_plan.read_text())['plan']
        if args.sprite_prefab_plan:
            import studio_sprite_prefab_runtime_fixture as sprite_prefab_fixture
            sprite_prefab_fixture.seed(studio,args.sprite_prefab_plan)
            proposal_plan=json.loads(args.sprite_prefab_plan.read_text())['plan']
        if args.movement_removal_plan:
            import studio_movement_runtime_fixture as movement_removal_fixture
            content.save_batch(content.preview(movement_removal_fixture.plan(op))['drafts'])
            studio.save_record('movements','common/Studio_AI_RetiredMovement',['face_up','step_end'],'new')
            proposal_plan=json.loads(args.movement_removal_plan.read_text())['plan']
        if args.evolution_item_plan:proposal_plan=json.loads(args.evolution_item_plan.read_text())['plan']
        if args.ability_text_plan:proposal_plan=json.loads(args.ability_text_plan.read_text())['plan']
        if args.ai_plan:proposal_plan=json.loads(args.ai_plan.read_text())['plan']
        if args.ai_story_plan:proposal_plan=json.loads(args.ai_story_plan.read_text())['plan']
        if args.trainer_removal:proposal_plan['operations'].insert(0,op('trainer.create','STUDIO_RETIRE_RUNTIME',template='YOUNGSTER_BEN',party=[dict(species='RATTATA',level=2,iv=0,moves=['TAIL_WHIP'])]))
        if args.movement_sequence:
            import studio_movement_runtime_fixture as movement_fixture
            proposal_plan=movement_fixture.plan(op)
        if args.battle_return:
            import studio_battle_return_runtime_fixture as return_fixture
            proposal_plan=return_fixture.plan(op,double=args.trainer_double)
        if args.field_encounters:
            import studio_field_encounter_runtime_fixture as field_fixture
            proposal_plan=field_fixture.plan(op,studio)
        if args.map_removal:proposal_plan['operations'].append(op('map.create','Custom_Studio_RemovedMap',template='PalletTown',width=10,height=10,fill=0x3001))
        if args.record_removal:proposal_plan['operations'].extend([op('text.create','Studio_Delete_Unused_Text',value='Unused record.$'),op('script.dialogue','Studio_Delete_Unused_Script',text='Studio_Delete_Unused_Text')])
        if args.species_growth:
            import studio_growth_runtime_fixture as growth_fixture
            proposal_plan['operations'].append(op('growth.replace','CUSTOM_RUNTIME_MOUSE',value=growth_fixture.VALUE))
        if args.species_retirement:proposal_plan['operations'].append(op('species.create','CUSTOM_LEGACY_MON',template='PIKACHU'))
        if args.move_retirement:proposal_plan['operations'].append(op('move.create','CUSTOM_LEGACY_STRIKE',template='TACKLE'))
        proposal=content.preview(proposal_plan)
        content.save_batch(proposal['drafts'])
        if args.double_animation_plan:double_anim_fixture.expected(studio,output)
        if args.move_backgrounds_plan:move_bg_fixture.expected(studio,output)
        if args.credits_timeline_plan:timeline_fixture.expected(studio,output)
        if args.credits_scenes_plan:credits_scenes_fixture.expected(studio,output)
        if args.credits_plan:credits_fixture.expected(studio,output)
        if args.credits_art_plan:credits_art_fixture.expected(studio,output)
        if args.ferry_art_plan:ferry_art_fixture.expected(studio,output)
        if args.hatch_art_plan:hatch_art_fixture.expected(studio,output)
        if args.field_art_plan:field_art_fixture.expected(studio,output)
        if args.ball_art_plan:ball_art_fixture.expected(studio,output)
        if args.dynamic_battle_art_plan:dynamic_art_fixture.expected(studio,output)
        if args.battle_ui_art_plan:battle_ui_fixture.expected(studio,output)
        if args.storage_art_plan:storage_art_fixture.expected(studio,output)
        if args.screen_art_plan:screen_art_fixture.expected(studio,output)
        if args.title_art_plan:title_art_fixture.expected(studio,output)
        if args.learn_move_art_plan:learn_fixture.expected(studio,output)
        if args.trainer_card_plan:card_fixture.expected(studio,output)
        if args.ui_tiles_plan:ui_tiles_fixture.expected(studio,output)
        if args.ui_art_plan:ui_art_fixture.expected(studio,output)
        if args.intro_art_plan:intro_art_fixture.expected(studio,output)
        if args.species_retirement:
            retired=content.preview(dict(operations=[op('record.remove','species:CUSTOM_LEGACY_MON')]))
            content.save_batch(retired['drafts'])
            assert studio.read_record('species','CUSTOM_LEGACY_MON')['retired']
            (output/'retirement.json').write_text(json.dumps(retired,ensure_ascii=False,indent=2))
        if args.move_retirement:
            retired=content.preview(dict(operations=[op('record.remove','moves:CUSTOM_LEGACY_STRIKE')]))
            content.save_batch(retired['drafts'])
            assert studio.read_record('moves','CUSTOM_LEGACY_STRIKE')['retired']
            (output/'retirement.json').write_text(json.dumps(retired,ensure_ascii=False,indent=2))
        if args.item_retirement:
            retired=content.preview(dict(operations=[op('record.remove','items:CUSTOM_RUNTIME_POTION')]))
            content.save_batch(retired['drafts'])
            assert studio.read_record('items','CUSTOM_RUNTIME_POTION')['retired']
            (output/'retirement.json').write_text(json.dumps(retired,ensure_ascii=False,indent=2))
        if args.sprite_prefab_plan:sprite_prefab_fixture.expected(studio,content,output)
        if args.species_growth:(output/'growth-proposal.json').write_text(json.dumps(proposal,ensure_ascii=False,indent=2)+'\n')
        if args.map_removal:
            assert 'Custom_Studio_RemovedMap' in studio.map_registry()
            removed=content.preview(dict(operations=[op('record.remove','maps:Custom_Studio_RemovedMap')]))
            content.save_batch(removed['drafts'])
            assert 'Custom_Studio_RemovedMap' not in studio.map_registry()
            (output/'removal-proposal.json').write_text(json.dumps(removed,ensure_ascii=False,indent=2))
        if args.script_rename:
            rename_plan=json.loads(args.script_rename_plan.read_text())['plan'] if args.script_rename_plan else dict(operations=[op('script.rename','scripts:Custom_Studio_Runtime_Script',name='Custom_Studio_Renamed_Script')])
            renamed=content.preview(rename_plan)
            content.save_batch(renamed['drafts'])
            (output/'rename-proposal.json').write_text(json.dumps(renamed,ensure_ascii=False,indent=2))
        if args.text_rename:
            rename_plan=json.loads(args.text_rename_plan.read_text())['plan'] if args.text_rename_plan else dict(operations=[op('text.rename','Custom_Studio_Runtime_Text',name='Custom_Studio_Renamed_Text')])
            renamed=content.preview(rename_plan)
            content.save_batch(renamed['drafts'])
            (output/'rename-proposal.json').write_text(json.dumps(renamed,ensure_ascii=False,indent=2))
        if args.trainer_removal:
            rows=studio.table_root('trainers')[3];before_ids=[r['id'] for r in rows]
            removal=content.preview(dict(operations=[op('record.remove','trainers:STUDIO_RETIRE_RUNTIME')]))
            content.save_batch(removal['drafts'])
            assert [r['id'] for r in studio.table_root('trainers')[3]]==before_ids
            (output/'removal-proposal.json').write_text(json.dumps(removal,ensure_ascii=False,indent=2))
        if args.record_removal:
            removal=content.preview(dict(operations=[op('record.remove','texts:Studio_Delete_Unused_Text'),op('record.remove','scripts:Studio_Delete_Unused_Script')]))
            content.save_batch(removal['drafts'])
            (output/'removal-proposal.json').write_text(json.dumps(removal,ensure_ascii=False,indent=2))
        if args.map_shift:
            revision_proposal=content.preview(shift_fixture.revision_plan(op))
            content.save_batch(revision_proposal['drafts'])
            (output/'shift-proposal.json').write_text(json.dumps(revision_proposal,ensure_ascii=False,indent=2))
        if args.warp_removal:
            revision_proposal=content.preview(warp_removal_fixture.revision_plan(op))
            content.save_batch(revision_proposal['drafts'])
            (output/'removal-proposal.json').write_text(json.dumps(revision_proposal,ensure_ascii=False,indent=2))
        if args.npc_removal:
            revision_proposal=content.preview(removal_fixture.revision_plan(op))
            content.save_batch(revision_proposal['drafts'])
            (output/'removal-proposal.json').write_text(json.dumps(revision_proposal,ensure_ascii=False,indent=2))
        if args.npc_identity:identity_fixture.prepare(studio,output)
        if args.choice_npc:
            revision_proposal=content.preview(choice_fixture.revision_plan(op))
            content.save_batch(revision_proposal['drafts'])
            (output/'revision-proposal.json').write_text(json.dumps(revision_proposal,ensure_ascii=False,indent=2))
        if args.update_npc:
            update=content.preview(dict(summary='Update saved NPC appearance',operations=[op('npc.update','PalletTown',local_id='LOCALID_STUDIO_RUNTIME' if args.new_npc else 'LOCALID_PALLET_SIGN_LADY',changes=dict(graphics_id='OBJ_EVENT_GFX_BALDING_MAN',movement_type='MOVEMENT_TYPE_FACE_UP'))],notes=[]))
            content.save_batch(update['drafts'])
            (output/'update-proposal.json').write_text(json.dumps(update,ensure_ascii=False,indent=2)+'\n')
        custom_name=None
        if args.custom_ow:
            from PIL import Image
            import studio_assets,studio_ow
            raw=(root/'assets/sprites/woman_1.bin').read_bytes();sheet=Image.frombytes('RGBA',(len(raw)//128,32),raw)
            colors=sorted({p[:3] for p in sheet.getdata() if p[3]})
            assert len(colors)<=15
            # Recolor the fixture's pink clothing blue while retaining native silhouette.
            palette=['#000000']+['#40a8f8' if r>g*1.3 and r>100 else f'#{r:02x}{g:02x}{b:02x}' for r,g,b in colors]
            palette+=['#000000']*(16-len(palette))
            frames=[]
            for frame in range(9):
                frames.append([0 if (p:=sheet.getpixel((frame*16+x,y)))[3]==0 else colors.index(p[:3])+1 for y in range(32) for x in range(16)])
            asset=dict(version=1,id='runtime_ow',name='Runtime OW fixture',palette=palette,tiles=[],metatiles=[],prefabs=[],sprites=[dict(id='walker',name='Blue walker',width=16,height=32,frames=frames,fps=6)])
            if args.small_ow:
                asset['sprites'][0].update(height=16,frames=[[1 if 3<=i%16<11 and 3<=i//16<15 else 0 for i in range(256)]])
            if args.wide_ow:
                asset['sprites'][0].update(width=32,height=48,frames=[[1+f%2 if 2<=i%32<29 and 2<=i//32<47 else 0 for i in range(32*48)] for f in range(9)])
            binding=content.preview(dict(operations=[op('assets.replace','runtime_ow',value=asset),op('npc.bind-ow','PalletTown',local_id='LOCALID_STUDIO_RUNTIME' if args.new_npc else 'LOCALID_PALLET_SIGN_LADY',asset='runtime_ow',sprite='walker')],notes=[]))
            if args.ow_plan:
                supplied=json.loads(args.ow_plan.read_text());asset=supplied['ow_bundle'];studio_assets.save(root,asset,'new')
                binding=content.preview(supplied['plan'])
                custom_name=studio_ow.name(asset['id'],'walker')
                (output/'ow-plan.json').write_text(json.dumps(supplied['plan'],ensure_ascii=False,indent=2))
            else:custom_name=studio_ow.name('runtime_ow','walker')
            content.save_batch(binding['drafts'])
            (output/'ow-binding.json').write_text(json.dumps(binding,ensure_ascii=False,indent=2)+'\n')
        (output/'proposal.json').write_text(json.dumps(proposal,ensure_ascii=False,indent=2)+'\n')
        test=TEST.replace('teleport 4,10','teleport 5,11') if args.new_npc else TEST
        if args.trades:
            test=trade_fixture.TEST
            if args.new_trade:
                test=test.replace('VAR_0x8004",8','VAR_0x8004",9').replace('trade_mon(8,0)','trade_mon(9,0)').replace('game_trade(8,0)','game_trade(9,0)')
                test=test.replace('let mut game=', 'assert_eq!(firered_data::ingame_trades::id_of("INGAME_TRADE_STUDIO"),Some(9));assert_eq!(firered_data::ingame_trades::id_of("INGAME_TRADE_SEEL"),Some(8));let mut game=',1)
        if args.tutors:
            import studio_tutor_runtime_fixture
            test=studio_tutor_runtime_fixture.TEST
        if args.shop:test=shop_fixture.TEST
        if args.trainer_battle:test=battle_fixture.double_sight_test() if args.trainer_double and args.trainer_sight else battle_fixture.double_test() if args.trainer_double else battle_fixture.sight_test() if args.trainer_sight else battle_fixture.TEST
        if args.native_move:test=native_move_fixture.test(test)
        if args.trainer_name:test=trainer_name_fixture.test(test)
        if args.trainer_art:test=trainer_art_fixture.test(test)
        if args.custom_move:test=battle_fixture.custom_move_test()
        if args.custom_species:
            import studio_species_runtime_fixture
            test=studio_species_runtime_fixture.test(battle_fixture.TEST)
            if args.species_art:test=art_fixture.test(test)
            if args.species_growth:test=growth_fixture.test(test)
        if args.custom_item:
            import studio_item_runtime_fixture
            test=studio_item_runtime_fixture.TEST
            battle=root/'crates/firered-app/src/battle.rs'
            battle.write_text(battle.read_text()+studio_item_runtime_fixture.BATTLE_TEST)
            double_tests=root/'crates/firered-app/src/double_battle/tests'
            for filename,fixture in [('bag.rs',studio_item_runtime_fixture.DOUBLE_TEST),('copy_moves.rs',studio_item_runtime_fixture.DOUBLE_ACCURACY_TEST)]:
                path=double_tests/filename
                path.write_text(path.read_text()+'\n'+fixture)
        if args.update_npc and not args.custom_ow:
            test=test.replace('let trace=crate::debug_proto::run_script', 'let updated=game.npcs.iter().find(|n|n.script=="Custom_Studio_Runtime_Script").unwrap();\n        assert_eq!(updated.sprite_name,"balding_man");\n        assert!(matches!(updated.facing,Direction::Up));\n        let trace=crate::debug_proto::run_script',1)
        if custom_name:
            test=test.replace('let trace=crate::debug_proto::run_script',f'let custom=game.npcs.iter().find(|n|n.script=="Custom_Studio_Runtime_Script").unwrap();\n        assert_eq!(custom.sprite_name,"{custom_name}");\n        assert_eq!(SpriteSheet::npc("{custom_name}").unwrap().frames(),9);\n        let trace=crate::debug_proto::run_script',1)
        if args.small_ow:
            test=test.replace('.unwrap().frames(),9)', '.unwrap().frames(),1)')
            checks=f'let index=game.npcs.iter().position(|n|n.script=="Custom_Studio_Runtime_Script").unwrap();let original=game.npcs[index].facing;let sheet=SpriteSheet::npc("{custom_name}").unwrap();assert_eq!(sheet.frame_size(),(16,16));assert_eq!(sheet.lift(),0);for direction in [Direction::Down,Direction::Up,Direction::Left,Direction::Right] {{game.npcs[index].facing=direction;assert_eq!(game.npc_sheet_frame(&game.npcs[index],&sheet),(0,false));}}game.npcs[index].facing=original;'
            test=test.replace('let trace=crate::debug_proto::run_script',checks+'let trace=crate::debug_proto::run_script',1)
        if args.wide_ow:
            checks=r"""
        let index=game.npcs.iter().position(|n|n.script=="Custom_Studio_Runtime_Script").unwrap();
        let original=(game.npcs[index].px,game.npcs[index].py,game.npcs[index].facing);
        let sheet=SpriteSheet::npc(&game.npcs[index].sprite_name).unwrap();assert_eq!(sheet.frame_size(),(32,48));assert_eq!(sheet.lift(),32);
        game.npcs[index].px=100.0;game.npcs[index].py=80.0;
        for (direction,frame,flip) in [(Direction::Down,0,false),(Direction::Up,1,false),(Direction::Left,2,false),(Direction::Right,2,true)] {
            game.npcs[index].facing=direction;assert_eq!(game.npc_sheet_frame(&game.npcs[index],&sheet),(frame,flip));
            let bg=Rgba::rgb(253,252,251);let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32,SCREEN_H as u32),bg);
            game.draw_npc(&mut fb,index,0,0);
            for y in 0..SCREEN_H {for x in 0..SCREEN_W {
                let mut expected=bg;
                if (92..124).contains(&x) && (48..96).contains(&y) {let fx=(x-92) as usize;let c=sheet.pixel(frame,if flip {31-fx} else {fx},(y-48) as usize);if c.a!=0 {expected=c;}}
                let got=fb.get_pixel(x as u32,y as u32).unwrap();assert_eq!((got.r,got.g,got.b),(expected.r,expected.g,expected.b),"anchor pixel {x},{y}");
            }}
        }
        game.npcs[index].px=original.0;game.npcs[index].py=original.1;game.npcs[index].facing=original.2;
        """
            test=test.replace('let trace=crate::debug_proto::run_script',checks+'let trace=crate::debug_proto::run_script',1)
        if args.map_conditions:test=conditions_fixture.TEST
        if args.map_bindings:test=binding_fixture.TEST
        if args.map_settings_plan:
            import studio_ai_map_settings_runtime_fixture
            test=studio_ai_map_settings_runtime_fixture.TEST
        if args.script_flow:test=flow_fixture.TEST
        if args.connected_map:test=map_fixture.TEST
        if args.movement_sequence:test=movement_fixture.TEST
        if args.battle_return:test=return_fixture.test(double=args.trainer_double)
        if args.wild_map:test=encounter_fixture.TEST
        if args.field_encounters:test=field_fixture.TEST
        if args.gift_npc:test=gift_fixture.test()
        if args.choice_npc:test=choice_fixture.TEST
        if args.map_shift:test=shift_fixture.test()
        if args.hidden_items:test=hidden_fixture.test()
        if args.warp_removal:test=warp_removal_fixture.TEST
        if args.npc_removal:test=removal_fixture.TEST
        if args.npc_identity:test=identity_fixture.TEST
        if args.npc_movement:test=npc_movement_fixture.TEST
        if args.npc_visibility:test=visibility_fixture.TEST
        if args.ai_story_plan:
            import studio_ai_story_runtime_fixture
            test=studio_ai_story_runtime_fixture.TEST
        if args.ai_plan:
            import studio_ai_runtime_fixture
            test=studio_ai_runtime_fixture.TEST
        if args.trainer_removal:test=test.replace('  let output=', '  assert!(firered_data::TrainerDb::load().get("STUDIO_RETIRE_RUNTIME").is_none());\n  let output=',1)
        if args.script_rename:
            test=test.replace('Custom_Studio_Runtime_Script','Custom_Studio_Renamed_Script')
            test=test.replace('        let output=', '        assert!(firered_data::object_scripts::get("Custom_Studio_Runtime_Script").is_none());\n        assert!(firered_data::object_scripts::get("Custom_Studio_Renamed_Script").is_some());\n        let output=',1)
        if args.text_rename:test=test.replace('        let output=', '        assert!(firered_data::text_lines::line("Custom_Studio_Runtime_Text").is_none());\n        assert!(firered_data::text_lines::line("Custom_Studio_Renamed_Text").is_some());\n        let output=',1)
        if args.map_removal:test=test.replace('        let output=', '        assert!(firered_data::GameMap::load("Custom_Studio_RemovedMap").is_none());\n        assert!(!firered_data::GameMap::available().contains(&"Custom_Studio_RemovedMap"));\n        let output=',1)
        if args.record_removal:test=test.replace('        let output=', '        assert!(firered_data::text_lines::line("Studio_Delete_Unused_Text").is_none());\n        assert!(firered_data::object_scripts::get("Studio_Delete_Unused_Script").is_none());\n        let output=',1)
        if args.movement_removal_plan:
            test=movement_removal_fixture.TEST.replace('  let output=', '  assert!(firered_data::movement::MovementSet::shared().sequence("Custom_MovementRoom","Studio_AI_RetiredMovement").is_none());\n  let output=',1)
        if args.evolution_item_plan:
            import studio_evolution_item_runtime_fixture
            test=studio_evolution_item_runtime_fixture.TEST
        if args.ability_text_plan:
            import studio_ability_text_runtime_fixture as ability_fixture
            test=ability_fixture.TEST
        if args.sprite_prefab_plan:test=sprite_prefab_fixture.TEST
        if args.battle_art:test=battle_art_fixture.test(test)
        if args.starter:test=starter_fixture.TEST
        if args.menu:test=menu_fixture.LONG_TEST if args.long_menu else menu_fixture.TEST
        if args.trade_binding:test=trade_binding_fixture.TEST
        if args.item_retirement:
            import studio_item_retirement_runtime_fixture
            test+=studio_item_retirement_runtime_fixture.TEST
        if args.move_retirement:
            import studio_move_retirement_runtime_fixture
            test=studio_move_retirement_runtime_fixture.TEST
        if args.species_retirement:
            import studio_species_retirement_runtime_fixture
            test=studio_species_retirement_runtime_fixture.TEST
        if args.credits_timeline_plan:
            path=root/'crates/firered-app/src/game.rs';path.write_text(path.read_text()+timeline_fixture.TEST)
        if args.credits_scenes_plan:
            path=root/'crates/firered-app/src/game.rs';path.write_text(path.read_text()+credits_scenes_fixture.TEST)
        if args.credits_plan:
            path=root/'crates/firered-app/src/game.rs';path.write_text(path.read_text()+credits_fixture.TEST)
        if args.credits_art_plan:
            path=root/'crates/firered-app/src/game.rs';path.write_text(path.read_text()+credits_art_fixture.TEST)
        if args.ferry_art_plan:
            path=root/'crates/firered-app/src/game.rs';path.write_text(path.read_text()+ferry_art_fixture.TEST)
        if args.hatch_art_plan:
            path=root/'crates/firered-app/src/game.rs';path.write_text(path.read_text()+hatch_art_fixture.TEST)
        if args.field_art_plan:
            path=root/'crates/firered-app/src/game.rs';path.write_text(path.read_text()+field_art_fixture.TEST)
        if args.ball_art_plan:
            for filename,extra in [('ball_anim.rs',ball_art_fixture.BALL),('battle.rs',ball_art_fixture.BATTLE)]:
                path=root/'crates/firered-app/src'/filename;path.write_text(path.read_text()+extra)
        if args.double_animation_plan:
            path=root/'crates/firered-app/src/double_battle.rs';path.write_text(path.read_text()+double_anim_fixture.TEST)
            path=root/'crates/firered-app/src/game.rs';path.write_text(path.read_text()+double_anim_fixture.GAME)
        if args.move_backgrounds_plan:
            path=root/'crates/firered-app/src/battle.rs';path.write_text(path.read_text()+move_bg_fixture.TEST)
        if args.dynamic_battle_art_plan:
            for filename,extra in [('battle.rs',dynamic_art_fixture.BATTLE),('double_battle.rs',dynamic_art_fixture.DOUBLE),('game.rs',dynamic_art_fixture.GAME)]:
                path=root/'crates/firered-app/src'/filename;path.write_text(path.read_text()+extra)
        if args.battle_ui_art_plan:
            for filename,extra in [('battle.rs',battle_ui_fixture.BATTLE),('double_battle.rs',battle_ui_fixture.DOUBLE),('game.rs',battle_ui_fixture.GAME)]:
                path=root/'crates/firered-app/src'/filename;path.write_text(path.read_text()+extra)
        if args.storage_art_plan:
            game=root/'crates/firered-app/src/game.rs';game.write_text(game.read_text()+storage_art_fixture.TEST)
        if args.screen_art_plan:
            screen=root/'crates/firered-app/src/berry_pouch.rs';screen.write_text(screen.read_text()+screen_art_fixture.TEST)
            game=root/'crates/firered-app/src/game.rs';game.write_text(game.read_text()+screen_art_fixture.GAME_TEST)
        if args.title_art_plan:
            title=root/'crates/firered-app/src/title.rs';title.write_text(title.read_text()+title_art_fixture.TEST)
        if args.window_art:
            test=window_art_fixture.TEST
            title=root/'crates/firered-app/src/main_menu.rs';title.write_text(title.read_text()+window_art_fixture.TITLE_TEST)
        if args.ability_retirement:
            retirement=content.preview(dict(operations=[op('record.patch','species:RATTATA',path=['abilities'],value=['RUN_AWAY','GUTS']),op('record.remove','abilities:AI_FOCUS_GUARD')]))
            content.save_batch(retirement['drafts']);(output/'retirement.json').write_text(json.dumps(retirement,ensure_ascii=False,indent=2))
        if args.ability_plan:
            if not args.ability_retirement:
                import studio_custom_ability_summary_fixture
                test+=studio_custom_ability_summary_fixture.TEST.replace('"RATTATA"',json.dumps(args.ability_species or 'RATTATA'))
            for name,extra in [('battle.rs',ability_fixture.SINGLE),('double_battle.rs',ability_fixture.DOUBLE)]:
                if args.ability_turn_end:
                    import studio_ability_turn_runtime_fixture
                    extra+=studio_ability_turn_runtime_fixture.SINGLE if name=='battle.rs' else studio_ability_turn_runtime_fixture.DOUBLE
                if args.ability_heal:
                    import studio_ability_heal_runtime_fixture as heal_fixture
                    extra+=heal_fixture.SINGLE if name=='battle.rs' else heal_fixture.DOUBLE
                if args.ability_species:extra=extra.replace('"RATTATA"',json.dumps(args.ability_species))
                if args.ability_retirement:extra=ability_fixture.retired_test(extra)
                path=root/'crates/firered-app/src'/name;path.write_text(path.read_text()+extra)
        if args.stat_moves:
            for name,extra in [('battle.rs',stat_fixture.SINGLE),('double_battle.rs',stat_fixture.DOUBLE)]:
                path=root/'crates/firered-app/src'/name;path.write_text(path.read_text()+extra)
        if args.ui_art_plan:
            for name,extra in [('party_menu.rs',ui_art_fixture.PARTY),('summary.rs',ui_art_fixture.SUMMARY),('battle.rs',ui_art_fixture.DEX)]:
                path=root/'crates/firered-app/src'/name;path.write_text(path.read_text()+extra)
        if args.ui_tiles_plan:
            for name,extra in [('party_menu.rs',ui_tiles_fixture.PARTY),('summary.rs',ui_tiles_fixture.SUMMARY)]:
                path=root/'crates/firered-app/src'/name;path.write_text(path.read_text()+extra)
        if args.learn_move_art_plan:
            path=root/'crates/firered-app/src/learn_move.rs';path.write_text(path.read_text()+learn_fixture.TEST)
        if args.trainer_card_plan:
            path=root/'crates/firered-app/src/battle.rs';path.write_text(path.read_text()+card_fixture.TEST)
        if args.intro_art_plan:test+=intro_art_fixture.TEST
        if args.player_art:test=player_art_fixture.TEST
        game=root/'crates/firered-app/src/game.rs';game.write_text(game.read_text()+test)
        env=dict(os.environ,CARGO_TARGET_DIR=str(original/'target/studio-dialogue-runtime'),STUDIO_DIALOGUE_OUTPUT=str(output))
        with (output/'test.log').open('w') as log:
            result=subprocess.run(['cargo','test','--offline','--manifest-path',str(root/'Cargo.toml'),'-p','firered-app','--lib','--no-default-features','studio_authored_dialogue_runtime','--','--nocapture'],env=env,stdout=log,stderr=subprocess.STDOUT)
        studio.ROOT=original
        unchanged=all((hashlib.sha256(p.read_bytes()).hexdigest() if p.exists() else None)==before[str(p)] for p in sources)
        report=dict(passed=result.returncode==0,source_assets_unchanged=unchanged,new_npc=args.new_npc,updated_npc=args.update_npc,custom_ow=args.custom_ow,small_ow=args.small_ow,wide_ow=args.wide_ow,shop=args.shop,trainer_battle=args.trainer_battle,trainer_sight=args.trainer_sight,trainer_double=args.trainer_double,custom_move=args.custom_move,scope=('New trainer + text + battle script + NPC binding; actual talk, win, defeated state, postbattle dialogue, no repeat battle, player control and screenshots' if args.trainer_battle else 'Saved text + dialogue template + NPC creation/binding/update, actual game input, facing, lock/release and screenshots'))
        if args.ability_plan:report.update(ability_plan=str(args.ability_plan),scope='Unmodified supplied ability/species proposal saved and compiled: single/double entry, turn non-repetition, switch out/in, party serialization and description. Dialogue smoke also retained.')
        if args.ability_species:report.update(ability_species=args.ability_species)
        if args.ability_heal:report.update(ability_heal=True,healing_scope='Supplied plan: real single/double turns heal once, clamp at max HP, no allied healing, single switch turn and faint guard; generation provenance is recorded by the separate assistant report.')
        if args.ability_turn_end:report.update(turn_end=True,turn_end_scope='Single/double normal and voluntary-switch turns: two speed stages once per turn, clamp at six, entry effect does not repeat, fainted bearer skipped by end-turn chain; single switch advances turn counter.')
        if args.ability_retirement:report.update(retirement=True,scope='Created/bound ability then retired with species migration; reconstructed legacy serialized party retains custom identity and runtime behavior through single/double entry and switches. New species uses native ability. No user save touched.')
        if args.stat_moves:report.update(stat_moves=True,scope='Saved authored stat moves; actual single/double turn execution, own versus opponent targets, spread, substitute, mist, protect, missed low-accuracy moves, stage cap, change text and PP. Also retains dialogue control smoke.')
        if args.learn_move_art_plan:report.update(learn_move_art=True,real_codex_plan=str(args.learn_move_art_plan),scope='Unchanged AI plan saved and compiled; raw resources and actual background, full info sheet in both palettes and both arrows compared pixelwise. Full move-relearner screen screenshot, not full interactive menu flow.')
        if args.trainer_card_plan:report.update(trainer_card=True,real_codex_plan=str(args.trainer_card_plan),scope='Unchanged AI plan compiled; all card tiles, palettes and maps compared; actual-render upper eight rows and every opaque badge/star pixel compared for both genders and five star variants. Full card screenshots captured, not full-frame pixel comparisons.')
        if args.ui_tiles_plan:report.update(ui_tiles=True,real_codex_plan=str(args.ui_tiles_plan),scope='Unchanged AI tile bank plan saved and compiled; raw indices/palette banks and real party background plus all four summary tilemap renderings compared pixelwise. Full-party screenshot and dialogue smoke retained.')
        if args.ui_art_plan:report.update(ui_art=True,real_codex_plan=str(args.ui_art_plan),scope='Unmodified actual AI plan saved and compiled; all party/type/keypad icon frames drawn by actual UI functions and compared pixelwise; caught marker rendered in the actual numerical dex list. Dialogue smoke retained.')
        if args.intro_art_plan:report.update(intro_art=True,real_codex_plan=str(args.intro_art_plan),scope='Unchanged supplied intro portrait plan saved and compiled; three bound RGBA portraits, scene selection and full-frame transparency/fade checks (black/white 0/8/16); dialogue smoke retained.')
        if args.double_animation_plan:report.update(double_animation=True,supplied_plan=str(args.double_animation_plan),scope='Saved unchanged actual-Codex background proposal consumed by double animation bridge: all active background views with player/enemy and left/right contexts, exact restore, fade/HUD separation and real player/enemy/partner Psychic action playback.')
        if args.move_backgrounds_plan:report.update(move_backgrounds=True,supplied_plan=str(args.move_backgrounds_plan),scope='27 saved background getters; all active backgrounds rendered through controlled native animation scripts with restoration, fade levels and native Psychic script rendering. BG_NONE sentinel retained. Double animation player not covered.')
        if args.credits_timeline_plan:report.update(credits_timeline=True,supplied_plan=str(args.credits_timeline_plan),scope='Saved timeline consumed by authored game entry: full pixel comparisons with editor for map shots and both player genders, stable staff IDs, mon cutaways, scales/fades, closing/wait states. Field map/actor/flags remain unchanged during playback, then input and field return work. Source-default native mon state expansion is approximate, not original-ROM parity.')
        if args.credits_timeline_plan:
            cfg=json.loads((output/'expected-timeline.json').read_text())
            report['credits_cry_cues']=[dict(index=i,species=c['cry_species'],frame=c.get('cry_frame',0)) for i,c in enumerate(cfg['commands']) if c.get('cry_species','none')!='none']
        if args.credits_scenes_plan:report.update(credits_scenes=True,supplied_plan=str(args.credits_scenes_plan),scope='Saved supplied scene configuration compiled into real game; full scene composites across staff pages, sequence repeats, walk-pose boundaries and u32 clock wrap match editor preview except independent font mask. Actual configured staff/copyright timers, skip, ending and field return verified.')
        if args.credits_plan:report.update(credits=True,supplied_plan=str(args.credits_plan),scope='Saved supplied staff-page proposal compiled into actual engine; complete ordered text, independently decoded glyph pixels for every page, automatic timing, skip/copyright/THE END and field return. Empty roll supported by same fixture.')
        if args.credits_art_plan:report.update(credits_art=True,supplied_plan=str(args.credits_art_plan),scope='Unchanged actual Codex credit artwork save: all 19 original/logical artwork getters, eight scene groups with six walk poses and eight local ground frames, separate visible closing images, full game skip/ending/field return. Text pixels excluded from scene-art comparisons; NPC dialogue smoke retained.')
        if args.ferry_art_plan:report.update(ferry_art=True,supplied_plan=str(args.ferry_art_plan),scope='Unchanged actual Codex ferry-art save: native indices/palettes, both full layouts, full pixel comparisons for 13 times in each direction, whole-sprite mirrors, all source wake frames, actual harbor script menu/crossing/arrival/release. NPC dialogue smoke retained.')
        if args.hatch_art_plan:report.update(hatch_art=True,supplied_plan=str(args.hatch_art_plan),scope='Unchanged actual Codex hatch-art save: native indices/palettes/full layout, both scene background renderers with flips, independent egg/shard frames and palettes, actual egg-step hatch through prompt/decline/return. NPC dialogue smoke retained.')
        if args.field_art_plan:report.update(field_art=True,supplied_plan=str(args.field_art_plan),scope='Unchanged actual Codex field-art save: native index/palette preservation; grass, dust, heal/HoF monitors and indexed glow, emotes and indoor/outdoor field-move pattern rendering. Effects are seeded; NPC dialogue smoke retained.')
        if args.ball_art_plan:report.update(ball_art=True,supplied_plan=str(args.ball_art_plan),scope='Saved actual Codex ball-art proposal: all twelve sheets and particle getter/frame/fade/mirror render checks, actual battle capture drawing for twelve kinds, plus NPC dialogue smoke.')
        if args.dynamic_battle_art_plan:report.update(dynamic_battle_art=True,supplied_plan=str(args.dynamic_battle_art_plan),scope='Seventeen saved dynamic battle sources: native element/back-frame/palette getters, HP thresholds/all EXP fills, single/double status and HP rendering, text colors, both five-pose avatar throw sheets, field wild/Safari avatar selection.')
        if args.battle_ui_art_plan:report.update(battle_ui_art=True,supplied_plan=str(args.battle_ui_art_plan),scope='Twelve saved battle/interface resources: getters, single/double/safari healthbox borders in full battle draws, floating enemy shadow, shared arrows/swap/tray drawers and evolution background/textbox scene.')
        if args.storage_art_plan:report.update(storage_art=True,supplied_plan=str(args.storage_art_plan),scope='Supplied storage artwork saved unchanged; seven resource getters, idle/active wave phases, panel/background transparency, moving pattern, cursor/shadow and mark-zero pixels checked in actual engine. Dialogue smoke retained.')
        if args.screen_art_plan:report.update(screen_art=True,real_codex_plan=str(args.screen_art_plan),scope='Unchanged supplied screen-art plan saved/compiled; all five RGBA resources, berry-pouch and five-pocket bag background/sprite pixels, and item-PC withdraw/deposit background pixels checked in actual renderers. Dialogue smoke retained.')
        if args.title_art_plan:report.update(title_art=True,real_codex_plan=str(args.title_art_plan),scope='Unchanged supplied title plan saved and compiled; all four bound layers equal saved RGBA, actual startup grayscale and settled composite pixel checks; dialogue smoke retained.')
        if args.window_art:report.update(window_art=True,scope='Saved 13 window palettes including map-name/save standard border: all border renderers, real NPC/sign interactions, dialogue dismissal and walking; all ten saved frame selections loaded through title-menu ticks into VRAM and palette; all ten rendered title-menu screenshots.')
        if args.move_retirement:report.update(move_retirement=True,scope='Retired move keeps its numeric ID and existing party serialization; battle executes it with native template damage and consumes its own PP. No user save modified.')
        if args.species_retirement:report.update(species_retirement=True,scope='Retired species keeps numeric identity, front/back/icon and growth; existing party serialization restores species and battles with native-template damage/PP. User saves unchanged.')
        if args.player_art:report.update(player_art=True,scope='Saved player sheet bindings: every frame matches recolored fixture; actual party-menu SURF entry, riding animation, shore return and walking art restoration; complete CUT interaction checks all five toss poses, obstacle removal and player control.')
        if args.movement_removal_plan and result.returncode==0:report.update(movement_removal=True,real_ai_plan=True,scope='Actual Codex deletion saved unchanged; compiled MovementSet no longer resolves retired label; existing scoped NPC route, dialogue/wait, release and walking execute normally in isolated game')
        if args.evolution_item_plan and result.returncode==0:report.update(evolution_item=True,real_ai_plan=True,scope='Unchanged actual Codex item.create and growth.replace batch compiled into game; native stone refused for exclusive condition, custom stone completes evolution scene, consumes its own inventory only and releases control')
        if args.ability_text_plan and result.returncode==0:report.update(ability_text=True,real_ai_plan=True,scope='Unchanged actual Codex ability description plan saved in isolation; normal menu navigation opens skills page; authored description glyph pixels match runtime render; source assets unchanged')
        if args.sprite_prefab_plan and result.returncode==0:report.update(sprite_prefab=True,real_ai_plan=True,scope='Unchanged actual Codex sprite conversion/mount/stamp plan; actual renderer and player collision, transparent cells, source assets unchanged',prefab_pixels=sprite_prefab_fixture.verify(output))
        if args.battle_art and result.returncode==0:report.update(battle_art=True,background_pixels=battle_art_fixture.verify(output))
        if args.trades:report.update(trades=True,new_trade=args.new_trade,scope='Saved trade edits; actual game request lookup and create/finish handlers exchange PIKACHU for RATTATA with authored nickname, OT, item, IVs and second ability. Level preserved and trade notice correct. OT gender, five contest conditions and sheen copied; save/load roundtrip, legacy defaults, beauty evolution eligibility and identity retention after evolution verified. Full NPC conversation and animation not exercised.')
        if args.tutors:report.update(tutors=True,actual_codex_plan=bool(args.tutor_plan),scope='Saved BULBASAUR tutor compatibility [0,15]. Actual game script_tutor_pick teaches MEGA_PUNCH and FRENZY_PLANT with PP and success result, rejects removed SWORDS_DANCE without changing moves. Handler invoked directly; full tutor NPC conversation not exercised.')
        if args.wide_ow:report.update(actual_codex_plan=bool(args.ow_plan),scope='Saved 32x48 nine-frame NPC art and dialogue binding; all framebuffer pixels match bottom-centered art in four facings, including right mirror; actual talk, lock/release and walking run in game.')
        if args.shop:report.update(actual_codex_plan=bool(args.shop_plan),scope='Saved shop inventory, object script and NPC binding; actual interaction opens POTION/ANTIDOTE stock, purchases one POTION for 300, updates bag and money, exits and releases script/player control. Source assets unchanged.')
        if args.native_move:report.update(native_move=True,scope='Saved native TACKLE animation override; actual battle uses TACKLE, spends its PP and creates gEmberSpriteTemplate. Victory, postbattle dialogue and walking preserved; screenshot review required.')
        if args.trainer_name:report.update(trainer_name=True,scope='Existing YOUNGSTER_BEN renamed through Studio record.patch with unchanged ID and party. Actual NPC challenge uses ALEX in battle name fields; battle victory retains original defeated ID, authored postbattle dialogue and movement work. Screenshot review required.')
        if args.map_conditions:report.update(map_conditions=True,scope='Ordered authored frame and warp-entry condition tables run first matching standalone scripts in the real engine. Frame condition state changes prevent retrigger over 160 frames and after save/load; actual reciprocal warp travel runs the entry condition once per arrival. Source assets unchanged.')
        if args.map_bindings:report.update(map_bindings=True,scope='Authored bindings saved atomically with new maps and scripts. Actual initial load/resume, reciprocal warp transition/load/resume, save/load verified; return-to-field dispatch invoked directly, not via a battle. Source assets unchanged.')
        if args.script_flow:report.update(structural_script=True,scope='Authored object/map/trigger scripts execute renamed call/return and branches, on_load, coordinate and sign events, dialogue, flags, release and save/load in the actual engine; source assets unchanged.')
        if args.trainer_removal:report.update(trainer_removal=True,scope='Retire a trainer while preserving all source slots; actual engine rejects its identity and the following trainer still battles, wins, records defeat and uses postbattle dialogue.')
        if args.script_rename:report.update(script_rename=True,actual_codex_plan=bool(args.script_rename_plan),scope='Saved script entry rename plus automatic NPC reference migration; old entry absent, renamed script opens actual dialogue, closes and releases player control. Source assets unchanged.')
        if args.text_rename:report.update(text_rename=True,actual_codex_plan=bool(args.text_rename_plan),scope='Saved text rename plus automatic script references; old label absent, new label present, actual NPC dialogue opens, closes and releases player control.')
        if args.battle_return:report.update(battle_return=True,scope='Authored map resume and return-to-field hooks execute once after a complete trainer battle; postbattle dialogue and walking remain usable without replaying hooks.')
        if args.movement_sequence:report.update(movement_sequence=True,scope='New map plus common and map-specific movement sequences; actual NPC interaction uses scoped sequence, waits for completion, displays dialogue and releases player control.')
        if args.field_encounters:report.update(field_encounters=True,scope='Authored water, all three rod groups and Rock Smash tables; actual Surf step, rod item use and rock script trigger expected species/levels, each battle settles back to field.')
        if args.map_removal:report.update(map_removal=True,scope='Create and remove an authored map in isolation, then compile; runtime map lookup and listing exclude it while retained NPC dialogue, release and walking still work. Native maps are not deleted.')
        if args.record_removal:report.update(record_removal=True,scope='Saved unused dialogue/script deletion compiled into the actual engine; both lookups absent, retained authored NPC dialogue opens, closes, releases control and walking resumes. Original project content unchanged.')
        if args.map_settings_plan:report.update(real_ai_map_settings=True,unmodified_ai_plan=True,scope='Unmodified actual Codex plan saved in isolation: native material pixels/palettes, map type/battle-scene header selection, actual music dispatch, running and bicycle permissions, NPC dialogue/release and save/load in the engine. Battle-scene artwork is not visually exercised.')
        if args.script_flow_plan:report.update(real_ai_script_tables=True,unmodified_ai_plan=True)
        if args.ai_plan:report.update(ai_plan=True,scope='The unmodified plan produced by the real in-editor Codex job is previewed and saved in an isolated project. Actual NPC and background interaction dialogue, conditional coordinate trigger, and reciprocal warp travel execute in the real engine. No project content or user saves are changed. Image generation and broader authoring are outside this fixture.')
        if args.custom_item:
            report.update(custom_item=True,custom_item_art=json.loads((output/'custom-item-art.json').read_text()),scope='Recolored pixel-editor item icon rendered in field bag with every visible pixel verified; bag closes and player walks. Saved item.create batch in real engine; field/single handlers and doubles bag menu flow; independent consumption/refusals; custom HM direct/replacement reuse and TM consumption, authored teach move, already-known/incompatible/HM-forget refusal; custom single-battle evasion and Scope Lens/Lucky Punch/Stick critical effects: paired 120 seeds each plus wrong-species controls; custom Bright Powder/Lax Incense double-battle accuracy: 120 paired seeds per template and unchanged held identities; custom evolution stone identity-first dispatch and pending evolution, custom Metal Coat trade gate/consumption and prefixed native identities, custom Everstone level/friendship/trade prevention, either-parent Lax/Sea Incense breeding, Soothe Bell friendship/cap, test reward-helper Macho Brace EVs; custom Choice Band physical damage and unchanged special damage, EXP Share/Lucky Egg experience allocation with fainted/level-100/traded/trainer cases, custom Charcoal/Light Ball damage, Leftovers in singles/doubles, custom Oran consumption/threshold and last-consumed identity, custom Chesto sleep/nightmare cure. Other special templates and full field/single menu flows remain unverified.')
        if args.custom_species:
            report.update(custom_species=True,scope='New species + trainer + dialogue/NPC saved together; actual talk-triggered battle and victory, custom enemy identity, native template front/back/icon bytes, growth and TM compatibility. Independent display name and native cry-template sample/ID/rate are verified. Custom artwork and imported audio remain unverified.')
        if args.trainer_art and result.returncode==0:report['portrait_pixel_check']=trainer_art_fixture.verify_frame(output)
        if args.trainer_art:report.update(trainer_art=True,scope='One saved batch creates a custom indexed portrait, trainer, battle dialogue and NPC binding. Actual talk-triggered battle uses the custom portrait, wins and returns to dialogue and walking. Screenshot pixel comparison performed separately.')
        if args.species_art:
            report.update(species_art=True,scope='Single proposal creates pixel assets, species and trainer/NPC battle. Runtime front/back/two icon frames equal saved indexed sprite pixels; actual battle shows custom front and back, completes victory and postbattle dialogue. Imported audio and broader game editing remain outside this fixture.')
        if args.species_growth:
            report.update(species_growth=True,scope='Species creation and growth.replace saved in one atomic proposal, then compiled into real engine. Independent experience curve, initial and level-up moves, level evolution threshold and applied evolution, all 58 TM/HM compatibility values and species bitmap verified. Talk-triggered custom-species trainer battle completes. Evolution animation and every evolution condition remain outside this fixture.')
        if args.connected_map:
            report.update(connected_map=True,scope='One saved proposal creates a map, NPC, text, script and reciprocal region connection. Real game walks from PalletTown across the new boundary, opens authored NPC dialogue, releases control and walks back. Rebound background interaction executes the new text on A; a coordinate trigger with an updated variable value stays silent until its variable condition is armed, then executes on an actual step. Two newly appended reciprocal warps execute on suitable native warp tiles and return to the source map. Teleports only position the player inside each map; both transitions use movement input.')
        if args.wild_map:
            report.update(wild_map=True,scope='One saved proposal creates species, grass map and encounter tables. Actual walking triggers a wild battle with the configured species and level range; battle reaches the move menu, finishes and returns to the authored map. Water, fishing and rock-smash triggering are outside this fixture.')
        if args.ai_story_plan:report.update(real_ai_story=True,scope='Unmodified actual Codex plan saved in isolation; default conditional NPC, YES/NO/cancel state actions, save/load, linked NPC responses and restored movement verified in engine.')
        if args.npc_visibility:report.update(npc_visibility=True,scope='Saved custom NPC visibility flag is set and cleared by actual dialogue, then hides and restores the NPC after actual save/load.')
        if args.map_shift:report.update(map_shift=True,scope='Saved whole-map wrap shift aligns actual terrain collision, NPC, background dialogue, coordinate trigger, hidden loot and warp travel; identities and save/reload verified.')
        if args.hidden_items:report.update(hidden_items=True,scope='Authored hidden pickups run in engine: full-stack failure retains pickup, retry succeeds, underfoot rule, quantities, no duplicates, save/reload and native pickup compatibility.')
        if args.warp_removal:report.update(warp_removal=True,scope='Actual content tools remove a warp and redirect/reindex inbound links; real travel checks the replacement, deleted tile, later and earlier exits, and save/reload.')
        if args.npc_removal:report.update(npc_removal=True,scope='Actual content tools delete first and last NPCs and create a replacement; engine keeps survivor ID 2, replacement ID 4, retired IDs 1/3 absent, dialogue and save/reload verified.')
        if args.npc_identity:report.update(npc_identity=True,scope='Stable explicit IDs load from isolated authored assets and survive runtime list deletion/reordering; name, numeric and variable references agree; dialogue and save/reload work; native guard numbering remains compatible. Editor deletion is not covered.')
        if args.npc_movement:report.update(npc_movement=True,scope='Saved NPC patrol, wander, and four-direction route types run in engine; checks cover ranges, terrain collision, and repeated route order with the native home-axis shortcut.')
        if args.choice_npc:report.update(choice_npc=True,scope='Saved branching dialogue executes YES, NO and cancel responses, applies branch-specific variables and flags, verifies their save/load persistence, reads them through authored variable/flag conditional interactions after reload and restores player control.')
        if args.gift_npc:
            report.update(gift_npc=True,scope='Saved item, texts, one-time gift script and NPC binding execute through actual dialogue. Full stack refuses without setting claim flag; retry grants two custom items; repeated interaction and actual save-file reload prevent another claim, including after making room. Saved map-entry script parameter moves the NPC to (7,15) after reload. Player control is restored. Other gift/reward mechanics are outside this fixture.')
        if args.trade_binding:report.update(trade_binding=True,scope='Actual saved NPC interaction: confirmation decline, party cancellation, wrong species, trade animation and success, repeat prevention, lock release.')
        if args.menu:report.update(menu=True,scope='Saved new multichoice menu, texts, script branches and NPC binding compiled. Actual interaction selects all three options and B cancellation, verifies VAR_RESULT, dialogue and control release.')
        if args.starter:report.update(starter=True,scope='Saved native starter script species/level edits. Actual ball preview, confirmation, level-9 Pikachu gift, nickname decline, rival choice/control release, save/load, evolution and GetStarterSpecies query verified; legacy saves retain native slot fallback.')
        if args.long_menu:report.update(long_menu=True,scope='Saved 12-option script.menu and NPC. Actual input selects all twelve outcomes and cancels; window stays within screen, screenshots of first/last selection, branch text/result/control release verified.')
        (output/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
        if not report['passed'] or not unchanged:raise SystemExit(1)

if __name__=='__main__':main()
