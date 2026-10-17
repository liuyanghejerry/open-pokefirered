#!/usr/bin/env python3
"""Read game content and preview typed, reviewable Studio change sets."""
import argparse
import copy
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path
import firered_studio as studio
import studio_assets
import studio_authoring

TOOLS={
 'world.region.create':'target=atlas; args={id:new region id,name:display name,terrain:water|land|sand|mountain|snow}. Creates one 20x15 region with exactly 300 uniform cells and no locations, preserving every existing region. Follow with world.paint and world.location.create. Uses current project/canvas draft; never repeat existing atlas grids.',
 'regions.region.create':'target=layout; args={id:new region id,name:display name,maps:[{id:existing or previously staged map id,x:integer,y:integer},...]}. Creates a production-layout region and moves only listed maps into it; preserves other positions and all game connections/events. Coordinates range -10000..10000. Empty maps is allowed. This is separate from the player atlas; use world.region.create for that.',
 'world.paint':'target=atlas; args={region:existing region id,cells:[[x,y,terrain],...]}. Paint 1–300 distinct cells in the player region map: x=0..19,y=0..14,terrain=water|land|sand|mountain|snow. Uses current unsaved region context and shared project transaction; preserves all locations, bindings, unlisted cells and other regions. This edits the Town Map artwork, not playable map tiles.',
 'world.location.create':'target=atlas; args={region:existing region id,location:{id,name,x,y,width,height,kind:city|route|landmark,maps:[],fly?:{enabled,map,x,y,flag}}}. Adds exactly one new location, preserving all existing atlas data and unsaved region context. IDs must be globally unique; map bindings and optional fly settings use shared validation. Does not automatically unlock flight.',
 'world.location.delete':'target=atlas; args={region:existing region id,location:existing location id}. Removes only that location and its atlas bindings, never deletes game maps. Native fly locations cannot be deleted. Preserve other atlas data.',
 'world.location.patch':'target=atlas; args={region:existing region id,location:existing location id,changes:{name,x,y,width,height,kind,maps,fly}} (only changed fields). Edits an existing location in the current region_editor world-maps snapshot, including unsaved locations; otherwise uses the projected project atlas. Preserves every other location and all 300-cell grids exactly. Final shared validation applies; use this for location edits instead of rewriting the atlas.',
 'content.batch':'The final combined transaction supports up to 4096 operations (authoring-schema transaction_limits). Operations are appended to the existing context project draft, never replace it. Return only new delta operations; do not repeat existing create/clone/rename/delete operations. Existing drafts are retained automatically; append put to edit an already staged record. For maps, each put must provide complete width/height and blocks or source_document; the last geometry wins while the original create retains map identity. Duplicate creates still reject. rematches supports create/clone/put/delete with raw trainer ID (no TRAINER_ prefix) as id and value {map,stages}. Use 2–64 existing trainer IDs, stages[0] equal to id; the final stage repeats. Map accepts a native constant without MAP_ or an existing map name. Same-batch trainer creation is supported. Custom map renames migrate rematch map references; deleting a referenced map requires explicitly relocating or removing its chains in the same batch. Deleting a chain disables rematches but preserves trainers and save progress; re-adding resumes existing progress. Saved changes require a build; script draft previews load instance-local rematch overrides, null deletions, and stage trainer dependencies. Scripts and draft previews support trainerbattle_rematch TRAINER_ID,intro_text,defeat_text and trainerbattle_rematch_double with a fourth insufficient-party text. Rematches require readiness; a skipped unready battle continues the script, so never assume the next instruction proves victory. Rename migrates both commands. Initial preview trainer_progress maps raw trainer IDs to saved rematch counts (also marks defeated); rematch_ready lists existing chain bases present in trainer_progress. These are temporary scene seeds, not player-save edits. Read schema/templates first. Custom abilities accept rename with id=old and new_id=STUDIO_NEW. This migrates species ability slots and flattens persistent old-save aliases; party, legacy PC, boxes and daycare ability identities migrate at load without changing individuals. Reserved aliases cannot be reused. abilities delete requires replacement naming an existing native/custom ability (NONE allowed); migrates species slots and all prior aliases to that replacement. A same-batch custom replacement may be created later. Unknown dependencies block deletion. Native abilities and unknown external/engine references block rename. Damage rules also accept opponent_status with the same values/default as self_status; it checks the defender for damage_dealt and attacker for damage_taken (not a random opposing battler), ANDed with self_status and other conditions. Damage rules additionally accept optional self_status:any|healthy|afflicted|poison|burn|paralysis|sleep|freeze, default any. It tests the rule holder (attacker for damage_dealt, defender for damage_taken) at damage evaluation. poison includes toxic; healthy means no primary status, afflicted any primary status; confusion and other volatile states are excluded. This combines with HP/type/category/weather, does not remove native burn penalties or immunity, and is not accepted on healing/stat/weather-setting rules. Damage rules in custom abilities and held items optionally accept weather:any|clear|rain|sun|sandstorm|hail. Omitted means any; clear means no effective weather, including suppression by CLOUD_NINE/AIR_LOCK. Conditions combine with HP/type/category and use effective weather when damage is calculated (future attacks snapshot at scheduling). Healing/stat/weather-setting rules do not accept this extra field. Custom UI data: ui_scenes IDs STUDIO_UI_[A-Z0-9_]+ accept create/clone/put/delete/rename using studio_interfaces.default schema. Rename uses id=old,new_id=new and atomically migrates typed showinterface script operands; unknown or engine references block it. Scene IDs are not persisted in player saves. showinterface STUDIO_UI_ID blocks a running script until a button or allowed B cancel returns a u16 to VAR_RESULT; use normal goto_if_eq branches afterward. The script and scene can be created together. Native scene IDs remain put-only. Custom-scene forms and script/choreography draft previews include same-batch interfaces and their image bundles, with exact frame lookup and isolated graphics. Read authoring-schema.ui_interfaces for the default contract. Optional navigation is spatial (screen-direction focus, row/column overlap preferred, no edge wrapping) or list (legacy order with wrapping); omitted defaults to list, new schema defaults to spatial. Optional details:{x,y,width,height,color} displays the focused button description behind buttons, within 240x160; min height16. Buttons accept optional description string, max640 characters, max10 newline-separated lines of max80 supported glyphs. Each line is16px tall and must fit details.width; all lines must fit height. No auto-wrap or clipping: insert explicit newlines. Descriptions remain stored when details is omitted; null is invalid. Optional list_layout:{x,y,width,row_height,rows} creates a scrolling viewport with navigation:list, 1-64 buttons, 1-8 visible rows, row_height>=20 and width>=20, entirely within 240x160. Omit list_layout for free-position buttons (max16); null is invalid. Button x/y/width/height remain valid stored free-layout rectangles; the viewport overrides their display. Labels reserve 16px of list width for margins and indicators. Focus scrolls and wraps, disabled rows remain visible but cannot be selected. Image layers accept animation frames/ticks/delay/mode in both visual forms and proposals. Buttons optionally accept condition:{kind:flag,id:FLAG_...,value:boolean} or {kind:var,id:VAR_...,op:eq|ne|ge|le,value:u16}. Conditions are resolved from live script state on every opening; disabled buttons are dimmed and skipped, A cannot activate them. A noncancellable scene must retain an unconditional button. State renames migrate condition IDs. Editor condition simulations are preview-only. Custom interface text layers optionally accept binding:{var:VAR_...,suffix:string}; text is the prefix and the current u16 variable is inserted before suffix when the interface opens. Width validation reserves five widest digits, state renames migrate binding.var, and visual preview simulation never changes game state. Native title text does not accept binding. Assets lifecycle: table=assets accepts clone with id=new bundle ID, source=existing bundle ID and optional name; copies preserve internal art but clear sprite npc_graphics/resource registrations. delete with id removes the whole library bundle only if final transaction references allow it; clear or redirect dependent content explicitly in the same batch. Mounted map snapshots remain independent. Trainer-only drafts also reach unchanged native NPC interactions: preview overlays every edited trainer, not just IDs in the selected script, and gathers roster species, learnsets, held items and their resources. Scene preview records A/B, directions, Start and Select inputs. Start opens the native menu for party field moves and bag items; these are isolated preview instances, not player saves. Script and choreography preview traverse static native warps/connections to discover reachable maps with draft map/events/settings/encounter or bound-script changes, keeping unchanged intermediate maps native. Dynamic destinations still need explicit resolved targets. They project final encounter tables for linked maps (including explicit no-encounter maps) and include referenced species/resources. Grass steps use unsaved land tables; water/fishing/rock-smash tables are instance-local. encounters create/put edits the full map encounter table: rate/mons for land (12 slots, or rate=0 and mons=[] to disable), optional water (5 slots), fishing (10 slots across old/good/super rods: 2/3/5), rock_smash (5 slots). Each optional group is null or {rate:0..100,mons:[{species,min_level:1..100,max_level:1..100}]}. Preserve other groups when updating a map. Same-batch species supported; rename migrates every encounter kind. Title ui_scenes image layers accept optional animation:null|{frames:[indices],ticks:1..600,delay:0..3600,mode:loop|once|ping_pong}. Use 1..64 explicit sprite-frame indices; 60 game frames per second. Before delay show the base frame, once holds the last frame, ping_pong does not repeat endpoints. Same-batch pixel sprites are supported and shrinking a referenced sequence is rejected. pokemon records accept habitat:null|0..8. Categories in order: grassland, forest, waters-edge, sea, cave, mountain, rough-terrain, urban, rare. Null/omitted uses the native species category, or the native graphics_source category for a new species. This controls Pokedex habitat pages, not wild encounter locations. Persisted, draft and built catalogs use the same category rule. moves create/put accepts optional display_name:null|string, 1..12 game-font characters, no surrounding whitespace, at most 72 pixels. Printed move labels change; IDs, learnsets, PP and animation references remain. pokemon create/put accepts optional display_name:null|string, 1..10 supported game-font characters, no surrounding whitespace, at most 60 pixels. This changes visible species labels, not identity/save keys; player nicknames retain priority. Read and preserve the complete pokemon record. map_settings put also supports display_name:null|string: player-facing entry-banner label, 1..40 supported printable Latin characters with no leading/trailing whitespace and at most 104 native-font pixels; null restores the default. It does not rename map IDs or save locations. Move particle sequences: moves create/put may include animation_steps (1..64), overriding animation_source. Read move_options.animation_sequence. Steps: {kind:particle,preset:hit|ember|sparkle,side:attacker|target}, {kind:delay,frames:1..600}, {kind:wait}. Total explicit delay <=3600 frames; final particle wait/end inserted automatically. Remove animation_steps to use animation_source again. Custom particle step: {kind:custom_particle,asset:ASSET_ID,sprite:SPRITE_ID,side:attacker|target,x:-128..128,y:-128..128,duration:1..600,frame_ticks:1..60}. References a generic pixel-editor sprite (palette index 0 transparent); frames loop every frame_ticks until duration, offsets are screen pixels from the battler center. Assets and moves can be created in the same batch; removing a referenced sprite rejects. Read move_options.animation_sequence.sprites or create a validated assets bundle. Custom particle form, compiled game and draft canvas preview support this step. Preview uses referenced pending asset bundles without saving; missing images reject instead of falling back to stale compiled art. Palette step: {kind:palette,scope:attacker|target|attacker_partner|target_partner|field|background,color:#RRGGBB,start:0..16,end:0..16,delay:0..30}. Intensity 0 is original color and 16 is the target color; delay controls blend interval. Each palette step waits for current visual work and its own transition; add delay steps to hold. A subsequent palette step replaces the current palette effect. Partners only appear in doubles. The draft preview has single/double scene selection and four-position actor/target selectors, including allies and self; these preview choices do not change the move data. Sequence cleanup restores original colors. Palette transitions share the 3600-frame estimated delay budget. Background step: {kind:background,id:ID_FROM_animation_sequence.backgrounds,fade:boolean}. ID 0 restores the scene. Fades wait for completion; final sequence cleanup restores the scene automatically. Native background images only; arbitrary tasks and camera editing are not yet supported. Single-battle sequence rendering is verified. Doubles play successful damage, self boosts/healing, stat reductions, status infliction, Helping Hand, weather, Protect/Detect/Endure, Reflect/Light Screen/Safeguard/Mist, Mud/Water Sport, Follow Me and Transform through the shared interpreter. Authored particle/background/boost/status/stat-reduction/screen/weather/transform sequences have isolated double-battle runtime coverage. A real browser Route12 trainer double battle has verified all four acting positions, particles, stable HP/PP during playback and return to next-turn input. Browser coverage does not yet include every authored sequence or special effect. Native script palette fades now map doubles actor/target/partners and render terrain, effect backgrounds and battlers independently; String Shot field fading has real-browser coverage. Per-tag sprite palette effects, remaining status effects and complete monbg behavior are incomplete; do not claim full double-battle support. Custom EFFECT_TRANSFORM moves work in doubles; presentation keeps the old actor until the result page. Custom Protect/Endure effects share protection-family consecutive-use rules with native moves in singles and doubles. Preset callback operands are fixed. Battle action menu: ui_scenes put id battle_actions; read full record. enabled:boolean, action_origin:{x:0..120,y:0..112}, labels:{fight,bag,party,run,ball,bait,rock}, colors preserves ui_battle_actions.colors original keys with #RRGGBB values. Window remains 120x48 and 2x2; right-column labels bag/run/bait must fit 42 game-font pixels, others 49. Single/double/Safari share rendering; labels do not change action identity. No reordering or hidden actions. Shop presentation: ui_scenes put id shop; read complete current record. Fields enabled:boolean, shop_positions (money,tabs,list,tm_list,quantity,bag_count,message,description,tm_description,tm_name,icon,confirm), rows:{normal:2..6,tm:2..5}, colors:{panel,border,ink,accent} using #RRGGBB. Each position has integer x,y; consult ui_shop.sizes and keep each panel within 240x160. List heights are rows*16; lists need 8px top/bottom arrow margins, quantity needs 10px. All list contents and arrows follow panel origins. Buying, selling and quantity semantics remain native. PC storage presentation: ui_scenes put id pc_storage; read the complete current record first. enabled and scroll_background are booleans. box_grid has integer x,y,dx,dy; use ui_pc_storage bounds and both combined size constraints. Six columns and five rows remain fixed; the hand cursor follows the icons. portrait has integer x,y for a 64x64 image. colors retains every source key listed by ui_pc_storage.colors and maps to #RRGGBB. These fields affect box presentation only, not storage capacity, slot identity or deposit/withdraw behavior. Disabled restores native rendering. Summary presentation: ui_scenes put id summary; read the complete current record. enabled:boolean, portrait:{x:0..56,y:16..35}, page_titles:{info,skills,moves} with game-font text <=106px, colors maps all ui_summary.colors source keys to #RRGGBB. Portrait is 64x64 and stays in the left pane; colors affect background/frame only, not creature sprites or values. Disabled restores native rendering. ui_summary metadata describes bounds and pages; do not remove fields or invent layout components. Custom species deletion: {action:delete,table:pokemon,id:CUSTOM_SPECIES,save_policy:{replacement:EXISTING_SPECIES}}. Require explicit user choice of replacement; never infer it from rename or ordinary editing. Saved party/boxes/daycare/eggs retain individuals and moves, nickname, IV/EV and level; species-derived stats/types/ability/gender are recalculated, saved nature and within-level EXP fraction retained. Dex and Hall of Fame migrate. Remove gameplay and image-binding references explicitly in the same batch; native species, NONE, retired replacement and replacement chains reject. Numeric IDs and old names remain reserved. Read references and projected records before editing. Custom move deletion: {action:delete,table:moves,id:CUSTOM_MOVE,save_policy:forget}. Requires explicit user choice to forget saved move slots and learned history; PP bonuses travel with surviving slots. Remove learning, party, teaching, animation-source and script dependencies in the same batch. Numeric slots and old IDs remain reserved. Do not infer forgetting consent from rename requests. Custom item deletion: {action:delete,table:items,id:CUSTOM_ITEM,save_policy:{save_policy:discard,capture_ball:POKE_BALL}}. Requires an explicit user choice to discard saved inventory and held copies; capture_ball is a native ball appearance for already caught monsters. Read references and remove dependencies in the same batch before deletion. Numeric slots and old names remain reserved. Do not infer discard authorization from a request to rename or replace an item. Custom item rename: {action:rename,table:items,id:OLD,new_id:NEW}; only registered custom_items. Keeps item index and migrates trainer inventory, starts, shops, hidden items, item evolutions, item_icon bindings and supported ITEM_ script operands. Saved bag/PC quantities, held items and capture balls follow aliases. Native, legacy unregistered and unsupported references reject; old normalized names remain reserved. Custom move rename: {action:rename,table:moves,id:OLD,new_id:NEW}; only explicitly registered custom_moves are eligible. Keeps numeric IDs, migrates learnsets, parties, teaching items, supported script operands, animation bindings and saved move names while retaining PP. Old names are reserved; native, unregistered legacy and unsupported references are rejected. Read projected records before further edits. Field pause menu: ui_scenes put id start_menu; read the full current record first. Fields enabled,x,y,width,rows,row_height,colors,entries. authoring-schema.ui_start_menu lists actions and colors. Keep exactly one entry for each native action; reorder entries, edit label/description, or visible=false to hide. At least one entry remains visible. {PLAYER} displays the player name. Two description lines, labels must fit game font/width; panel must stay above y120. Native action routing and B/START close behavior remain. Custom abilities use abilities create/put/clone/delete with STUDIO_ uppercase IDs and {name:ASCII up to 18,description:ASCII up to 34,rules:[{kind:damage_dealt|damage_taken,move_type:null|TYPE_ID,category:any|physical|special,hp_at_most:1..100,percent:1..400}]}. 1-8 ordered rules; damage modifiers multiply. HP is the ability holder current HP before the hit. Final combined ability modifier is capped to 1..1600 percent; fixed damage/status moves keep native behavior. Bind pokemon.species.abilities to custom IDs in the same batch; native abilities cannot be overridden. Healing rules use {kind:entry_heal|turn_end_heal,hp_at_most:1..100,percent:1..100} without move_type/category. Restore percent of maximum HP (minimum one), never revive; rules see HP updated by prior rules. Turn-end healing runs before held items and poison. At most one {kind:entry_weather,weather:rain|sun|sandstorm|hail,turns:0..8} rule; zero persists until replaced. Entry weather runs before entry healing, and does not shorten identical permanent weather. Timed identical weather refreshes. Native weather suppression and damage apply. Self stage rules: {kind:entry_stat|turn_end_stat,stat:attack|defense|speed|sp_atk|sp_def|accuracy|evasion,stages:nonzero integer -6..6,hp_at_most:1..100}. Execute after healing in the same event; standard -6..6 stage caps, no fainted activation, no opponent targeting. No custom field/contact hooks yet. target=project; args={operations:[{action:"create"|"clone"|"put"|"delete",table:"abilities"|"ui_scenes"|"movements"|"map_settings"|"audio"|"texts"|"scripts"|"trainers"|"encounters"|"events"|"assets"|"pokemon"|"moves"|"items"|"states"|"heal_locations"|"starts"|"maps"|"regions"|"world_maps",id:SYMBOL,value:complete_record,template:existing_symbol}]}. All references resolve against the complete batch. map_settings put replaces map overrides using a map ID and any of {music:null|MUS_NAME|AUDIO_ID,map_type:null|supported_id,battle_scene:null|supported_id,weather:null|supported_WEATHER_id,battle_weather:null|none|field|rain|sun|sandstorm|hail,allow_running:null|bool,allow_cycling:null|bool}; read the existing record first to preserve other settings. Omitted or null fields inherit native/template defaults (weather defaults to none while native headers lack weather metadata); enum choices are in authoring-schema.map_setting_options; null restores template/native defaults, MUS_NONE silences, AUDIO_ID must be bgm. Works for same-batch new maps, native maps and generated caves. Existing bindings protect audio deletion/kind changes. audio supports create/put/clone and reference-checked delete with AUDIO_ uppercase IDs and {name,kind:"cry"|"sfx"|"bgm",rate:8000..48000,samples:[signed_16_bit_PCM]}; mono, 1 sample to 10 seconds. Bind pokemon.cry_source to a same-batch audio ID. Use script playse AUDIO_ID for sfx; waitse waits for completion. Audio kind changes are rejected while incompatible species/scripts reference the asset. For bgm use kind:"bgm", channels:1|2, loop_start and loop_end in sample frames (0 <= start < end <= frames), volume:0..127, and interleaved PCM up to 120 seconds. playbgm AUDIO_ID plays its intro then repeats the specified loop. cry/sfx remain mono and limited to 10 seconds. world_maps:atlas supports put of the complete version=1 player atlas document read by read --table world_maps --id atlas; 20x15 cells, palette indices 0..4, unique locations and map bindings. Bind same-batch new maps; preserve native flight location IDs. Optional source_revision protects stale atlas drafts. Locations may add fly:{enabled:bool,map:MAP_ID,x,y,flag:null|FLAG_ID}; omitted fly preserves native rules, disabled suppresses flight, enabled requires a walkable unoccupied landing cell, and flag gates availability. Empty flag (null) means always unlocked. Same-batch landing maps are supported. regions:layout supports put with {regions:[{id,name,positions:{MAP_ID:{x,y}}}]}; read the current layout first, preserve exactly one membership per final map, including same-batch new maps. Coordinates are integers -10000..10000. read returns source_revision; include it on the regions put operation to reject changes since the region editor was loaded. This changes editor arrangement, not player atlas art or boundary connections; use events.connections for travel links. maps delete uses {action:delete,table:maps,id:CUSTOM_MAP,fallback:{map:EXISTING_MAP,x,y}}. Deletion runs after other operations; explicitly remove or retarget external links, scripts, starts/healing, item conditions and atlas flight bindings in the same batch first. It removes owned geometry/events/settings/land encounters and region/atlas membership, preserves permanent aliases plus fixed safe save landing points, and discards retired-map boulder records on load. Native maps, blocked/occupied/trigger landing cells, self fallback and Johto_ membership changes are rejected. Future edits cannot block the migration landing cell. maps rename uses {action:rename,table:maps,id:OLD,new_id:NEW} for custom maps only. It migrates typed map references, registry/geometry/events, encounters/settings, region positions, atlas/flight, starts/healing and supported warp script operands; preserves prose and flattens permanent old-save aliases. Preserve Johto_ membership prefix. Native maps, unknown resource/engine references and alias reuse are rejected. Operations execute in order; put edits to the new ID after the rename. Use explicit custom map names as warp/warpsilent/setescapewarp/setdynamicwarp map operands. maps supports create with {template_map:existing_native_map,width:1..255,height:1..255,fill:encoded_block,blocks?:row_major_encoded_blocks,extra?,border_fill?,custom_tilesets?} (maximum 16384 cells). Optional source_document stores a generic cave {version:1,id:map_id,kind:cave,width,height,terrain:[rows of . # ~ L or floor variants],upper:[2x rows of 0/1],props:[rows of - or prop chars],corner_mode:native}; dimensions must match, compilation derives blocks and graphics, NPCs/warps require walkable ground. Cave puts must preserve the complete source document; do not edit derived blocks. Use read --table maps first. Source and generated layout save atomically. Optional blocks supplies the complete painted map at creation; omitted blocks uses fill. custom_tilesets accepts embedded bundles or {asset:bundle_id} references resolved against final same-batch assets; stored mounts are snapshots. Custom metatiles occupy IDs starting at 1024 minus the total mounted metatile count, in mount and metatile order, or put on existing non-source-document maps with {width,height,blocks,extra?,border_fill?,custom_tilesets?}; New maps start with empty objects/warps/coord_events/bg_events/connections; use events put to populate them, including same-batch scripts and warp links. New identities resolve independent of operation order. Geometry and events resolve together, so NPCs may occupy a newly expanded area. Ordinary map drafts may be saved atomically with one project content draft. The legacy Johto_Azalea_SlowpokeWell_B1F source id remains slowpoke-well and is saved atomically with its compiled layout and events; preserve its fixed story anchors and dimensions. starts only supports put on firered or johto with {enabled:bool,map,x,y,facing:up|down|left|right,heal_location:null|SUFFIX_ID,party:null|[{species,level,moves:null|[MOVE_ID],held_item:null|ITEM_ID}],bag:null|[{item,quantity}],money:null|0..999999}. Optional null fields preserve defaults; empty party/bag clears them. Party allows 6 members, levels 1..100; null moves uses the level learnset; bag quantities 1..999. It configures fresh entries, not save/review restoration. Enabled points reject blocked tiles, NPCs and warps. heal_locations stores suffix IDs without HEAL_LOCATION_ and values {map,x,y,center,respawn:[x,y],healer:null|NPC_ID,recovery_script:null|SCRIPT_ID|empty_string}. special HealPlayerParty restores the party; follow it with setrespawn HEAL_LOCATION_ID to bind the point. Empty recovery script returns control without a scene; null preserves the native scene. Point selection persists in saves. states documents FLAG_/VAR_ identities with {kind:flag|variable,label,description}; registration does not modify a player save. Supports create/put/clone and reference-checked delete. texts/scripts rename uses {action:rename,table:texts|scripts,id:OLD,new_id:NEW}; rewrites typed script operands, event bindings, entry labels and recovery scripts, preserves prose/local-label scope and rejects native references. states rename uses {action:rename,table:states,id:OLD,new_id:NEW}; migrates script operands and event flags/vars, retains old-save aliases, rejects native engine references and temporary/special states. references --id SYMBOL [--input batch.json] locates saved or draft references. ui_scenes:party_menu supports put {enabled,layouts:{single:[six {x,y}],double:[six {x,y}]},colors:{source_hex:replacement_hex}}. Read the whole existing record; ui_party_menu lists card footprints and colors. Cards move with icons, HP, status and labels; retain party identity/order. Card bounds must stay above y=128 with x/y>=8; overlapping card rectangles are rejected. Native menu actions and sprite palettes stay unchanged. ui_scenes:bag_menu supports put of the complete existing record; read it first. ui_bag_menu describes required component positions, pocket/action label keys and color keys. The 240x160 layout shares field and battle bag rendering. List stays above y=112, rows 1..6, row_height 16..24; all component bounds and native-font label widths are validated. Action labels rename native behavior, not action identities. Disabled keeps native rendering. ui_scenes:title supports put {enabled,background:#RRGGBB,layers:[text|rect|image]}; text uses {kind:text,x,y,text,color,scale:1..3,blink:0..240}, rect uses {kind:rect,x,y,width,height,color}. image uses {kind:image,x,y,asset:bundle_id,sprite:sprite_id,frame:zero_based_index,scale:1..3}; ui_images lists saved sprites, and same-batch assets are supported. Palette index zero is transparent. Referenced sprites cannot be removed or resized out of bounds, including through the pixel editor. Canvas is 240x160; ui_font lists supported glyphs. ui_scenes:battle_hud supports put {enabled:bool,positions:{role:{x,y}},colors:{source_hex:replacement_hex}}; read the existing complete record first. ui_hud schema lists all single/double/safari role footprints and native color keys. Keep every role and color key; resting HUD must stay in the 240x112 field area. Positions move complete panels including labels, HP/EXP/status; colors only remap HUD pixels before native fades and level flashes. ui_scenes:dialogue and ui_scenes:signpost support put {enabled:bool,y:0..112,palette:[16 #RRGGBB colors],frame:null|{asset,sprite,frame}}. These are separate field message styles, with fixed 240x48 panel and 208x32 text buffer, shifted vertically; choice popup is repositioned to avoid overlap. frame uses a 24x24 sprite as nine 8x8 repeating patches, with its own palette and transparent index zero; null recolors the native frame. Text control color indices and pagination stay native; palette indices 1 background, 2 neutral ink, 3 shadow, 4 female ink, 8 male ink. Same-batch assets and reference protection apply. Disabled restores native title; title input and opening remain native. movements supports create/put/clone and reference-checked delete of shared sequences (array of action names, ending with one step_end, max 1024 actions). movement_options lists validated actions with path offsets and timing; map-local name collisions are rejected. Script applymovement takes [target,sequence], followed by waitmovement [0] to wait; target can be LOCALID_PLAYER or VAR_LAST_TALKED. For parallel choreography, use lockall, optionally special SpawnCameraObject, one applymovement per distinct target, waitmovement 0, special RemoveCameraObject if a camera was created, then releaseall. LOCALID_CAMERA drives the camera; always restore it at scene end. If an outer scene owns the lock, omit the inner lockall/releaseall pair. These are ordinary script statements, not a separate scene format. For multi-stage scenes, spawn the camera once before the first stage and remove it only after the final stage, keeping lock ownership across stages. Each stage may start playse [SE_* or custom AUDIO_*], start distinct actor movements concurrently, waitmovement [0], optionally waitse [], then delay [decimal frames 0..65535]. Do not respawn the camera between stages: subsequent movements continue from its previous position. Sound-only or delay-only stages omit waitmovement; never emit waitse without a preceding sound. Creates new text/scripts/trainers/land encounters, edits NPC lists and script instruction structure. events only supports put on an existing map, preserving other events; coord_events supports trigger x/y, var (empty or VAR_ name), decimal-string var_value, and script; bg_events supports sign scripts or hidden_item with item, unique FLAG_ collection state, quantity 1..999 and boolean underfoot. events.connections is a list of {direction:up|down|left|right,offset:-255..255,map_name:target}; edges must overlap, and multiple targets on one direction must occupy disjoint source-edge intervals (clipped to source bounds). Add the opposite direction with negated offset on the target for two-way travel. events.warps is a list of {x,y,elevation,dest_map_name,dest_warp_id}; target indices resolve against final same-batch events. events.marts maps stock labels to ordered item names (without ITEM_); events.mart is fallback stock. The pokemart script command takes a stock label from the current map, including labels reached through script calls. Scripts/text/items may be created in the same batch. Event elevation 0 accepts any player-tile elevation; other values require a match. bg_events player_facing_dir accepts BG_EVENT_PLAYER_FACING_ANY/NORTH/SOUTH/WEST/EAST and constrains the player facing at interaction; assets supports create/put of full bundles, including sprite npc_graphics registrations usable by NPCs and resource bindings (battle_front/battle_back/species_icon/item_icon/trainer_pic) usable by game records in this same batch. pokemon is a unified species/dex/growth/learnset/evolution/machine record, supporting create/put/clone while preserving existing species order. Custom pokemon also supports rename with new_id: it preserves the numeric species position, migrates trainer parties, land encounters, initial parties, evolution targets, teaching item species lists and species image bindings, and records flattened old-save aliases. Native species and reserved old IDs are rejected. Species parameters in givemon/showmonpic/playmoncry, bufferspeciesname, setwildbattle and SPECIES_ value constants in setvar/setorcopyvar/addvar/subvar and comparison goto_if/call_if migrate; dynamic variables and numeric IDs remain stable. Old migrated species operands are rejected in later scripts. Read references first; other unsupported script or external resource references reject the transaction instead of guessing. pokemon and trainers authoring-record support projected draft reads. moves supports create/put/clone of complete MoveData plus animation_source; native effects and animation sources come from move_options. Existing move indices are preserved. items supports create/put/clone with studio_effect and icon_source; optional studio_held is an ordered list (0..8) of damage_dealt/damage_taken rules or turn_end_heal/after_hit_heal rules using the same fields/ranges as abilities. Nonempty held rules require an item ID starting STUDIO_ to avoid native hardcoded effects. Optional studio_held_consume:boolean defaults false; true requires a turn_end_heal or after_hit_heal rule and consumes once after actual healing, not at full HP, unmet thresholds or fainting. Consumed items use native Recycle bookkeeping. Otherwise rules persist while currently held; healing runs after abilities before poison, no revival. after_hit_heal fires after ordinary direct damage and Counter/Mirror Coat, doubles Bide release, and singles delayed Future Sight/Doom Desire landing. It never revives a fainted holder. Ordinary misses/substitute hits do not trigger. Doubles EFFECT_MULTI_HIT, EFFECT_DOUBLE_HIT, EFFECT_TWINEEDLE and EFFECT_TRIPLE_KICK execute each strike through damage, substitute, survival and held healing; one PP cost. Standard 2-5-hit moves roll 2/3 at 3/8 each and 4/5 at 1/8 each after initial accuracy; subsequent strikes do not reroll accuracy. Triple Kick checks each strike and uses base power times 1/2/3. Stop on fainting or an endured lethal hit. These are effect-based, including custom move templates. Singles now resolve these effects strike-by-strike too, including custom moves, substitute absorption without spillover, held healing/consumption, per-strike poison and stopping before a fainted target replacement. Singles target HP now stays at each strike start during animation, lands at that strike damage, then shows held recovery separately. Runtime observation hp_display contains shown HP, scroll, pending strike, current step/attack and animation flags; these are read-only presentation diagnostics, not save edits. Multi-hit contact ROUGH_SKIN now holds attacker HP through the attack animation and changes it at the reaction message; SHELL_BELL recovery follows its own message before the next strike. Multi-hit enemy replacement now retains the outgoing identity for attack/faint healthbox, sprite and cry until the send-out message; hp_display.enemy_species reports this read-only presentation identity, which can differ from the already planned battle enemy. Complete faint animations, other replacement paths/recoil families and original-game message timing are not fully accepted; do not claim complete original-game fidelity. Doubles EFFECT_FUTURE_SIGHT now schedules per-target-slot damage for the third end-of-turn tick, preserving damage calculated at use; duplicate pending attacks on a slot reject. The current occupant and current held/status conditions apply on landing. Pending shots are included in runtime observations as future_attacks. Substitute damage does not trigger holder healing; misses and fainted targets do not heal. Native edge cases and landing animation visuals still need complete acceptance. Use studio_effect {kind:none} for a passive-only item. Damage rules compose after ability modifiers, fixed damage excluded. Damage rules on abilities and held items accept optional opponent_hp_at_least (integer 0..100, default 0) and opponent_hp_at_most (integer 1..100, default 100), lower <= upper. Inclusive exact percentage bounds inspect the defender for damage_dealt, attacker for damage_taken, before this damage calculation; combined with all other conditions by AND. Non-damage rules reject these opponent HP fields. Healing rules (abilities: entry_heal/turn_end_heal; held items: turn_end_heal/after_hit_heal) accept optional self_status:any|healthy|afflicted|poison|burn|paralysis|sleep|freeze. This checks the holder at activation, AND with HP threshold; default any. Confusion is not a major status. It does not cure or suppress status damage. Consumable held items consume only after actual healing. item_options lists supported consumable behaviors, routes are derived from behavior. Other indexed content lists do not yet support deletion; custom species, items and moves use the explicit deletion policies above. Script and choreography draft preview resolve playse AUDIO_ID from the final project audio record, including same-batch edits/clones. Only sfx is valid for playse; waitse follows actual sample duration. Preview starts muted, explicit sound enables only new frames; seeking stays silent. Script draft preview also resolves playbgm/savebgm/fadenewbgm AUDIO_ID from final project audio records of kind bgm, preserving channels, loop points and volume. Script/choreography preview projects current map music from final map_settings plus its referenced bgm records; script warp/warpsilent destinations are also included. Null music restores the native/template default, MUS_NONE silences it. Script preview uses the final layouts, complete mounted/cave tilesets, map settings and display names from the project transaction, including new map identities and warp/warpsilent travel between them. Choreography preview shares the same final map/resource/event projection; its synthetic entry is isolated from existing script labels. map_settings accepts requires_flash:null|boolean: true enables darkness and FLASH use, false disables it; null restores the native/template default without inheriting template overrides. Applies to saved maps and draft previews. FLASH retains badge/move requirements and is reset on outdoor arrival. map_settings also accepts allow_escaping:null|boolean and escape_target:null|{map,x,y}. False blocks DIG and Escape Rope (including custom escape items); null/true retains recorded entrance behavior unless a fixed escape_target is set. Null target uses the recorded entrance. Fixed targets must be valid, walkable, and free of NPC/warp/coordinate triggers in the final transaction; same-batch new destinations work, renames rewrite references, deletion/resize protect them. Draft previews include destination dependencies. Native map-specific story rules remain outside these settings. Script preview projects edited NPC/warp/coordinate/sign events for its initial and linked destination maps, and links same-batch event script roots with isolated local labels. NPC sprite images in script/choreography preview use final project asset bindings, including removed/reassigned targets; native sheets are used after a binding is cleared. Event placement and affected event-script roots are injected in both script and choreography preview, so NPC interaction remains available after the choreography finishes. Script draft preview supports setwildbattle SPECIES_ID, level[, ITEM_ID] followed by dowildbattle, and specialvar VAR_NAME, GetBattleOutcome with B_OUTCOME_* conditional comparisons. A living initial party is required. Battle return branches wait through the encounter transition; defeat whites out and does not execute ordinary post-battle rewards. Scripted wild held items are preserved when caught. trainers delete supports registered custom trainers with explicit save_policy:forget authorization: forget only that trainer victory/rematch history, preserve the numeric slot, reserve old IDs. Clear all NPC/script/external references in the same transaction first; numeric trainer operands and derived FLAG_DEFEATED conditions block deletion. Never infer forget authorization from rename or replacement. trainers rename supports explicitly registered custom trainers only; trainer_lifecycle schema lists IDs and the operation shape. Preserve roster indices, migrate supported trainer script operands, NPC trainer_id, rematches base keys and every matching stage, and flatten old-save aliases for defeated_trainers/rematch_wins (converging stages keep maximum, never sum). Native/unregistered trainers, old-ID reuse and unknown references reject the transaction. Read references first. Trainer party members accept optional held_item:null|ITEM_ID (canonical item ID without ITEM_ prefix). Missing/null means no held item. Same-batch new items are supported; this is separate from trainer.items, the medicine used by the trainer. Held items reach both built and draft battles. Read authoring-schema and existing templates; never guess IDs.',
 'record.patch':'target=table:id; args={path:[field,index,...],value:...}. Existing typed fields only.',
 'map.reconnect':'target=map name; args={brush:path|pond}. Recompute the selected terrain at connected map edges on the target and its directly linked neighbors as one project draft. Reads pending map geometry/events, preserves protected event cells and unrelated terrain. Explicitly use after painting both sides; does not create connections or change their offsets.',
 'map.maze':'target=map name; args={rect:[left,top,right,bottom],seed:uint32,brush:forest} OR {rect,seed,prefab:existing 3x3 prefab name,floor:valid metatile ID}. Inclusive rect, even width/height >=10; forest needs even left/top and one extra bottom row for roots. All affected event cells reject; outside footprint is protected. Reads pending project maps/events/assets, uses the same seeded generator and collision as the UI. Inspect map terrain/prefabs first; do not invent IDs.',
 'map.paint':'target=map name; args={brush:grass|path|pond|forest,points:[[x,y],...]} or {brush,rect:[left,top,right,bottom]}. After content.batch, map/cave operations edit the projected transaction, including new maps, pending events and same-batch assets. Existing unsaved project context is supported. Geometry merges into its original create/put operation; do not mix a separate map draft for the same target.',
 'map.attributes':'target=map name; args={points:[[x,y],...] OR rect:[left,top,right,bottom],collision?:0..3,elevation?:0..15}. Set one or both numeric block fields without changing metatile IDs or other fields. Uses hand-editor bit rules. At least one field and nonempty coordinates required; booleans/fractions reject. Any requested collision change on an NPC/warp/trigger/sign cell rejects the entire operation. Height does not automatically update event elevation, tile behavior, surfing or bridges. Ordinary block maps only; cave source maps require cave tools. Pending project maps/events supported.',
 'map.resize':'target=map name; args={width,height,fill:raw_u16_block}. Events cannot be cropped.',
 'map.smartpath':'target=map name; args={prefab:existing complete 3x3 preset,points:[[x,y],...] OR rect:[left,top,right,bottom],copy_attributes?:boolean}. Uses the same Smart Path as UI: each point paints a 2x2 core, clips at map borders, and reconnects adjacent tiles only in this preset family. Event-cell collision changes are rejected, as in UI; visual tiles may change while collision is preserved. copy_attributes defaults false (preserve collision/elevation), true copies preset attributes. No concave-corner tiles in this 3x3 format. Read project-read maps first; supports pending mounts/new maps.',
 'map.building':'target=map name; args={prefab:existing building prefab name,rect:[left,top,right,bottom]}. Stretch a complete >=4x5 building with exactly one real bottom-row doorway, preserving roof/eaves/facade and collision. Rect inclusive and no smaller than source; events or out-of-bounds reject. Use project-read maps to inspect pending mounted prefabs and door_tiles. Same-batch map/assets/mount supported. Does not create an interior or warp.',
 'map.stamp':'target=map name; args={prefab:existing prefab name or mounted asset-id:prefab-id,x,y}.',
 'map.mount':'target=map name; args={asset:tileset id}. Mount a saved tileset or one created earlier in this proposal.',
 'cave.paint':'target=Johto_Azalea_SlowpokeWell_B1F; args={material:"#"|"~"|"."|","|":"|";"|"s"|"p"|"upper"|"erase-upper"|"prop:r"...,points or rect}. Upper coordinates are 8px; other coordinates 16px.',
 'cave.resize':'target=generic cave map; args={width:1..255,height:1..255}. Resize all source grids together, preserving the top-left cells and rejecting cropped events; fixed story caves cannot resize.',
 'cave.terraces':'target=cave map; args={repair:true|false}. Generate or repair supported upper terraces.',
 'assets.frame.copy':'target=tileset id; args={item:existing sprite id,source_frame:zero-based existing frame,target_frame:zero-based existing frame,flip_x?:boolean,flip_y?:boolean}. Copy the source frame snapshot onto the target within the same sprite, optionally mirrored. Replaces the complete target frame, preserving other frames, palette, dimensions, FPS and bindings; no new frames are added. Source and target may be equal for an in-place mirror. Require user scope covering the entire target frame; extra visual context does not authorize replacement. Uses the same unsaved/project transaction and conflict checks as assets.paint; subsequent paint may refine the copied frame.',
 'ui.card.positions':'target=trainer_card; args={positions:{control_id:{x:integer,y:integer},...}}. Set only named trainer-card control coordinates. Read ui_card_layout.positions for IDs and bounds. Preserves all tilemaps, enabled state and other coordinates from the current project draft; no automatic enabling.',
 'assets.palette':'target=tileset id; args={colors:[[index,hex_color],...]}. Edit 1–16 unique palette slots 0..15 (#RRGGBB). Preserves all indexed pixels and bindings; index 0 remains transparent.',
 'assets.bind':'target=tileset id; args={item:sprite id,resource:{kind:resource kind,target:symbolic id}|null}. Bind or unbind an existing sprite using the shared resource contract; preserves art, palette and other items. Conflicting NPC bindings are rejected, never silently removed.',
 'assets.paint':'target=tileset id; args={kind:tiles|sprites,item:existing item id,frame:zero-based frame (0 for tiles),pixels:[[x,y,palette_index],...]}. Sparse indexed-pixel edits in local pixel coordinates, palette index 0..15 (0 transparent). Keeps every other pixel/frame/item/palette/binding unchanged. Read current editing metadata and context value first; never guess item IDs or frame. Up to 16384 distinct positions per operation. Does not draw metatile/prefab composites; edit their source tiles explicitly. With a project context or preceding content.batch, edit the projected asset and append its put to that transaction, including newly created or cloned assets. Conflicting standalone asset drafts must be merged first.',
 'assets.compose':'target=tileset id; args={kind:metatiles|prefabs,item:existing id,cells?:[[zero_based_slot,value],...],properties?:{layer,collision,elevation,behavior}}. Metatile slots 0..3 lower and 4..7 upper, row-major in each 2x2 layer; values are null or {tile:existing tile id,flip_x?:bool,flip_y?:bool}. Prefab slots are row-major; values are existing metatile IDs or null. Properties are metatile-only. At least one edit required; duplicate slots rejected. Preserves all unlisted cells, artwork, dimensions and other items. Uses current standalone/project draft and shared asset validation.',
 'assets.replace':'target=tileset id; args={value:complete version=1 indexed tileset}. May create a new tileset; use studio_assets.validate schema.',
 'image.generate':'target=descriptive draft name; args={prompt,kind:"ow"|"tile"|"reference",columns:1..16,rows:1..16,frame_width:8..128,frame_height:8..128}. Generates a draft only; user refines and accepts pixels.'}
