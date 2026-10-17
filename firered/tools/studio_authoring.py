"""Transactional content creation shared by Studio forms and AI proposals.

Operations address symbolic identities, never array offsets. Preview computes the
same file plan as save, and save checks a revision of all participating sources.
"""
MAX_OPERATIONS = 4096
DYNAMIC_GRAPHICS = tuple(f'OBJ_EVENT_GFX_VAR_{i:X}' for i in range(16))

import copy
import hashlib
import json
import re
import struct
from pathlib import Path
from functools import lru_cache
import firered_studio as studio
import studio_layouts
import studio_caves
import studio_assets
import studio_species
import studio_species_rename
import studio_moves
import studio_item_delete
import studio_trainers
import studio_rematches
import studio_item_rename
import studio_move_delete
import studio_species_delete
import studio_move_rename
import studio_movements
import studio_items
import studio_map_settings
import studio_audio
import studio_states
import studio_ui
import studio_abilities
import studio_rename
import studio_map_rename
import studio_map_delete
import studio_services
import studio_starts
import studio_connections
import studio_regions
import studio_world_map

CREATABLE=('rematches','abilities','ui_scenes','movements','map_movements','audio','texts','scripts','trainers','encounters','pokemon','moves','items','states','heal_locations','starts')

def symbol(value):
    if not isinstance(value,str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,127}',value):raise ValueError('内容标识需要字母或下划线开头，只含字母、数字、下划线，最长 128 字符')
    return value

def snapshot():
    docs={};tables={};digest=hashlib.sha256()
    for table in studio.TRANSACTION_TABLES:
        path,raw,doc,_=studio.table_root(table)
        if path not in docs:docs[path]=doc;digest.update(str(path).encode()+raw)
        rows=docs[path]
        for part in studio.TRANSACTION_TABLES[table][2]:rows=rows[part]
        tables[table]=rows
    registry=studio.map_registry();events={}
    overlay_path=studio_layouts.path(studio.ROOT)
    raw=overlay_path.read_bytes() if overlay_path.exists() else b'';digest.update(raw)
    world_path=studio_world_map.path();digest.update(world_path.read_bytes() if world_path.exists() else b'')
    region_path=studio_regions.path();digest.update(region_path.read_bytes() if region_path.exists() else b'')
    overlays=studio_layouts.document(studio.ROOT)
    for name in studio_caves.LEGACY:
        doc=studio_caves.legacy_document(studio.ROOT,name)
        digest.update(str(studio_caves.legacy_path(studio.ROOT,name)).encode()+json.dumps(doc,sort_keys=True).encode())
    assets=studio_assets.library(studio.ROOT);digest.update(json.dumps(assets,sort_keys=True).encode())
    for name,info in registry.items():
        raw=info['events'].read_bytes();digest.update(name.encode()+raw)
        events[name]=json.loads(overlays['maps'].get(name,{}).get('events_json') or raw)
    state=dict(docs=docs,tables=tables,events=events,registry=registry,overlays=overlays,assets=assets)
    import studio_script_catalog
    studio_script_catalog.attach(studio.ROOT,state,digest)
    studio_trainers.attach(studio.ROOT,state,digest)
    studio_abilities.attach(studio.ROOT,state,digest)
    studio_ui.attach(studio.ROOT,state,digest)
    studio_map_settings.attach(studio.ROOT,state,digest);studio_audio.attach(studio.ROOT,state,digest);studio_services.attach(studio.ROOT,state,digest);studio_starts.attach(studio.ROOT,state,digest);studio_states.attach(studio.ROOT,state,digest);studio_items.attach(studio.ROOT,state,digest);studio_moves.attach(studio.ROOT,state,digest);studio_species.attach(studio.ROOT,state,digest);state['revision']=digest.hexdigest();return state

def read():return dict(table='project',id='content',value={'operations':[]},revision=snapshot()['revision'])

def row_id(value):return 'TRAINER_'+value['id'].removeprefix('TRAINER_') if 'party' in value and 'id' in value else value.get('name')

def lookup(rows,id):
    if isinstance(rows,dict):return id if id in rows else None
    return next((i for i,v in enumerate(rows) if row_id(v)==id),None)

@lru_cache(maxsize=1)
def script_services():
    # The extractor declares runtime support; game content also contains
    # unimplemented service names and cannot serve as a capability list.
    import importlib.util
    path=Path(__file__).resolve().parents[1]/'scripts/extract_object_scripts.py'
    spec=importlib.util.spec_from_file_location('studio_script_extractor',path)
    module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    return sorted(module.SPECIALS)

def validate_service_command(cmd,args):
    if cmd not in ('special','specialvar'):return
    if len(args)!=(1 if cmd=='special' else 2):raise ValueError(cmd+' 参数数量错误')
    if args[-1] not in script_services():raise ValueError('未知或尚未实现的场景服务：'+args[-1])
    if cmd=='specialvar' and not re.fullmatch(r'VAR_[A-Za-z0-9_]+',args[0]):raise ValueError('specialvar 需要 VAR_ 变量标识')

def validate_gift_command(cmd,args,state):
    if cmd not in ('givemon','giveegg','getpartysize'):return
    items={v['name'] for v in state['tables']['items']}
    if cmd=='givemon':
        if not 2<=len(args)<=3 or not (args[0].startswith('SPECIES_') and args[0][8:] in state['tables']['pokemon'] and args[0]!='SPECIES_NONE' or re.fullmatch(r'VAR_[A-Za-z0-9_]+',args[0])) or not args[1].isdigit() or not 1<=int(args[1])<=100:raise ValueError('赠送宝可梦需要有效物种或VAR_变量和1–100级')
        if len(args)==3 and args[2] not in ('','ITEM_NONE','0') and not (args[2].startswith('ITEM_') and args[2][5:] in items or re.fullmatch(r'VAR_[A-Za-z0-9_]+',args[2])):raise ValueError('赠送宝可梦携带道具不存在')
    if cmd=='giveegg' and (len(args)!=1 or not args[0].startswith('SPECIES_') or args[0].removeprefix('SPECIES_') not in state['tables']['pokemon'] or args[0]=='SPECIES_NONE'):raise ValueError('赠蛋需要一个有效的物种标识')
    if cmd=='getpartysize' and args:raise ValueError('getpartysize 参数数量错误')

def validate_encounter_command(cmd,args,state):
    if cmd=='dowildbattle':
        if args:raise ValueError('dowildbattle 不接受参数')
        return
    if cmd not in ('setwildbattle','seteventmon'):return
    if not 2<=len(args)<=3 or not args[0].startswith('SPECIES_') or args[0][8:] not in state['tables']['pokemon'] or args[0]=='SPECIES_NONE' or not args[1].isascii() or not args[1].isdigit() or not 1<=int(args[1])<=100:raise ValueError('遭遇需要有效 SPECIES_ 物种和1–100级')
    items={v['name'] for v in state['tables']['items'] if not v.get('studio_retired')}
    if len(args)==3 and args[2] not in ('','0','ITEM_NONE') and not (args[2].startswith('ITEM_') and args[2][5:] in items):raise ValueError('遭遇携带道具需要有效 ITEM_ 标识')

def validate_hole_command(cmd,args,state):
    if cmd=='setstepcallback' and (len(args)!=1 or args[0] not in ('STEP_CB_ICE','STEP_CB_DUMMY','4','0')):raise ValueError('setstepcallback 当前只支持 ICE 和 DUMMY')
    if cmd!='warphole':return
    constants={r['map_id']:r['name'] for r in json.loads((studio.ROOT/'assets/maps/index.json').read_text())['maps']}
    if len(args)!=1 or constants.get(args[0],args[0]) not in state['registry']:raise ValueError('warphole 需要存在的明确目标地图；不支持 MAP_UNDEFINED')

def validate_service_changes(value,before):
    state=None
    for label,commands in value['stmts'].items():
        previous=before['stmts'].get(label,[])
        for i,(cmd,args) in enumerate(commands):
            if i>=len(previous) or [cmd,args]!=previous[i]:
                validate_service_command(cmd,args)
                if cmd in ('givemon','giveegg','getpartysize','setwildbattle','seteventmon','dowildbattle','warphole','setstepcallback'):
                    if state is None:state=snapshot()
                    validate_gift_command(cmd,args,state)
                    validate_encounter_command(cmd,args,state)
                    validate_hole_command(cmd,args,state)

