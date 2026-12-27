"""Data-only gameplay scenarios for isolated Studio proposal verification.

Scenarios use ordinary input after a test-only post-starter starting fixture.
After startup they cannot execute scripts directly, set flags, award items or force victory.
Optional badges lists unique badge numbers 1–8 in the initial fixture only;
arbitrary story flags remain forbidden even in that fixture.
Optional pc_fill seeds ordinary non-egg mons at startup only; pc_count/pc_eggs
are read-only assertions, never gameplay mutation steps.
"""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]


def validate(value):
    def fields(obj, required, optional=()):
        if not isinstance(obj, dict) or not set(required) <= obj.keys() or obj.keys() - set(required) - set(optional):
            raise ValueError('Unexpected or missing scenario fields')

    def integer(n, lo, hi):
        if type(n) is not int or not lo <= n <= hi:
            raise ValueError('Scenario integer out of range')

    def text(s):
        if not isinstance(s, str) or not s or len(s) > 256:
            raise ValueError('Scenario needs a nonempty bounded string')

    def expectation(e):
        fields(e, (), ('money', 'map', 'map_label', 'banner', 'tile', 'flags', 'items', 'defeated', 'party', 'music', 'dialogue', 'dialogue_open', 'diploma_open', 'idle', 'battle', 'battle_phase', 'battle_enemy', 'battle_message', 'party_moves', 'party_abilities', 'party_hp', 'party_hp_full', 'party_eggs', 'menu', 'menu_message', 'menu_item', 'interface_open', 'vars', 'npcs', 'pc_count', 'pc_eggs', 'world_region', 'map_section', 'menu_region', 'fly_unlocked'))
        if not e:
            raise ValueError('Empty expectation cannot prove a scenario condition')
        if 'money' in e:integer(e['money'],0,999999)
        for key in ('pc_count','pc_eggs'):
            if key in e:integer(e[key],0,420)
        for key in ('map', 'map_label', 'banner', 'music', 'dialogue', 'battle_phase', 'battle_message', 'menu', 'menu_message', 'menu_item', 'world_region', 'map_section', 'menu_region'):
            if key in e:
                text(e[key])
        if 'tile' in e:
            if not isinstance(e['tile'], list) or len(e['tile']) != 2:
                raise ValueError('Tile needs two coordinates')
            for n in e['tile']:
                integer(n, 0, 254)
        if 'fly_unlocked' in e:
            if not isinstance(e['fly_unlocked'],dict) or not 1<=len(e['fly_unlocked'])<=64:raise ValueError('Invalid fly assertions')
            for name,enabled in e['fly_unlocked'].items():
                text(name)
                if type(enabled) is not bool:raise ValueError('Fly assertions must be booleans')
        for key in ('flags', 'items', 'vars'):
            if key in e:
                if not isinstance(e[key], dict) or not 1 <= len(e[key]) <= 64:
                    raise ValueError('Invalid state assertions')
                for name, n in e[key].items():
                    text(name)
                    if key == 'flags':
                        if type(n) is not bool:
                            raise ValueError('Flag assertions must be booleans')
                    else:
                        integer(n, 0, 65535 if key == 'vars' else 999)
        for key in ('defeated', 'party'):
            if key in e:
                if not isinstance(e[key], list) or len(e[key]) > 64:
                    raise ValueError('Invalid assertion list')
                for name in e[key]:
                    text(name)
                if key == 'defeated' and not e[key]:
                    raise ValueError('Defeated-trainer assertion cannot be empty')
        if 'party_abilities' in e:
            if not isinstance(e['party_abilities'],list) or not 1<=len(e['party_abilities'])<=6:raise ValueError('Expected abilities needs 1–6 members')
            for ability in e['party_abilities']:
                if ability is not None:text(ability)
        if 'party_eggs' in e:
            if not isinstance(e['party_eggs'],list) or not 1<=len(e['party_eggs'])<=6 or any(type(v) is not bool for v in e['party_eggs']):raise ValueError('Expected egg states needs 1–6 booleans')
        if 'party_hp_full' in e:
            if not isinstance(e['party_hp_full'],list) or not 1<=len(e['party_hp_full'])<=6 or any(type(v) is not bool for v in e['party_hp_full']):raise ValueError('Expected full HP needs 1–6 booleans')
        if 'party_hp' in e:
            if not isinstance(e['party_hp'],list) or not 1<=len(e['party_hp'])<=6:raise ValueError('Expected HP needs 1–6 members')
            for hp in e['party_hp']:integer(hp,0,65535)
        if 'party_moves' in e:
            parties=e['party_moves']
            if not isinstance(parties,list) or not 1<=len(parties)<=6:raise ValueError('Expected party moves need 1–6 members')
            for moves in parties:
                if not isinstance(moves,list) or len(moves)>4:raise ValueError('Expected member moves need 0–4 slots')
                for move in moves:
                    if not isinstance(move,list) or len(move)!=2:raise ValueError('Expected move needs name and PP')
                    text(move[0]);integer(move[1],0,255)
        if 'battle_enemy' in e:
            enemy=e['battle_enemy']
            fields(enemy, ('species', 'moves'), ('display_name','level'))
            if 'level' in enemy:integer(enemy['level'],1,100)
            if 'display_name' in enemy:text(enemy['display_name'])
            text(enemy['species'])
            if not isinstance(enemy['moves'],list) or not 1<=len(enemy['moves'])<=4:
                raise ValueError('Enemy expectation needs 1–4 moves')
            for name in enemy['moves']:text(name)
        if 'npcs' in e:
            if not isinstance(e['npcs'],dict) or not 1<=len(e['npcs'])<=64:raise ValueError('NPC observations need 1–64 local IDs')
            for id, npc in e['npcs'].items():
                text(id);fields(npc,(),('tile','facing','frame','flip','hidden','sprite','frames'))
                if not npc:raise ValueError('Empty NPC observation')
                if 'tile' in npc:
                    if not isinstance(npc['tile'],list) or len(npc['tile'])!=2:raise ValueError('NPC tile requires two coordinates')
                    for n in npc['tile']:integer(n,0,254)
                if 'facing' in npc and npc['facing'] not in ('up','down','left','right'):raise ValueError('Invalid NPC facing')
                for key in ('frame','frames'):
                    if key in npc:integer(npc[key],0 if key=='frame' else 1,1024)
                for key in ('hidden','flip'):
                    if key in npc and type(npc[key]) is not bool:raise ValueError('NPC flag must be boolean')
                if 'sprite' in npc:text(npc['sprite'])
        for key in ('idle', 'battle', 'dialogue_open', 'interface_open', 'diploma_open'):
            if key in e and type(e[key]) is not bool:
                raise ValueError('State assertion must be boolean')

    fields(value, ('version', 'start', 'steps'))
    if type(value['version']) is not int or value['version'] != 1:
        raise ValueError('Unsupported scenario version')
    start = value['start']
    fields(start, ('map', 'x', 'y'), ('party', 'bag', 'pc_fill', 'badges'))
    text(start['map'])
    integer(start['x'], 0, 254)
    integer(start['y'], 0, 254)
    if 'badges' in start:
        badges=start['badges']
        if not isinstance(badges,list) or len(badges)>8:raise ValueError('Starter badges need at most eight entries')
        for badge in badges:integer(badge,1,8)
        if len(set(badges))!=len(badges):raise ValueError('Starter badges must be unique')
    if 'bag' in start:
        if not isinstance(start['bag'], dict) or len(start['bag']) > 64:
            raise ValueError('Scenario bag needs at most 64 items')
        for name, quantity in start['bag'].items():
            text(name)
            integer(quantity, 1, 999)
    if 'pc_fill' in start:
        fill=start['pc_fill'];fields(fill,('species','level','moves','count'))
        text(fill['species']);integer(fill['level'],1,100);integer(fill['count'],0,420)
        if not isinstance(fill['moves'],list) or not 1<=len(fill['moves'])<=4:raise ValueError('PC fixture needs 1–4 moves')
        for move in fill['moves']:text(move)
    if 'party' in start:
        if not isinstance(start['party'], list) or not 1 <= len(start['party']) <= 6:
            raise ValueError('Scenario party must contain 1–6 members')
        for mon in start['party']:
            fields(mon, ('species', 'level', 'moves'))
            text(mon['species'])
            integer(mon['level'], 1, 100)
            if not isinstance(mon['moves'], list) or not 1 <= len(mon['moves']) <= 4:
                raise ValueError('Scenario member needs 1–4 moves')
            for name in mon['moves']:
                text(name)
    steps = value['steps']
    if not isinstance(steps, list) or not 1 <= len(steps) <= 256:
        raise ValueError('Scenario needs 1–256 steps')
    assertions = 0
    budget = 0
    for step in steps:
        if not isinstance(step, dict):
            raise ValueError('Scenario steps must be objects')
        kind = step.get('kind')
        if kind in ('walk', 'face'):
            fields(step, ('kind', 'direction', 'tiles') if kind == 'walk' else ('kind', 'direction'))
            if step['direction'] not in ('up', 'down', 'left', 'right'):
                raise ValueError('Invalid direction')
            if kind == 'walk':
                integer(step['tiles'], 1, 255)
                budget += step['tiles'] * 16
        elif kind == 'tap':
            fields(step, ('kind','button'))
            if step['button'] not in ('A','B','Start','Select','Up','Down','Left','Right'):raise ValueError('Invalid tap button')
            budget+=2
        elif kind == 'wait':
            fields(step, ('kind', 'frames'))
            integer(step['frames'], 1, 60000)
            budget += step['frames']
        elif kind == 'press_until':
            fields(step, ('kind', 'button', 'limit', 'expect'), ('must_see_trainer', 'forbid_battle'))
            if step['button'] not in ('A', 'B'):
                raise ValueError('Invalid advance button')
            integer(step['limit'], 1, 60000)
            budget += step['limit']
            expectation(step['expect'])
            assertions += 1
            if 'must_see_trainer' in step:
                text(step['must_see_trainer'])
            if 'forbid_battle' in step and type(step['forbid_battle']) is not bool:
                raise ValueError('forbid_battle must be boolean')
            if step.get('forbid_battle') and 'must_see_trainer' in step:
                raise ValueError('Contradictory battle expectations')
        elif kind == 'assert':
            fields(step, ('kind', 'expect'))
            expectation(step['expect'])
            assertions += 1
        elif kind in ('reload', 'screenshot'):
            fields(step, ('kind',))
        else:
            raise ValueError('Unsupported scenario action')
    if assertions == 0 or budget > 200000:
        raise ValueError('Scenario requires assertions and a bounded input budget')
    return value