SCHEMA={'type':'object','properties':{'summary':{'type':'string'},'operations':{'type':'array','items':{'type':'object','properties':{'tool':{'type':'string','enum':list(TOOLS)},'target':{'type':'string'},'args_json':{'type':'string'}},'required':['tool','target','args_json'],'additionalProperties':False}},'notes':{'type':'array','items':{'type':'string'}}},'required':['summary','operations','notes'],'additionalProperties':False}


def read_target(table,id):
    if table=='project' and id=='content':return studio_authoring.read()
    if table=='map_settings':
        state=studio_authoring.snapshot()
        if id not in state['registry']:raise ValueError('未知地图')
        return dict(table=table,id=id,value=state['tables']['map_settings'].get(id,dict(music=None)),revision=state['revision'])
    if table=='world_maps':
        if id!='atlas':raise ValueError('玩家地区大地图标识应为 atlas')
        import studio_world_map
        world=studio_world_map.read()
        return dict(table=table,id=id,value=world['value'],revision=studio_authoring.snapshot()['revision'],source_revision=world['revision'])
    if table=='regions':
        if id!='layout':raise ValueError('区域布局标识应为 layout')
        import studio_regions
        region=studio_regions.read()
        return dict(table=table,id=id,value=dict(regions=region['value']['regions']),revision=studio_authoring.snapshot()['revision'],source_revision=region['revision'])
    if table in ('audio','heal_locations','starts'):
        state=studio_authoring.snapshot()
        if id not in state['tables'][table]:raise ValueError('配置记录不存在')
        return dict(table=table,id=id,value=state['tables'][table][id],revision=state['revision'])
    if table in ('abilities','ui_scenes'):
        state=studio_authoring.snapshot()
        if id not in state['tables'][table]:raise ValueError('内容不存在')
        return dict(table=table,id=id,value=state['tables'][table][id],revision=state['revision'])
    if table=='states':
        import studio_states
        state=studio_authoring.snapshot()
        return dict(table=table,id=id,value=state['tables']['states'].get(id,studio_states.template(id)),revision=state['revision'])
    if table=='pokemon':
        state=studio_authoring.snapshot()
        if id not in state['tables']['pokemon']:raise ValueError('物种不存在')
        return dict(table=table,id=id,value=state['tables']['pokemon'][id],revision=state['revision'])
    if table=='maps':
        data=studio.read_map(id)
        value={k:data[k] for k in ('width','height','blocks','extra','border_fill','custom_tilesets')}
        if data.get('authoring'):value['source_document']=data['authoring']['document']
        return dict(table=table,id=id,value=value,revision=data['revision'])
    if table=='assets':
        try:data=studio_assets.read(studio.ROOT,id)
        except ValueError:return dict(table=table,id=id,value=None,revision='new')
    else:data=studio.read_record(table,id)
    return dict(table=table,id=id,value=data['value'],revision=data['revision'])