def schema(*,preview=True):
    s=snapshot();gfx=studio.ROOT/'crates/firered-data/src/sprites_gen.rs'
    graphics=schema_graphics()
    movement=sorted({o.get('movement_type','MOVEMENT_TYPE_FACE_DOWN') for e in s['events'].values() for o in e.get('objects',[])})
    glyphs=studio_ui.font(studio.ROOT)
    if not preview:glyphs={c:dict(width=g['width']) for c,g in glyphs.items()}
    return dict(wing_flap_contract=dict(service="LoopWingFlapSound",count="VAR_0x8004: total flaps, including the immediate first sound",interval="VAR_0x8005: frames between sounds; use >=2",rule="Nonblocking field task reads both variables live on every frame. Other scripts can change them. waitse waits only for currently playing sound, not all future repeats. Normal map changes and battles cancel the field task.",sound="SE_M_WING_ATTACK"),ghost_battle_contract=dict(service="StartMarowakBattle",enemy="Preceding setwildbattle/seteventmon record",scope="SILPH_SCOPE in the bag reveals the enemy; without it, ghost appearance and move cancellation apply",capture="All balls are consumed and dodged, including guaranteed/custom balls",result="VAR_RESULT is 0 only on victory, 1 on other outcomes; defeat whites out and aborts the script",progression="Service does not set story/map-scene variables; caller must branch on result",attributes="With Scope: 31 IVs, Serious nature, female where species permits. Configured species and level are preserved for custom scenes.",reveal="Ghost greeting, Scope identity text, mosaic transformation, revealed identity, then player send-out",limitations="Ghost art is currently built-in; native no-Scope non-battle fallback has been removed"),step_callback_contract=dict(command="setstepcallback",options=["STEP_CB_ICE","STEP_CB_DUMMY"],rule="ICE uses the native Seafoam cracked-ice/hole metatiles 0x35A/0x35B and behavior 0x26/0x27. Native nine Icefall positions map to FLAG_TEMP_1..9; tiles retain elevation. Breaking sets VAR_TEMP_1=1; bind an on-frame script to fall. DUMMY disables the callback. Native Icefall restore special restores visited positions to cracked ice. Other step callback IDs are unsupported; not a general arbitrary-tileset brush."),hole_warp_contract=dict(command="warphole",arguments=["existing map ID or native MAP_ constant"],coordinates="Current player tile is retained; destination must contain it",rule="Caller owns hide/sound/delay sequence. Arrival fades in and resumes after destination callbacks. MAP_UNDEFINED/fixed-hole state is unsupported. Ice cracking is driven separately by setstepcallback STEP_CB_ICE."),map_callback_contract=dict(field="map_settings.callbacks",immediate=["on_transition","on_load","on_resume","on_return_to_field"],conditional=["on_frame","on_warp_into_map"],inherit="omit phase",disable="null",immediate_value="runnable script ID",conditional_value="ordered [{var: VAR_ identifier, value: u16 integer or VAR_ identifier, script: runnable script ID}]",max_rows=64),transaction_limits=dict(max_operations=MAX_OPERATIONS),map_movement_contract=dict(table='map_movements',id='existing or same-batch new map ID',value='complete mapping of local labels to instruction arrays ending in step_end',lookup='current map local sequence, then common movement',read='project-read preserves pending local edits',rule='Preserve unrelated sequences; use put for existing map records, create for absent records. Referenced deletion rejects; unchanged native source is retained. Same labels on other maps remain independent.'),scene_party_contract=dict(optional_friendship=[0,255],default_friendship="species default",original_trainer="preview player",scope="Independent rehearsal only; never modifies player saves"),event_encounter_contract=dict(command="seteventmon",arguments=["SPECIES_<id>","level 1..100","optional ITEM_<id>; ITEM_NONE for none"],start="dowildbattle or special StartLegendaryBattle",metadata="modern_fateful_encounter persists after capture and save/load",variables=["VAR_0x8004 species","VAR_0x8005 level","VAR_0x8006 item"],native_scenes="Native event scenes still require separate integration verification"),gift_mon_contract=dict(command="givemon",arguments=["SPECIES_<id> or VAR_<id>","level 1..100","optional ITEM_<id> or VAR_<id>; ITEM_NONE for no held item"],result_variable="VAR_RESULT",results={"0":"party","1":"PC","2":"no space"},rule="Player OT; level-derived initial moves; Pokedex registration only on success. Branch before marking rewards received."),gift_egg_contract=dict(command="giveegg",arguments=["SPECIES_<id>"],result_variable="VAR_RESULT",results={"0":"party","1":"PC","2":"no space"},rule="Creates an unhatched level-5 egg with player OT and species hatch cycles; no Pokedex registration until hatch. Branch on failure before setting one-time reward flags."),script_services=dict(contracts={"DoDeoxysTriangleInteraction":dict(scope="BirthIsland_Exterior with original rock local ID",result_variable="VAR_RESULT",results={"0":"step budget exceeded; reset","1":"next stage","2":"awakened","3":"already awake"},variables=["VAR_DEOXYS_INTERACTION_NUM","VAR_DEOXYS_INTERACTION_STEP_COUNTER"],rule="Use waitstate for rock motion. Original ten-stage puzzle; completed island steps enforce budgets. Awakening sets FLAG_SYS_DEOXYS_AWAKENED; caller owns shatter, approach, encounter and battle outcomes."),"SetDeoxysTrianglePalette":dict(rule="Native meteorite reads current puzzle stage at render time; authored NPC art takes precedence. Does not change variables or shared palettes."),"UpdateTrainerCardPhotoIcons":dict(input_variable="VAR_0x8004",tints={"0":"normal","1":"black","2":"pink","3":"sepia"},rule="Snapshots up to six current party species, personality/form and egg status; clears unused slots and saves tint. Persists independently of later party changes. Does not charge money or change VAR_RESULT. Native icon variables are retained; the typed photo snapshot prevents custom species/Unown encoding collisions."),"EnterSafariMode":dict(rule="Initializes Safari mode with 30 Safari Balls and 600 steps, replacing any stale Safari Balls. Does not charge money or check party/PC capacity; the caller must validate capacity and payment before entering. Does not warp the player."),"IsThereRoomInAnyBoxForMorePokemon":dict(result="1 if any PC box has a free slot, otherwise 0",rule="Read-only scan of all PC boxes. Does not check party size. Use specialvar to store the returned result; plain special does not write VAR_RESULT."),"StickerManGetBragFlags":dict(outputs={"VAR_0x8004":"Hall of Fame entries, truncated to u16","VAR_0x8005":"Hatched eggs, saturated at 65535","VAR_0x8006":"Link battle wins, truncated to u16"},result="Bit mask: 1 Hall of Fame, 2 eggs, 4 link wins; each bit means its output counter is nonzero",rule="Read-only achievement query; specialvar stores the result in the chosen variable. Plain special preserves VAR_RESULT. Awards and brag tier persistence belong to the caller script."),"SampleResortGorgeousMonAndReward":dict(outputs=["VAR_RESORT_GORGEOUS_REQUESTED_MON","VAR_RESORT_GORGEOUS_REWARD","VAR_RESORT_GOREGEOUS_STEP_COUNTER","STR_VAR_1"],rule="Preserves active request/reward/counter; samples a seen species on NONE or 65535, 70% LUXURY_BALL else six deluxe rewards; resets counter for a new request. Completed player steps expire requests at 250. Does not give reward or change VAR_RESULT. Empty seen dex returns NONE, no reward, empty text; caller must handle this rehearsal case."),"ChooseMonForMoveRelearner":dict(outputs={"VAR_0x8004":"party slot; 6 on cancel","VAR_0x8005":"relearnable move count on selection"},rule="Use waitstate; inspect IsSelectedMonEgg and move count before teaching; does not change VAR_RESULT"),"TeachMoveRelearnerMove":dict(input_variable="VAR_0x8004",result_variable="VAR_0x8004",results={"0":"cancel/no lesson","1":"learned"},rule="Use waitstate; move list and replacement UI. No payment is deducted by this service; caller script charges only after success."),"CapeBrinkGetMoveToTeachLeadPokemon":dict(result=[0,1],rule="First non-egg party member, even if fainted; Venusaur/Charizard/Blastoise and friendship exactly 255; once per tutor move",outputs={"VAR_0x8007":"lead slot (always)","VAR_0x8005":"tutor 15/16/17 after eligibility","STR_VAR_2":"move name after eligibility","VAR_0x8006":"known move count only on success"}),"HasLearnedAllMovesFromCapeBrinkTutor":dict(result=[0,1],input_variable="VAR_0x8005",mutation="Marks the current tutor move as learned, then returns whether all three are marked. Call only after confirmed teaching."),"GetLeadMonFriendship":dict(result="tier 0..6",tiers={"0":"0","1":"1..49","2":"50..99","3":"100..149","4":"150..199","5":"200..254","6":"255"},input="First healthy party member friendship; set optional preview party.friendship to rehearse branches"),"PlayerPartyContainsSpeciesWithPlayerID":dict(input_variable="VAR_0x8004",input="SPECIES_<id> or SPECIES_EGG",result=[0,1],rule="Current party only; species-or-egg and full original trainer ID must match the player. Eggs do not match their eventual species.")},names=script_services(),query_command="specialvar",action_command="special",note="Runtime-supported names; individual services may require variables, owner NPC or specific map state. Draft scene preview supports a subset."),healing_self_status=dict(field='self_status',optional=True,default='any',values=['any','healthy','afflicted','poison','burn','paralysis','sleep','freeze'],ability_kinds=['entry_heal','turn_end_heal'],held_kinds=['turn_end_heal','after_hit_heal'],timing='current holder status at activation; AND with HP threshold; consumption only after actual healing'),rematches_contract=dict(id="raw trainer ID without TRAINER_",fields=["map","stages"],min_stages=2,max_stages=64,first_stage="same as id",last_stage="repeat",deletion="preserve trainer and saved rematch wins",preview="instance-local overrides, including null chain deletion"),trainer_lifecycle=dict(custom_trainers=['TRAINER_'+name for name in s['docs'][studio_trainers.path(studio.ROOT)]['custom_trainers']],rename=dict(action='rename',table='trainers',id='TRAINER_STUDIO_OLD',new_id='TRAINER_STUDIO_NEW'),delete=dict(action='delete',table='trainers',id='TRAINER_STUDIO_OLD',save_policy='forget'),save_migration=['defeated_trainers','rematch_wins']),damage_opponent_hp=dict(fields=['opponent_hp_at_least','opponent_hp_at_most'],defaults=[0,100],integer=True,inclusive=True,owner='defender for damage_dealt; attacker for damage_taken',timing='before this damage calculation',rule_kinds=['damage_dealt','damage_taken'],tables=['abilities','items']),damage_opponent_status=dict(field='opponent_status',optional=True,default='any',values=['any','healthy','afflicted','poison','burn','paralysis','sleep','freeze'],owner='defender for damage_dealt; attacker for damage_taken',rule_kinds=['damage_dealt','damage_taken']),damage_self_status=dict(field='self_status',optional=True,default='any',values=['any','healthy','afflicted','poison','burn','paralysis','sleep','freeze'],owner='holder of the ability or held item',rule_kinds=['damage_dealt','damage_taken'],confusion='excluded from primary status'),ability_lifecycle=dict(rename=dict(action='rename',table='abilities',id='STUDIO_OLD',new_id='STUDIO_NEW'),delete=dict(action='delete',table='abilities',id='STUDIO_OLD',replacement='NONE'),reserved_aliases=sorted(s['docs'][studio_abilities.path(studio.ROOT)].get('aliases',{}))),damage_weather=dict(field='weather',optional=True,default='any',values=['any','clear','rain','sun','sandstorm','hail'],rule_kinds=['damage_dealt','damage_taken'],tables=['abilities','items'],suppressed_weather='clear'),ui_interfaces=dict(prefix='STUDIO_UI_',default=studio_ui.studio_interfaces.default(),command='showinterface',result='VAR_RESULT',text_binding=dict(var='VAR_STUDIO_PROGRESS',suffix=''),list_layout=dict(x=20,y=20,width=200,row_height=24,rows=5),details=dict(x=20,y=0,width=200,height=16,color='#FFFFFF'),button_description=dict(optional=True,max_characters=640,max_lines=10,line_height=16,manual_line_breaks=True),list_limits=dict(max_buttons=64,max_rows=8,min_row_height=20,required_navigation='list')),sfx_timing=studio_audio.sfx_timing(studio.ROOT,s),ui_battle_actions=studio_ui.studio_battle_actions.schema(studio.ROOT,preview),ui_card_layout=studio_ui.studio_card_layout.schema(studio.ROOT),ui_shop=studio_ui.studio_shop.schema(),ui_pc_storage=studio_ui.studio_pc.schema(studio.ROOT,preview),ui_summary=studio_ui.studio_summary.schema(studio.ROOT,preview),ui_party_menu=studio_ui.studio_party_menu.schema(studio.ROOT,preview),ui_bag_menu=studio_ui.studio_bag_menu.schema(studio.ROOT,preview),ui_start_menu=dict(actions=studio_ui.studio_start_menu.ACTIONS,colors=studio_ui.studio_start_menu.COLORS),ui_hud=studio_ui.studio_hud.schema(studio.ROOT,preview),ui_windows=studio_ui.window_previews(studio.ROOT) if preview else dict(width=240,height=48,text_width=208,text_height=32),ui_images=studio_ui.images(s['assets']),ui_font=glyphs,movement_options=studio_movements.options(),movement_labels=sorted(studio_movements.labels(studio.ROOT,s)),script_targets=sorted(set(s['tables']['scripts'])|set(s['docs'][studio.table_root('scripts')[0]].get('engine',{}).get('scripts',{}))),map_setting_options=studio_map_settings.options(studio.ROOT),map_music_options=studio_map_settings.music_options(studio.ROOT),audio_kinds={id:v['kind'] for id,v in s['tables']['audio'].items()},custom_maps=[name for name,info in s['registry'].items() if info.get('template_map')],map_templates=[name for name,info in s['registry'].items() if not info.get('template_map')],state_options=studio_states.catalog(s,strings),item_options=dict(custom_items=s['docs'][studio_items.identity_path(studio.ROOT)].get('custom_items',[]),kinds=studio_items.KINDS,ball_rules=studio_items.BALL_RULES,ball_art=studio_items.BALL_ART,statuses=studio_items.STATUSES,stats=studio_items.STATS,icons=[r['name'] for r in s['tables']['items'] if not r.get('icon_source') and not r.get('studio_retired')]),move_options=studio_moves.options(studio.ROOT,s),tables=[*CREATABLE,'assets','map_settings'],npc_sprite_contract=dict(sizes=[list(size) for size in studio_assets.NPC_SIZES],frames=list(studio_assets.NPC_FRAME_COUNTS),field='npc_graphics',native_graphics_numbers=studio.studio_resources.read(studio.ROOT,'object_graphics_numbers.json'),native_frame_sizes=studio.studio_resources.read(studio.ROOT,'object_graphics_sizes.json'),dynamic=dict(slots=[f'VAR_OBJ_GFX_ID_{i:X}' for i in range(16)],object_ids=[f'OBJ_EVENT_GFX_VAR_{i:X}' for i in range(16)],command='setvar',rule='Use an existing OBJ_EVENT_GFX constant or its numeric ID. The matching variable controls the corresponding dynamic map object. Set in the map transition script before spawning; runtime setvar also updates existing objects. Custom NPC resource bindings override native art. Static editor map thumbnails do not execute these scripts.')),resource_contract=studio_assets.RESOURCE_SIZES,trainer_card_tile_templates=studio_assets.trainer_card_tile_templates(studio.ROOT),trainer_card_tile_targets=list(studio_assets.CARD_TILE_TARGETS),trainer_card_sticker_templates=studio_assets.trainer_card_sticker_templates(studio.ROOT),trainer_card_sticker_targets=[f'{kind}_{tier}' for kind in ('HOF','EGG','LINK_WIN') for tier in range(1,5)],trainer_pics=sorted({r['pic'] for r in s['tables']['trainers'] if not r.get('studio_retired')}|{target for kind,target in studio_assets.registered_resources(studio.ROOT) if kind=='trainer_pic'}),templates={t:[dict(id=(k if isinstance(rows,dict) else row_id(v)),label=(k if isinstance(rows,dict) else row_id(v))) for k,v in (rows.items() if isinstance(rows,dict) else enumerate(rows)) if not (t=='pokemon' and k=='NONE') and not (t in ('items','moves','trainers') and v.get('studio_retired'))] for t,rows in s['tables'].items() if t in CREATABLE},pokemon_options=dict(machines=s['docs'][studio.ROOT/'assets/pokedex.json']['tmhm_moves'],native_species=[r['name'] for r in s['tables']['species'] if r['name']!='NONE' and not s['docs'][studio.ROOT/'assets/editor/species.json']['species'].get(r['name'],{}).get('custom')],types=list(s['docs'][studio.ROOT/'assets/pokedex.json']['types']),abilities=sorted(studio_abilities.native_ids(studio.ROOT)|set(s['tables']['abilities'])),egg_groups=sorted({a for r in s['tables']['species'] for a in r['egg_groups']}),growth_rates=sorted(set(s['docs'][studio.ROOT/'assets/growth.json']['growth_rate'].values())),evolution_kinds=sorted({e['kind'] for es in s['docs'][studio.ROOT/'assets/growth.json']['evolutions'].values() for e in es})),graphics=graphics,movements=movement,maps=list(s['registry']),species=[r['name'] for r in s['tables']['species'] if not r.get('studio_retired')],moves=[r['name'] for r in s['tables']['moves'] if not r.get('studio_retired')],items=[r['name'] for r in s['tables']['items'] if not r.get('studio_retired')])