RUST_PROBE = r'''
    #[test]
    fn studio_proposal_gameplay_scenario() {
        use serde_json::{Value, json};
        fn npc_states(g:&FireRedGame)->Value {
            let mut states=serde_json::Map::new();
            for n in &g.npcs {
                let sheet=g.sprites.iter().find(|(name,_)|name==&n.sprite_name).map(|(_,s)|s);
                let pose=sheet.map(|s|g.npc_sheet_frame(n,s));
                let facing=match n.facing {Direction::Up=>"up",Direction::Down=>"down",Direction::Left=>"left",Direction::Right=>"right"};
                states.insert(n.local_id.clone().unwrap_or_else(||n.local_id_num.to_string()),json!({"tile":[(n.px/16.0).floor() as i32,(n.py/16.0).floor() as i32],"facing":facing,"sprite":n.sprite_name,"hidden":n.hidden,"frame":pose.map(|p|p.0),"flip":pose.map(|p|p.1),"frames":sheet.map(|s|s.frames())}));
            }
            Value::Object(states)
        }
        fn matches(g: &FireRedGame, e: &Value) -> bool {
            if let Some(n)=e.get("money") {if g.money as u64!=n.as_u64().unwrap(){return false;}}
            if let Some(n)=e.get("pc_count") {if g.pc_boxes.iter().map(|b|b.mons.len()).sum::<usize>()!=n.as_u64().unwrap() as usize{return false;}}
            if let Some(n)=e.get("pc_eggs") {if g.pc_boxes.iter().flat_map(|b|&b.mons).filter(|m|m.is_egg).count()!=n.as_u64().unwrap() as usize{return false;}}
            if let Some(v)=e.get("world_region") {if firered_data::region_map::region_of_map(g.current_map_name())!=v.as_str().unwrap(){return false;}}
            if let Some(v)=e.get("map_section") {if firered_data::region_map::section_of_map(g.current_map_name()).map(|s|s.id)!=v.as_str(){return false;}}
            if let Some(v)=e.get("menu_region") {if g.menu.as_ref().map(|m|m.world_region.as_str())!=v.as_str(){return false;}}
            if let Some(v)=e.get("fly_unlocked") {for(id,want)in v.as_object().unwrap(){if firered_data::region_map::authored_fly(id).is_none()||firered_data::region_map::fly_unlocked(id,|flag|g.has_flag(flag))!=want.as_bool().unwrap(){return false;}}}
            if let Some(map)=e.get("map") {if g.current_map_name()!=map.as_str().unwrap(){return false;}}
            if let Some(label)=e.get("map_label") {if banner_text(g.current_map_name())!=label.as_str().unwrap(){return false;}}
            if let Some(label)=e.get("banner") {if g.map_banner.as_ref().map(|b|b.0.as_str())!=label.as_str(){return false;}}
            if let Some(tile)=e.get("tile") {if g.actor.tile()!=(tile[0].as_i64().unwrap() as i32,tile[1].as_i64().unwrap() as i32){return false;}}
            if let Some(flags)=e.get("flags") {for (name,want) in flags.as_object().unwrap(){if g.has_flag(name)!=want.as_bool().unwrap(){return false;}}}
            if let Some(items)=e.get("items") {for (name,want) in items.as_object().unwrap(){if g.bag.count(name) as u64!=want.as_u64().unwrap(){return false;}}}
            if let Some(ids)=e.get("defeated") {for id in ids.as_array().unwrap(){if !g.defeated_trainers.iter().any(|n|n==id.as_str().unwrap()){return false;}}}
            if let Some(party)=e.get("party") {if g.party.iter().map(|m|m.species.as_str()).collect::<Vec<_>>()!=party.as_array().unwrap().iter().map(|n|n.as_str().unwrap()).collect::<Vec<_>>(){return false;}}
            if let Some(eggs)=e.get("party_eggs") {if g.party.iter().map(|m|m.is_egg).collect::<Vec<_>>()!=eggs.as_array().unwrap().iter().map(|v|v.as_bool().unwrap()).collect::<Vec<_>>(){return false;}}
            if let Some(music)=e.get("music") {let id=firered_data::sfx::id_of(music.as_str().unwrap()).expect("unknown expected music");if g.sfx.current_bgm()!=Some(id){return false;}}
            if let Some(text)=e.get("dialogue") {if !g.dialogue.as_ref().is_some_and(|d|d.text().contains(text.as_str().unwrap())){return false;}}
            if let Some(v)=e.get("dialogue_open") {if g.dialogue.is_some()!=v.as_bool().unwrap(){return false;}}
            if let Some(v)=e.get("interface_open") {if g.studio.interface.is_some()!=v.as_bool().unwrap(){return false;}}
            if let Some(vars)=e.get("vars") {for (name,want) in vars.as_object().unwrap(){if g.vars.get(name) as u64!=want.as_u64().unwrap(){return false;}}}
            if let Some(npcs)=e.get("npcs") {
                let actual=npc_states(g);
                for (id,wanted) in npcs.as_object().unwrap() {
                    let Some(npc)=actual.get(id) else {return false;};
                    for (key,value) in wanted.as_object().unwrap() {if npc.get(key)!=Some(value){return false;}}
                }
            }
            let battle=g.battle.is_some() || g.double_battle.is_some();
            if let Some(v)=e.get("battle") {if battle!=v.as_bool().unwrap(){return false;}}
            if let Some(v)=e.get("battle_enemy") {let Some(b)=g.battle.as_ref() else {return false;};if let Some(level)=v.get("level") {if b.enemy.level as u64!=level.as_u64().unwrap(){return false;}}if let Some(label)=v.get("display_name") {if b.enemy.display_name()!=label.as_str().unwrap(){return false;}}if b.enemy.species!=v["species"].as_str().unwrap() || b.enemy.moves.iter().map(|m|m.0.as_str()).collect::<Vec<_>>()!=v["moves"].as_array().unwrap().iter().map(|n|n.as_str().unwrap()).collect::<Vec<_>>(){return false;}}
            if let Some(v)=e.get("battle_message") {if !g.battle.as_ref().is_some_and(|b|b.message.join(" ").contains(v.as_str().unwrap())){return false;}}
            if let Some(v)=e.get("party_moves") {if json!(g.party.iter().map(|m|&m.moves).collect::<Vec<_>>())!=*v{return false;}}
            if let Some(v)=e.get("party_abilities") {if json!(g.party.iter().map(|m|&m.ability).collect::<Vec<_>>())!=*v{return false;}}
            if let Some(v)=e.get("party_hp_full") {if json!(g.party.iter().map(|m|m.hp==m.max_hp).collect::<Vec<_>>())!=*v{return false;}}
            if let Some(v)=e.get("party_hp") {if json!(g.party.iter().map(|m|m.hp).collect::<Vec<_>>())!=*v{return false;}}
            if let Some(v)=e.get("menu") {if g.menu.as_ref().map(|m|format!("{:?}",m.state)).unwrap_or_else(||"closed".into())!=v.as_str().unwrap(){return false;}}
            if let Some(v)=e.get("menu_item") {if g.menu.as_ref().and_then(|m|m.target_bag_slot).and_then(|i|g.bag.slots.get(i)).map(|s|s.0.as_str())!=v.as_str(){return false;}}
            if let Some(v)=e.get("menu_message") {if !g.menu.as_ref().is_some_and(|m|m.message.contains(v.as_str().unwrap())){return false;}}
            if let Some(v)=e.get("battle_phase") {if g.battle.as_ref().map(|b|b.debug_phase())!=v.as_str(){return false;}}
            if let Some(v)=e.get("diploma_open") {if g.diploma.is_some()!=v.as_bool().unwrap(){return false;}}
            if let Some(v)=e.get("idle") {let idle=!battle && g.script_run.is_none() && g.dialogue.is_none() && g.diploma.is_none();if idle!=v.as_bool().unwrap(){return false;}}
            true
        }
        fn state(g:&FireRedGame)->Value {
            json!({"money":g.money,"pc_count":g.pc_boxes.iter().map(|b|b.mons.len()).sum::<usize>(),"pc_eggs":g.pc_boxes.iter().flat_map(|b|&b.mons).filter(|m|m.is_egg).count(),"party_eggs":g.party.iter().map(|m|m.is_egg).collect::<Vec<_>>(),"npcs":npc_states(g),"map":g.current_map_name(),"map_label":banner_text(g.current_map_name()),"banner":g.map_banner.as_ref().map(|b|&b.0),"tile":g.actor.tile(),"party":g.party.iter().map(|m|(&m.species,m.hp)).collect::<Vec<_>>(),
                "world_region":firered_data::region_map::region_of_map(g.current_map_name()),"map_section":firered_data::region_map::section_of_map(g.current_map_name()).map(|s|s.id),"menu_region":g.menu.as_ref().map(|m|&m.world_region),"menu":g.menu.as_ref().map(|m|format!("{:?}",m.state)),"menu_message":g.menu.as_ref().map(|m|&m.message),"menu_item":g.menu.as_ref().and_then(|m|m.target_bag_slot).and_then(|i|g.bag.slots.get(i)).map(|s|&s.0),"battle":g.battle.is_some() || g.double_battle.is_some(),"battle_phase":g.battle.as_ref().map(|b|b.debug_phase()),"party_abilities":g.party.iter().map(|m|&m.ability).collect::<Vec<_>>(),"party_hp_full":g.party.iter().map(|m|m.hp==m.max_hp).collect::<Vec<_>>(),"party_moves":g.party.iter().map(|m|&m.moves).collect::<Vec<_>>(),"battle_message":g.battle.as_ref().map(|b|&b.message),"battle_enemy":g.battle.as_ref().map(|b|json!({"species":b.enemy.species,"level":b.enemy.level,"display_name":b.enemy.display_name(),"moves":b.enemy.moves})),"dialogue":g.dialogue.as_ref().map(|d|d.text()),
                "diploma_open":g.diploma.is_some(),"interface_open":g.studio.interface.is_some(),"result":g.vars.get("VAR_RESULT"),"script":g.script_run.as_ref().map(|r|&r.label),"defeated":g.defeated_trainers,"flags":g.story_flags,"bag":g.bag.slots})
        }
        let scenario:Value=serde_json::from_str(include_str!("studio_proposal_scenario.json")).unwrap();
        let start=&scenario["start"];
        let mut g=game_on(start["map"].as_str().unwrap(),start["x"].as_i64().unwrap() as i32,start["y"].as_i64().unwrap() as i32);
        if let Some(badges)=start.get("badges") {
            for badge in badges.as_array().unwrap() {g.set_flag(&format!("FLAG_BADGE{:02}_GET",badge.as_u64().unwrap()));}
        }
        if let Some(party)=start.get("party") {
            g.party=party.as_array().unwrap().iter().map(|m|{
                let species=m["species"].as_str().unwrap();assert!(g.pokedex.species(species).is_some(),"unknown fixture species");
                let moves=m["moves"].as_array().unwrap().iter().map(|n|n.as_str().unwrap()).collect::<Vec<_>>();
                for name in &moves {assert!(g.pokedex.move_(name).is_some(),"unknown fixture move");}
                Mon::new(&g.pokedex,species,m["level"].as_u64().unwrap() as u8,&moves)
            }).collect();
        }
        if let Some(fill)=start.get("pc_fill") {
            let species=fill["species"].as_str().unwrap();assert!(g.pokedex.species(species).is_some(),"unknown PC fixture species");
            let moves=fill["moves"].as_array().unwrap().iter().map(|m|m.as_str().unwrap()).collect::<Vec<_>>();
            for name in &moves {assert!(g.pokedex.move_(name).is_some(),"unknown PC fixture move");}
            let mon=Mon::new(&g.pokedex,species,fill["level"].as_u64().unwrap() as u8,&moves);
            let mut count=fill["count"].as_u64().unwrap() as usize;
            for b in &mut g.pc_boxes {let n=count.min(firered_data::save::PC_BOX_CAPACITY);b.mons=vec![mon.clone();n];count-=n;}
            assert_eq!(count,0,"PC fixture exceeds actual capacity");
        }
        if let Some(bag)=start.get("bag") {
            g.bag.slots.clear();
            for (id,count) in bag.as_object().unwrap() {
                assert!(g.items.get(id).is_some_and(|item|item.name==*id),"unknown fixture item {id}");
                assert!(g.bag.add_with_items(&g.items,id,count.as_u64().unwrap() as u16),"fixture bag exceeds capacity");
            }
        }
        let output=std::path::PathBuf::from(std::env::var("STUDIO_SCENARIO_OUTPUT").unwrap());
        if let Ok(path)=std::env::var("STUDIO_SCENARIO_INPUT_SAVE") {
            let raw=std::fs::read_to_string(path).unwrap();
            let saved=firered_data::save::SaveState::from_json(&raw).expect("generated save fixture must decode");
            let before=saved.to_json();let mut restored=FireRedGame::new("PalletTown").unwrap();restored.load_save(&saved);
            assert_eq!(saved.to_json(),before,"loading must not mutate the input fixture");g=restored;
        }
        let mut trail=vec![state(&g)];
        for (i,s) in scenario["steps"].as_array().unwrap().iter().enumerate() {
            let direction=|| match s["direction"].as_str().unwrap(){"up"=>(Direction::Up,GbButton::Up),"down"=>(Direction::Down,GbButton::Down),"left"=>(Direction::Left,GbButton::Left),_=>(Direction::Right,GbButton::Right)};
            match s["kind"].as_str().unwrap() {
                "walk"=>{for _ in 0..s["tiles"].as_u64().unwrap(){step(&mut g,direction().1,STEP);}}
                "face"=>g.actor.set_facing(direction().0),
                "tap"=>{let button=match s["button"].as_str().unwrap(){"A"=>GbButton::A,"B"=>GbButton::B,"Start"=>GbButton::Start,"Select"=>GbButton::Select,"Up"=>GbButton::Up,"Down"=>GbButton::Down,"Left"=>GbButton::Left,"Right"=>GbButton::Right,_=>unreachable!()};press(&mut g,button);g.update(&InputState::new());},
                "wait"=>{for _ in 0..s["frames"].as_u64().unwrap(){g.update(&InputState::new());}}
                "assert"=>assert!(matches(&g,&s["expect"]),"scenario step {i}: expected {} actual {}",s["expect"],state(&g)),
                "press_until"=>{
                    let mut seen=false;let mut reached=false;
                    let observe=|g:&FireRedGame,seen:&mut bool|{
                        if s["forbid_battle"].as_bool()==Some(true){assert!(g.battle.is_none() && g.double_battle.is_none(),"scenario step {i}: unexpected battle");}
                        if let Some(id)=s.get("must_see_trainer") {if g.battle.as_ref().is_some_and(|b|b.trainer_id.as_deref()==id.as_str()){*seen=true;}}
                    };
                    for _ in 0..s["limit"].as_u64().unwrap(){
                        observe(&g,&mut seen);
                        press(&mut g,if s["button"]=="A"{GbButton::A}else{GbButton::B});
                        observe(&g,&mut seen);
                        // A real tap includes a released frame. This lets end/
                        // release finish without immediately reopening the NPC.
                        g.update(&InputState::new());
                        observe(&g,&mut seen);
                        if matches(&g,&s["expect"]) && (s.get("must_see_trainer").is_none() || seen){reached=true;break;}
                    }
                    assert!(reached,"scenario step {i}: timed out; expected {} actual {}; trainer seen {seen}",s["expect"],state(&g));
                }
                "reload"=>{
                    let save=g.to_save();let before=save.to_json();
                    let decoded=firered_data::save::SaveState::from_json(&before).unwrap();
                    let mut restored=FireRedGame::new("PalletTown").unwrap();restored.load_save(&decoded);
                    assert_eq!(decoded.to_json(),before,"loading must not mutate the input save");g=restored;
                }
                "screenshot"=>{
                    let mut fb=FrameBuffer::new(dotzuki_engine::render_config::RenderConfig::new(240,160),Rgba::BLACK);
                    g.draw(&mut fb);fb.save_png(&output.join(format!("scenario-{i:03}.png"))).unwrap();
                }
                _=>unreachable!(),
            }
            trail.push(json!({"step":i,"action":s,"state":state(&g)}));
            std::fs::write(output.join("scenario-trace.json"),serde_json::to_vec_pretty(&trail).unwrap()).unwrap();
        }
        std::fs::write(output.join("scenario-save.json"),g.to_save().to_json()).unwrap();
    }
'''