def read_project_target(table,id,context=None):
    """Read symbolic authoring identities from the current project transaction."""
    context=context or {}
    local={(d.get('table'),d.get('id')):d for d in context.get('drafts',[]) if isinstance(d,dict)}
    if all(k in context for k in ('table','id','value','revision')):local[(context['table'],context['id'])]=context
    project=local.get(('project','content'))
    current=studio_authoring.read()
    if project and project.get('revision')!=current['revision']:raise FileExistsError('内容源版本已变化，请重新载入')
    operations=project['value']['operations'] if project else []
    if (table,id) in local and table!='project':raise ValueError('此目标有独立编辑草稿；请读取 CURRENT EDITOR CONTEXT 中的原快照，不把项目投影当作该表单最终值')
    region_context=context.get('region_editor') or {}
    if (table,id) in (('regions','layout'),('world_maps','atlas')) and region_context.get('mode')==('regions' if table=='regions' else 'world-maps'):
        raise ValueError('此目标有区域画布快照；请读取 CURRENT EDITOR CONTEXT.region_editor.value，不把项目投影当作画布最终值')
    if table=='maps':
        if operations:
            state=studio_authoring.plan(operations,with_state=True)['state']
            if id not in state['registry']:raise ValueError('草稿中的地图不存在')
            result=studio.read_map(id,state['registry'][id],state['overlays']['maps'].get(id))
            result['events']=copy.deepcopy(state['events'][id]);result['revision']=state['revision']
            result['npcs']=studio.studio_resources.npc_sprites(studio.ROOT,state['events'][id],state['assets'])
        else:result=studio.read_map(id)
        enrich_map_info(result,result,state['registry'][id] if operations else studio.map_info(id))
        # CLI consumers need IDs, geometry and semantic brushes, not base64 atlases.
        result.pop('atlas',None);result.pop('foreground_atlas',None)
        for npc in result.get('npcs',[]):npc.pop('image',None)
        if result.get('authoring'):result['authoring'].pop('preview',None)
        return dict(table=table,id=id,value=result,revision=current['revision'],source='project_projection')
    result=studio_authoring.projected_record(table,id,operations)
    result['source']='project_projection'
    return result