def record_template(table,id,new_id):
    if table not in CREATABLE:raise ValueError('此类内容的新增流程尚未接入')
    symbol(new_id)
    if table=='abilities':return copy.deepcopy(snapshot()['tables']['abilities'].get(id,studio_abilities.template()))
    if table=='ui_scenes':return copy.deepcopy(snapshot()['tables']['ui_scenes'][id])
    if table=='audio':return copy.deepcopy(snapshot()['tables']['audio'].get(id,dict(name=new_id,kind='cry',rate=22050,samples=[0])))
    if table=='items':return studio_items.template(snapshot(),id,new_id)
    if table=='moves':return studio_moves.template(studio.ROOT,snapshot(),id,new_id)
    if table=='pokemon':return studio_species.template(studio.ROOT,snapshot(),id,new_id)
    if table=='starts':return copy.deepcopy(snapshot()['tables']['starts'][id])
    if table=='heal_locations':
        value=studio_services.template(snapshot(),id) if id!=new_id else copy.deepcopy(snapshot()['tables']['heal_locations'][id])
        return value
    if table=='states':return copy.deepcopy(snapshot()['tables']['states'].get(id,studio_states.template(new_id)))
    rows=snapshot()['tables']['scripts'] if table=='scripts' else studio.table_root(table)[3];key=lookup(rows,id)
    if key is None:raise ValueError('模板不存在')
    value=copy.deepcopy(rows[key])
    if table=='trainers' and value.get('studio_retired'):raise ValueError('已删除训练师不能作为模板')
    if table=='rematches':value['stages'][0]=new_id
    if table=='trainers':value['id']=new_id.removeprefix('TRAINER_')
    if table=='scripts':
        def rewrite(v):
            if isinstance(v,list):return [rewrite(x) for x in v]
            if isinstance(v,dict):return {(new_id if k==id else k):rewrite(x) for k,x in v.items()}
            return new_id if v==id else v
        value=rewrite(value)
    return value

def strings(value,path=(),include_keys=False):
    if isinstance(value,str):yield path,value
    elif isinstance(value,list):
        for i,v in enumerate(value):yield from strings(v,(*path,i),include_keys)
    elif isinstance(value,dict):
        for k,v in value.items():
            if include_keys:yield (*path,k),k
            yield from strings(v,(*path,k),include_keys)

def references(state,id):
    found=[]
    ability_lookup=id in state['tables']['abilities']
    targets={id}
    trainer_name=id.removeprefix('TRAINER_')
    trainer_index=next((i for i,r in enumerate(state['tables']['trainers']) if r['id']==trainer_name),None) if id.startswith('TRAINER_') else None
    trainer_lookup=trainer_index is not None
    if trainer_lookup:
        meta=state['docs'][studio_trainers.path(studio.ROOT)]
        identities={trainer_name}|{old for old,new in meta.get('aliases',{}).items() if new==trainer_name}
        targets.update(identities);targets.update('TRAINER_'+n for n in identities);targets.update(studio_trainers.flag_tokens(identities))
    if ability_lookup:targets.update(old for old,new in state['docs'][studio_abilities.path(studio.ROOT)].get('aliases',{}).items() if new==id)
    for table,rows in state['tables'].items():
        for k,v in (rows.items() if isinstance(rows,dict) else enumerate(rows)):
            if table=='states' and k==id:continue
            for path,text in strings(v):
                if text in targets and path not in (('id',),('name',)):
                    found.append(dict(table=table,id=k,path=list(path)))
    for name,events in state['events'].items():
        for path,text in strings(events):
            if text in targets:found.append(dict(table='events',id=name,path=list(path)))
    # Native map callback bindings live outside the script record table.
    for source,doc in state['docs'].items():
        if source.name=='map_scripts.json':
            for at,text in strings(doc.get('maps',{})):
                if text in targets:found.append(dict(source=str(source.relative_to(studio.ROOT)),path=['maps',*at]))
    if trainer_lookup:
        for owner,script in state['tables']['scripts'].items():
            for label,statements in script.get('stmts',{}).items():
                for row,(cmd,args) in enumerate(statements):
                    operand=studio_trainers.TRAINER_OPERANDS.get(cmd)
                    if operand is None or operand>=len(args):continue
                    try:number=int(args[operand],16 if str(args[operand]).lower().startswith('0x') else 10)
                    except (ValueError,TypeError):continue
                    if number==trainer_index:
                        found.append(dict(table='scripts',id=owner,path=['stmts',label,row,1,operand],kind='trainer_numeric'))
    # Additional converted resources and engine closures may retain a symbol.
    for path in (studio.ROOT/'assets').rglob('*.json'):
        if path in state['docs'] or path==studio_layouts.path(studio.ROOT) or (not ability_lookup and '/maps/' in str(path)):continue
        try:value=json.loads(path.read_text())
        except (ValueError,UnicodeError):continue
        for at,text in strings(value,include_keys=True):
            if text in targets:
                ref=dict(source=str(path.relative_to(studio.ROOT)),path=list(at))
                if ref not in found:found.append(ref)
    for path in (studio.ROOT/'crates').glob('*/src/**/*.rs'):
        text=path.read_text()
        matched=any(m.group(1) in targets for m in re.finditer(r'"(STUDIO_[A-Z0-9_]+)"',text)) if ability_lookup else any('"'+target+'"' in text for target in targets)
        if matched:found.append(dict(source=str(path.relative_to(studio.ROOT)),path=[]))
    return found

def shop_requirements(script,state,seen=None):
    seen=set() if seen is None else seen
    if script in seen:return set(),seen
    seen.add(script);data=state['tables']['scripts'].get(script,{})
    labels=set()
    for block in data.get('stmts',{}).values():
        for cmd,args in block:
            if cmd=='setrespawn' and args[0].removeprefix('HEAL_LOCATION_') not in state['tables']['heal_locations']:raise ValueError('复活点不存在：'+args[0])
            if cmd=='pokemart' and args:labels.add(args[0])
            elif cmd.startswith(('goto','call')) and args and args[-1] in state['tables']['scripts']:
                nested,_=shop_requirements(args[-1],state,seen);labels.update(nested)
    return labels,seen

def validate_shop_bindings(events,state):
    for group in ('objects','coord_events','bg_events'):
        for event in events.get(group,[]):
            labels,_=shop_requirements(event.get('script'),state)
            missing=labels-set(events.get('marts',{}))
            if missing:raise ValueError('事件脚本使用的商品表不在当前地图：'+', '.join(sorted(missing)))

def validate_script(id,value,state):
    if not isinstance(value,dict) or set(value)!={'runnable','gap','stmts'} or value['runnable'] is not True or value['gap'] is not None:raise ValueError('新脚本必须可执行并包含 runnable / gap / stmts')
    studio_trainers.reject_legacy('scripts',value,state['docs'][studio_trainers.path(studio.ROOT)].get('aliases',{}))
    studio_map_delete.reject_legacy_script_maps(value,state['overlays'].get('aliases',{}))
    studio_item_rename.reject_legacy_script_items(value,state['docs'][studio_items.identity_path(studio.ROOT)].get('aliases',{}))
    studio_move_rename.reject_legacy_script_moves(value,state['docs'][studio.ROOT/'assets/move_anims.json'].get('aliases',{}))
    studio_species_rename.reject_legacy_script_species(value,state['docs'][studio.ROOT/'assets/editor/species.json'].get('aliases',{}))
    labels=value['stmts']
    if not isinstance(labels,dict) or id not in labels or not 1<=len(labels)<=128:raise ValueError('脚本需要与标识一致的入口标签，最多 128 个标签')
    doc=state['docs'][studio.table_root('scripts')[0]];supported=set(doc['supported'])|{'warpsilent','warphole','setstepcallback','map_script_2','showinterface','seteventmon'}
    external={**state['tables']['scripts'],**doc.get('engine',{}).get('scripts',{})}
    texts=state['tables']['texts'];trainers={row_id(v) for v in state['tables']['trainers']};items={v['name'] for v in state['tables']['items']}
    simple={'getpartysize':(0,0),'trainerbattle_rematch':(3,3),'trainerbattle_rematch_double':(4,4),'warpsilent':(3,3),'special':(1,1),'specialvar':(2,2),'setrespawn':(1,1),'pokemart':(1,1),'end':(0,0),'return':(0,0),'lock':(0,0),'lockall':(0,0),'release':(0,0),'releaseall':(0,0),'faceplayer':(0,0),'closemessage':(0,0),'waitmessage':(0,0),'waitbuttonpress':(0,0),'setflag':(1,1),'clearflag':(1,1),'checkflag':(1,1),'setvar':(2,2),'addvar':(2,2),'subvar':(2,2),'msgbox':(1,2),'message':(1,1),'giveitem':(1,2),'goto':(1,1),'call':(1,1),'goto_if_set':(2,2),'goto_if_unset':(2,2),'trainerbattle_single':(3,4)}
    for label,commands in labels.items():
        symbol(label)
        if not isinstance(commands,list) or not 1<=len(commands)<=1024:raise ValueError('每个脚本标签需要 1–1024 条指令')
        for stmt in commands:
            if not isinstance(stmt,list) or len(stmt)!=2 or stmt[0] not in supported or not isinstance(stmt[1],list) or any(not isinstance(a,str) or len(a)>512 for a in stmt[1]):raise ValueError('未知脚本指令或参数格式')
            cmd,args=stmt
            validate_service_command(cmd,args)
            if cmd=='showinterface' and (len(args)!=1 or not studio_ui.studio_interfaces.custom_id(args[0]) or args[0] not in state['tables']['ui_scenes']):raise ValueError('showinterface 需要存在的自定义界面标识')
            if cmd in simple and not simple[cmd][0]<=len(args)<=simple[cmd][1]:raise ValueError(cmd+' 参数数量错误')
            validate_gift_command(cmd,args,state)
            validate_encounter_command(cmd,args,state)
            validate_hole_command(cmd,args,state)
            if cmd=='map_script_2' and (len(args)!=3 or not re.fullmatch(r'VAR_[A-Za-z0-9_]+',args[0]) or not (args[1].isdigit() and 0<=int(args[1])<=65535 or re.fullmatch(r'VAR_[A-Za-z0-9_]+',args[1])) or args[2] not in labels):raise ValueError('map_script_2 需要变量、u16或变量比较值和本脚本目标标签')
            if cmd=='applymovement':
                if len(args) not in (2,3) or not args[0] or args[1] not in studio_movements.labels(studio.ROOT,state):raise ValueError('applymovement 需要目标对象和存在的移动序列')
            if cmd=='waitmovement' and (len(args)>1 or args and not args[0]):raise ValueError('waitmovement 需要 0 或目标对象')
            if cmd in ('playse','playbgm','savebgm','fadenewbgm'):

                if not args or (cmd=='playse' and len(args)!=1):raise ValueError(cmd+' 需要音频标识')
                expected='sfx' if cmd=='playse' else 'bgm'
                if args[0].startswith('AUDIO_') and state['tables']['audio'].get(args[0],{}).get('kind')!=expected:raise ValueError(cmd+' 需要存在的 '+expected+' 音频')
            if cmd in ('msgbox','message','messageautoscroll','braillemessage') and (not args or args[0] not in texts):raise ValueError('对话文本不存在：'+str(args[:1]))
            if cmd.startswith(('goto','call')) and (not args or args[-1] not in labels and args[-1] not in external):raise ValueError('脚本跳转标签不存在：'+str(args[-1:]))
            if cmd.startswith(('goto','call')) and args and args[-1] not in labels and not external[args[-1]].get('runnable'):raise ValueError('目标脚本尚不能运行：'+args[-1])
            if cmd in ('trainerbattle_rematch','trainerbattle_rematch_double'):
                if args[0] not in trainers or any(t not in texts for t in args[1:]):raise ValueError('再战训练师或文本不存在')
            if cmd=='trainerbattle_single':
                if args[0] not in trainers or any(a not in texts for a in args[1:3]):raise ValueError('训练师或战斗对话不存在')
                if len(args)>3 and args[3] not in ('','FALSE','TRUE') and args[3] not in labels and args[3] not in external:raise ValueError('战后脚本不存在')
                if len(args)>3 and args[3] not in ('','FALSE','TRUE') and args[3] not in labels and not external[args[3]].get('runnable'):raise ValueError('战后脚本尚不能运行：'+args[3])
            if cmd=='pokemart' and args[0] not in {label for events in state['events'].values() for label in events.get('marts',{})}:raise ValueError('商店商品表不存在：'+args[0])
            if cmd in ('giveitem','additem','removeitem','checkitem','checkitemspace') and args and args[0].startswith('ITEM_') and args[0][5:] not in items:raise ValueError('道具不存在')

def validate_events(name,value,state,before):
    if not isinstance(value,dict) or not set(before)<=set(value) or set(value)-set(before)-{'objects','warps','coord_events','bg_events','mart','marts','connections'}:raise ValueError('保留事件组字段；在组内新增或删除事件')
    info=state['registry'][name];layer=state['overlays']['maps'].get(name,{});w,h=layer.get('width',info['width']),layer.get('height',info['height'])
    old={o.get('local_id'):o for o in before.get('objects',[])};ids=set();gfx=set(schema_graphics(state['assets']))
    movements={o.get('movement_type','') for e in snapshot()['events'].values() for o in e.get('objects',[])}
    for group in ('objects','warps','coord_events','bg_events'):
        entries=value.get(group,[])
        if not isinstance(entries,list) or len(entries)>255:raise ValueError('事件组最多 255 项')
        for index,e in enumerate(entries):
            if e in before.get(group,[]):continue
            previous=old.get(e.get('local_id'),{}) if isinstance(e,dict) and e.get('local_id') is not None else (before.get(group,[])[index] if index<len(before.get(group,[])) else {})
            implicit=group=='objects' and bool(previous) and previous.get('local_id') is None and isinstance(e,dict) and e.get('local_id') is None
            if not isinstance(e,dict) or any(type(e.get(k)) is not int for k in ('x','y')) or not 0<=e['x']<w or not 0<=e['y']<h:raise ValueError('事件坐标超出地图')
            if layer.get('source_document') and group in ('objects','warps') and layer['blocks'][e['y']*w+e['x']]&0xC00:raise ValueError('洞穴 NPC 与出口需要可通行地面')
            if type(e.get('elevation',0)) is not int or not 0<=e.get('elevation',0)<=15:raise ValueError('事件高度无效')
            script=e.get('script')
            if script is not None and not isinstance(script,str):raise ValueError('事件脚本标识必须为字符串')
            if script and script not in ('0','NULL') and script not in state['tables']['scripts'] and script!=previous.get('script'):raise ValueError('事件脚本不存在：'+script)
            if group=='objects':
                for k in ('local_id','graphics_id','movement_type','script','flag','trainer_type','trainer_sight_or_berry_tree_id'):
                    if k not in e and not (implicit and k not in previous):raise ValueError('NPC 缺少字段 '+k)
                if e['graphics_id'] not in gfx and e['graphics_id']!=previous.get('graphics_id'):raise ValueError('NPC 外观不存在')
                if e['movement_type'] not in movements:raise ValueError('NPC 移动类型无效')
                if any(not isinstance(e[k],str) for k in ('local_id','graphics_id','movement_type','script','trainer_type','trainer_sight_or_berry_tree_id') if k in e and not (k=='local_id' and implicit)):raise ValueError('NPC 标识、行为和脚本字段需要字符串')
                if e.get('text') is not None and not isinstance(e.get('text'),str):raise ValueError('NPC 对话需要字符串')
                for k in ('movement_range_x','movement_range_y'):
                    if type(e.get(k,0)) is not int or not 0<=e.get(k,0)<=255:raise ValueError('NPC 移动范围无效')
            if group=='coord_events':
                if e.get('type')!='trigger' or not isinstance(e.get('var'),str) or (e['var'] and not re.fullmatch(r'VAR_[A-Z0-9_]+',e['var'])):raise ValueError('坐标触发需要 trigger 类型和 VAR_变量（可留空）')
                if not isinstance(e.get('var_value'),str) or not e['var_value'].isdigit() or not 0<=int(e['var_value'])<=65535:raise ValueError('坐标触发条件值需要 0–65535 十进制字符串')
                if not isinstance(script,str) or script in ('','0','NULL'):raise ValueError('坐标触发需要绑定脚本')
            if group=='bg_events':
                if e.get('type') not in ('sign','hidden_item'):raise ValueError('调查事件类型需要 sign 或 hidden_item')
                if e.get('player_facing_dir','BG_EVENT_PLAYER_FACING_ANY') not in ('BG_EVENT_PLAYER_FACING_ANY','BG_EVENT_PLAYER_FACING_NORTH','BG_EVENT_PLAYER_FACING_SOUTH','BG_EVENT_PLAYER_FACING_EAST','BG_EVENT_PLAYER_FACING_WEST'):raise ValueError('调查朝向无效')
                if e['type']=='sign':
                    if not isinstance(script,str) or script in ('','0','NULL'):raise ValueError('调查事件需要绑定脚本')
                    if e.get('text') is not None and not isinstance(e.get('text'),str):raise ValueError('调查文本必须为字符串')
                else:
                    if not isinstance(e.get('item'),str) or e['item'].removeprefix('ITEM_') not in {r['name'] for r in state['tables']['items']}:raise ValueError('隐藏道具不存在')
                    if not isinstance(e.get('flag'),str) or not re.fullmatch(r'FLAG_[A-Z0-9_]+',e['flag']):raise ValueError('隐藏道具需要收集状态 FLAG_标识')
                    if type(e.get('quantity')) is not int or not 1<=e['quantity']<=999:raise ValueError('隐藏道具数量需要 1–999')
                    if type(e.get('underfoot')) is not bool:raise ValueError('脚下拾取开关需要布尔值')
            if group=='warps':
                target=e.get('dest_map_name');idx=e.get('dest_warp_id')
                if target not in state['events'] or type(idx) is not int or not 0<=idx<len(state['events'][target].get('warps',[])):raise ValueError('目标入口不存在')
    for index,e in enumerate(value.get('objects',[])):
        id=e.get('local_id')
        if id is None and index<len(before.get('objects',[])) and before['objects'][index].get('local_id') is None:continue
        if not isinstance(id,str) or id in ids:raise ValueError('NPC 本地图标识重复或无效')
        ids.add(id)
    if value.get('marts',{})!=before.get('marts',{}) or value.get('mart',[])!=before.get('mart',[]):
        marts=value.get('marts',{})
        if not isinstance(marts,dict) or len(marts)>64:raise ValueError('地图最多 64 张商店商品表')
        items={r['name'] for r in state['tables']['items']}
        for label,stock in [*marts.items(),('默认商品',value.get('mart',[]))]:
            if label!='默认商品':symbol(label)
            if not isinstance(stock,list) or len(stock)>128 or any(not isinstance(item,str) or item not in items for item in stock):raise ValueError('商店商品需要有效道具标识，每张表最多 128 项')
            if len(stock)!=len(set(stock)):raise ValueError('商店商品不能重复')
        removed=set(before.get('marts',{}))-set(marts)
        for script,data in state['tables']['scripts'].items():
            if any(cmd=='pokemart' and args and args[0] in removed for block in data.get('stmts',{}).values() for cmd,args in block):raise ValueError('商品表仍被脚本引用：'+script)
    validate_shop_bindings(value,state)
    # Reindexing a removed warp would invalidate incoming warp IDs.
    if len(value.get('warps',[]))<len(before.get('warps',[])):raise ValueError('删除入口需同时迁移目标编号；请通过区域入口编辑修改')

def schema_graphics(assets=None):
    return sorted(set(DYNAMIC_GRAPHICS)|set(['OBJ_EVENT_GFX_'+n.upper() for n in re.findall(r'name: "([^"]+)"',(studio.ROOT/'crates/firered-data/src/sprites_gen.rs').read_text())])|set(studio_assets.registered_sprites(studio.ROOT,assets)))