def points(args,width,height):
    if 'rect' in args:
        rect=args['rect']
        if not isinstance(rect,list) or len(rect)!=4 or any(type(v) is not int for v in rect):raise ValueError('rect 需要四个整数')
        l,t,r,b=rect
        if not 0<=l<=r<width or not 0<=t<=b<height or (r-l+1)*(b-t+1)>16384:raise ValueError('矩形超出地图')
        return [[x,y] for y in range(t,b+1) for x in range(l,r+1)]
    result=args.get('points')
    if not isinstance(result,list) or len(result)>16384 or any(not isinstance(p,list) or len(p)!=2 or any(type(v) is not int for v in p) or not 0<=p[0]<width or not 0<=p[1]<height for p in result):raise ValueError('画笔坐标无效')
    return result


def node_executable():
    configured=os.environ.get('STUDIO_NODE')
    if configured:
        resolved=shutil.which(configured)
        if not resolved:raise ValueError('STUDIO_NODE 指向的 Node.js 不可执行')
        return resolved
    resolved=shutil.which('node')
    if resolved:return resolved
    # Services commonly omit nvm's bin directory from PATH.
    versions=Path(os.environ.get('NVM_DIR',str(Path.home()/'.nvm')))/'versions/node'
    candidates=[p for p in versions.glob('v*/bin/node') if os.access(p,os.X_OK)]
    def version(p):
        try:return tuple(int(n) for n in p.parents[1].name.removeprefix('v').split('.'))
        except ValueError:return ()
    if candidates:return str(max(candidates,key=version))
    raise ValueError('地形工具需要 Node.js；请安装或设置 STUDIO_NODE 为可执行文件路径')