def plan(operations,with_state=False):
    if not isinstance(operations,list) or not 1<=len(operations)<=MAX_OPERATIONS:raise ValueError(f'内容事务需要 1–{MAX_OPERATIONS} 个操作')
    state=snapshot();changed={};removed=[];summary=[];asset_copies={};event_before={};resized_maps=set();renamed_maps=set();map_revisions={};map_deletions=[];item_deletions=[];move_deletions=[];species_deletions=[];trainer_deletions=[]
    # Register all new map identities first so scripts, warps and NPCs may refer
    # to maps created later in the same batch. Nothing is written here.
    created_maps=set()
    for op in operations:
        if not isinstance(op,dict) or op.get('table')!='maps' or op.get('action')!='create':continue
        name=op.get('id');v=op.get('value')
        if not isinstance(v,dict) or not {'template_map','width','height','fill'}<=set(v) or set(v)-{'template_map','width','height','fill','blocks','extra','border_fill','custom_tilesets','source_document'}:raise ValueError('新地图需要 template_map、width、height、fill，可附加 blocks、extra、border_fill、custom_tilesets、source_document')
        layer=studio.prepare_new_map(name,v['template_map'],v['width'],v['height'],v['fill'],state['registry'])
        template=state['registry'][v['template_map']]
        state['registry'][name]=dict(template,name=name,width=v['width'],height=v['height'],template_map=v['template_map'])
        state['overlays']['maps'][name]=layer;state['events'][name]=json.loads(layer['events_json']);created_maps.add(name)
    for operation_index,op in enumerate(operations):
        if not isinstance(op,dict):raise ValueError('内容操作格式错误')
        action,table,id=op.get('action'),op.get('table'),op.get('id')
        if table=='assets':
            studio_assets.identifier(id)
            bundles=state['assets']['tilesets'];index=next((i for i,v in enumerate(bundles) if v['id']==id),None)
            if action=='delete':
                if index is None:raise ValueError('待删除素材集不存在')
                bundles.pop(index)
                changed[(table,id)]=op;summary.append(dict(action=action,table=table,id=id));continue
            if action not in ('create','put','clone'):raise ValueError('素材事务支持 create、put、clone 或 delete')
            if (action in ('create','clone'))!=(index is None):raise ValueError('素材创建或修改目标状态不符')
            if action=='clone':
                source=next((v for v in bundles if v['id']==op.get('source')),None)
                if source is None:raise ValueError('待复制素材集不存在')
                value=copy.deepcopy(source);value['id']=id
                value['name']=op.get('name',source['name'])
                # Copies are independent art, never duplicate live registrations.
                for sprite in value.get('sprites',[]):
                    sprite.pop('npc_graphics',None);sprite.pop('resource',None)
            else:value=copy.deepcopy(op.get('value'))
            studio_assets.validate(value)
            if value['id']!=id:raise ValueError('素材标识与目标不一致')
            if action=='clone':asset_copies[operation_index]=copy.deepcopy(value)
            if index is None:bundles.append(value)
            else:bundles[index]=value
            changed[(table,id)]=op;summary.append(dict(action=action,table=table,id=id));continue
        symbol(id)
        if table=='map_settings':
            if action!='put':raise ValueError('地图属性仅支持 put；music:null 恢复默认值')
            state['tables']['map_settings'][id]=copy.deepcopy(op.get('value'));changed[(table,id)]=op;summary.append(dict(action=action,table=table,id=id));continue
        if table=='world_maps':
            if action!='put' or id!='atlas':raise ValueError('玩家地区大地图仅支持 world_maps:atlas put')
            if 'source_revision' in op and op['source_revision']!=studio_world_map.read()['revision']:raise FileExistsError('玩家地区大地图来源已变化，请重新载入')
            state['world_map']=copy.deepcopy(op.get('value'));changed[(table,id)]=op;summary.append(dict(action=action,table=table,id=id));continue
        if table=='regions':
            if action!='put' or id!='layout' or not isinstance(op.get('value'),dict) or set(op['value'])!={'regions'}:raise ValueError('区域布局仅支持 regions:layout put，值为 {regions:[...]}')
            if 'source_revision' in op and op['source_revision']!=studio_regions.read()['revision']:raise FileExistsError('区域草稿来源已变化，请重新载入区域后再加入内容草稿')
            state['region_layout']=copy.deepcopy(op['value']);changed[(table,id)]=op;summary.append(dict(action=action,table=table,id=id));continue
        if table=='maps' and action=='delete':
            map_deletions.append(copy.deepcopy(op));continue
        if table=='maps' and action=='rename':
            new=op.get('new_id')
            previous_revision=map_revisions.get(id) or (studio.map_revision(state['registry'][id]) if id in state['registry'] else None)
            affected,before=studio_map_rename.apply(studio.ROOT,state,id,new)
            map_revisions[new]=previous_revision
            for target in ('maps','events','map_settings','encounters','map_movements'):
                if (target,id) in changed:
                    moved=dict(changed.pop((target,id)),id=new)
                    if target=='maps' and isinstance(moved.get('value'),dict) and moved['value'].get('source_document'):
                        moved=copy.deepcopy(moved);moved['value']['source_document']['id']=new
                    changed[(target,new)]=moved
            if id in event_before:event_before[new]=event_before.pop(id)
            if id in created_maps:created_maps.remove(id);created_maps.add(new)
            renamed_maps.discard(id);renamed_maps.add(new)
            for target,key in affected:
                changed.setdefault((target,key),dict(action='rename' if target=='maps' else 'put',table=target,id=key))
                if target=='events':event_before.setdefault(key,before[key])
            summary.append(dict(action=action,table=table,id=id,new_id=new));continue
        if table=='maps':
            if action not in ('create','put') or id not in state['registry']:raise ValueError('地图事务需要 create 或 put 操作')
            # Full put snapshots supersede earlier geometry, including a staged create.
            # Identity registration above still rejects duplicate creates.
            value=op.get('value')
            if 'source_revision' in op and op['source_revision']!=(map_revisions.get(id) or studio.map_revision(state['registry'][id])):raise FileExistsError('地图源版本已变化，请重新载入后加入内容草稿')
            if action=='put' and (not isinstance(value,dict) or not {'width','height'}<=set(value) or not ('blocks' in value or 'source_document' in value)):raise ValueError('地图事务需要完整尺寸，以及图块或洞穴源文档')
            if studio.source_project(id):
                if not value.get('source_document'):raise ValueError('井下修改必须提供源图层')
                previous=state['overlays']['maps'].get(id)
                if previous and not previous.get('source_project'):raise ValueError('井下有独立图块覆盖，请先迁移后再编辑源图层')
            changed[(table,id)]=copy.deepcopy(op);summary.append(dict(action=action,table=table,id=id));continue
        if table=='items' and id in state['docs'][studio_items.identity_path(studio.ROOT)].get('retired',{}):
            raise ValueError('道具标识已保留为旧存档别名或已删除标识，不能复用')
        if table=='items' and action=='delete':
            item_deletions.append(op);continue
        if table=='trainers' and id.removeprefix('TRAINER_') in state['docs'][studio_trainers.path(studio.ROOT)].get('retired',{}):raise ValueError('训练师标识已保留为旧存档删除占位，不能复用')
        if table=='trainers' and action=='delete':
            trainer_deletions.append(op);continue
        if table=='trainers' and action=='rename':
            new=op.get('new_id');affected=studio_trainers.rename(studio.ROOT,state,id,new,event_before)
            changed.pop(('trainers',id),None)
            for target,key in affected:changed[(target,key)]=dict(action='put',table=target,id=key)
            summary.append(dict(action=action,table=table,id=id,new_id=new));continue
        if table=='items' and action=='rename':
            new=op.get('new_id');affected=studio_item_rename.apply(studio.ROOT,state,id,new,event_before)
            changed.pop(('items',id),None)
            for target,key in affected:changed[(target,key)]=dict(action='put',table=target,id=key)
            summary.append(dict(action=action,table=table,id=id,new_id=new));continue
        if table=='moves' and action=='delete':
            move_deletions.append(op);continue
        if table=='moves' and action=='rename':
            new=op.get('new_id');affected=studio_move_rename.apply(studio.ROOT,state,id,new)
            changed.pop(('moves',id),None)
            for target,key in affected:changed[(target,key)]=dict(action='put',table=target,id=key)
            summary.append(dict(action=action,table=table,id=id,new_id=new));continue
        if table=='pokemon' and action=='delete':
            species_deletions.append(op);continue
        if table=='pokemon' and action=='rename':
            new=op.get('new_id')
            affected=studio_species_rename.apply(studio.ROOT,state,id,new)
            changed.pop(('pokemon',id),None)
            for target,key in affected:changed[(target,key)]=dict(action='put',table=target,id=key)
            summary.append(dict(action=action,table=table,id=id,new_id=new));continue
        if table=='pokemon':
            if action not in ('create','put','clone'):raise ValueError('物种编号保留；支持创建、复制和修改')
            value=studio_species.template(studio.ROOT,state,op.get('template'),id) if action=='clone' else op.get('value')
            studio_species.apply(studio.ROOT,state,id,value,action!='put');changed[(table,id)]=op;summary.append(dict(action=action,table=table,id=id));continue
        if table=='events':
            if action!='put' or id not in state['events']:raise ValueError('事件需要指定已存在的地图和 put 操作')
            if not isinstance(op.get('value'),dict):raise ValueError('地图事件需要完整对象')
            if not isinstance(op['value'].get('marts',{}),dict) or not isinstance(op['value'].get('mart',[]),list):raise ValueError('商店商品表需要对象，默认商品需要列表')
            event_before.setdefault(id,copy.deepcopy(state['events'][id]));state['events'][id]=copy.deepcopy(op['value']);changed[(table,id)]=op;continue
        if table in ('texts','scripts') and action=='rename':
            new=symbol(op.get('new_id'));before=copy.deepcopy(state['events'])
            for target,key in studio_rename.apply(studio.ROOT,state,table,id,new,references,strings):
                changed[(target,key)]=op
                if target=='events':event_before.setdefault(key,before[key])
            summary.append(dict(action=action,table=table,id=id,new_id=new));continue
        if table=='abilities' and action=='delete':
            for target,key in studio_abilities.delete(studio.ROOT,state,id,op.get('replacement')):changed[(target,key)]=op
            summary.append(dict(action=action,table=table,id=id,replacement=op.get('replacement')));continue
        if table=='abilities' and action=='rename':
            for target,key in studio_abilities.rename(studio.ROOT,state,id,op.get('new_id')):changed[(target,key)]=op
            summary.append(dict(action=action,table=table,id=id,new_id=op.get('new_id')));continue
        if table=='abilities' and id in state['docs'][studio_abilities.path(studio.ROOT)].get('aliases',{}):raise ValueError('特性标识已保留为旧存档别名')
        if table=='ui_scenes' and action=='rename':
            new=op.get('new_id')
            for target,key in studio_ui.studio_interfaces.rename(studio.ROOT,state,id,new,references):changed[(target,key)]=op
            summary.append(dict(action=action,table=table,id=id,new_id=new));continue
        if table=='states' and action=='rename':
            new=symbol(op.get('new_id'))
            before=copy.deepcopy(state['events'])
            for target,key in studio_states.rename(studio.ROOT,state,id,new,references):
                changed[(target,key)]=op
                if target=='events':event_before.setdefault(key,before[key])
            summary.append(dict(action=action,table=table,id=id,new_id=new));continue
        if table=='states' and id in state['docs'][studio_states.path(studio.ROOT)].get('aliases',{}):
            raise ValueError('此标识已保留为旧存档别名，不能重新使用')
        if table=='ui_scenes' and not studio_ui.studio_interfaces.custom_id(id) and (action!='put' or id not in studio_ui.SCENES):raise ValueError('界面使用 ui_scenes put；enabled=false 恢复原画面')
        if table=='starts' and (action!='put' or id not in ('firered','johto')):raise ValueError('出生点只能修改 firered / johto 配置，使用 enabled 开关恢复默认')
        if table not in CREATABLE:raise ValueError('此类内容的新增流程尚未接入：'+str(table))
        rows=state['tables'][table];key=lookup(rows,id)
        if action=='delete':
            if key is None:raise ValueError('删除目标不存在')
            if isinstance(rows,list):raise ValueError('列表记录删除尚需稳定编号迁移；当前可创建和修改训练师')
            del rows[key];removed.append((table,id))
        elif action in ('create','put','clone'):
            if action in ('create','clone') and key is not None:raise ValueError('内容标识已存在：'+id)
            if action=='put' and key is None:raise ValueError('修改目标不存在：'+id)
            value=copy.deepcopy(op.get('value'))
            if action=='clone':
                source=lookup(rows,op.get('template'));value=copy.deepcopy(rows[source]) if source is not None else None
                if value is None:raise ValueError('复制模板不存在')
                if table=='scripts':
                    def rewrite(v):
                        if isinstance(v,list):return [rewrite(a) for a in v]
                        if isinstance(v,dict):return {(id if k==op['template'] else k):rewrite(a) for k,a in v.items()}
                        return id if v==op['template'] else v
                    value=rewrite(value)
                if table=='items':value=studio_items.template(state,op['template'],id)
                if table=='moves':
                    value['animation_source']=value.get('animation_source',op['template']);value['name']=id
                if table=='rematches':value['stages'][0]=id
                if table=='trainers':value['id']=id.removeprefix('TRAINER_')
            if table=='items' and (not isinstance(value,dict) or value.get('name')!=id):raise ValueError('道具标识与内容不一致')
            if table=='moves' and (not isinstance(value,dict) or value.get('name')!=id):raise ValueError('招式标识与内容不一致')
            if table=='items':studio_items.register_identity(studio.ROOT,state,id,action in ('create','clone'))
            if table=='moves':studio_moves.register_identity(studio.ROOT,state,id,action in ('create','clone'))
            if table=='trainers' and (not isinstance(value,dict) or not id.startswith('TRAINER_') or value.get('id')!=id.removeprefix('TRAINER_')):raise ValueError('训练师标识与内容不一致')
            if table=='trainers':studio_trainers.register(studio.ROOT,state,id,action in ('create','clone'))
            if isinstance(rows,dict):rows[id]=value
            elif key is None:rows.append(value)
            else:rows[key]=value
        else:raise ValueError('未知内容操作')
        changed[(table,id)]=op;summary.append(dict(action=action,table=table,id=id))
    for table,id in changed:
        if table=='audio' and id in state['tables']['audio']:studio_audio.validate(id,state['tables']['audio'][id])
    # Compile geometry against the final event set, independent of operation order.
    for (table,id),op in list(changed.items()):
        if table!='maps' or op['action']=='rename':continue
        info=state['registry'][id]
        original=state['overlays']['maps'][id] if id in created_maps|renamed_maps else studio_layouts.effective(studio.ROOT,id,info)
        # Keep the new map's registration metadata and use supplied paint data.
        v={**original,**op['value']} if op['action']=='create' else op['value']
        if (v['width'],v['height'])!=(original['width'],original['height']):resized_maps.add(id)
        mounts=v.get('custom_tilesets')
        if mounts is not None:
            if not isinstance(mounts,list):raise ValueError('custom_tilesets 需要素材列表')
            resolved=[]
            for mount in mounts:
                if isinstance(mount,dict) and 'asset' in mount:
                    if set(mount)!={'asset'}:raise ValueError('素材引用仅接受 asset 标识')
                    bundle=next((b for b in state['assets']['tilesets'] if b['id']==mount['asset']),None)
                    if bundle is None:raise ValueError('地图引用未知素材集：'+str(mount['asset']))
                    # Maps store a snapshot so later library changes cannot shift tile IDs.
                    mount=copy.deepcopy(bundle);mount['sprites']=[]
                resolved.append(mount)
            mounts=resolved
        if v.get('source_document'):
            layer=studio_caves.prepare(id,v,original,info,state['events'][id],studio.ROOT)
        else:
            if original.get('source_document'):raise ValueError('洞穴修改必须保留源文档')
            layer=studio.prepare_map(info,original,v['blocks'],v['width'],v['height'],v.get('extra'),v.get('border_fill'),mounts,state['events'][id])
        state['overlays']['maps'][id]=layer
        event_before.setdefault(id,copy.deepcopy(state['events'][id]))
        changed.setdefault(('events',id),dict(action='put',table='events',id=id))
    for op in map_deletions:
        id=op['id'];affected=studio_map_delete.apply(studio.ROOT,state,id,op.get('fallback'))
        for target in ('maps','events','map_settings','encounters','map_movements'):changed.pop((target,id),None)
        event_before.pop(id,None);created_maps.discard(id);renamed_maps.discard(id)
        for target,key in affected:changed[(target,key)]=dict(action='delete',table=target,id=key)
        summary.append(dict(action='delete',table='maps',id=id,fallback=op['fallback']))
    for op in item_deletions:
        id=op['id'];studio_item_delete.apply(studio.ROOT,state,id,op.get('save_policy'))
        changed[('items',id)]=op;summary.append(dict(action='delete',table='items',id=id,save_policy=op['save_policy']))
    for op in move_deletions:
        id=op['id'];studio_move_delete.apply(studio.ROOT,state,id,op.get('save_policy'))
        changed[('moves',id)]=op;summary.append(dict(action='delete',table='moves',id=id,save_policy=op['save_policy']))
    for op in species_deletions:
        id=op['id'];studio_species_delete.apply(studio.ROOT,state,id,op.get('save_policy'))
        changed[('pokemon',id)]=op;summary.append(dict(action='delete',table='pokemon',id=id,save_policy=op['save_policy']))
    # The engine uses these derived fields for talk previews and trainer sight.
    # Rebuild them when a script or its NPC binding changes, including other maps.
    script_changes={id for table,id in changed if table=='scripts'}
    for name,events in state['events'].items():
        original=event_before.get(name,copy.deepcopy(events))
        old={o.get('local_id'):o for o in original.get('objects',[])}
        touched=False
        for index,npc in enumerate(events.get('objects',[])):
            script=npc.get('script','0')
            previous=old.get(npc.get('local_id')) if npc.get('local_id') is not None else (original.get('objects',[])[index] if index<len(original.get('objects',[])) else None)
            if script not in script_changes and (name not in event_before or previous is not None and previous.get('script')==script):continue
            data=state['tables']['scripts'].get(script)
            if not data:continue
            commands=[s for block in data.get('stmts',{}).values() for s in block]
            text=next((s[1][0] for s in commands if s[0]=='msgbox' and s[1]),None)
            trainer=next((s[1][0] for s in commands if s[0].startswith('trainerbattle') and s[1]),None)
            npc['text']=state['tables']['texts'].get(text)
            npc['trainer_id']=trainer.removeprefix('TRAINER_') if trainer else None
            touched=True
        if touched:
            event_before.setdefault(name,original);changed[('events',name)]={'action':'put','table':'events','id':name}
    for op in trainer_deletions:
        id=op['id'];studio_trainers.delete(studio.ROOT,state,id,op.get('save_policy'))
        changed[('trainers',id)]=op;summary.append(dict(action='delete',table='trainers',id=id,save_policy=op['save_policy']))
    if len(state['tables']['audio'])>32767:raise ValueError('自制叫声编号空间已满')
    for ability_id,ability in state['tables']['abilities'].items():studio_abilities.validate(studio.ROOT,ability_id,ability)
    studio_abilities.validate_aliases(studio.ROOT,state)
    known_abilities=studio_abilities.native_ids(studio.ROOT)|set(state['tables']['abilities'])
    for species in state['tables']['species']:
        if any(a not in known_abilities for a in species['abilities']):raise ValueError('物种引用的特性不存在：'+species['name'])
    for scene_id,scene in state['tables']['ui_scenes'].items():studio_ui.validate(studio.ROOT,scene_id,scene,state['assets'])
    studio_assets.registered_sprites(studio.ROOT,state['assets'])
    studio_assets.registered_resources(studio.ROOT,state['assets'])
    studio_assets.validate_registration_changes(studio.ROOT,studio_assets.library(studio.ROOT),state['assets'],state['events'])
    studio_assets.validate_resource_changes(studio.ROOT,studio_assets.library(studio.ROOT),state['assets'],state['tables'])
    for (table,id),op in changed.items():
        if table in ('abilities','assets','maps','regions','world_maps','map_settings'):continue
        if table=='audio':
            if id in state['tables']['audio']:studio_audio.validate(id,state['tables']['audio'][id])
            continue
        if table=='starts':continue
        if table=='heal_locations':
            if id in state['tables']['heal_locations']:studio_services.validate(id,state['tables']['heal_locations'][id],state)
            continue
        if table=='states':
            if id in state['tables']['states']:studio_states.validate(id,state['tables']['states'][id])
            continue
        if table=='ui_scenes':continue
        if table=='map_movements':
            studio_movements.validate_map(studio.ROOT,state,id,state['tables']['map_movements'].get(id,{}),deleted=id not in state['tables']['map_movements'])
            continue
        if table=='movements':
            if id in state['tables']['movements']:studio_movements.validate(studio.ROOT,state,id,state['tables']['movements'][id])
            continue
        if table=='items':
            if id not in state['docs'][studio_items.identity_path(studio.ROOT)].get('retired',{}):studio_items.validate(state,id)
            continue
        if table=='moves':
            if id not in state['docs'][studio.ROOT/'assets/move_anims.json'].get('retired',{}):studio_moves.validate(studio.ROOT,state,id)
            continue
        if table=='pokemon':
            if id not in state['docs'][studio.ROOT/'assets/editor/species.json'].get('retired',{}):studio_species.validate(studio.ROOT,state,id)
            continue
        if table=='events':validate_events(id,state['events'][id],state,event_before[id]);continue
        key=lookup(state['tables'][table],id)
        if key is None:continue
        v=state['tables'][table][key]
        if table=='texts':
            if not isinstance(v,str) or not 1<=len(v)<=32768:raise ValueError('对话需要 1–32768 字符')
        elif table=='scripts':validate_script(id,v,state)
        elif table=='trainers':
            if v.get('studio_retired'):continue
            required={'id','name','class','class_display','pic','money_mult','party'}
            if not required<=set(v) or not isinstance(v['party'],list) or not 1<=len(v['party'])<=6:raise ValueError('训练师需要完整字段和 1–6 个队员')
            if type(v.get('double_battle',False)) is not bool or (v.get('double_battle',False) and len(v['party'])<2):raise ValueError('双打训练师至少需要两名队员，double_battle 必须为布尔值')
            if any(not isinstance(v[k],str) for k in ('id','name','class','class_display','pic')) or type(v['money_mult']) is not int or not 0<=v['money_mult']<=255:raise ValueError('训练师字段类型错误')
            pictures={r['pic'] for r in studio.table_root('trainers')[3] if not r.get('studio_retired')}
            pictures.update(target for kind,target in studio_assets.registered_resources(studio.ROOT,state['assets']) if kind=='trainer_pic')
            if v['pic'] not in pictures:raise ValueError('训练师立绘尚未注册')
            for m in v['party']:
                if not isinstance(m,dict) or type(m.get('level')) is not int or not 1<=m['level']<=100 or m.get('species') not in {a['name'] for a in state['tables']['species']}:raise ValueError('队伍等级或物种无效')
                if type(m.get('iv',0)) is not int or not 0<=m.get('iv',0)<=255 or not isinstance(m.get('moves',[]),list) or len(m.get('moves',[]))>4:raise ValueError('队员个体值或招式槽无效')
                if any(a not in {r['name'] for r in state['tables']['moves']} for a in m.get('moves',[])):raise ValueError('队员招式不存在')
                held=m.get('held_item')
                if held is not None and (not isinstance(held,str) or held not in {r['name'] for r in state['tables']['items'] if not r.get('studio_retired')}):raise ValueError('队员携带道具不存在或已删除')
            if len(v.get('items',[]))>4 or any(a.removeprefix('ITEM_') not in {r['name'] for r in state['tables']['items']} for a in v.get('items',[])):raise ValueError('训练师道具无效')
        elif table=='encounters':
            if id not in state['registry'] or not isinstance(v,dict):raise ValueError('遭遇地图或表无效')
            if set(v)-{'rate','mons','water','fishing','rock_smash'}:raise ValueError('未知遭遇类型')
            species={r['name'] for r in state['tables']['species'] if not r.get('studio_retired')}
            for key,count in [('land',12),('water',5),('fishing',10),('rock_smash',5)]:
                group=v if key=='land' else v.get(key)
                if group is None:continue
                if not isinstance(group,dict) or type(group.get('rate')) is not int or not 0<=group['rate']<=100:raise ValueError(key+' 遭遇率需要 0–100')
                if key!='land' and set(group)!={'rate','mons'}:raise ValueError(key+' 需要 rate/ mons')
                mons=group.get('mons')
                if not isinstance(mons,list) or (len(mons)!=count and not (key=='land' and not mons and group['rate']==0)):raise ValueError(key+' 遭遇需要 '+str(count)+' 个概率槽；关闭陆地时 rate=0、mons=[]')
                for m in mons:
                    if not isinstance(m,dict) or m.get('species') not in species or any(type(m.get(k)) is not int for k in ('min_level','max_level')) or not 1<=m['min_level']<=m['max_level']<=100:raise ValueError(key+' 遭遇物种或等级无效')
    if any(table=='audio' for table,_ in changed):
        for species in state['tables']['pokemon'].values():
            source=species.get('cry_source','')
            if source.startswith('AUDIO_') and state['tables']['audio'].get(source,{}).get('kind')!='cry':raise ValueError('音频仍被宝可梦叫声引用，类型不能改变或删除')
        for script in state['tables']['scripts'].values():
            for commands in script.get('stmts',{}).values():
                for cmd,args in commands:
                    if cmd in ('playse','playbgm','savebgm','fadenewbgm') and args and args[0].startswith('AUDIO_') and state['tables']['audio'].get(args[0],{}).get('kind')!=('sfx' if cmd=='playse' else 'bgm'):raise ValueError('音频仍被 '+cmd+' 引用，类型不能改变或删除')
    for map_id,settings in state['tables']['map_settings'].items():studio_map_settings.validate(studio.ROOT,map_id,settings,state)
    for table,id in changed:
        if table=='starts':studio_starts.validate(studio.ROOT,id,state['tables']['starts'][id],state)
    changed_maps={id for table,id in changed if table=='maps'}
    connection_nodes={name:dict(width=state['overlays']['maps'].get(name,{}).get('width',info['width']),height=state['overlays']['maps'].get(name,{}).get('height',info['height'])) for name,info in state['registry'].items()}
    for name,events in state['events'].items():
        links=events.get('connections',[])
        if name in event_before or name in changed_maps or any(isinstance(c,dict) and c.get('map_name') in changed_maps for c in links):
            before=event_before.get(name,events).get('connections',[])
            studio_connections.validate(name,links,connection_nodes,before,resized_maps)
    for start_id,point in state['tables']['starts'].items():
        if point['enabled'] and point['map'] in changed_maps:studio_starts.validate(studio.ROOT,start_id,point,state)
    for heal_id,point in state['tables']['heal_locations'].items():
        if point.get('center') in event_before or point.get('map') in changed_maps:studio_services.validate(heal_id,point,state)
    if script_changes:
        for events in state['events'].values():
            if any(shop_requirements(e.get('script'),state)[1] & script_changes for group in ('objects','coord_events','bg_events') for e in events.get(group,[])):
                validate_shop_bindings(events,state)
    if 'world_map' in state:studio_world_map.validate(state['world_map'],state['registry'],state)
    elif (changed_maps or event_before) and studio_world_map.path().exists():
        atlas=json.loads(studio_world_map.path().read_text())
        if any(l.get('fly',{}).get('map') in changed_maps|set(event_before) for w in atlas['regions'] for l in w['locations'] if isinstance(l.get('fly'),dict)):studio_world_map.validate(atlas,state['registry'],state)
    if 'region_layout' in state:studio_regions.validate_layout(state['region_layout'],state['registry'])
    for table,id in removed:
        if table=='map_movements':continue  # Sequence references validated individually.
        if table=='rematches':continue  # Removing a chain does not remove its trainer identity.
        refs=references(state,id)
        if table=='heal_locations':refs+=references(state,'HEAL_LOCATION_'+id)
        if refs:raise ValueError('内容仍被引用，不能删除：'+id+' '+json.dumps(refs[:5],ensure_ascii=False))
    studio_states.validate_aliases(studio.ROOT,state,strings)
    studio_map_rename.validate_aliases(state)
    studio_map_delete.validate_retired(studio.ROOT,state)
    studio_species.validate_aliases(studio.ROOT,state)
    for retired_id,policy in state['docs'][studio.ROOT/'assets/editor/species.json'].get('retired',{}).items():
        studio_species_delete.ensure_unreferenced(studio.ROOT,state,retired_id,policy['index'])
    for rematch_id,chain in state['tables']['rematches'].items():studio_rematches.validate(studio.ROOT,state,rematch_id,chain)
    studio_trainers.validate(studio.ROOT,state)
    for name,policy in state['docs'][studio_trainers.path(studio.ROOT)].get('retired',{}).items():studio_trainers.ensure_unreferenced(studio.ROOT,state,name,policy['index'])
    studio_items.validate_identities(studio.ROOT,state)
    for retired_id,policy in state['docs'][studio_items.identity_path(studio.ROOT)].get('retired',{}).items():
        studio_item_delete.ensure_unreferenced(studio.ROOT,state,retired_id,policy['index'])
    studio_moves.validate_identities(studio.ROOT,state)
    studio_moves.studio_move_animation.validate_references(studio.ROOT,state['assets'],state['tables']['moves'])
    for retired_id,policy in state['docs'][studio.ROOT/'assets/move_anims.json'].get('retired',{}).items():
        studio_move_delete.ensure_unreferenced(studio.ROOT,state,retired_id,policy['index'])
    # Runtime dispatch must preserve authored NPC behavior after compilation.
    script_changes={id for table,id in changed if table=='scripts'}
    if script_changes:
        doc=state['docs'][studio.table_root('scripts')[0]]
        doc['studio_authored_scripts']=sorted((set(doc.get('studio_authored_scripts',[]))|script_changes)&set(state['tables']['scripts']))
    writes={}
    for table,id in changed:
        if table=='scripts':continue
        elif table=='moves':writes[studio.ROOT/'assets/move_anims.json']=state['docs'][studio.ROOT/'assets/move_anims.json'];writes[studio.ROOT/'assets/pokedex.json']=state['docs'][studio.ROOT/'assets/pokedex.json']
        elif table=='trainers':
            writes[studio_trainers.path(studio.ROOT)]=state['docs'][studio_trainers.path(studio.ROOT)]
            path=studio.table_root(table)[0];writes[path]=state['docs'][path]
        elif table=='items':
            writes[studio_items.identity_path(studio.ROOT)]=state['docs'][studio_items.identity_path(studio.ROOT)]
            path=studio.table_root(table)[0];writes[path]=state['docs'][path]
        elif table=='world_maps':writes[studio_world_map.path()]=state['world_map']
        elif table=='regions':writes[studio_regions.path()]=dict(version=1,**state['region_layout'])
        elif table=='maps':
            writes[studio_layouts.path(studio.ROOT)]=state['overlays']
            if id in studio_caves.LEGACY:writes[studio_caves.legacy_path(studio.ROOT,id)]=state['overlays']['maps'][id]['source_document']
        elif table=='assets':writes[studio_assets.path(studio.ROOT)]=state['assets']
        elif table=='abilities':writes[studio_abilities.path(studio.ROOT)]=state['docs'][studio_abilities.path(studio.ROOT)]
        elif table=='starts':writes[studio_starts.path(studio.ROOT)]=state['docs'][studio_starts.path(studio.ROOT)]
        elif table=='heal_locations':writes[studio_services.path(studio.ROOT)]=state['docs'][studio_services.path(studio.ROOT)]
        elif table=='map_settings':writes[studio_map_settings.path(studio.ROOT)]=state['docs'][studio_map_settings.path(studio.ROOT)]
        elif table=='audio':writes[studio_audio.path(studio.ROOT)]=state['docs'][studio_audio.path(studio.ROOT)]
        elif table=='ui_scenes':writes[studio_ui.path(studio.ROOT)]=state['docs'][studio_ui.path(studio.ROOT)]
        elif table=='states':writes[studio_states.path(studio.ROOT)]=state['docs'][studio_states.path(studio.ROOT)]
        elif table=='pokemon':
            for path in studio_species.paths(studio.ROOT):writes[path]=state['docs'][path]
        elif table=='events':
            info=state['registry'][id];layout=state['overlays']['maps'][id] if ('maps',id) in changed else studio_layouts.effective(studio.ROOT,id,info)
            if studio.source_project(id) and not state['overlays']['maps'].get(id,{}).get('cave_assets') and (not state['overlays']['maps'].get(id) or state['overlays']['maps'][id].get('source_project')):layout=dict(source_project=studio.source_project(id))
            else:layout=dict(layout,tileset=studio_layouts.signature(info))
            state['overlays']['maps'][id]=dict(layout,events_json=json.dumps(state['events'][id],ensure_ascii=False))
            writes[studio_layouts.path(studio.ROOT)]=state['overlays']
        else:
            path=studio.table_root(table)[0];writes[path]=state['docs'][path]
    import studio_script_catalog
    studio_script_catalog.writes(studio.ROOT,state,changed,writes)
    result=dict(revision=state['revision'],writes=writes,changes=summary,events=list(event_before),asset_copies=asset_copies)
    if with_state:result['state']=state
    return result