def node_edit(tool,value,info,args):
    script="""const fs=require('fs'),d=JSON.parse(fs.readFileSync(0,'utf8')),T=require('./firered/crates/firered-web/web/studio/terrain-tools.js'),M=require('./firered/crates/firered-web/web/studio/map-tools.js'),C=require('./firered/crates/firered-web/web/studio/cave-tools.js');
const p=new Set(['objects','warps','coord_events','bg_events'].flatMap(k=>(d.info.events[k]||[]).map(e=>e.y*d.value.width+e.x)));let out=d.value;
if(d.tool==='map.paint'){const brush=d.info.terrain.find(b=>b.id===d.args.brush);if(!brush)throw Error('Unknown terrain brush');out=T.paint(out,d.info,brush,d.args.points,p,true);}
if(d.tool==='map.maze'){const args={...d.args};if(args.prefab!==undefined){const prefab=d.info.prefabs.items.find(p=>p.name===args.prefab);if(!prefab)throw Error('Unknown prefab');args.pattern=prefab.pattern;}out=T.buildMaze(out,d.info,args,p,M.smart);}
if(d.tool==='map.attributes'){
 for(const [x,y]of d.args.points){const i=y*out.width+x;if(p.has(i)&&d.args.collision!==undefined&&M.sample(out.blocks[i],'collision')!==d.args.collision)throw Error('事件格碰撞受保护，请调整目标区域');}
 for(const [x,y]of d.args.points){const i=y*out.width+x;for(const key of ['collision','elevation'])if(d.args[key]!==undefined)out.blocks[i]=M.merge(out.blocks[i],d.args[key],key);}
}
if(d.tool==='map.resize')out=T.resize(out,d.args.width,d.args.height,d.args.fill,d.info.events);
if(d.tool==='map.smartpath'){const prefab=d.info.prefabs.items.find(p=>p.name===d.args.prefab);if(!prefab)throw Error('Unknown prefab');if(!M.smart(out.blocks,{...d.info,width:out.width,height:out.height},prefab.pattern,d.args.points,{layer:'tiles',copyAttributes:d.args.copy_attributes===true,protected:p}))throw Error('Smart Path需要完整3×3预制件');}
if(d.tool==='map.building'){const prefab=d.info.prefabs.items.find(p=>p.name===d.args.prefab);if(!prefab)throw Error('Unknown prefab');const [l,t,r,b]=d.args.rect;if(r-l+1<prefab.pattern.width||b-t+1<prefab.pattern.height)throw Error('建筑区域不能小于原预制件');M.building(out.blocks,{...d.info,width:out.width,height:out.height},prefab.pattern,[l,t],[r,b],{layer:'tiles',copyAttributes:true,protected:p});}
if(d.tool==='map.stamp'){const prefab=d.info.prefabs.items.find(p=>p.name===d.args.prefab);if(!prefab)throw Error('Unknown prefab');M.stamp(out.blocks,{...d.info,width:out.width,height:out.height},prefab.pattern,d.args.x,d.args.y,{layer:'tiles',copyAttributes:true,protected:p});}
if(d.tool==='cave.resize')out=C.resize(out,d.args.width,d.args.height,d.info.events);
if(d.tool==='cave.paint'){if(out.source_document.id==='slowpoke-well')for(const i of [317,227,87,46,296])p.add(i);for(const [x,y]of d.args.points)C.setCell(out.source_document,x,y,d.args.material,p);}
process.stdout.write(JSON.stringify(out));"""
    data=dict(tool=tool,value=value,info={k:info[k] for k in ('events','terrain','extra_start','custom_start','prefabs','width','height','door_tiles')},args=args)
    result=subprocess.run([node_executable(),'-e',script],input=json.dumps(data),text=True,capture_output=True,cwd=Path(__file__).resolve().parents[2],timeout=30)
    if result.returncode:
        lines=result.stderr.splitlines()
        reason=next((line for line in lines if line.startswith(('Error:','TypeError:','RangeError:'))),lines[0] if lines else 'Node.js 操作失败')
        raise ValueError('地图操作失败：'+reason[:200])
    return json.loads(result.stdout)


def map_preview(id,value,state=None):
    from PIL import Image
    import base64,io
    w,h=value.get('width'),value.get('height');blocks=value.get('blocks')
    if any(type(n) is not int or not 1<=n<=255 for n in (w,h)) or w*h>16384 or not isinstance(blocks,list) or len(blocks)!=w*h:raise ValueError('地图草稿尺寸错误')
    atlas,valid=studio.atlas(studio.map_info(id),value.get('extra',[]),mounts=value.get('custom_tilesets',[]));valid=set(valid)
    if any(type(b) is not int or not 0<=b<=65535 or b&1023 not in valid for b in blocks):raise ValueError('地图草稿包含无效元瓦片')
    image=Image.new('RGBA',(w*16,h*16),(38,49,57,255))
    for i,b in enumerate(blocks):
        t=b&1023;x=t%16*16;y=t//16*16;tile=atlas.crop((x,y,x+16,y+16));image.alpha_composite(tile,(i%w*16,i//w*16))
    info=studio.read_map(id)
    npcs=info['npcs'] if state is None else studio.studio_resources.npc_sprites(studio.ROOT,state['events'][id],state['assets'])
    for npc in sorted(npcs,key=lambda n:n['y']):
        if npc.get('missing'):continue
        sprite=Image.open(io.BytesIO(base64.b64decode(npc['image'].split(',',1)[1]))).convert('RGBA');image.alpha_composite(sprite,(npc['x']*16,npc['y']*16+16-npc['height']))
    return studio.png(image)


def enrich_map_info(value,info,raw_info):
    """Expose mounted prefab patterns and their actual doorway behaviors."""
    if value.get('custom_tilesets'):
        compiled=studio_assets.compile_mounts(raw_info,value.get('extra',[]),value['custom_tilesets']);info['custom_start']=compiled['start']
        for bundle in value['custom_tilesets']:
            pack=next(p for p in compiled['packs'] if p['id']==bundle['id']);metas={m['id']:m for m in bundle['metatiles']}
            info.setdefault('door_tiles',[]).extend(pack['metatiles'][m['id']] for m in bundle['metatiles'] if m.get('behavior',0)&511==0x69)
            for prefab in bundle['prefabs']:
                cells=[None if c is None else pack['metatiles'][c]|(metas[c].get('collision',0)<<10)|(metas[c].get('elevation',0)<<12) for c in prefab['cells']]
                info['prefabs']['items'].append(dict(name=bundle['id']+':'+prefab['id'],pattern=dict(width=prefab['width'],height=prefab['height'],cells=cells,fromMap=True)))


def edit_map_value(tool,id,value,info,raw_info,args,asset_lookup):
    """One rule path for saved maps and projected content transactions."""
    if tool=='map.mount':
        asset_id=args.get('asset')
        if not isinstance(asset_id,str):raise ValueError('需要素材集标识')
        asset=asset_lookup(asset_id)
        if not asset['value']:raise ValueError('未知素材集')
        if value.get('source_document'):raise ValueError('洞穴源地图不能挂载普通元瓦片')
        return studio.mount_asset(id,value,asset_id,asset['value'],info=raw_info)['value']
    enrich_map_info(value,info,raw_info)
    if tool.startswith('cave.'):
        if not value.get('source_document'):raise ValueError('此地图没有洞穴源图层')
        doc=value['source_document']
        if tool=='cave.resize':value=node_edit(tool,value,info,args)
        elif tool=='cave.terraces':
            from johto_editor_model import cave_cells
            from johto_rock_terraces import resolve_upper,terrace_footprint
            if args.get('repair'):doc['upper'],_=resolve_upper(cave_cells(doc),doc['upper'])
            else:
                mask=terrace_footprint(cave_cells(doc));doc['upper']=[''.join('1' if (x,y) in mask else '0' for x in range(doc['width']*2)) for y in range(doc['height']*2)]
        else:
            material=args.get('material');allowed={m['value'] for m in info['authoring']['materials']}|{'~','erase-upper','prop:-'}
            if material not in allowed:raise ValueError('未知洞穴素材')
            scale=2 if 'upper' in material else 1;args['points']=points(args,doc['width']*scale,doc['height']*scale)
            value=node_edit(tool,value,info,args)
    else:
        if value.get('source_document'):raise ValueError('洞穴源地图请使用 cave 工具')
        if tool=='map.paint':args['points']=points(args,value['width'],value['height'])
        if tool=='map.maze':
            if set(args)-{'rect','seed','brush','prefab','floor'}:raise ValueError('未知迷宫参数')
            points({'rect':args.get('rect')},value['width'],value['height'])
            if type(args.get('seed')) is not int or not 0<=args['seed']<=4294967295:raise ValueError('迷宫种子需要 uint32 整数')
            if ('brush' in args)==('prefab' in args):raise ValueError('选择森林笔刷或墙体预制件之一')
            if 'prefab' in args and (type(args.get('floor')) is not int or args['floor'] not in info['valid']):raise ValueError('无效迷宫地面')
            if 'brush' in args and 'floor' in args:raise ValueError('森林迷宫使用草地，不接受 floor')
        if tool=='map.smartpath':
            if set(args)-{'prefab','points','rect','copy_attributes'} or not isinstance(args.get('prefab'),str):raise ValueError('Smart Path需要预制件与坐标')
            if ('points' in args)==('rect' in args):raise ValueError('请选择points或rect之一')
            if 'copy_attributes' in args and type(args['copy_attributes']) is not bool:raise ValueError('copy_attributes需要布尔值')
            args['points']=points(args,value['width'],value['height'])
            if not args['points']:raise ValueError('Smart Path坐标不能为空')
        if tool=='map.attributes':
            if set(args)-{'points','rect','collision','elevation'} or not {'collision','elevation'}&set(args):raise ValueError('需要碰撞或高度字段')
            if ('points' in args)==('rect' in args):raise ValueError('请选择points或rect之一')
            for field,maximum in (('collision',3),('elevation',15)):
                if field in args and (type(args[field]) is not int or not 0<=args[field]<=maximum):raise ValueError(field+'超出有效整数范围')
            args['points']=points(args,value['width'],value['height'])
            if not args['points']:raise ValueError('属性坐标不能为空')
        if tool=='map.building':
            if set(args)!={'rect','prefab'} or not isinstance(args['prefab'],str):raise ValueError('建筑需要 prefab 和 rect')
            points({'rect':args['rect']},value['width'],value['height'])
        if tool=='map.resize' and (type(args.get('fill')) is not int or not 0<=args['fill']<=65535 or args['fill']&1023 not in info['valid']):raise ValueError('无效图外填充')
        if tool=='map.stamp':
            for k in ('x','y'):
                if type(args.get(k)) is not int:raise ValueError('放置位置需要整数')
        value=node_edit(tool,value,info,args)
    return value