def save(value,expected):
    result=plan(value.get('operations'))
    if result['revision']!=expected:raise FileExistsError('项目内容已经变化，整组未保存；请重新预览')
    backups={p:p.read_bytes() if p.exists() else None for p in result['writes']}
    try:
        for p,v in result['writes'].items():
            p.parent.mkdir(parents=True,exist_ok=True);tmp=p.with_suffix('.authoring-tmp');tmp.write_text(json.dumps(v,ensure_ascii=False,indent=2)+'\n');tmp.replace(p)
    except Exception:
        for p,raw in backups.items():
            if raw is None:p.unlink(missing_ok=True)
            else:p.write_bytes(raw)
        raise
    return dict(revision=snapshot()['revision'])


def reference_report(id,operations=None):
    symbol(id)
    state=plan(operations,with_state=True)['state'] if operations else snapshot()
    return dict(id=id,references=references(state,id),includes_draft=bool(operations))


def preview_map(operations,name):
    planned=plan(operations,with_state=True);state=planned['state']
    if not any(o.get('table') in ('maps','events') and (o.get('new_id') if o.get('action')=='rename' else o.get('id'))==name for o in operations):raise ValueError('草稿中没有此地图')
    info=state['registry'][name];layout=state['overlays']['maps'].get(name)
    result=studio.read_map(name,info,layout)
    result['events']=copy.deepcopy(state['events'][name])
    result['npcs']=studio.studio_resources.npc_sprites(studio.ROOT,state['events'][name],state['assets'])
    result['revision']=state['revision'];result['draft_map']=True
    result['template_map']=(layout or {}).get('template_map',name)
    return result


def preview_regions(operations):
    planned=plan(operations,with_state=True)
    result=studio_regions.read(planned['state'])
    result['source_revision']=studio_regions.read()['revision']
    result['revision']=hashlib.sha256((planned['revision']+json.dumps(operations,sort_keys=True)).encode()).hexdigest()
    result['project_draft']=True
    state=planned['state']
    changed={state['overlays'].get('aliases',{}).get(o['id'],o['id']) for o in operations if o.get('table') in ('maps','events')}
    for node in result['nodes']:
        if node['id'] in changed:
            name=node['id'];node['preview_image']=studio_regions.thumbnail(name,state['registry'][name],state['overlays']['maps'][name])
    return result


def preview_world_map(operations):
    planned=plan(operations,with_state=True)
    result=studio_world_map.read()
    result['source_revision']=result['revision']
    result['value']=copy.deepcopy(planned['state'].get('world_map',result['value']))
    result['revision']=hashlib.sha256((planned['revision']+json.dumps(operations,sort_keys=True)).encode()).hexdigest()
    result['project_draft']=True
    return result


PROJECTED_TABLES=('regions','world_maps','rematches','abilities','ui_scenes','assets','audio','movements','map_movements','texts','scripts','states','events','map_settings','encounters','starts','heal_locations','pokemon','trainers','items','moves')

def _projected_record(state,table,id):
    if table=='regions':
        if id!='layout':raise ValueError('区域布局标识应为 layout')
        result=studio_regions.read(state)
        return dict(table=table,id=id,value=dict(regions=copy.deepcopy(result['value']['regions'])),revision=state['revision'],source_revision=studio_regions.read()['revision'])
    if table=='world_maps':
        if id!='atlas':raise ValueError('玩家地区大地图标识应为 atlas')
        source=studio_world_map.read()
        return dict(table=table,id=id,value=copy.deepcopy(state.get('world_map',source['value'])),revision=state['revision'],source_revision=source['revision'])
    rows={asset['id']:asset for asset in state['assets']['tilesets']} if table=='assets' else state['events'] if table=='events' else state['tables'][table]
    if table=='map_movements' and id in state['registry'] and id not in rows:return dict(table=table,id=id,value={},revision=state['revision'])
    if table=='map_settings' and id in state['registry'] and id not in rows:return dict(table=table,id=id,value={'music':None},revision=state['revision'])
    key=lookup(rows,id)
    if key is None:raise ValueError('草稿中的内容不存在')
    result=dict(table=table,id=id,value=copy.deepcopy(rows[key]),revision=state['revision'])
    if table=='events':
        bindings=dict(state['docs'].get(studio.ROOT/'assets/scripts/map_scripts.json',{}).get('maps',{}).get(id,{}))
        overrides=state['tables']['map_settings'].get(id,{}).get('callbacks',{})
        bindings.update(overrides)
        result['map_callbacks']=[]
        for tag,binding in bindings.items():
            rows=[dict(script=binding)] if isinstance(binding,str) else binding or []
            for row in rows:
                label=row['script']
                result['map_callbacks'].append(dict(tag=tag,script=label,editable=label in state['tables']['scripts'],runnable=bool(state['tables']['scripts'].get(label,{}).get('runnable')),**({'condition':dict(var=row['var'],value=row['value'])} if 'var' in row else {})))

    return result

def projected_record(table,id,operations=None):
    if table not in PROJECTED_TABLES:raise ValueError('此类内容不支持草稿投影读取')
    state=plan(operations,with_state=True)['state'] if operations else snapshot()
    return _projected_record(state,table,id)

def projected_records(requests,operations=None):
    """One validated transaction for a bounded batch; no cross-request cache."""
    if not isinstance(requests,list) or not 1<=len(requests)<=256 or any(not isinstance(r,dict) or set(r)!={'table','id'} or r['table'] not in PROJECTED_TABLES or not isinstance(r['id'],str) for r in requests):
        raise ValueError('批量投影需要1–256个有效的table/id记录')
    state=plan(operations,with_state=True)['state'] if operations else snapshot()
    return dict(records=[_projected_record(state,r['table'],r['id']) for r in requests],revision=state['revision'])


def projected_pokemon_preview(operations=None, species=None):
    """Compile owned species art from the final transaction, never individual ops."""
    operations=operations or []
    if not isinstance(species,list) or len(species)>128 or any(not isinstance(n,str) for n in species):
        raise ValueError('物种预览需要最多128个物种标识')
    state=plan(operations,with_state=True)['state'] if operations else snapshot()
    requested=set(species)
    kinds={'battle_front','battle_back','species_icon'}
    changed_assets={op['id'] for op in operations if op.get('table')=='assets'}
    # Include both removed and newly assigned bindings, so removals cannot fall
    # back to stale compiled images. Species renames are already resolved by plan.
    for library in (studio_assets.library(studio.ROOT),state['assets']):
        for bundle in library['tilesets']:
            if bundle['id'] in changed_assets:
                requested.update(s['resource']['target'] for s in bundle.get('sprites',[]) if s.get('resource',{}).get('kind') in kinds)
    aliases=state['docs'][studio.ROOT/'assets/editor/species.json'].get('aliases',{})
    requested={aliases.get(n,n) for n in requested}
    retired=state['docs'][studio.ROOT/'assets/editor/species.json'].get('retired',{})
    requested-=set(retired)
    if len(requested)>128:raise ValueError('物种预览最多128项')
    if requested-set(state['tables']['pokemon']):raise ValueError('物种预览引用不存在')
    bundles=[]
    for bundle in state['assets']['tilesets']:
        sprites=[s for s in bundle.get('sprites',[]) if s.get('resource',{}).get('kind') in kinds and s['resource']['target'] in requested]
        if sprites:bundles.append(dict(id=bundle['id'],palette=bundle['palette'],sprites=sprites))
    ability_ids={op['id'] for op in operations if op.get('table')=='abilities'}
    ability_ids.update(a for n in requested for a in state['tables']['pokemon'][n]['species']['abilities'])
    abilities={n:state['tables']['abilities'][n] for n in sorted(ability_ids) if n in state['tables']['abilities']}
    cry_ids={op['id'] for op in operations if op.get('table')=='audio'}
    cry_ids.update(state['tables']['pokemon'][n]['cry_source'] for n in requested)
    cries={n:state['tables']['audio'][n] for n in sorted(cry_ids) if n in state['tables']['audio'] and state['tables']['audio'][n]['kind']=='cry'}
    return copy.deepcopy(dict(pokemon=[state['tables']['pokemon'][n] for n in sorted(requested)],pokemon_assets=dict(tilesets=bundles,authoritative_species=sorted(requested)),abilities=abilities,cries=cries,revision=state['revision']))