def preview(plan,context=None):
    if not isinstance(plan,dict) or not isinstance(plan.get('operations'),list) or len(plan['operations'])>100:raise ValueError('修改方案最多 100 个操作')
    drafts={};images=[];warnings=[];context=context or {}
    local={}
    for d in context.get('drafts',[]):
        if isinstance(d,dict) and all(k in d for k in ('table','id','value','revision')):local[(d['table'],d['id'])]=d
    if all(k in context for k in ('table','id','value','revision')):local[(context['table'],context['id'])]=context
    # Capture the region canvas before any other operation in the proposal.
    # Map creation/rename and location tools must observe the same unsaved atlas.
    region_context=context.get('region_editor',{})
    region_seed=None
    if isinstance(region_context,dict) and region_context.get('mode')=='world-maps' and any(isinstance(o,dict) and o.get('tool') in ('world.location.patch','world.location.create','world.location.delete','world.paint','world.region.create') for o in plan['operations']):
        import studio_world_map
        project_key=('project','content');project=read_target(*project_key)
        if project_key in local:
            if project['revision']!=local[project_key]['revision']:raise FileExistsError('内容源版本已变化，请重新载入')
            project['value']=copy.deepcopy(local[project_key]['value'])
        project['before']=copy.deepcopy(project['value'])
        operations=project['value']['operations']
        relevant=any(o.get('table') in ('maps','events','regions','world_maps','map_settings') for o in operations)
        expected=studio_authoring.preview_world_map(operations)['revision'] if relevant else studio_world_map.read()['revision']
        if region_context.get('revision')!=expected:raise FileExistsError('地区画布来源已变化，请重新载入后生成方案')
        project['region_context']=copy.deepcopy(region_context)
        region_seed=len(operations)
        operations.append(dict(action='put',table='world_maps',id='atlas',value=copy.deepcopy(region_context['value'])))
        drafts[project_key]=project
    if isinstance(region_context,dict) and region_context.get('mode')=='regions' and any(o.get('tool')=='regions.region.create' for o in plan['operations'] if isinstance(o,dict)):
        import studio_regions
        project_key=('project','content');project=read_target(*project_key)
        if project_key in local:
            if project['revision']!=local[project_key]['revision']:raise FileExistsError('内容源版本已变化，请重新载入')
            project['value']=copy.deepcopy(local[project_key]['value'])
        project['before']=copy.deepcopy(project['value']);operations=project['value']['operations']
        relevant=any(o.get('table') in ('maps','events','regions','map_settings') for o in operations)
        expected=studio_authoring.preview_regions(operations)['revision'] if relevant else studio_regions.read()['revision']
        if region_context.get('revision')!=expected:raise FileExistsError('地区画布来源已变化，请重新载入后生成方案')
        project['region_context']=copy.deepcopy(region_context)
        operations.append(dict(action='put',table='regions',id='layout',value=dict(regions=copy.deepcopy(region_context['value']['regions']))))
        drafts[project_key]=project
    for index,op in enumerate(plan['operations']):
        if not isinstance(op,dict):raise ValueError(f'操作 {index+1} 必须是对象')
        tool=op.get('tool');target=op.get('target')
        try:args=json.loads(op.get('args_json','{}'))
        except (json.JSONDecodeError,TypeError) as e:
            detail=f'{e.msg}，第 {e.lineno} 行第 {e.colno} 列' if isinstance(e,json.JSONDecodeError) else '必须是 JSON 字符串'
            raise ValueError(f'操作 {index+1} ({tool}:{target}) 的 args_json 无效：{detail}。请使用 JSON 编码器生成参数，游戏文本中的反斜线也需转义；整组未应用。') from e
        if tool not in TOOLS or not isinstance(target,str) or not isinstance(args,dict):raise ValueError('未知编辑工具或参数')
        if tool=='image.generate':
            from studio_images import validate_request
            images.append(validate_request(dict(args,name=target)));continue
        if tool in ('ui.card.positions','regions.region.create','content.batch','world.location.patch','world.location.create','world.location.delete','world.paint','world.region.create'):table,id='project','content'
        elif tool=='record.patch':
            if ':' not in target:raise ValueError('记录目标使用 table:id')
            table,id=target.split(':',1)
            if table in ('ui_scenes','movements','audio','pokemon','states','heal_locations','starts','regions','world_maps','map_settings'):raise ValueError('整合内容记录请通过 content.batch 修改')
        else:table,id=('assets' if tool in ('assets.replace','assets.paint','assets.frame.copy','assets.palette','assets.bind','assets.compose') else 'maps'),target
        key=(table,id)
        project_key=('project','content')
        if tool=='ui.card.positions':
            import studio_card_layout
            if target!='trainer_card' or set(args)!={'positions'} or not isinstance(args['positions'],dict) or not args['positions']:raise ValueError('卡片位置需要非空positions，目标为trainer_card')
            if project_key not in drafts:
                project=read_target(*project_key)
                if project_key in local:
                    if project['revision']!=local[project_key]['revision']:raise FileExistsError('内容源版本已变化，请重新载入')
                    project['value']=copy.deepcopy(local[project_key]['value'])
                project['before']=copy.deepcopy(project['value']);drafts[project_key]=project
            project=drafts[project_key];operations=project['value']['operations']
            state=studio_authoring.plan(operations,with_state=True)['state'] if operations else studio_authoring.snapshot()
            value=copy.deepcopy(state['tables']['ui_scenes']['trainer_card'])
            value.setdefault('card_positions',{}).update(copy.deepcopy(args['positions']))
            studio_card_layout.validate(value)
            operations.append(dict(action='put',table='ui_scenes',id='trainer_card',value=value));continue
        if tool=='regions.region.create':
            import studio_regions
            if target!='layout' or set(args)!={'id','name','maps'} or not isinstance(args['maps'],list) or len(args['maps'])>512:raise ValueError('区域创建需要 id/name/maps，目标为 layout')
            if project_key not in drafts:
                project=read_target(*project_key)
                if project_key in local:
                    if project['revision']!=local[project_key]['revision']:raise FileExistsError('内容源版本已变化，请重新载入')
                    project['value']=copy.deepcopy(local[project_key]['value'])
                project['before']=copy.deepcopy(project['value']);drafts[project_key]=project
            project=drafts[project_key];operations=project['value']['operations']
            state=studio_authoring.plan(operations,with_state=True)['state'] if operations else studio_authoring.snapshot()
            layout=dict(regions=copy.deepcopy(studio_regions.read(state)['value']['regions']))
            if any(r['id']==args['id'] for r in layout['regions']):raise ValueError('区域标识已存在')
            positions={}
            for m in args['maps']:
                if not isinstance(m,dict) or set(m)!={'id','x','y'} or not isinstance(m['id'],str) or m['id'] not in state['registry'] or m['id'] in positions:raise ValueError('区域地图不存在或重复')
                positions[m['id']]=dict(x=m['x'],y=m['y'])
            for r in layout['regions']:
                for name in positions:r['positions'].pop(name,None)
            layout['regions'].append(dict(id=args['id'],name=args['name'],positions=positions))
            studio_regions.validate_layout(layout,state['registry'])
            operations.append(dict(action='put',table='regions',id='layout',value=layout));continue
        if tool in ('world.location.patch','world.location.create','world.location.delete','world.paint','world.region.create'):
            import studio_world_map
            if target!='atlas':raise ValueError('地区地点工具目标应为 atlas')
            if tool=='world.location.patch' and (set(args)!={'region','location','changes'} or not isinstance(args['changes'],dict) or not args['changes'] or not set(args['changes'])<={'name','x','y','width','height','kind','maps','fly'}):raise ValueError('地区地点修改字段无效')
            if tool in ('world.location.create','world.location.delete') and set(args)!={'region','location'}:raise ValueError('地区地点参数无效')
            if tool=='world.paint' and (set(args)!={'region','cells'} or not isinstance(args['cells'],list) or not 1<=len(args['cells'])<=300):raise ValueError('地区底图绘制需要1–300个格子')
            if tool=='world.region.create' and (set(args)!={'id','name','terrain'} or args.get('terrain') not in ('water','land','sand','mountain','snow')):raise ValueError('地区创建需要 id/name/terrain')
            if tool!='world.region.create' and (not isinstance(args['region'],str) or (tool!='world.paint' and (not isinstance(args['location'],dict) if tool=='world.location.create' else not isinstance(args['location'],str)))):raise ValueError('地区或地点参数类型无效')
            first=project_key not in drafts
            if first:
                project=read_target(*project_key)
                if project_key in local:
                    if project['revision']!=local[project_key]['revision']:raise FileExistsError('内容源版本已变化，请重新载入')
                    project['value']=copy.deepcopy(local[project_key]['value'])
                project['before']=copy.deepcopy(project['value']);drafts[project_key]=project
            project=drafts[project_key]
            state=studio_authoring.plan(project['value']['operations'],with_state=True)['state'] if project['value']['operations'] else studio_authoring.snapshot()
            atlas=copy.deepcopy(state.get('world_map',studio_world_map.read()['value']))
            if tool=='world.region.create':
                if any(r['id']==args['id'] for r in atlas['regions']):raise ValueError('地区标识已存在')
                atlas['regions'].append(dict(id=args['id'],name=args['name'],width=20,height=15,cells=[('water','land','sand','mountain','snow').index(args['terrain'])]*300,locations=[]))
                studio_world_map.validate(atlas,state['registry'],state)
                project['value']['operations'].append(dict(action='put',table='world_maps',id='atlas',value=atlas));continue
            regions=[r for r in atlas['regions'] if r['id']==args['region']]
            if len(regions)!=1:raise ValueError('地区不存在或重复')
            if tool=='world.paint':
                seen=set();terrain={'water':0,'land':1,'sand':2,'mountain':3,'snow':4}
                for cell in args['cells']:
                    if not isinstance(cell,list) or len(cell)!=3:raise ValueError('地区底图格需要[x,y,terrain]')
                    x,y,kind=cell
                    if type(x) is not int or type(y) is not int or not 0<=x<20 or not 0<=y<15 or not isinstance(kind,str) or kind not in terrain:raise ValueError('地区底图坐标或材质无效')
                    if (x,y) in seen:raise ValueError('同一次绘制不能重复指定格子')
                    seen.add((x,y));regions[0]['cells'][y*20+x]=terrain[kind]
            elif tool=='world.location.create':
                location=args['location']
                if set(location)-{'id','name','x','y','width','height','kind','maps','fly'}:raise ValueError('新地点包含未知字段')
                if any(l.get('id')==location.get('id') for r in atlas['regions'] for l in r['locations']):raise ValueError('地点标识已存在')
                regions[0]['locations'].append(copy.deepcopy(location))
            else:
                locations=[l for l in regions[0]['locations'] if l['id']==args['location']]
                if len(locations)!=1:raise ValueError('地点不存在或重复')
                if tool=='world.location.delete':regions[0]['locations'].remove(locations[0])
                else:locations[0].update(copy.deepcopy(args['changes']))
            if region_seed is not None and len(project['value']['operations'])==region_seed+1:
                project['value']['operations'].pop()
            region_seed=None
            project['value']['operations'].append(dict(action='put',table='world_maps',id='atlas',value=atlas))
            continue
        if tool=='map.reconnect' and project_key not in drafts and project_key not in local:
            project=read_target(*project_key)
            project['before']=copy.deepcopy(project['value']);drafts[project_key]=project
        if tool in ('assets.paint','assets.frame.copy','assets.palette','assets.bind','assets.compose') and (project_key in drafts or project_key in local):
            if key in drafts or key in local:
                raise ValueError('同一素材同时存在独立草稿和内容事务，请先将素材修改合入内容事务')
            if project_key not in drafts:
                project=read_target(*project_key)
                if project['revision']!=local[project_key]['revision']:raise FileExistsError('内容源版本已变化，请重新载入')
                project['value']=copy.deepcopy(local[project_key]['value'])
                project['before']=copy.deepcopy(project['value']);drafts[project_key]=project
            project=drafts[project_key]
            state=studio_authoring.plan(project['value']['operations'],with_state=True)['state'] if project['value']['operations'] else studio_authoring.snapshot()
            bundle=next((b for b in state['assets']['tilesets'] if b['id']==id),None)
            if bundle is None:raise ValueError('内容草稿中的素材不存在：'+id)
            from studio_pixel_patch import apply,copy_frame,palette,bind_resource,compose
            edit={'assets.frame.copy':copy_frame,'assets.paint':apply,'assets.palette':palette,'assets.bind':bind_resource,'assets.compose':compose}[tool]
            project['value']['operations'].append(dict(action='put',table='assets',id=id,value=edit(bundle,args)))
            continue
        if table=='maps' and tool!='record.patch' and (project_key in drafts or project_key in local):
            if key in drafts or key in local:
                raise ValueError('同一地图同时存在独立草稿和内容事务，请先将地图修改合入内容事务')
            if project_key not in drafts:
                project=read_target(*project_key)
                if project['revision']!=local[project_key]['revision']:raise FileExistsError('内容源版本已变化，请重新载入')
                project['value']=copy.deepcopy(local[project_key]['value'])
                project['before']=copy.deepcopy(project['value']);drafts[project_key]=project
            project=drafts[project_key]
            state=studio_authoring.plan(project['value']['operations'],with_state=True)['state'] if project['value']['operations'] else studio_authoring.snapshot()
            if id not in state['registry']:raise ValueError('内容草稿中的地图不存在：'+id)
            if tool=='map.reconnect':
                brush=args.get('brush','path')
                if brush not in ('path','pond'):raise ValueError('接边仅支持 path 或 pond')
                names={id}|{c['map_name'] for c in state['events'][id].get('connections',[]) if c.get('map_name') in state['registry']}
                entries={}
                for name in sorted(names):
                    if ('maps',name) in drafts or ('maps',name) in local:raise ValueError('连接地图存在独立草稿，请先合入内容事务：'+name)
                    raw=state['registry'][name]
                    layout=state['overlays']['maps'].get(name) or studio.studio_layouts.effective(studio.ROOT,name,raw)
                    info=studio.read_map(name,raw,layout)
                    if info.get('authoring'):raise ValueError('洞穴源地图需使用洞穴分层接边工具：'+name)
                    value={k:copy.deepcopy(info[k]) for k in ('width','height','blocks','extra','border_fill','custom_tilesets')}
                    events=state['events'][name]
                    entries[name]=dict(value=value,info={k:info[k] for k in ('terrain','extra_start','custom_start')},
                        connections=events.get('connections',[]),protected=[e['y']*value['width']+e['x'] for group in ('objects','warps','coord_events','bg_events') for e in events.get(group,[])])
                script="const fs=require('fs'),T=require('./firered/crates/firered-web/web/studio/terrain-tools.js'),d=JSON.parse(fs.readFileSync(0,'utf8'));process.stdout.write(JSON.stringify(T.reconnect(d.maps,d.brush)));"
                run=subprocess.run([node_executable(),'-e',script],input=json.dumps(dict(maps=entries,brush=brush)),text=True,capture_output=True,cwd=Path(__file__).resolve().parents[2],timeout=30)
                if run.returncode:raise ValueError('连接地形重算失败：'+run.stderr.splitlines()[0][:200])
                for name,entry in json.loads(run.stdout).items():
                    value=entry['value']
                    if value==entries[name]['value'] and name!=id:continue
                    geometry=next((o for o in reversed(project['value']['operations']) if o.get('table')=='maps' and o.get('id')==name and o.get('action') in ('create','put')),None)
                    if geometry is not None:geometry['value']={**geometry['value'],**value}
                    else:project['value']['operations'].append(dict(action='put',table='maps',id=name,value=value))
                continue
            raw_info=state['registry'][id]
            layout=state['overlays']['maps'].get(id) or studio.studio_layouts.effective(studio.ROOT,id,raw_info)
            info=studio.read_map(id,raw_info,layout)
            value={k:copy.deepcopy(info[k]) for k in ('width','height','blocks','extra','border_fill','custom_tilesets')}
            if info.get('authoring'):value['source_document']=copy.deepcopy(info['authoring']['document'])
            def lookup_asset(asset_id):
                bundle=next((b for b in state['assets']['tilesets'] if b['id']==asset_id),None)
                return dict(value=bundle) if bundle else drafts.get(('assets',asset_id)) or local.get(('assets',asset_id)) or read_target('assets',asset_id)
            value=edit_map_value(tool,id,value,info,raw_info,args,lookup_asset)
            geometry=next((o for o in reversed(project['value']['operations'])
                           if o.get('table')=='maps' and o.get('id')==id and o.get('action') in ('create','put')),None)
            if geometry is not None:
                geometry['value']={**geometry['value'],**value}
            else:
                project['value']['operations'].append(dict(action='put',table='maps',id=id,value=value))
            continue
        if key not in drafts:
            data=read_target(table,id);current=local.get(key)
            if current:
                if current['revision']!=data['revision']:raise FileExistsError(f'{table}:{id} 源版本已变化，请重新载入')
                data['value']=copy.deepcopy(current['value'])
            data['before']=copy.deepcopy(data['value']);drafts[key]=data
        data=drafts[key];value=data['value']
        if tool=='content.batch':
            if not isinstance(args.get('operations'),list):raise ValueError('需要内容操作列表')
            value['operations'].extend(copy.deepcopy(args['operations']))
        elif tool=='record.patch':
            path=args.get('path')
            if not isinstance(path,list) or not path or len(path)>20:raise ValueError('需要明确的字段路径')
            obj=value
            for k in path[:-1]:obj=obj[k]
            k=path[-1]
            if isinstance(obj,dict) and k not in obj:raise ValueError('不能新增未知字段')
            obj[k]=copy.deepcopy(args['value'])
            # Project patches may reference records created later in this proposal.
            # The final authoring plan validates the entire projected transaction.
            if table!='project':
                studio.validate_shape(data['before'],value);studio.validate_references(value)
                if table=='scripts':studio_authoring.validate_service_changes(value,data['before'])
        elif tool in ('assets.paint','assets.frame.copy','assets.palette','assets.bind','assets.compose'):
            from studio_pixel_patch import apply,copy_frame,palette,bind_resource,compose
            data['value']={'assets.frame.copy':copy_frame,'assets.paint':apply,'assets.palette':palette,'assets.bind':bind_resource,'assets.compose':compose}[tool](value,args)
        elif tool=='assets.replace':
            value=copy.deepcopy(args['value']);studio_assets.validate(value)
            if value['id']!=id:raise ValueError('素材集目标与标识不一致')
            data['value']=value
        else:
            info=studio.read_map(id)
            lookup_asset=lambda asset_id: drafts.get(('assets',asset_id)) or local.get(('assets',asset_id)) or read_target('assets',asset_id)
            data['value']=edit_map_value(tool,id,value,info,studio.map_info(id),args,lookup_asset)
    combined=combined_content_operations(list(drafts.values()))
    project=drafts.get(('project','content'))
    authored=studio_authoring.plan(combined if combined is not None else project['value']['operations'],with_state=True) if project else None
    for data in drafts.values():
        if data['table']=='project':
            # Freeze each clone at its position in the transaction, not at the
            # final source state. Forms can consume the same complete snapshot
            # as hand-created assets immediately after applying an AI proposal.
            for index,bundle in authored['asset_copies'].items():
                if index<len(data['value']['operations']):
                    data['value']['operations'][index]=dict(action='create',table='assets',id=bundle['id'],value=copy.deepcopy(bundle))
            data['changes']=authored['changes']
            if any(o.get('table')=='world_maps' for o in data['value']['operations']):
                import studio_world_map
                before=data.get('region_context',{}).get('value') if data.get('region_context',{}).get('mode')=='world-maps' else None
                if before is None:before=studio_authoring.preview_world_map(data['before']['operations'])['value'] if data['before']['operations'] else studio_world_map.read()['value']
                after=authored['state'].get('world_map',studio_world_map.read()['value'])
                data['world_review']=dict(before=copy.deepcopy(before),value=copy.deepcopy(after),palette=studio_world_map.PALETTE)

            old_state=None
            if any(o.get('table') in ('maps','events') for o in data['value']['operations']):
                import studio_map_review
                try:
                    old_ops=data['before']['operations']
                    old_state=studio_authoring.plan(old_ops,with_state=True)['state'] if old_ops else studio_authoring.snapshot()
                    data['map_reviews']=studio_map_review.reviews(old_state,authored['state'],old_ops+data['value']['operations'])
                except (ValueError,FileExistsError) as e:
                    data['map_review_warning']='地图前后图像不可用：'+str(e)
            if any(o.get('table')=='assets' for o in data['value']['operations']):
                try:
                    old_ops=data['before']['operations']
                    if old_state is None:old_state=studio_authoring.plan(old_ops,with_state=True)['state'] if old_ops else studio_authoring.snapshot()
                    old={b['id']:b for b in old_state['assets']['tilesets']}
                    new={b['id']:b for b in authored['state']['assets']['tilesets']}
                    data['asset_reviews']=[dict(table='assets',id=id,before=old.get(id),value=new.get(id)) for id in sorted(old.keys()|new.keys()) if old.get(id)!=new.get(id)]
                except (ValueError,FileExistsError) as e:
                    data['asset_review_warning']='原草稿无法投影，素材前后预览不可用：'+str(e)
            continue
        if data['table']=='maps' and data['value'].get('source_document'):
            import johto_editor_model as model
            p=model.preview(data['value']['source_document'])
            if p['errors']:raise ValueError('；'.join(p['errors']))
            warnings.extend(p.get('warnings',[]));data['image']=p['image'];data['before_image']=model.preview(data['before']['source_document'])['image']
        elif data['table']=='maps':
            data['before_image']=map_preview(data['id'],data['before']);data['image']=map_preview(data['id'],data['value'],authored['state'] if authored else None)
    return dict(summary=plan.get('summary',''),drafts=list(drafts.values()),images=images,notes=plan.get('notes',[])+warnings)