def projected_items_preview(operations=None, items=None):
    """Resolve item behavior and owned art together from the final transaction."""
    operations=operations or []
    if not isinstance(items,list) or len(items)>128 or any(not isinstance(n,str) for n in items):
        raise ValueError('道具预览需要最多128个道具标识')
    state=plan(operations,with_state=True)['state'] if operations else snapshot()
    requested=set(items)
    requested.update(op.get('new_id') if op.get('action')=='rename' else op['id'] for op in operations if op.get('table')=='items')
    changed_assets={op['id'] for op in operations if op.get('table')=='assets'}
    for library in (studio_assets.library(studio.ROOT),state['assets']):
        for bundle in library['tilesets']:
            if bundle['id'] in changed_assets:
                requested.update(s['resource']['target'] for s in bundle.get('sprites',[]) if s.get('resource',{}).get('kind')=='item_icon')
    metadata=state['docs'][studio.ROOT/'assets/editor/items.json']
    requested={metadata.get('aliases',{}).get(n,n) for n in requested}
    requested-=set(metadata.get('retired',{}))
    if len(requested)>128:raise ValueError('道具预览最多128项')
    rows={r['name']:r for r in state['tables']['items'] if not r.get('studio_retired')}
    if requested-set(rows):raise ValueError('道具预览引用不存在')
    bundles=[]
    for bundle in state['assets']['tilesets']:
        sprites=[s for s in bundle.get('sprites',[]) if s.get('resource',{}).get('kind')=='item_icon' and s['resource']['target'] in requested]
        if sprites:bundles.append(dict(id=bundle['id'],palette=bundle['palette'],sprites=sprites))
    # Null / empty rules are authoritative too: they clear a compiled override.
    return copy.deepcopy(dict(
        items=[rows[n] for n in sorted(requested)],
        item_effects={n:rows[n].get('studio_effect') for n in sorted(requested)},
        held_items={n:dict(display=rows[n]['display'],rules=rows[n].get('studio_held',[]),consume=rows[n].get('studio_held_consume',False)) for n in sorted(requested)},
        item_assets=dict(tilesets=bundles,authoritative_items=sorted(requested)),
        revision=state['revision']))


def projected_music_preview(operations=None, maps=None, music=None):
    """Resolve scene map bindings and script music from one final transaction."""
    operations=operations or []
    for values,limit in ((maps,1024),(music,128)):
        if not isinstance(values,list) or len(values)>limit or any(not isinstance(n,str) for n in values):
            raise ValueError('音乐预览需要有限数量的地图和音乐标识')
    state=plan(operations,with_state=True)['state'] if operations else snapshot()
    native=json.loads((studio.ROOT/'assets/maps/index.json').read_text())['maps']
    headers={r['name']:r for r in native}
    constants={r['map_id']:r['name'] for r in native}
    bindings={};requested=set(music)
    def default_music(name,seen=None):
        seen=set() if seen is None else seen
        if name in seen:raise ValueError('地图音乐模板循环')
        seen.add(name)
        template=state['registry'][name].get('template_map')
        return default_music(template,seen) if template else headers.get(name,{}).get('music','MUS_NONE')
    for token in maps:
        name=constants.get(token,token)
        if name not in state['registry']:raise ValueError('音乐预览地图不存在：'+name)
        binding=state['tables']['map_settings'].get(name,{}).get('music')
        bindings[name]=binding
        requested.add(binding if binding is not None else default_music(name))
    native_music=set(studio_map_settings.music_options(studio.ROOT))
    tracks={}
    for name in sorted(requested):
        if name.startswith('AUDIO_'):
            track=state['tables']['audio'].get(name)
            if not track or track['kind']!='bgm':raise ValueError('音乐预览需要存在的 bgm 音频：'+name)
            tracks[name]=track
        elif name not in native_music:raise ValueError('音乐预览引用无效：'+name)
    if len(tracks)>128:raise ValueError('音乐预览最多128首草稿')
    return copy.deepcopy(dict(map_music=bindings,music=tracks,revision=state['revision']))


def projected_npc_preview(operations=None):
    """Keep final OW bindings together with removed targets for native fallback."""
    operations=operations or []
    state=plan(operations,with_state=True)['state'] if operations else snapshot()
    changed={op['id'] for op in operations if op.get('table')=='assets'}
    targets=set();bundles=[]
    for bundle in studio_assets.library(studio.ROOT)['tilesets']:
        if bundle['id'] in changed:
            targets.update(s['npc_graphics'].removeprefix('OBJ_EVENT_GFX_').lower() for s in bundle.get('sprites',[]) if s.get('npc_graphics'))
    for bundle in state['assets']['tilesets']:
        sprites=[s for s in bundle.get('sprites',[]) if s.get('npc_graphics')]
        targets.update(s['npc_graphics'].removeprefix('OBJ_EVENT_GFX_').lower() for s in sprites)
        if sprites:bundles.append(dict(id=bundle['id'],palette=bundle['palette'],sprites=sprites))
    if len(targets)>1024:raise ValueError('人物素材预览最多1024项')
    card_bundles=[]
    for bundle in state['assets']['tilesets']:
        sprites=[s for s in bundle.get('sprites',[]) if s.get('resource',{}).get('kind')in ('trainer_card_sticker','trainer_card_tiles')]
        if sprites:card_bundles.append(dict(id=bundle['id'],palette=bundle['palette'],sprites=sprites))
    return copy.deepcopy(dict(npc_assets=dict(tilesets=bundles,authoritative_npcs=sorted(targets)),card_assets=dict(tilesets=card_bundles),card_layout=state['tables']['ui_scenes']['trainer_card'],revision=state['revision']))


def projected_maps_preview(operations=None, maps=None):
    """Complete map snapshots from one final transaction, including mounted art.

    Resources replace the compiled catalog rather than appending onto it. This
    keeps repeated previews and removal/rebinding of a tileset deterministic.
    """
    operations=operations or []
    if not isinstance(maps,list) or len(maps)>128 or any(not isinstance(n,str) for n in maps):
        raise ValueError('地图预览需要最多128个地图标识')
    state=plan(operations,with_state=True)['state'] if operations else snapshot()
    native=json.loads((studio.ROOT/'assets/maps/index.json').read_text())['maps']
    constants={r['map_id']:r['name'] for r in native}
    layouts={};templates={}
    for token in maps:
        name=constants.get(token,token)
        if name not in state['registry']:raise ValueError('预览地图不存在：'+name)
        if name in layouts:continue
        info=state['registry'][name]
        layout=state['overlays']['maps'].get(name)
        if not layout or layout.get('source_project') and not layout.get('cave_assets'):
            layout=studio_layouts.effective(studio.ROOT,name,info)
        cave=layout.get('cave_assets')
        assets={key:list(cave[key+'.bin']) if cave else list(info[key].read_bytes()) for key in
                ('tiles','palettes','metatiles_primary','metatiles_secondary','attributes_primary','attributes_secondary')}
        graphics=layout.get('graphics') or {}
        assets['tiles'].extend(ink for tile in graphics.get('tiles',[]) for ink in tile)
        for palette in graphics.get('palettes',[]):
            offset=palette['bank']*64
            assets['palettes'][offset:offset+64]=[channel for color in palette['colors'] for channel in color]
        for metatile in layout.get('metatiles',[]):
            assets['metatiles_secondary'].extend(struct.pack('<8H',*metatile['entries']))
            assets['attributes_secondary'].extend(struct.pack('<I',metatile['attributes']))
        layouts[name]=dict(width=layout['width'],height=layout['height'],blocks=layout['blocks'],border_fill=layout.get('border_fill'),assets=assets,settings=studio_map_settings.preview_settings(studio.ROOT,name,state,{r['name']:r for r in native}))
        if cave:layouts[name]['cave']=True
        templates[name]=layout.get('template_map',info.get('template_map',name))
    return copy.deepcopy(dict(layouts=layouts,templates=templates,revision=state['revision']))


def projected_events_preview(operations=None, maps=None):
    """Project edited map events and collect edited event-script roots."""
    operations=operations or []
    if not isinstance(maps,list) or len(maps)>128 or any(not isinstance(n,str) for n in maps):
        raise ValueError('事件预览需要最多128个地图标识')
    state=plan(operations,with_state=True)['state'] if operations else snapshot()
    native=json.loads((studio.ROOT/'assets/maps/index.json').read_text())['maps']
    constants={r['map_id']:r['name'] for r in native}
    edited_maps={op.get('new_id',op['id']) for op in operations if op.get('table') in ('events','maps')}
    edited_scripts={op.get('new_id',op['id']) for op in operations if op.get('table')=='scripts'}
    edited_texts={op.get('new_id',op['id']) for op in operations if op.get('table')=='texts'}
    # A text-only edit or a changed shared subroutine must reach its NPC caller.
    changed=True
    while changed and (edited_scripts or edited_texts):
        changed=False
        for label,script in state['tables']['scripts'].items():
            if label in edited_scripts:continue
            for command,args in (row for rows in script.get('stmts',{}).values() for row in rows):
                text_refs=args[:1] if command in ('msgbox','message') else args[1:] if command in ('trainerbattle_rematch','trainerbattle_rematch_double') else args[1:3] if command=='trainerbattle_single' else args[1:2] if command=='trainerbattle_no_intro' else []
                calls=args[-1:] if command.startswith(('call','goto')) else args[3:4] if command=='trainerbattle_single' else []
                if edited_texts.intersection(text_refs) or edited_scripts.intersection(target for target in calls if target not in script.get('stmts',{})):
                    edited_scripts.add(label);changed=True;break
    # Native intermediate maps already exist in the runtime. Traverse their
    # static routes too, but only project affected destinations, not the world.
    affected_maps={op.get('new_id',op['id']) for op in operations if op.get('table') in ('events','maps','map_settings','encounters') and op.get('action')!='delete'}
    reachable=set();pending=[constants.get(token,token) for token in maps]
    while pending:
        name=pending.pop()
        if name in reachable or name not in state['registry']:continue
        reachable.add(name);rows=state['events'][name]
        destinations=[r.get('dest_map_name') for r in rows.get('warps',[])]+[r.get('map_name') for r in rows.get('connections',[])]
        escape=state['tables']['map_settings'].get(name,{}).get('escape_target')
        if escape:destinations.append(escape['map'])
        pending.extend(constants.get(target,target) for target in destinations if target)
        if any(r.get('script') in edited_scripts for group in ('objects','coord_events','bg_events') for r in rows.get(group,[])):affected_maps.add(name)
    from studio_map_callbacks import script_roots as callback_roots
    for name in reachable:
        if callback_roots(state['tables']['map_settings'].get(name,{}).get('callbacks',{})) & edited_scripts:affected_maps.add(name)
    events={};encounters={};roots=set();related_maps=(reachable & affected_maps)-{constants.get(token,token) for token in maps}
    for token in maps:
        name=constants.get(token,token)
        if name not in state['registry']:raise ValueError('事件预览地图不存在：'+name)
        target=state['tables']['map_settings'].get(name,{}).get('escape_target')
        if target:related_maps.add(target['map'])
        encounters[name]=state['tables']['encounters'].get(name)
        rows=state['events'][name]
        scripts={r.get('script') for group in ('objects','coord_events','bg_events') for r in rows.get(group,[]) if r.get('script')}
        callbacks=callback_roots(state['tables']['map_settings'].get(name,{}).get('callbacks',{}))
        roots.update(callbacks)
        changed=scripts & edited_scripts
        if name in edited_maps or changed:events[name]=rows
        roots.update(changed)
    missing=roots-set(state['tables']['scripts'])
    if missing:raise ValueError('事件预览脚本不存在：'+sorted(missing)[0])
    saved_rematches=studio.table_root('rematches')[3];projected_rematches=state['tables']['rematches']
    rematches={key:projected_rematches.get(key) for key in saved_rematches.keys()|projected_rematches.keys() if saved_rematches.get(key)!=projected_rematches.get(key)}
    return copy.deepcopy(dict(events=events,encounters=encounters,rematches=rematches,script_roots=sorted(roots),related_maps=sorted(related_maps),revision=state['revision']))


def preview_asset_change(value, expected, operations=None):
    """Validate a standalone asset edit against saved and pending project references."""
    candidate = copy.deepcopy(value)
    studio_assets.validate(candidate)
    old = next((b for b in studio_assets.library(studio.ROOT)['tilesets'] if b['id'] == candidate['id']), None)
    if (studio_assets.revision(old) if old else 'new') != expected:
        raise FileExistsError('素材集已改变，请重新载入或另存副本')
    if operations is not None and not isinstance(operations, list):
        raise ValueError('项目草稿 operations 需要列表')
    pending = copy.deepcopy(operations or [])
    if any(isinstance(o, dict) and o.get('table') == 'assets' and o.get('id') == candidate['id'] for o in pending):
        raise ValueError('此素材已在内容创作草稿中修改，请在同一草稿中合并操作')
    pending.append(dict(action='put' if old else 'create', table='assets', id=candidate['id'], value=candidate))
    result = plan(pending)
    return dict(valid=True, revision=result['revision'])