def combined_content_operations(drafts):
    projects=[d for d in drafts if d.get('table')=='project']
    if not projects or len(drafts)==1:return None
    if len(projects)!=1 or any(d.get('table') not in ('project','maps') for d in drafts):raise ValueError('内容事务目前可与地图草稿一起保存；其他记录请放入 content.batch')
    operations=copy.deepcopy(projects[0]['value']['operations'])
    existing={op.get('id') for op in operations if op.get('table')=='maps'}
    for d in drafts:
        if d.get('table')!='maps':continue
        if d['id'] in existing:raise ValueError('地图在内容事务与地图草稿中重复，请合并修改')
        operations.append(dict(action='put',table='maps',id=d['id'],value=copy.deepcopy(d['value'])))
    return operations


def save_batch(drafts):
    if not isinstance(drafts,list) or not 1<=len(drafts)<=100:raise ValueError('保存批次需要 1–100 个目标')
    combined=combined_content_operations(drafts)
    if combined is not None:
        keys=set()
        for d in drafts:
            key=(d['table'],d['id'])
            if key in keys:raise ValueError('批次目标重复')
            keys.add(key)
            if read_target(*key)['revision']!=d['revision']:raise FileExistsError('源版本已变化；整组未保存')
        project=next(d for d in drafts if d['table']=='project')
        studio_authoring.save(dict(operations=combined),project['revision'])
        return dict(saved=[dict(table=d['table'],id=d['id'],revision=read_target(d['table'],d['id'])['revision']) for d in drafts])
    backups={};keys=set()
    for d in drafts:
        key=(d['table'],d['id'])
        if key in keys:raise ValueError('批次目标重复')
        keys.add(key);fresh=read_target(*key)
        if fresh['revision']!=d['revision']:raise FileExistsError(f'{key[0]}:{key[1]} 已变化；整组未保存')
        if d['table']=='project':paths=list(studio_authoring.plan(d['value']['operations'])['writes'])
        elif d['table']=='assets':paths=[studio_assets.path(studio.ROOT)]
        elif d['table']=='maps' or d['table']=='events' and (d['id'].startswith('Johto_') or studio.studio_layouts.entry(studio.ROOT,d['id'])):
            paths=[studio.studio_layouts.path(studio.ROOT)]
            if d['table']=='maps' and studio.source_project(d['id']) and d['value'].get('source_document'):
                import johto_editor_model as model
                paths.append(studio.ROOT/'assets/johto/editor'/(d['value']['source_document']['id']+'.json'))
        elif d['table']=='events':paths=[studio.map_info(d['id'])['events']]
        else:paths=[studio.table_root(d['table'])[0]]
        for p in paths:
            if p not in backups:backups[p]=p.read_bytes() if p.exists() else None
    try:
        for d in drafts:
            table,id,value=d['table'],d['id'],d['value'];expected=read_target(table,id)['revision']
            if table=='project':studio_authoring.save(value,expected)
            elif table=='assets':studio_assets.save(studio.ROOT,value,expected)
            elif table=='maps':studio.save_map(id,value['blocks'],expected,value['width'],value['height'],value.get('extra'),value.get('border_fill'),value.get('source_document'),value.get('custom_tilesets'))
            else:studio.save_record(table,id,value,expected)
    except Exception:
        for p,raw in backups.items():
            if raw is None:p.unlink(missing_ok=True)
            else:
                tmp=p.with_suffix(p.suffix+'.rollback');tmp.write_bytes(raw);tmp.replace(p)
        raise
    return dict(saved=[dict(table=d['table'],id=d['id'],revision=read_target(d['table'],d['id'])['revision']) for d in drafts])


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('command',choices=['guide','describe','catalog','records','read','project-read','preview','authoring-schema','references','project-check','package-export','package-preview','audio-import','image-import','image-drafts','image-draft']);p.add_argument('--list-sections',action='store_true',help='authoring-schema: list available schema keys');p.add_argument('--section',action='append',help='authoring-schema: include only named top-level sections (repeatable)');p.add_argument('--table');p.add_argument('--id');p.add_argument('--input',type=Path);p.add_argument('--context',type=Path,help='preview/project-read: full editor context JSON; defaults to STUDIO_PREVIEW_CONTEXT_FILE when provided by Studio');p.add_argument('--image',type=Path);p.add_argument('--audio',type=Path);p.add_argument('--name',default='Imported audio');p.add_argument('--kind',choices=['cry','sfx','bgm'],default='cry');p.add_argument('--provider',choices=['upload','codex-imagegen'],default='upload');a=p.parse_args()
    if a.context and a.command not in ('preview','project-read'):p.error('--context is only supported by preview/project-read')
    if a.list_sections and (a.command!='authoring-schema' or a.section):p.error('--list-sections requires authoring-schema without --section')
    if a.section and a.command!='authoring-schema':p.error('--section is only supported by authoring-schema')
    context=None
    if a.command in ('preview','project-read'):
        context_path=a.context or os.environ.get('STUDIO_PREVIEW_CONTEXT_FILE')
        context=json.loads(Path(context_path).read_text()) if context_path else None
        if context_path and not isinstance(context,dict):p.error('preview context must be a JSON object')
    if a.command=='project-read':result=read_project_target(a.table,a.id,context)
    elif a.command=='guide':
        import studio_guide
        result=studio_guide.read(studio.ROOT/'docs/studio-content-tools.md',a.id)
    elif a.command=='describe':result=dict(tools=TOOLS,schema=SCHEMA,read_commands={'project-read':'--table TABLE --id SYMBOLIC_ID [--context editor-context.json]. Reads maps (geometry/terrain/events, omitting raster atlas data) and supported authoring records from the validated pending project transaction. Uses the same automatic Studio context as preview. Symbolic IDs, unlike numeric read IDs for list tables. Deleted IDs and stale revisions reject. Independent target editor drafts reject; inspect their CURRENT EDITOR CONTEXT snapshot instead. Never saves.', 'preview':'--input proposal.json (or stdin), optional --context editor-context.json. In a Studio assistant job, STUDIO_PREVIEW_CONTEXT_FILE automatically supplies the exact unsaved editor context. Return only delta operations; the same shared validation as the server runs without saving. Context must be a JSON object, not a request wrapper.', 'guide':'No arguments returns the current documentation section index; --id sN reads that exact section. Read relevant sections instead of loading the full historical guide.', 'authoring-schema':'--list-sections lists available keys. --section NAME may repeat to return only selected top-level schema entries. Omit for the complete schema. No data is modified.', 'package-export':'--input exported-draft.json [--name NAME]; validates and returns a version=1 change package with base-content file hashes. Does not write game data.', 'package-preview':'--input package.json; checks matching base content and returns validated operations/revision or explicit conflicts. Does not apply or save. UI can merge into a non-overlapping draft.', 'project-check':'Read-only saved-project diagnostics; optional --input batch.json or exported project draft includes projected operations. Returns issues, exact record paths, counts, coverage limits and draft_error. Includes direct NPC trainer bindings, saved rematch map/stage validation and single/double rematch trainer/text references. Retired trainer/species/move/item placeholders do not satisfy live references. Never treat a clean static report as a successful build or gameplay test.'})
    elif a.command=='audio-import':
        import base64,studio_audio
        if not a.audio:p.error('audio-import 需要 --audio WAV路径')
        if a.audio.stat().st_size>(studio_audio.MAX_MUSIC_BYTES if a.kind=='bgm' else 1000000):p.error('WAV 文件过大')
        result=dict(value=studio_audio.import_wav(base64.b64encode(a.audio.read_bytes()).decode(),a.name,a.kind))
    elif a.command=='image-import':
        import studio_images
        if not a.image or not a.input:p.error('image-import 需要 --image PNG路径 --input 草稿说明.json')
        if a.image.stat().st_size>studio_images.MAX_IMAGE_BYTES:p.error('草稿 PNG 最大 8MB')
        result=studio_images.store_draft(studio.ROOT,json.loads(a.input.read_text()),a.image.read_bytes(),'Codex ImageGen' if a.provider=='codex-imagegen' else '导入 PNG',a.provider);result.pop('image',None)
    elif a.command in ('image-drafts','image-draft'):
        import studio_images
        result=studio_images.drafts(studio.ROOT) if a.command=='image-drafts' else studio_images.read(studio.ROOT,a.id)
        if isinstance(result,dict):result.pop('image',None)
    elif a.command in ('package-export','package-preview'):
        import studio_packages
        if not a.input:p.error('内容包命令需要 --input JSON路径')
        data=json.loads(a.input.read_text())
        if a.command=='package-export':
            draft=data.get('value',data);result=studio_packages.export(draft['operations'],data.get('revision'),a.name)
        else:result=studio_packages.preview(data)
    elif a.command=='project-check':
        import studio_integrity
        data=json.loads(a.input.read_text()) if a.input else {}
        if 'value' in data:data={**data,**data['value']}
        result=studio_integrity.report(data.get('operations'),data.get('revision'))
    elif a.command=='authoring-schema':
        import studio_guide
        schema=studio_authoring.schema(preview=False)
        result=dict(sections=list(schema)) if a.list_sections else studio_guide.select_schema(schema,a.section)
    elif a.command=='references':result=studio_authoring.reference_report(a.id,json.loads(a.input.read_text()).get('operations') if a.input else None)
    elif a.command=='catalog':result=studio.catalog()
    elif a.command=='records':
        if a.table in ('abilities','ui_scenes','audio','heal_locations','starts','map_settings'):result=[dict(id=id,value=value) for id,value in studio_authoring.snapshot()['tables'][a.table].items()]
        elif a.table=='world_maps':result=[dict(id='atlas',value=read_target('world_maps','atlas')['value'])]
        elif a.table=='regions':result=[dict(id='layout',value=read_target('regions','layout')['value'])]
        elif a.table=='states':
            import studio_states
            result=studio_states.catalog(studio_authoring.snapshot(),studio_authoring.strings)
        else:result=studio.records(a.table)
    elif a.command=='read':result=read_target(a.table,a.id)
    else:
        result=preview(json.loads(a.input.read_text() if a.input else sys.stdin.read()),context)
    print(json.dumps(result,ensure_ascii=False))



# Both content protocols share validated source resources while retaining their
# own projection, dependency validation and atomic write/rollback boundaries.
_transaction_tools = TOOLS.copy()
_transaction_read_target = read_target
_transaction_preview = preview
_transaction_save_batch = save_batch
_transaction_main = main
_transaction_map_preview = map_preview

def _record_tools():
    import studio_content_tools_records
    return studio_content_tools_records

# Catalog strings describe the selected protocol; no available tool is hidden.
TOOLS = {**_transaction_tools, **_record_tools().TOOLS}
TOOLS['world.paint'] = (_transaction_tools['world.paint'] + ' Alternatively, target=region ID; args={material:0..4,points:[[x,y],...] or rect:[left,top,right,bottom]} uses the record editor canvas.')
SCHEMA["properties"]["operations"]["items"]["properties"]["tool"]["enum"] = list(TOOLS)

def map_preview(id,value,state=None,bundles=(),*,events=None):
    if events is not None:return _record_tools().map_preview(id,value,events,bundles)
    if state is None or isinstance(state,dict) and 'events' in state and 'assets' in state:
        return _transaction_map_preview(id,value,state)
    return _record_tools().map_preview(id,value,state,bundles)

def read_target(table,id):
    # Native transaction identities retain their revision domain; form records
    # retain their resource cards, references, choices and extended map fields.
    if (table=='audio' and id.startswith('AUDIO_')) or table in ('project','pokemon','map_settings','ui_scenes','world_maps','states','heal_locations','starts') or (table=='regions' and id=='layout'):
        return _transaction_read_target(table,id)
    return _record_tools().read_target(table,id)

def preview(plan,context=None):
    operations=plan.get('operations',[]) if isinstance(plan,dict) else []
    names={op.get('tool') for op in operations if isinstance(op,dict)}
    records=_record_tools()
    legacy_only=set(_transaction_tools)-set(records.TOOLS)
    transaction=bool(names & legacy_only or 'content.batch' in names)
    # Both editors expose world.paint with different complete request shapes.
    # The atlas/cells form must retain the native project revision and drafts.
    transaction |= any(isinstance(op,dict) and op.get('tool')=='world.paint' and op.get('target')=='atlas' for op in operations)
    if names<=set(_transaction_tools):
        for op in operations:
            if not isinstance(op,dict) or not str(op.get('tool','')).startswith('cave.'):continue
            layer=studio.studio_layouts.entry(studio.ROOT,op.get('target')) or {}
            document=layer.get('source_document')
            if document and not __import__('studio_cave_source').independent(document) and not studio.source_project(op.get('target')):
                transaction=True
    context=context or {}
    snapshots=[context,*context.get('drafts',[])]
    transaction |= any(isinstance(d,dict) and d.get('table')=='project' and isinstance(d.get('value'),dict) and isinstance(d['value'].get('operations'),list) for d in snapshots)
    result=(_transaction_preview if transaction else records.preview)(plan,context)
    for draft in result.get('drafts',[]):draft['_content_workflow']='transaction' if transaction else 'records'
    return result

def save_batch(drafts):
    if not isinstance(drafts,list):return _transaction_save_batch(drafts)
    flows={d.get('_content_workflow')for d in drafts if isinstance(d,dict)}- {None}
    projected_maps=any(d.get('table')=='project' for d in drafts if isinstance(d,dict)) and all(isinstance(d,dict) and d.get('table') in ('project','maps') for d in drafts)
    if len(flows)>1 and not projected_maps:raise ValueError('请将跨内容事务的修改放入同一个 content.batch 后保存')
    clean=[{k:v for k,v in d.items()if k!='_content_workflow'}if isinstance(d,dict)else d for d in drafts]
    if projected_maps:return _transaction_save_batch(clean)
    native_tables={'project','pokemon','map_settings','ui_scenes','world_maps','states','heal_locations','starts'}
    native=any(d.get('table') in native_tables or (d.get('table')=='regions' and d.get('id')=='layout') or (d.get('table')=='abilities' and isinstance(d.get('value'),dict) and 'rules' in d['value']) for d in clean if isinstance(d,dict))
    if flows=={'records'} or (not flows and not native):return _record_tools().save_batch(clean)
    return _transaction_save_batch(clean)

def main():
    import sys
    if len(sys.argv)>1 and sys.argv[1] in ('context','audio','audio-draft','art-sources','map-capacity'):
        return _record_tools().main()
    return _transaction_main()

if __name__=='__main__':main()
