#!/usr/bin/env python3
"""Read game content and preview typed, reviewable Studio change sets."""
import argparse
import re
import studio_warp_removal
import studio_map_shift
import copy
import json
import subprocess
import sys
from pathlib import Path
import firered_studio as studio
import studio_audio_import
import studio_audio_bindings
import studio_assets
import studio_asset_removal
import studio_dialogue
import studio_npcs
import studio_ow
import studio_region_tools
import studio_world_map

TOOLS={
 'credits.timeline':'target=overview; args={enabled:bool,commands:[typed stages]}. Read credits-timeline:overview choices/templates. Stage kinds: map (camera and avatar; optional camera=[{frame,cx,cy,zoom}] up to32 strictly increasing keys starting atframe0, frame<=pan_frames, center coordinates in native world pixels -65536..65536, zoom25..400 percent; empty/missing camera retains x/y tile start and dx/dy fixed pan; linear segments hold last key; staff/wait retain shot motion, avatar stays screen-space), staff (stable page ID), mon (art, scale and backdrop; sprite=species:NAME uses current bound front art; sprite=asset:BUNDLE/SPRITE uses an arbitrary pixel-editor sprite, optional frame=0..N-1 or -1 for its FPS animation; optional cry_species=NAME/none and cry_frame play one non-ducking cry; optional layers=[{sprite,x,y,scale,replace,frame?}] stack up to 8 images, replace clears foreground inside that window; ring_mode=scale/affine with ring_affine_from/to=0..4096, 256 is unity), closing, wait, legacy (existing scene composition by stable page ID). All visual stages have duration/fade_in/fade_out. Preserve unrelated commands and IDs. Validate final page/map references across the entire batch; remove references before deleting content. Saved enabled timelines render through the actual credits player after building. Native MON expansion is approximate, not frame-exact original-ROM parity.',
 'credits.scenes':'target=overview; args={page_frames:1..3600,copyright_frames:1..3600,scroll_speed:0..8,scenes:[{sprite,ground,halo:bool,pages:1..256,x:0..240,y:-128..159,frame_ticks:1..120}]}. Read credits-scenes:overview for real sprite/ground choices. Ground sheets contain eight 64x32 frames; scroll_speed multiplies the ground animation clock (one frame per eight ticks at 1), with 0 static. Halo uses the composed 160x160 credits_circle canvas, preferring it over legacy atlas bindings. Ordered scenes cycle by staff-page counts; ground=cycle advances city/dirt/grass across repeats; none disables art. x is sprite center, y top. Walk sprites use six poses. Empty scenes gives black staff background. Preserves staff text and global artwork bindings. Versioned drafts and atomic save apply; record.patch can edit individual fields.',
 'credits.replace':'target=overview; args={pages:[{id?,title,names},...]}. Replace the ordered staff roll, allowing insert/delete/reorder (0..256 pages). Read credits:overview and preserve unrelated pages and blank lines. Each field has at most seven lines, roles and names occupy distinct corresponding rows; game font and 224-pixel line limits apply. Empty pages list goes straight to closing art. Preserve every existing page id across edits/reordering; new pages may provide a unique ID or omit it for deterministic assignment. ID-less imports preserve only uniquely matching text identities. record.patch credits:overview edits text fields, not IDs or page structure.',
 'assets.copy-intro-portrait':'target=new bundle ID; args={slot:oak|red|leaf,name?:label}. Copy native 64x96 new-game portrait into lossless palette-layer prefabs; composition order is source_resource.prefab_layers.',
 'assets.paint-ui-layout':'target=bundle ID; args={slot:field_streaks_outdoors|field_streaks_indoors|ferry_water|hatch_trade|party|summary|learn_move|learn_move_sprites|menu_info|trainer_card_0..trainer_card_4,layout,x,y,width,height,entries:[u16 tilemap entries]} or {slot,layout,restore:true}. Field streak slots use banner:32x10 entries,16/4 tiles respectively,one palette,index0 transparent. Complete field bank overrides legacy icon-only art; unbind restores legacy art/native layout. Paint indexed UI layout; bits 0..9 tile, 10/11 flip X/Y, 12..15 palette. Requires active UI bank binding to affect game.',
 'assets.copy-ui-tiles':'target=new bundle ID; args={slot:field_streaks_outdoors|field_streaks_indoors|ferry_water|hatch_trade|party|summary|learn_move|learn_move_sprites|menu_info|trainer_card_0..trainer_card_4|battle_healthbox_colors|battle_message_colors,name?:label}. Copy indexed UI tile banks and all palettes; source_resource.tile_order preserves native tile numbering.',
 'assets.bind-ui-tiles':'target=bundle ID; args={slot:field_streaks_outdoors|field_streaks_indoors|ferry_water|hatch_trade|party|summary|learn_move|learn_move_sprites|menu_info|trainer_card_0..trainer_card_4|battle_healthbox_colors|battle_message_colors,tiles:[ordered IDs] or null}. Bind full native tile bank, null restores original. Palette bank count must be preserved.',
 'assets.copy-ui-icons':'target=new bundle ID; args={slot:ferry_boat|ferry_wake|hatch_egg|hatch_shards|field_grass|field_dust|field_heal_ball|field_heal_monitor|field_hof_monitor|field_streaks_outdoors|field_streaks_indoors|field_emotes|battle_ball_poke|battle_ball_great|battle_ball_ultra|battle_ball_master|battle_ball_safari|battle_ball_net|battle_ball_dive|battle_ball_nest|battle_ball_repeat|battle_ball_timer|battle_ball_luxury|battle_ball_premier|battle_ball_particles|party_ball|held_item|status|types|caught|keypad|hp_bar_hp_text|hp_bar_green|exp_bar|status_psn|status_par|status_slp|status_frz|status_brn|hp_bar_yellow|hp_bar_red|hp_bar_left_border|ball_party_summary|ball_caught|battle_back_red|battle_back_leaf|storage_waveform|storage_markings|storage_cursor|storage_shadow|healthbox_opponent|healthbox_player|healthbox_doubles_player|healthbox_doubles_opponent|healthbox_safari|party_summary_bar|bag_swap|red_arrow|scroll_arrow|enemy_mon_shadow,name?:label}. Copy native UI icon frames losslessly.',
 'assets.bind-ui-icons':'target=bundle ID; args={slot,sprite:ID or null}. Bind native-sized UI icon frames, null restores original. One owner per slot.',
 'assets.bind-intro-portrait':'target=bundle ID; args={slot:oak|red|leaf,prefabs:[ordered prefab IDs] or null}. Bind 4x6 prefabs as a new-game portrait, or restore native. One global owner per slot.',
 'assets.bind-title':'target=bundle ID; args={slot:box|logo|field|copyright,prefabs:[ordered prefab IDs] or null}. Bind composited 256x160 title layer, or restore native. Each prefab must be 16x10; one global owner per slot.',
 'assets.copy-screen':'target=new bundle ID; args={slot:berry_pouch_bg|berry_pouch_sprite|bag_bg|bag_sprite|item_pc_bg|storage_bg|storage_pattern|storage_panel|battle_textbox|evolution_bg|storage_wallpaper_<forest|city|desert|savanna|crag|volcano|snow|cave|beach|seafloor|river|sky|stars|pokecenter|tiles|simple>|mail_<orange|harbor|glitter|mech|wood|wave|bead|shadow|tropic|dream|fab|retro>|move_bg_0..move_bg_26,name?:label}. Copy native screen art into editable palette layers. source_resource.prefab_layers gives complete composition order; no automatic binding.',
 'assets.bind-screen':'target=bundle ID; args={slot:berry_pouch_bg|berry_pouch_sprite|bag_bg|bag_sprite|item_pc_bg|storage_bg|storage_pattern|storage_panel|battle_textbox|evolution_bg|storage_wallpaper_<forest|city|desert|savanna|crag|volcano|snow|cave|beach|seafloor|river|sky|stars|pokecenter|tiles|simple>|mail_<orange|harbor|glitter|mech|wood|wave|bead|shadow|tropic|dream|fab|retro>|move_bg_0..move_bg_26,prefabs:[ordered prefab IDs] or null}. Bind editable screen art, or restore native. Full backgrounds are 15x10 metatiles; pouch/bag sprites are 4x4; storage_pattern is 2x2 and storage_panel is 4x1; move backgrounds are 15x7. IDs follow assets/move_anim_bgs.json; 0 is a no-background sentinel in the animation player. Storage wallpaper planes are10x9(160x144) and selected by the box wallpaper index; a global storage_bg override retains priority. Mail stationery is 15x10 with its original transparent border; message, sender, icon and gender backdrop keep their existing layout. One global owner per slot.',
 'assets.copy-title':'target=new bundle ID; args={slot:box|logo|field|copyright,name?:label}. Lossless native 256x160 title layer as editable 16x10 metatile prefabs. Logo uses ordered source_resource.prefab_layers to retain 8-bit colors; other slots use title_layer. Copies art only, does not bind the title screen.',
 'assets.copy-window':'target=new bundle ID; args={slot:standard|dialogue|signpost|user_1..user_10,name?:label}. Copy native window frame pixels and palette losslessly; does not bind automatically.',
 'assets.bind-window':'target=bundle ID; args={slot:standard|dialogue|signpost|user_1..user_10,sprite:sprite ID or null}. Bind window frame or restore native. Fixed native dimensions, one frame, one global owner per slot.',
 'assets.metatile-properties':'target=bundle ID; args={metatiles:[existing IDs],changes:{layer?:0|1|2,collision?:0..3,elevation?:0..15,behavior?:0..511}}. Change only selected property fields; preserve pixels, tile quadrants/flips, prefabs, animation and unselected metatiles. Layer0 Normal and2 Split put top quadrants over field actors; layer1 Covered puts both halves behind actors. Re-mount maps to update owned snapshots.',
 'assets.tile-animation':'target=bundle ID; args={tile,enabled?:true,frames?:2..64 (only initial creation; existing count must match),period?:1..3600 game ticks,phase?:0..period-1}. Complete cycle <=65535 ticks. Clone initial static pixels; retiming preserves current frames. enabled:false accepts frame?:0-based to keep as static. Use assets.paint-tile-frame to refine. Mounted maps keep snapshots; map.mount again to update them.',
 'assets.paint-tile-frame':'target=bundle ID; args={tile,frame:0-based,color:0..15,points:[[x,y],...] or rect:[l,t,r,b]}. Paint one8x8 static/animated tile frame with bounds checks and preserve all others. Map frames use the tile palette_index and normal mount palette allocation.',
 'assets.copy-door':'target=new bundle ID; args={map:source map ID,block:raw door block,above?:raw block above,name?:label}. Read the actual map first. Losslessly copy a native door and three opening frames into multi-palette tile/metatile/prefab art. Double-height doors require above. The closed prefab has its own local animation binding; native maps remain unchanged. Mount the bundle and stamp closed, then author the warp separately.',
 'assets.bind-door':'target=bundle ID; args={metatile:local door metatile ID,frames:[prefab0,prefab1,prefab2] or null,sliding:boolean}. Binds local three-frame 1x1 or 1x2 door art (flat bottom-layer quarters and consistent quarter palettes), or unbinds. Sliding selects the door sound; motion is painted in the frames. Target behavior must be105. Map snapshots update only when remounted.',
 'assets.copy-tileset-animation':'target=new bundle ID; args={slot:tileset/name,name?:label}. Use describe tileset_animation_slots. Copy all native map-animation indexed frames; palette is a representative preview only. Runtime retains native map palette banks and cadence.',
 'assets.bind-tileset-animation':'target=bundle ID; args={slot:tileset/name,sprite:sprite ID or null}. Bind exact original frame dimensions/count, or restore native. Global across maps using this tileset; save and build. Bundle palette/FPS only affect editor preview, not map palette/cadence.',
 'assets.paint-sprite':'target=bundle ID; args={sprite,frame:0-based,color:0..15,points:[[x,y],...] or rect:[left,top,right,bottom]}. Edit indexed pixels in one existing sprite frame, preserve other pixels/frames/bindings; pending drafts supported.',
 'assets.copy-player':'target=new bundle ID; args={slot:walk|surf|field_move|walk_female|surf_female|field_move_female,name?:label}. Copy native player sheet losslessly into editable 16x32 frames. Does not bind automatically.',
 'assets.bind-player':'target=bundle ID; args={slot:walk|surf|field_move|walk_female|surf_female|field_move_female,sprite:sprite ID or null}. Bind player art, or restore native art by removing this binding. Requires 16x32 frames: walk 9, surf 3, field_move 5. Preserve native frame order. One global binding per slot; save and build to apply.',
 'world.location':'target=region ID; args={value:{id,name,x,y,width,height,kind:city|route|landmark,maps:[map IDs],fly?:{map:bound map ID,x:tile X,y:tile Y}},replace?:false}. Append one atlas location while preserving all other cells and locations. Existing location IDs require replace=true, which may move the location between regions. Pending maps in this proposal may be bound.',
 'world.paint':'target=region ID; args={material:0..4,points:[[x,y],...] or rect:[left,top,right,bottom]}. Paint only specified 20x15 world-map cells; preserve other cells and every location. Palette: water, land, sand, forest/mountain, snow.',
 'world.region':'target=region ID; args={name,fill?:0..4}. Create a 20x15 region with uniform fill (default land), or rename an existing region without changing cells/locations; fill is only valid for a new region.',
 'world.replace':'target=overview; args={value:complete player world-map document}. Prefer world.region/world.location/world.paint for partial changes. Read world-maps:overview first and preserve unrelated regions and protected native fly locations. Replace 20x15 palette cells, regions and named locations with map bindings. Maps created earlier in the same proposal may be bound. Atomic version checking and rollback apply.',
 'ferry.port':'target=port ID0..126; args={changes:{name?,map?,x?,y?}}. Existing0..10 identities preserved; create new11..126 with all4 fields. Names1..14 English chars/80px, native8..10 keep name:null. Final landing passability, pending map dependency, migration/version/rollback guarded. New ports use authored ferry.route and script.ferry; native ticket menus unchanged.',
 'ferry.route':'target=originID:destinationID, e.g.11:12; args={eastbound:bool,number:1..99,requirements?:[condition]}. All conditions must hold: {kind:"flag",flag:"FLAG_NAME",value:bool}, {kind:"var",var:"VAR_NAME",op:"eq"|"ne"|"lt"|"le"|"gt"|"ge",value:0..65535}, {kind:"item",item:"ITEM_NAME",count:1..999}. At most16, empty/omitted means unrestricted. Items are checked, not consumed. Conditions hide destinations in script.ferry menus and are rechecked before any configured crossing. Create/edit one directed route between existing or same-batch ports/items; return route is independent. Native ticket menu rows remain separate.',
 'script.ferry':'target=new object script label; args={origin:port ID,question:text label,cancel:text label}. Show authored outgoing routes with scroll/cancel, cross to selected port, release control. No routes yields EXIT only. Bind to a captain via npc.create/npc.bind-script. Create return route and captain separately.',
 'heal.location':'target=heal location suffix ID, new IDs start STUDIO_; args={value:{map:outdoor map,x,y,center:respawn map,respawn:[x,y],healer:NPC local_id}}. Create/edit heal and whiteout destinations. Stable native IDs, passable landings, unique center and healer existence checked against final same-batch maps/events. Activate separately with heal.activate or setrespawn HEAL_LOCATION_ID in a lifecycle/script.',
 'heal.activate':'target=center map; args={location:heal suffix ID}. Create a short map script and bind on_transition to arm this heal point on entry. Existing different entry hooks are protected; edit their setrespawn explicitly. Can use pending maps, healer NPCs and heal definitions in one batch.',
 'audio.bind':'target=native MUS_/SE_ name from audio catalog; args={source:authored MUS_STUDIO_/SE_STUDIO_ name or null to restore original}. Globally replace samples while retaining native identity, player, priority and volume. Music/effect kinds must match. Supports same-batch import/edit, reversible drafts and atomic save.',
 'audio.replace':'target=existing MUS_STUDIO_NAME or SE_STUDIO_NAME; args={wav_base64?:replacement PCM WAV,loop_start_frame?:sample frame,revision?:expected source revision}. Preserve numeric ID, name and kind; omitted WAV keeps current draft samples. Uses revision and same-batch atomic save.',
 'audio.edit':'target=existing or same-batch imported authored audio; args={start_frame?:0,end_frame?:frame count,loop_start_frame?:post-trim sample frame,gain_percent?:100 (integer 0..400),fade_in_frames?:0,fade_out_frames?:0,revision?:expected source revision}. Trim [start,end), then apply gain and linear fades on complete PCM frames; fade lengths are integer 0..post-trim frame count, may overlap multiplicatively, with zero at the outer endpoint (one-frame fade silences that endpoint). Saturate PCM limits; preserve channels/rate and stable identity. Default BGM loop shifts with start; if removed, explicitly choose a new final-relative loop point. SFX loop must stay zero.',
 'audio.import':'target=MUS_STUDIO_NAME or SE_STUDIO_NAME; args={kind:bgm|sfx,wav_base64:PCM WAV base64,loop_start_frame?:0}. New audio only, maximum 2 MiB each. Creates a reversible draft; saving registers the resource for map.settings and script commands. Music loops from loop_start_frame to EOF. Existing names cannot be overwritten.',
 'script.condition':'target=new script label; args={condition:{kind:flag,name:FLAG_...} or {kind:variable,name:VAR_...,value:0..65535},matched:text label,otherwise:text label}. Use replace:true to revise an existing condition template without rebinding. Branch on current saved story state when interacting; bind via npc.create/npc.bind-script or event.create.',
 'script.choice':'target=new script label; args={question:text label,yes:text label,no:text label}. Ask a yes/no question, then display the corresponding response. Cancel uses the no branch. To revise an existing choice template at the same target, use replace:true; NPC/event bindings remain. Optional yes_actions/no_actions arrays (max 32) run after the response: {kind:setvar,name:VAR_...,value:0..65535} or {kind:setflag|clearflag,name:FLAG_...}. Texts can be created earlier in this proposal; bind using npc.create or npc.bind-script.',
 'script.menu':'target=new script label; args={menu:numeric menu ID,responses:[text labels in option order],cancel:text label}. Generates one branch per multichoice option plus B-cancel handling and control release. Menu/texts may be created earlier in the proposal. Bind via npc.bind-script or npc.create.',
 'script.trade':'target=new script label; args={trade:existing or earlier-created numeric trade ID,question:text label,thanks:text label,after:text label,declined:text label,wrong:text label}. One-time NPC exchange with yes/no, party selection, cancellation and requested-species validation. Bind using npc.bind-script or npc.create. Texts may be created earlier in the same proposal.',
 'script.mon-gift':'target=new script label; args={species:species ID,level:1..100,held_item?:item ID default NONE,received:text label,boxed:text label,after:text label,full:text label}. One-time Pokémon gift. Success goes to party or PC with distinct text; all-full leaves the claim flag unset for retry. Species/items/texts may be new in the same proposal. Bind with npc.create or npc.bind-script.',
 'script.gift':'target=new script label; args={item:item ID,quantity:1..99,received:text label,after:text label,full:text label}. One-time gift with success, already-received and bag-full branches. Generated persistent flag is set only after additem succeeds. Items/texts may be created earlier in the proposal; bind via npc.bind-script or npc.create.',
 'encounters.replace':'target=map ID; args={value:{rate,mons:[{species,min_level,max_level}],water?:{rate,mons},fishing?:{rate,mons},rock_smash?:{rate,mons}}}. Create or replace encounter tables; land uses 12 slots (or [] with rate 0), water/rock_smash 5, fishing 10. Can reference maps and species created earlier in the proposal.',
 'region.place':'target=existing or same-batch new map ID; args={region:existing region ID,x:integer -10000..10000,y:integer -10000..10000}. Place or move one map in the region overview without creating or changing runtime links/warps. Preserve other map positions and regions. Read regions:overview first; all maps in the final group need one region membership.',
 'region.connect':'target=source map ID; args={target:destination map ID,direction:up|down|left|right,offset?:integer,bidirectional?:true,align?:true,replace?:false}. Connect existing maps or maps created earlier in the proposal; by default create reciprocal links and align destination in region overview. Existing directional links require explicit replace=true.',
 'map.create':'target=new map ID; args={template:existing native map ID,width,height,fill:raw_u16_block,kind?:tiles|cave}. For an independent semantic cave use kind=cave, a Custom_ ID and width/height; omit template/fill or set template=MtMoon_1F. Then cave.paint/cave.terraces/cave.resize and custom mounts edit its own source grid. Creates an empty map using template materials; later map.paint/map.resize/map.stamp in this proposal may edit it. Later npc.create may populate this map in the same proposal; save maps, scripts and NPCs together. Use region.connect after creating maps to connect them in the same proposal.',
 'growth.replace':'target=existing species ID or species created earlier in this proposal; args={value:{rate,learnset:[{level,move}],evolutions:[{kind,param,to}],machines:[1..58],egg_moves?:[move IDs],tutors?:[tutor IDs from choices.tutor]}}. Replace progression lists; egg_moves supports empty to clear, no duplicates/NONE, and same-batch new moves. Evolution item parameters may reference items created earlier in this proposal (ITEM_<name>). Omission preserves existing egg moves and tutor compatibility; empty tutors clears all tutor compatibility. Save growth, TM bitmap and egg moves atomically.',
 'species.create':'target=new uppercase species ID; args={template:existing species index or name,changes?:base stat fields}. Copies linked growth, dex and native art on save. changes.abilities can reference an ability.create earlier in this proposal. front_sprite/back_sprite/icon_sprite/footprint_sprite may bind compatible sprites from an assets.replace earlier in this proposal. A trainer.create or trainer.party later in this proposal may reference the new species. New species mechanics and custom artwork require runtime verification.',
 'new-game.configure':'target=overview; args=complete new-game settings read from new-game:overview. Configure enabled, intro(native|skip), identity(name/rival/female), spawn(map/x/y/facing), money, coins, party(species/level/moves/held_item), bag and pc_items(item/quantity), optional storage_boxes=[14 ordered {name:1..8 game-font chars,wallpaper:0..15}], optional story={flags:[{name,value:bool}],vars:[{name,value:u16}]}. Read choices for native identifiers; custom names use FLAG_STUDIO_*/VAR_STUDIO_*. Only persistent story state is allowed, applied before birth-map entry scripts. Preserve existing story and storage_boxes when editing. Box defaults apply only to NEW GAME, leaving saved boxes intact. Applies only when starting a NEW GAME; never patches saved player state. Empty moves derive the level moveset; TM/berry cases auto-added. Birth tile must be walkable and not occupied by an NPC. May reference same-batch maps/species/moves/items.',
 'chat.group':'target=stable uppercase group ID; args={name,words:[phrases],availability:always|seen|league|national|hidden,hidden_words:[zero-based indices]}. Create or replace a group; preserve existing word order/count, edit text in place or append, hide instead of delete. Old mail phrase aliases are preserved on save. Native species word filters retain original identities; move-name labels are independent.',
 'item.create':'target=new uppercase item ID; args={template:existing item index or name,changes?:fields except name and behavior}. Copies an item and icon, retaining its behavior template. Custom items have independent inventory identity. TM/HM items accept changes.machine_compatibility={mode:template|list,species:[species IDs]}; template with [] inherits native machine compatibility; list permits only listed species, including [] for none. May reference same-batch species. Update description (at most 3 lines) when changing effects, so displayed text matches behavior. New mechanics require runtime verification.',
 'ability.create':'target=new uppercase ability ID; args={value:{display:1–12 characters,description:1–32 characters,on_entry:[{stat:attack|defense|speed|sp_atk|sp_def|accuracy|evasion,stages:nonzero -6..6}],on_turn_end?:[{stat,stages}],on_damage_taken?:[{stat,stages}],on_damage_dealt?:[{stat,stages}],entry_heal_percent?:integer 0..100,turn_end_heal_percent?:integer 0..100,damage_taken_heal_percent?:integer 0..100,damage_dealt_heal_percent?:integer 0..100}}. Changes affect the bearer at the configured trigger; each of the four lists allows 0–7 distinct stats. At least one trigger list must be nonempty, any healing percent positive, or damage_rules nonempty. Healing occurs at its corresponding trigger, after stat changes, floors max HP times percent/100 with minimum one, capped at missing HP, never revives. Use record.patch with path=[] to add on_turn_end to an existing definition. Create before assigning species abilities with record.patch. Native identities cannot be overwritten. Optional damage_rules:[{direction:outgoing|incoming,move_type:ANY|TYPE_FIRE etc,category:any|physical|special,hp_at_most_percent:1..100,multiplier_percent:1..400 except100}], maximum8. Ordinary formula damage and FUTURE_SIGHT-effect stored base damage, bearer HP condition, ordered integer scaling. Delayed rules are checked at casting before screens/Helping Hand and frozen in the snapshot; landing never reapplies rules or rechecks HP/abilities. Ordinary immunity and fixed damage unchanged; native delayed attacks keep their typeless calculation. Can be used alone with on_entry:[]. on_damage_taken/on_damage_dealt change the living bearer after each immediate or FUTURE_SIGHT-effect delayed hit that reduces target body HP (target hook then attacker hook); no trigger on substitute damage, miss, immunity, protection, zero actual HP loss or indirect damage. Surviving clamps precede hooks, no revival; damage-dealt may trigger on a KO if attacker lives. Multi-hit triggers each real body hit, fixed damage included. Optional damage_taken_filter/damage_dealt_filter require the corresponding nonempty on_damage list or positive damage_taken_heal_percent/damage_dealt_heal_percent and the full object {chance_percent:1..100,contact:any|contact|non_contact,move_type:ANY|TYPE_NORMAL etc,category:any|physical|special,hp_at_most_percent:1..100}. All filters conjunctive, HP is living bearer after hit/contact reactions; matching chance<100 draws once per hit and rolls below the percent; unmatched filters and chance100 draw no extra RNG. Omitted filter means unconditional. These are self stat changes and self healing, not arbitrary callbacks. FUTURE_SIGHT-effect aliases dispatch on landing, not casting; source/target are current occupants of the stored positions. Separate HP paths (confusion, residual, recoil, hazards, Pain Split) are not covered.',
 'prizes.replace':'target=existing prize-room map; args={mons:{SPECIES:{coins:1..9999,level:1..100}},tms:{ITEM:coins},items:{ITEM:coins},order:{mons:[IDs],tms:[IDs],items:[IDs]}}. Replace/reorder up to 7 prizes per counter (empty allowed). Order must match keys exactly. Existing or earlier same-group new map; bind clerks using npc.bind-prize. Saved and earlier same-batch species/items supported. Displayed prices and redemption read the same saved data.',
 'move.create':'target=new uppercase move ID; args={template:existing move index or name,changes?:move fields except name}. Clones data, original description and animation binding; appends a numeric ID without renumbering existing moves. changes.display is an optional display-only name (up to 12 native-font characters and 72 pixels; empty keeps original spelling); references and animations continue using the immutable name ID. New moves do not inherit a template display-name override. changes.description is optional text with up to 4 lines, each at most 108 pixels in the native font; empty string explicitly clears it. Description is editable in the move record and used by summary/forget/relearn screens; keep text consistent with mechanics. Authored stat changes use effect=EFFECT_STUDIO_STAT, stat_change={stat:attack|defense|speed|sp_atk|sp_def|accuracy|evasion,stages:nonzero -6..6} or ordered array of 1..7 such objects with distinct stats, power=0, secondary_effect_chance=0. target=16 and target_user=true affects self; target=0 or 8 and target_user=false lowers selected/all foes (negative stages). Other new mechanics require runtime implementation and verification.',
 'script.trainer':'target=new script label; args={trainer:trainer ID,intro:text label,defeat:text label,after:text label,not_enough?:text label (required for doubles)}. Creates a trainer battle interaction matching the trainer double_battle flag; previously defeated trainer uses after text without rematching. Referenced trainer/texts may be created earlier in the proposal. Bind with npc.bind-script or npc.create.',
 'species.bind-art':'target=species record index or ID; args={slot:front|back|icon|footprint,asset:tileset ID,sprite:sprite ID}. Binds native or authored species art, preserving identity/stats/growth/dex. Front/back require 64x64 one frame; icon 32x32 one or two frames; footprint 16x16 one frame (index 0 transparent, all other pixels monochrome ink). Saved or pending assets allowed. Use asset:null to restore the original/template image for this slot. An explicit Unown binding overrides every letter.',
 'item.bind-art':'target=item record index or ID; args={asset:tileset ID,sprite:sprite ID}. Bind a 24x24 single-frame icon from saved assets or earlier assets.replace. Native item identity and behavior are preserved.',
 'trainer.bind-art':'target=trainer record index or ID; args={asset:tileset ID,sprite:sprite ID}. Bind a 64x64 single-frame portrait from saved assets or earlier assets.replace; preserves party and identity.',
 'trainer.create':'target=new unique trainer ID (letters, digits, underscore; starts with letter or underscore); args={template:existing trainer record index or ID,name?:display name (1–30 characters),party?:1–6 members}. Clone an existing trainer without modifying it; produces a new reviewable record.',
 'trainer.party':'target=trainer record index; args={party:[{species,level:1..100,iv:0..255,moves:[],held_item?:item name (NONE to clear)}]}. Replace/reorder 1–6 members; 0–4 distinct moves per member, empty moves use level-up moves. Keeps trainer identity. Held items are distinct from the trainer bag items; saved and same-batch authored items supported. Existing held_item uses record.patch path=[party,index,held_item].',
 'starter.configure':'target=native choice slot 0 (Bulbasaur ball), 1 (Squirtle ball), 2 (Charmander ball); args={species:existing species,level:1..100,prompt:complete confirmation text}. Changes the player gift and confirmation together using existing object script/text drafts. Initial moves follow the species level learnset. Rival parties/choice slots are preserved and must be edited independently when requested. Refuses rewritten unrecognizable ball scripts.',
 'mail.create':'target=unused numeric ID 0..254; args={words:[nine text segments, each at most 16 characters]}. Create a mail template before binding trades mail_num in the same batch. Trade held_item must be stationery. Existing templates use record.patch trade-mail:ID; custom templates 1+ support record.remove after references are migrated.',
 'menu.create':'target=unused numeric ID 0..255; args={name:unique MULTICHOICE_NAME,items:[1..12 option texts]}. Creates a script multichoice list; existing lists and branch indices are preserved. Existing text edits use record.patch menus:ID. Bind via script.program multichoice; VAR_RESULT is zero-based selection or 127 on B cancellation.',
 'trade.create':'target=new numeric trade ID (0..65535); args={template:existing numeric trade ID,name:unique INGAME_TRADE_CUSTOM label,changes?:{species,requested_species,nickname,ot_name,held_item,ivs,ability_num,...}}. Append without renumbering. Use numeric target in NPC script setvar VAR_0x8004 before existing trade specials. Does not bind an NPC automatically.',
 'shop.remove':'target=map ID; args={label:inventory label}. Remove an unused shop inventory. Remaining script references, NPC mart labels and default stock prevent deletion. Script replacement/removal may be included in the same batch; references are checked against the final batch.',
 'shop.stock':'target=map ID; args={label:inventory label,items:[item IDs]}. Create or replace a map-local pokemart inventory, 1..64 distinct non-NONE items. Preserve unrelated lists and events; sync legacy default stock if it matched the replaced list. Bind via a script.program using pokemart label and npc.bind-script. Pending items created earlier in the batch are accepted.',
 'npc.identify':'target=map name; args={}. Explicitly add missing NPC local_id/object_id fields without reordering or changing effective runtime IDs. Missing names use LOCALID_STUDIO_NATIVE_<object_id> (collision suffix _2 etc). Preserve named/retired objects. Preview the returned identities before later npc.update/bind-ow/bind-script operations; save identities before deleting previously unnamed NPCs.',
 'npc.bind-ow':'target=map name; args={local_id:existing NPC label,asset:tileset id,sprite:sprite id}. Binds an OW up to 128x128 with one static frame or nine walking frames from saved assets or an earlier assets.replace operation; frame order down/up/left idle, down steps, up steps, left steps. Right is mirrored.',
 'npc.remove':'target=map name; args={local_id:existing saved or pending NPC label}. Pending-only cancellation checks saved/pending object references, preserves sibling IDs/edits, and does not retire uncommitted identities or delete scripts/art; handle references before cancellation. Saved removal retains guarded retirement. Remove an NPC after reference checks, preserve surviving object IDs and retire removed name/number. Keeps shared script/text records. Referenced or engine-driven NPCs report their references and require those to be handled first.',
 'npc.update':'target=map name; args={local_id:existing NPC label,changes:{graphics_id?,movement_type?,movement_range_x?,movement_range_y?,x?,y?,elevation?,flag?}}. Known sprite and supported FACE_*, LOOK_AROUND, ROTATE_CLOCKWISE/COUNTERCLOCKWISE, WANDER_AROUND/WANDER_UP_AND_DOWN/DOWN_AND_UP/LEFT_AND_RIGHT/RIGHT_AND_LEFT, WALK_UP_AND_DOWN/DOWN_AND_UP/LEFT_AND_RIGHT/RIGHT_AND_LEFT, or WALK_SEQUENCE_ followed by a permutation of UP_RIGHT_DOWN_LEFT (all prefixed MOVEMENT_TYPE_); movement ranges are 0..255 (0 means no radius limit on that axis); flag is 0 or a FLAG_ name: when set, this NPC is hidden on map entry/reload; keeps identity and script binding.',
 'warp.remove':'target=saved map name; args={index:existing warp index,replacement?:another original warp index in this map}. Remove one warp and reindex incoming event links in a single group. Replacement is required when another entrance points to the deleted warp. Script/engine map references require manual handling first. Save every returned draft together.',
 'warp.connect':'target=source map; args={destination:other map,x,y,dest_x,dest_y,elevation?:0..15,dest_elevation?:0..15}. Append reciprocal warps without renumbering existing ones. Both maps may be created earlier in this proposal. Paint suitable door/ladder/warp metatiles at both ends; event rows alone do not change terrain behavior.',
 'hidden-item.create':'target=map name; args={id:new stable pickup identifier,item:item name,x,y,quantity?:1..99,underfoot?:false}. Create a hidden pickup with an automatically generated persistent collection flag. Deleted identifiers cannot be reused.',
 'hidden-item.update':'target=map name; args={index:background event index,changes:{item?,x?,y?,quantity?,underfoot?}}. Preserve the collection flag; updating loot does not reset already collected saves.',
 'event.remove':'target=map name; args={group:bg_events|coord_events,index:current index}. Delete a saved sign, step trigger, or hidden item; preserve shared scripts/texts and retire hidden-item collection flags. Save other edits to the same group first; remaining events must be unchanged and in order. NPCs and warps use their dedicated removal tools.',
 'event.update':'target=map name; args={group:bg_events|coord_events,index:existing index,changes:{x?,y?,script?,elevation?,var?,var_value?}}. Rebind supported signs/triggers or edit conditions/position without changing indices. Explicit script rebinding opts native events into the authored object-script executor. Cannot edit hidden items or unrelated event types.',
 'event.create':'target=map name; args={kind:sign|trigger,x,y,script,elevation?:0..15,var?:VAR_ name,var_value?:decimal text}. Append an authored background interaction or step trigger, preserving indices. Script may be created earlier in the proposal. Trigger conditions default to always; sign runs on facing A interaction.',
 'npc.create':'target=map name; args={local_id:new unique label,graphics_id:existing OBJ_EVENT_GFX_ name,x,y,script:runnable saved or pending script label,movement_type?:supported type listed under npc.update,movement_range_x?:0..255,movement_range_y?:0..255,elevation?:0..15,flag?:0 or FLAG_ name}. Supports OW from saved or current pending pixel bundles. Appends an NPC with an automatically allocated immutable object_id, without renumbering existing objects; protects blocked terrain and exits.',
 'script.rename-label':'target=entry label or scripts/map-scripts/trigger-scripts:entry label; args={old:existing non-entry branch,new:unique new label}. Requires studio_flow. Renames a branch and its local goto/call/conditional/trainer post-battle references. External references block saving; handle and save them first.',
 'script.program':'target=entry label or scripts/map-scripts/trigger-scripts:entry label; args={stmts:{label:[[opcode,[string operands]],...]},replace?:true}. Create or replace a runnable structural object, map-lifecycle or coordinate-trigger script. The entry label must remain; unreferenced branches may be removed, while persisted event/script/engine references block deletion with their locations. Remove external references and save before deleting the branch. Each label ends with end/return/goto. Use the script_commands catalog from record data for interpreter-supported commands and observed argument forms. Currency commands accept u32 decimal/hex amounts or existing VAR_ values, with optional ignore byte (0/FALSE executes, nonzero/TRUE ignores). Text and branch references must exist or be created in the same batch.',
 'script.dialogue':'target=new unique script label; args={text:existing text label or a text.create earlier in this proposal}. Creates lock/faceplayer/msgbox/release/end dialogue.',
 'npc.bind-prize':'target=map; args={local_id:NPC label,kind:mons|tms|items|null}. Explicitly replace NPC interaction with its map prize counter; null restores original script behavior. Requires saved or same-group prizes.replace. Keeps NPC/script identity; original trainer sight is suppressed only while bound.',
 'npc.bind-script':'target=map name; args={local_id:existing NPC local_id OR index:zero-based object index,script:runnable script label,sight?:0..15 for authored trainer scripts (0=talk only)}. Replaces that NPC interaction; does not create or remove NPCs.',
 'text.create':'target=new unique text label; args={value:dialogue string}. Creates a reviewable draft, never overwrites an existing label.',
 'animation.program':'target=existing animation ID or a new move ID created earlier in this proposal/context; args={enabled:bool,entry:label,labels:{label:[[command,arg,...],...]},template?:saved fallback animation ID}. New owner and program are promoted and saved together; the new move selects its own animation and retains its prior template as fallback. Read the full record and choices first. Edits isolate all branches from shared native labels. enabled:false restores the native/template program. Every branch ends explicitly; cyclic/recursive labels rejected. Only current engine command/template/task catalog is supported; no new Rust callbacks. For a new move, run move.create first with an existing template, then animation.program on that new move ID; do not try to select the unknown own-animation ID inside move.create.changes. Preserve template metadata when refining an existing pending program. Preserve unrelated commands; preview/apply/save and rebuild before runtime verification.',
 'movement.replace':'target=common/Label or MapName/Label; args={steps:[movement instruction,...,step_end]}. Create or edit a 1–256 instruction movement sequence. Read movements choices.actions for supported instructions. Invoke from script.program using applymovement [object ID,label] and waitmovement [object ID]. Map-scoped sequences override global labels on that map; movement and related script changes save as one atomic group.',
 'script.rename':'target=scripts/map-scripts/trigger-scripts:saved entry; args={name:new entry}. Rename the entry and owned branches, update static script calls, NPC/events and map hooks/conditions as an atomic reviewed group. Preserves current drafts. Engine or unsupported remaining references block the proposal. Destination labels must be unused.',
 'text.rename':'target=saved text label; args={name:new label}. Renames the text and updates known text operands in all three script tables as an atomic reviewed group. Preserves current drafts. Engine/unsupported remaining references block the proposal; destination must be unused.',
 'record.remove':'target=abilities:custom-ID (retire after species references are migrated; old party identities retain their behavior), species:authored-species-ID/index (retire with stable identity and legacy art/growth preserved), moves:authored-move-ID/index (retire with stable IDs and legacy animation preserved), items:authored-item-ID/index (retire without renumbering; original item art retained for old saves), texts|scripts|map-scripts|trigger-scripts:label, movements:common/Label or movements:MapName/Label, trainers:ID/index, trades:authored-numeric-ID (9+), menus:authored-numeric-ID (65+), trade-mail:authored-numeric-ID (1..254), maps:authored-map-name, assets:bundle-id, audio:MUS_STUDIO_NAME/SE_STUDIO_NAME, ferry-ports:custom-ID11..126 or ferry-routes:origin:destination; args={}. Ferry port deletion protects native IDs, requires final route/typed script migration and permanently reserves the deleted ID; directed route removal leaves reverse edges independent. Authored audio removal checks final map/script/species references, deletes the WAV and reserves its name/numeric ID permanently. Movement removal conservatively rejects any surviving same-label script/data/engine reference, even when another scope has that label. Unused saved pixel bundles may be deleted; internal player, battle-background, window, title and intro bindings must first be explicitly unbound and saved. Asset deletion considers same-batch replacement records for item icons, species art, trainer portraits, NPC events and map mounts; all replacements save before deletion. Delete a saved symbolic record and its script branches, or retire a trainer without shifting indices or reusing its identity. Preview and save reject remaining references in scripts, events, data or engine code. Authored map deletion checks incoming connections/warps/scripts/engine references and removes owned layout, settings, encounters, movements, map hooks and region bindings; native/generated maps are protected. May remove an unused script and its texts together; shared records remain protected. Same-batch final edits are considered; source revisions and atomic rollback apply.',
 'record.patch':'target=table:id; args={path:[field,index,...],value:...}. Tables include field-animation:overview (typed numeric global field-move timing/window settings; read choices.fields for ranges/defaults; outdoor_top<=outdoor_center<outdoor_bottom, indoor_top<indoor_bottom; zero scroll/hold/toss allowed, movement/open/close speeds positive; preserve callbacks/party selection), ferry-menu:overview (path=["other"] or ["exit"], static shared ferry captions,1..14 English characters,80-pixel maximum; preserves native page/cancel meanings), typechart (attack type ID; path=[defense type ID], value=0|5|10|20 for 0x|0.5x|1x|2x), scripts (NPC), map-scripts (map lifecycle), trigger-scripts (coordinate/background triggers). Script edits preserve opcodes and structure; edit operands only. Existing typed fields only; path=[] replaces the root value with the same shape (use for dialogue strings).',
 'map.smart-path':'target=map name; args={tiles:[nine valid metatile IDs in 3x3 row-major order],points:[[x,y],...] or rect:[left,top,right,bottom]}. Porymap-style 2x2 path cores with four-neighbor edge repair, using the editor smart path algorithm. Keeps existing collision/elevation, rejects affected event cells. No dedicated concave corners: use map.paint for pond/path terrain.',
 'map.paint':'target=map name; args={brush:grass|path|pond|forest,points:[[x,y],...]} or {brush,rect:[left,top,right,bottom]}.',
 'cave.resize':'target=cave source map; args={width,height,fill?:# or floor character}. Preserve top-left terrain, props, upper layers and all event coordinates. Well requires width>=18,height>=16, dimensions<=255 and area<=16384. Reject event cropping and material-budget overflow.',
 'cave.border':'target=cave source map; args={width,height,terrain:[rows]}. Periodic semantic border, 1..8 cells each dimension. Characters: # lower rock, H raised rock, ~ water, - dark void, . , : ; s p floor variants. Flat southern banks and periodic wrap seams use the same water components as in-map terrain. The border is blocked and regenerated with cave materials.',
 'map.set-conditions':'target=map name; args={tag:on_frame|on_warp_into_map,rows:[{var,value,script}]} or {tag,source:native condition-table label}. Ordered equality checks, first match runs. Operands are VAR_ names or integer strings 0..65535. Targets are runnable root scripts, including same-batch creations. Empty rows disable matching. Frame scripts should change their condition if intended to run once.',
 'map.bind-script':'target=map name; args={tag:on_transition|on_load|on_resume|on_return_to_field,script:root script label or null to unbind}. Bind a runnable object or map script, including scripts/maps created earlier or later in the same proposal. Use short state-update scripts for direct lifecycle hooks; conditional on_frame/on_warp_into_map tables are preserved.',
 'map.border':'target=map name; args={width,height,blocks:[raw_u16,...]}. Set a repeating outside-map border pattern, width/height 1..255, at most 16384 cells; row-major cells preserve collision and elevation. Ordinary tile maps only.',
 'map.shift':'target=saved map name; args={dx,dy} integers -10000..10000. Cyclically shift all raw tiles including collision/elevation and every in-bounds NPC/warp/trigger/background event. Off-map sentinels remain. Save the returned map and event drafts together. Save event/size edits first. Fixed-anchor cave source documents are not supported; script coordinates and map-connection offsets are unchanged.',
 'map.trim-materials':'target=authored ordinary map; args={keep?:native metatile IDs} trims unused secondary/tile tails preserving native IDs and animation slots; {restore:true} restores full source if mounts still fit. Checks map/border/terrain recipes and reachable pending scripts; opaque native specials/layout changes rejected. Applies undoable map draft; no source files modified.',
 'map.tileset':'target=map name; args={source:native map ID,mapping:{old_metatile_id:new_metatile_id}}. Explicitly map every used tile including outside border. Preserve collision/elevation/events; choose target metatiles with suitable door/water/grass behavior. Replaces the native materials and consumes/removes mounted extensions after remapping. Cave source documents excluded.',
 'map.settings':'target=map name; args={changes:{map_type?,battle_scene?,music?,allow_running?,allow_cycling?}}. Independent header settings; choose supported enum/music values from map-settings record choices. May target a map created earlier in this proposal.',
 'map.resize':'target=map name; args={width,height,fill:raw_u16_block}. Events cannot be cropped.',
 'map.maze':'target=map name; args={rect:[left,top,right,bottom],seed:0..4294967295,brush:forest|walls,floor:walkable metatile ID,tiles?:[nine valid metatile IDs]}. Creates reproducible connected maze inside rectangle, preserving outside cells and rejecting events. Forest needs 10x11 cells including roots; walls need 10x10 and a complete 3x3 tiles selection. Does not add warps.',
 'map.building':'target=map name; args={prefab:existing complete building prefab name,rect:[left,top,right,bottom]}. Stretch a single-door building with the same native-pixel rules as the editor. Preserves doorway and source collision/elevation. Rectangle must fit the full source building and avoid every event. Does not create a warp; use warp.connect separately.',
 'map.stamp':'target=map name; args={prefab:existing prefab name or mounted asset-id:prefab-id,x,y}.',
 'map.palette':'target=map; args={bank:0..12,colors:{index1..15:#RRGGBB}} patches native palette colors for this map only; or {restore:true,bank?:0..12} restores bank/all. Index0 remains transparent. Preserve map geometry/events, source cave grids, custom owned snapshots and unrelated colors. Custom allocation respects overridden banks. Save/build for runtime; pixels/indexed native animation cadence remain unchanged.',
 'map.unmount':'target=map ID; args={asset:mounted bundle ID}. Remove an unused snapshot from ordinary maps or semantic caves. Refuse live grid/border/source placements; replace or clear those first. Keep library asset, other mounts and map metadata. Remaining numeric references are remapped including borders. Supports pending drafts and atomic save.',
 'map.mount':'target=map name; args={asset:tileset id}. Mount a saved tileset or one created earlier in this proposal. Semantic caves keep a named snapshot in source_document; map.stamp supports mounted asset:prefab there without replacing terrain.',
 'cave.stamp':'target=semantic cave map; args={prefab:mounted asset:prefab,mode:points|rect|fill,points:[[originX,originY],...] or rect:[l,t,r,b] or start:[x,y],global?:bool (fill only)}. Points place whole footprints or skip invalid origins. Rect/fill tile and clip the named stencil, leaving nulls untouched. Skip walls/water/source props/anchors/events. Fill matches source floor material plus existing custom asset/metatile, connected by4 neighbours; global:true includes disconnected matching floor. Preserve source grids. Guard final path reachability and budgets.',
 'cave.paint':'target=Johto_Azalea_SlowpokeWell_B1F; args={material:"#"|"~"|"."|","|":"|";"|"s"|"p"|"upper"|"erase-upper"|"prop:r"...|"clear-custom",points or rect}. clear-custom removes only named custom placements; terrain remains. Upper coordinates are 8px; other coordinates 16px.',
 'cave.terraces':'target=cave map; args={repair:true|false}. Generate or repair supported upper terraces.',
 'assets.copy-pattern':'target=new tileset ID; args={map,width:1..32,height:1..32,blocks:[raw block or null],name?}. Copy a native rectangular selection into editable tiles/metatiles and prefab selection. Preserve each cell collision/elevation and holes, deduplicate tiles, retain layers/flips. Preserves up to 13 native palettes using per-tile palette_index.',
 'assets.copy-metatile':'target=new tileset ID; args={map:source native map ID,block:raw 16-bit block,name?:display name}. Copy native metatile into editable 8x8 tiles plus two-layer metatile, preserving flips, behavior, collision and elevation. Lossless only (max 15 combined opaque colors). Does not flatten or overwrite source. Generated/extra/mounted metatiles are not supported.',
 'assets.recolor':'target=tileset ID; args={palette_index?:0..12,colors:{color index 1..15:hex #RRGGBB}}. Change only selected shared palette colors; index 0 is editable for ferry_water/hatch_trade/party/learn_move UI and battle color-card banks (opaque in the game). Otherwise preserve transparent index zero, pixels, sprite frames, metatiles and prefabs. Affects every asset sharing this bundle. Supports saved or pending bundles.',
 'assets.sprite-to-prefab':'target=tileset ID; args={sprite:source sprite ID,frame?:0-based frame,prefab:new prefab ID,name?:label,ground?:existing opaque bottom-only metatile ID in this bundle,collision?:0..3,elevation?:0..15,behavior?:0..511,layer?:0..2}. Losslessly split a sprite frame into reusable tiles and a map prefab. Pads right/bottom to 16 pixels; transparent cells stay null. Preserves source sprite. Optional ground occupies lower layer and sprite occupies upper layer, preserving palette banks and flips; fully transparent cells still stay null. Defaults passable collision, elevation 3, normal layer; adjust per-cell collision/occlusion before map placement.',
 'assets.bind-battle-background':'target=tileset ID; args={terrain:native terrain name,prefab:15x10 prefab ID or null to restore native}. Globally replaces this terrain after build. Shake margins extend edge pixels. Supports saved or pending assets.',
 'assets.copy-battle-background':'target=new tileset ID; args={terrain:native terrain name,name?:display name}. Copy the native 240x160 visible battle background losslessly into a multi-palette 15x10 metatile prefab named background. Read map-settings resources.battle_terrains for names. Creates editable art only; does not bind the battle runtime.',
 'assets.copy-resource':'target=new tileset ID; args={table:species|trainers|items|moves,id:saved record ID,card?:zero-based resources.cards index,name?:display name,sprite?:new sprite ID (default art)}. Read source resources first. Losslessly copy the displayed image (8..128 pixels, max 15 opaque colors) into a new independent single-frame indexed bundle; never overwrites existing assets. Can bind it later in the same batch.',
 'assets.remove-item':'target=tileset ID; args={kind:tiles|metatiles|prefabs|sprites,id:asset ID}. Remove exactly one entry. Reject tile references from metatiles and metatile references from prefabs. Game sprite bindings are checked on save; unbind saved game references first. Map mounts retain their own snapshots.',
 'assets.remove-frame':'target=tileset ID; args={sprite:sprite ID,frame:zero-based index}. Remove exactly one animation frame, preserving order and at least one frame. Save checks bound sprite format compatibility.',
 'assets.replace':'target=tileset id; args={value:complete version=1 indexed tileset}. May create a new tileset; use studio_assets.validate schema.',
 'image.generate':'target=descriptive draft name; args={prompt,kind:"ow"|"tile"|"reference",columns:1..16,rows:1..16,frame_width:8..128,frame_height:8..128}. Generates a draft only; user refines and accepts pixels.'}
SCHEMA={'type':'object','properties':{'summary':{'type':'string'},'operations':{'type':'array','items':{'type':'object','properties':{'tool':{'type':'string','enum':list(TOOLS)},'target':{'type':'string'},'args_json':{'type':'string'}},'required':['tool','target','args_json'],'additionalProperties':False}},'notes':{'type':'array','items':{'type':'string'}}},'required':['summary','operations','notes'],'additionalProperties':False}


def read_target(table,id):
    if table=='audio-bindings':
        if id!='overview':raise ValueError('音频绑定目标应为 overview')
        return studio_audio_bindings.read(studio.ROOT)
    if table=='audio':return studio_audio_import.read(studio.ROOT,id)
    if table=='growth' and not any(s['name']==id for s in studio.table_root('species')[3]):
        studio.studio_species.identifier(id)
        return dict(table=table,id=id,value=None,revision='new')
    if table=='world-maps':
        if id!='overview':raise ValueError('地区大地图目标应为 overview')
        data=studio_world_map.read()
        return dict(table=table,id=id,**data)
    if table=='regions':
        if id!='overview':raise ValueError('地区目标应为 overview')
        data=studio_region_tools.regions.read()
        return dict(table=table,id=id,value=data['value'],revision=data['revision'],**({'script_commands':data['script_commands']} if 'script_commands' in data else {}))
    if table=='events':
        try:studio.map_info(id)
        except ValueError as e:
            if str(e)!='未知地图':raise
            return dict(table=table,id=id,value=None,revision='new')
    if table=='maps':
        try:studio.map_info(id)
        except ValueError as e:
            if str(e)!='未知地图':raise
            return dict(table=table,id=id,value=None,revision='new')
        data=studio.read_map(id)
        value={k:data[k] for k in ('width','height','blocks','extra','border_fill','custom_tilesets','border_pattern','tileset_map','tileset_revision')}
        if data.get('material_trim'):value['material_trim']=data['material_trim']
        if data.get('palette_overrides'):value['palette_overrides']=data['palette_overrides']
        if data.get('authoring'):value['source_document']=data['authoring']['document']
        return dict(table=table,id=id,value=value,revision=data['revision'],palette_banks=data['palette_banks'])
    if table=='assets':
        try:data=studio_assets.read(studio.ROOT,id)
        except ValueError:return dict(table=table,id=id,value=None,revision='new')
        return dict(table=table,id=id,value=data['value'],revision=data['revision'],references=studio_asset_removal.references(studio.ROOT,id),reference_locations=studio_asset_removal.locations(studio.ROOT,id),references_scope='saved content only; unsaved drafts excluded')
    else:data=studio.read_record(table,id)
    if table in ('credits-scenes','credits-timeline','move-animations'):return dict(table=table,id=id,value=data['value'],revision=data['revision'],choices=data['choices'])
    if table=='map-settings':
        resources=copy.deepcopy(data['resources'])
        for card in resources.get('battle_terrains',{}).values():card.pop('image',None)
        return dict(table=table,id=id,value=data['value'],revision=data['revision'],choices=data['choices'],resources=resources)
    return dict(table=table,id=id,value=data['value'],revision=data['revision'],**({'script_commands':data['script_commands']} if 'script_commands' in data else {}))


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


def node_edit(tool,value,info,args):
    script="""try {const fs=require('fs'),d=JSON.parse(fs.readFileSync(0,'utf8')),T=require('./firered/crates/firered-web/web/studio/terrain-tools.js'),M=require('./firered/crates/firered-web/web/studio/map-tools.js'),C=require('./firered/crates/firered-web/web/studio/cave-tools.js');
const p=new Set(['objects','warps','coord_events','bg_events'].flatMap(k=>(d.info.events[k]||[]).map(e=>e.y*d.value.width+e.x)));let out=d.value;
if(d.tool==='map.smart-path'){for(const [x,y] of d.args.points)for(let dy=-1;dy<=2;dy++)for(let dx=-1;dx<=2;dx++)if(x+dx>=0&&x+dx<out.width&&y+dy>=0&&y+dy<out.height&&p.has((y+dy)*out.width+x+dx))throw Error('智能路径影响区域包含事件');M.smart(out.blocks,{...d.info,width:out.width,height:out.height},{width:3,height:3,cells:d.args.tiles},d.args.points,{layer:'tiles',copyAttributes:false,protected:p});}
if(d.tool==='map.paint'){const brush=d.info.terrain.find(b=>b.id===d.args.brush);if(!brush)throw Error('Unknown terrain brush');out=T.paint(out,d.info,brush,d.args.points,p,true);}
if(d.tool==='map.maze')out=T.mazeRegion(out,d.info,d.args.rect,{...d.args,floor:d.args.floor|0x3000,pattern:d.args.tiles?{width:3,height:3,cells:d.args.tiles}:null},p,M);
if(d.tool==='map.building'){const prefab=d.info.prefabs.items.find(p=>p.name===d.args.prefab);if(!prefab)throw Error('Unknown prefab');const [l,t,r,b]=d.args.rect;M.building(out.blocks,{...d.info,width:out.width,height:out.height},prefab.pattern,[l,t],[r,b],{layer:'tiles',copyAttributes:true,protected:p});}
if(d.tool==='map.resize')out=T.resize(out,d.args.width,d.args.height,d.args.fill,d.info.events);
if(d.tool==='map.stamp'){const prefab=d.info.prefabs.items.find(p=>p.name===d.args.prefab);if(!prefab)throw Error('Unknown prefab');M.stamp(out.blocks,{...d.info,width:out.width,height:out.height},prefab.pattern,d.args.x,d.args.y,{layer:'tiles',copyAttributes:true,protected:p});}
if(d.tool==='cave.stamp'){const [asset,name]=d.args.prefab.split(':');const bundle=(out.source_document.custom_tilesets||[]).find(b=>b.id===asset),prefab=bundle?.prefabs.find(p=>p.id===name);if(!prefab)throw Error('未知洞穴自制预制件');C.paintCustom(out.source_document,{width:prefab.width,height:prefab.height,cells:prefab.cells.map(id=>id===null?null:{asset,metatile:id})},d.args.mode,d.args,p);}
if(d.tool==='cave.paint'){for(const [x,y]of C.anchors(out.source_document))p.add(y*out.source_document.width+x);for(const [x,y]of d.args.points)C.setCell(out.source_document,x,y,d.args.material,p);}
process.stdout.write(JSON.stringify(out));
}catch(error){process.stderr.write(JSON.stringify({error:String(error.message||error)}));process.exitCode=1;}"""
    data=dict(tool=tool,value=value,info={k:info[k] for k in ('events','terrain','extra_start','custom_start','prefabs','width','height','door_tiles')},args=args)
    try:
        result=subprocess.run(['node','-e',script],input=json.dumps(data),text=True,capture_output=True,cwd=Path(__file__).resolve().parents[2],timeout=30)
    except subprocess.TimeoutExpired as error:
        raise ValueError(f'{tool}：地图操作超过 30 秒，未保存修改') from error
    if result.returncode:
        try:reason=json.loads(result.stderr).get('error')
        except (ValueError,AttributeError):reason=None
        raise ValueError(f'{tool}：'+(reason[:500] if isinstance(reason,str) and reason else '地图工具执行失败，未保存修改'))
    edited=json.loads(result.stdout)
    if edited.get('source_document'):
        import johto_editor_model as model
        edited=model.source_layout(edited,edited['source_document'])
    return edited


def map_preview(id,value,events=None,bundles=()):
    from PIL import Image
    import base64,io
    w,h=value.get('width'),value.get('height');blocks=value.get('blocks')
    if any(type(n) is not int or not 1<=n<=255 for n in (w,h)) or w*h>16384 or not isinstance(blocks,list) or len(blocks)!=w*h:raise ValueError('地图草稿尺寸错误')
    if value.get('source_document'):
        import studio_regions
        if __import__('studio_cave_source').independent(value['source_document']):id=value['source_document']['id'].removeprefix('cave:')
        return studio_regions.draft_thumbnail(id,value,events,bundles)['image']
    info=studio.studio_tilesets.info(studio,studio.map_info(id),value)
    atlas,valid=studio.atlas(info,value.get('extra',[]),mounts=value.get('custom_tilesets',[]));valid=set(valid)
    if any(type(b) is not int or not 0<=b<=65535 or b&1023 not in valid for b in blocks):raise ValueError('地图草稿包含无效元瓦片')
    image=Image.new('RGBA',(w*16,h*16),(38,49,57,255))
    for i,b in enumerate(blocks):
        t=b&1023;x=t%16*16;y=t//16*16;tile=atlas.crop((x,y,x+16,y+16));image.alpha_composite(tile,(i%w*16,i//w*16))
    npcs=studio.read_map(id)['npcs'] if events is None else studio.studio_resources.npc_sprites(studio.ROOT,events,bundles)
    import studio_map_composition as composition
    composition.objects(image,npcs,composition.foreground(studio,info,value))
    pattern=value.get('border_pattern')
    studio.studio_layouts.validate_border(pattern,valid)
    if pattern:
        framed=Image.new('RGBA',((w+4)*16,(h+4)*16),(38,49,57,255))
        for y in range(-2,h+2):
            for x in range(-2,w+2):
                if 0<=x<w and 0<=y<h:continue
                tile=pattern['blocks'][(y%pattern['height'])*pattern['width']+x%pattern['width']]&1023
                framed.alpha_composite(atlas.crop((tile%16*16,tile//16*16,tile%16*16+16,tile//16*16+16)),((x+2)*16,(y+2)*16))
        framed.alpha_composite(image,(32,32));image=framed
    return studio.png(image)


def preview(plan,context=None):
    if not isinstance(plan,dict) or not isinstance(plan.get('operations'),list) or len(plan['operations'])>100:raise ValueError('修改方案最多 100 个操作')
    drafts={};images=[];warnings=[];pending_cancellations=[];context=context or {}
    local={}
    # Numeric selectors and stable names can refer to the same manual draft.
    # Coalesce identical snapshots; never silently choose between conflicting ones.
    def remember(d):
        key=(d['table'],d['id']);identity=studio.studio_record_removal.target_identity(studio,*key)
        aliases=[k for k in local if studio.studio_record_removal.target_identity(studio,*k)==identity]
        for alias in aliases:
            prior=local[alias]
            if prior['revision']!=d['revision'] or prior['value']!=d['value']:
                raise ValueError('同一记录的上下文草稿冲突：'+str(identity))
        if not aliases:local[key]=d
    for d in context.get('drafts',[]):
        if isinstance(d,dict) and all(k in d for k in ('table','id','value','revision')):remember(d)
    if all(k in context for k in ('table','id','value','revision')):
        # The active editor snapshot supersedes its exact stored key, but not
        # a different alias with a divergent value.
        key=(context['table'],context['id'])
        if key in local:local[key]=context
        else:remember(context)
    for op in plan['operations']:
        tool=op.get('tool');target=op.get('target');args=json.loads(op.get('args_json','{}'))
        if tool not in TOOLS or not isinstance(target,str) or not isinstance(args,dict):raise ValueError('未知编辑工具或参数')
        if tool=='heal.activate':
            operations=studio.studio_heal_locations.activation(studio,target,args,{**local,**drafts})
            expanded=preview(dict(operations=operations),dict(drafts=list({**local,**drafts}.values())))
            effective={**local,**drafts};point=studio.studio_heal_locations.rows(studio,{k:d['value'] for k,d in effective.items()})[args['location']]
            dependencies={point['map'],point['center']};included={(d['table'],d['id']) for d in expanded['drafts']}
            for key,current in effective.items():
                if key[0] in ('maps','events') and key[1] in dependencies and key not in included:
                    dependency=read_target(*key)
                    if dependency['revision']!=current['revision']:raise FileExistsError('治疗点关联地图／NPC源版本已变化')
                    dependency.update(before=copy.deepcopy(current['value']),value=copy.deepcopy(current['value']));expanded['drafts'].append(dependency)
            for data in expanded['drafts']:
                key=(data['table'],data['id'])
                if key in drafts:data['before']=drafts[key]['before']
                drafts[key]=data
            continue
        if tool=='starter.configure':
            import studio_starters
            operations=studio_starters.operations(studio,target,args,{**local,**drafts})
            configured=preview(dict(operations=operations),dict(drafts=list({**local,**drafts}.values())))
            for data in configured['drafts']:
                key=(data['table'],data['id'])
                if key in drafts:data['before']=drafts[key]['before']
                drafts[key]=data
            continue
        if tool in ('text.rename','script.rename'):
            if set(args)!={'name'}:raise ValueError('改名需要 name')
            import studio_text_rename,studio_script_rename
            renamer=studio_text_rename if tool=='text.rename' else studio_script_rename
            operations=renamer.operations(studio,target,args['name'],{**local,**drafts})
            renamed=preview(dict(operations=operations),dict(drafts=list({**local,**drafts}.values())))
            for data in renamed['drafts']:
                key=(data['table'],data['id'])
                if key in drafts:data['before']=drafts[key]['before']
                drafts[key]=data
            continue
        if tool=='image.generate':
            from studio_images import validate_request
            images.append(validate_request(dict(args,name=target)));continue
        if tool=='prizes.replace':table,id='prizes',target
        elif tool=='credits.timeline':table,id='credits-timeline',target
        elif tool=='credits.scenes':table,id='credits-scenes',target
        elif tool=='credits.replace':table,id='credits',target
        elif tool=='animation.program':table,id='move-animations',target
        elif tool=='movement.replace':table,id='movements',target
        elif tool=='ferry.route':table,id='ferry-routes',target
        elif tool=='ferry.port':table,id='ferry-ports',target
        elif tool=='heal.location':table,id='heal-locations',target
        elif tool=='audio.bind':table,id='audio-bindings','overview'
        elif tool in ('audio.import','audio.replace','audio.edit'):table,id='audio',target
        elif tool=='map.settings':table,id='map-settings',target
        elif tool in ('map.bind-script','map.set-conditions'):table,id='map-bindings',target
        elif tool=='encounters.replace':table,id='encounters',target
        elif tool in ('world.location','world.paint','world.region'):table,id='world-maps','overview'
        elif tool=='world.replace':table,id='world-maps',target
        elif tool in ('region.connect','region.place'):table,id='regions','overview'
        elif tool=='trade.create':table,id='trades',target
        elif tool=='mail.create':table,id='trade-mail',target
        elif tool=='new-game.configure':table,id='new-game',target
        elif tool=='chat.group':table,id='easy-chat',target
        elif tool=='menu.create':table,id='menus',target
        elif tool=='growth.replace':table,id='growth',target
        elif tool in ('species.create','species.bind-art'):table,id='species',target
        elif tool in ('item.create','item.bind-art'):table,id='items',target
        elif tool=='ability.create':table,id='abilities',target
        elif tool=='move.create':table,id='moves',target
        elif tool in ('trainer.party','trainer.create','trainer.bind-art'):table,id='trainers',target
        elif tool in ('script.program','script.rename-label'):
            table,id=target.split(':',1) if ':' in target else ('scripts',target)
            if table not in studio.studio_script_flow.TABLES:raise ValueError('脚本目标使用 scripts/map-scripts/trigger-scripts:标签')
        elif tool in ('script.dialogue','script.trainer','script.mon-gift','script.gift','script.trade','script.menu','script.ferry','script.choice','script.condition'):table,id='scripts',target
        elif tool in ('hidden-item.create','hidden-item.update','warp.remove','warp.connect','event.remove','event.update','event.create','npc.create','npc.identify','npc.remove','npc.bind-script','npc.bind-prize','npc.update','npc.bind-ow','shop.stock','shop.remove'):table,id='events',target
        elif tool=='text.create':table,id='texts',target
        elif tool in ('record.patch','record.remove'):
            if ':' not in target:raise ValueError('记录目标使用 table:id')
            table,id=target.split(':',1)
        else:table,id=('assets' if tool in ('assets.copy-door','assets.bind-door','assets.metatile-properties','assets.tile-animation','assets.paint-tile-frame','assets.copy-tileset-animation','assets.bind-tileset-animation','assets.paint-sprite','assets.copy-screen','assets.bind-screen','assets.paint-ui-layout','assets.copy-ui-tiles','assets.bind-ui-tiles','assets.copy-ui-icons','assets.bind-ui-icons','assets.copy-intro-portrait','assets.bind-intro-portrait','assets.bind-title','assets.copy-title','assets.copy-window','assets.bind-window','assets.copy-player','assets.bind-player','assets.replace','assets.sprite-to-prefab','assets.bind-battle-background','assets.copy-battle-background','assets.copy-resource','assets.copy-metatile','assets.copy-pattern','assets.recolor','assets.remove-item','assets.remove-frame') else 'maps'),target
        key=(table,id)
        identity=studio.studio_record_removal.target_identity(studio,table,id)
        context_key=next((k for k in local if studio.studio_record_removal.target_identity(studio,*k)==identity),None)
        if context_key is not None:
            table,id=context_key;key=context_key
        if any(k!=key and studio.studio_record_removal.target_identity(studio,*k)==identity for k in {**local,**drafts}):
            raise ValueError('同一记录不能混用编号与标识；请统一目标或先保存已有草稿')
        if key not in drafts:
            data=read_target(table,id);current=local.get(key)
            if current:
                if current['revision']!=data['revision']:raise FileExistsError(f'{table}:{id} 源版本已变化，请重新载入')
                data['value']=copy.deepcopy(current['value'])
                if table=='regions':data.update({k:copy.deepcopy(current[k]) for k in ('warp_bases','connection_bases') if k in current})
            data['before']=copy.deepcopy(data['value']);drafts[key]=data
            if table=='events' and data['value'] is None:
                parent=drafts.get(('maps',id)) or local.get(('maps',id))
                if not parent or not parent.get('value') or parent['revision']!='new':raise ValueError('请先创建 NPC 所在地图')
                data['value']=json.loads(parent['value']['events_json'])
        data=drafts[key];value=data['value']
        extra_abilities=[i for (t,i),d in {**local,**drafts}.items() if t=='abilities' and d.get('value') and not studio.studio_record_removal.pending(d['value']) and not d['value'].get('studio_retired')]
        extra_mail=[i for (t,i),d in {**local,**drafts}.items() if t=='trade-mail' and d.get('value') and not studio.studio_record_removal.pending(d['value'])]
        extra_species=[d['value']['name'] for (t,i),d in {**local,**drafts}.items() if t=='species' and d['value'] and not studio.studio_record_removal.pending(d['value'])]
        extra_moves=[d['value']['name'] for (t,i),d in {**local,**drafts}.items() if t=='moves' and d['value'] and not studio.studio_record_removal.pending(d['value'])]
        extra_items=[d['value']['name'] for (t,i),d in {**local,**drafts}.items() if t=='items' and d.get('value') and not studio.studio_record_removal.pending(d['value'])]
        extra_assets=[d['value'] for (t,i),d in {**local,**drafts}.items() if t=='assets' and d.get('value') and not studio.studio_record_removal.pending(d['value'])]
        extra_animations=[i for (t,i),d in {**local,**drafts}.items() if t=='move-animations' and d.get('value')]
        if tool=='new-game.configure':
            studio.studio_new_game.identity(id);studio.studio_new_game.validate(studio,args,check_refs=False);data['value']=copy.deepcopy(args)
        elif tool=='chat.group':
            config={'id':id,**args};studio.studio_easy_chat.validate(studio,id,config,value);data['value']=copy.deepcopy(config)
        elif tool=='prizes.replace':
            studio.studio_prizes.validate(studio,args,extra_species,[d['value'] for (t,i),d in {**local,**drafts}.items() if t=='items' and d.get('value') and not studio.studio_record_removal.pending(d['value'])]);data['value']=copy.deepcopy(args)
        elif tool=='animation.program':
            studio.studio_move_animations.validate(studio,args);data['value']=copy.deepcopy(args)
            if data['revision']=='new':
                owner=('moves',id)
                if owner not in drafts and owner in local:
                    source=read_target(*owner)
                    if source['revision']!=local[owner]['revision']:raise FileExistsError('新招式源版本已变化')
                    source.update(before=copy.deepcopy(local[owner]['value']),value=copy.deepcopy(local[owner]['value']));drafts[owner]=source
                parent=drafts.get(owner)
                if not parent or parent['revision']!='new' or not parent.get('value'):raise ValueError('请先在同组创建动画所属的新招式')
                data['value'].setdefault('template',(value or {}).get('template',parent['value']['animation']))
                studio.studio_move_animations.validate(studio,data['value'])
                parent['value']['animation']=id
        elif tool=='credits.timeline':
            studio.studio_credits_timeline.validate(studio,args,check_refs=False);data['value']=copy.deepcopy(args)
        elif tool=='credits.scenes':
            studio.studio_credits_scenes.validate(studio.ROOT,args);data['value']=copy.deepcopy(args)
        elif tool=='credits.replace':
            data['value']=studio.studio_credits.normalize(studio.ROOT,args,value)
        elif tool=='movement.replace':
            if set(args)!={'steps'}:raise ValueError('动作序列需要 steps')
            studio.studio_movements.identity(studio,id,[i for (t,i),d in {**local,**drafts}.items() if t=='maps' and d.get('value')]);studio.studio_movements.validate(args['steps']);data['value']=copy.deepcopy(args['steps'])
        elif tool=='mail.create':
            if data['revision']!='new' or value is not None:raise FileExistsError('邮件模板已存在或已有草稿')
            if set(args)!={'words'}:raise ValueError('邮件模板需要 words')
            data['value']=studio.studio_trade_mail.create(studio,id,args['words'])
        elif tool=='menu.create':
            if data['revision']!='new' or value is not None:raise FileExistsError('菜单编号已存在或已有草稿')
            if set(args)!={'name','items'}:raise ValueError('新菜单需要 name 和 items')
            data['value']=studio.studio_menus.create(studio,id,args['name'],args['items'])
            if any(isinstance(d.get('value'),dict) and d['value'].get('name')==args['name'] for (t,i),d in {**local,**drafts}.items() if t=='menus' and i!=id):raise FileExistsError('菜单标识在方案中重复')
        elif tool=='trade.create':
            if data['revision']!='new' or value is not None:raise FileExistsError('交换编号已存在或已有草稿')
            if set(args)-{'template','name','changes'}:raise ValueError('未知交换创建参数')
            data['value']=studio.studio_trades.create(studio,id,args.get('template'),args.get('name'),args.get('changes'),extra_species,extra_mail)
            if any(d['value'] and d['value'].get('name')==data['value']['name'] for (t,i),d in {**local,**drafts}.items() if t=='trades' and i!=id):raise FileExistsError('方案中交换标识重复')
        elif tool=='shop.remove':
            if set(args)!={'label'}:raise ValueError('删除库存需要 label')
            data['value']=studio.studio_shops.remove(studio.ROOT,value,args['label'],check=False)
        elif tool=='shop.stock':
            if set(args)!={'label','items'}:raise ValueError('商店库存需要 label 和 items')
            known=[v['name'] for v in studio.table_root('items')[3]]+[v['value']['name'] for (t,i),v in {**local,**drafts}.items() if t=='items' and v.get('value')]
            data['value']=studio.studio_shops.replace(value,args['label'],args['items'],known)
        elif tool=='record.remove':
            if args:raise ValueError('删除操作不接收额外参数')
            data['value']=studio.studio_record_removal.proposal(studio,table,id)
            if table=='maps':warnings.append('删除地图 '+id+' 将同时清理其 NPC/出口、属性、遭遇、专属动作、地图钩子和地区地图绑定；共享脚本及素材保留。')
        elif tool=='ferry.route':
            studio.studio_ferry_routes.identity(studio,id);data['value']=copy.deepcopy(args)
        elif tool=='ferry.port':
            if set(args)!={'changes'} or not isinstance(args['changes'],dict) or not args['changes'] or set(args['changes'])-{'name','map','x','y'}:raise ValueError('港口修改需要 changes 和有效字段')
            data['value']={**(value or {}),**copy.deepcopy(args['changes'])}
            dependency_key=('maps',data['value'].get('map') if isinstance(data['value'].get('map'),str) else None)
            if dependency_key in local and dependency_key not in drafts:
                current=local[dependency_key];dependency=read_target(*dependency_key)
                if dependency['revision']!=current['revision']:raise FileExistsError('港口关联地图源版本已变化')
                dependency.update(before=copy.deepcopy(current['value']),value=copy.deepcopy(current['value']));drafts[dependency_key]=dependency
        elif tool=='heal.location':
            if set(args)!={'value'}:raise ValueError('治疗点需要 value')
            studio.studio_heal_locations.identity(id)
            if data['revision']=='new' and not id.startswith('STUDIO_'):raise ValueError('新治疗点标识需要以 STUDIO_ 开头')
            data['value']=copy.deepcopy(args['value'])
        elif tool=='audio.bind':
            data['value']=studio_audio_bindings.bind(studio.ROOT,value,target,args,{k:d['value'] for k,d in {**local,**drafts}.items()})
        elif tool=='audio.import':
            if data['before'] is not None:raise ValueError('音频标识已存在，请使用新标识')
            studio_audio_import.validate(studio.ROOT,id,args);data['value']=copy.deepcopy(args)
        elif tool in ('audio.replace','audio.edit'):
            if 'revision' in args:
                if args['revision']!=data['revision']:raise FileExistsError('音频资源已变化，请重新载入')
                args={k:v for k,v in args.items() if k!='revision'}
            if value is None:raise ValueError('请先导入音频')
            data['value']=(studio_audio_import.replace if tool=='audio.replace' else studio_audio_import.edit)(studio.ROOT,id,value,args)
        elif tool=='map.settings':
            if value is None:
                parent=drafts.get(('maps',id)) or local.get(('maps',id))
                if not parent or parent['revision']!='new':raise ValueError('请先创建地图')
                value=studio.read_record('map-settings',parent['value']['template_map'])['value']
            changes=args.get('changes')
            if not isinstance(changes,dict) or set(changes)-set(studio.studio_map_settings.FIELDS):raise ValueError('未知地图属性字段')
            value={**value,**changes};studio.studio_map_settings.validate(studio,value,data['before'],[i for (t,i),d in {**local,**drafts}.items() if t=='audio' and d.get('value') and not studio.studio_record_removal.pending(d['value']) and d['value']['kind']=='bgm']);data['value']=value
        elif tool=='map.set-conditions':
            if set(args) not in ({'tag','rows'},{'tag','source'}) or args['tag'] not in studio.studio_map_bindings.CONDITIONS:raise ValueError('未知条件生命周期')
            value[args['tag']]=copy.deepcopy(args['rows'] if 'rows' in args else args['source'])
        elif tool=='map.bind-script':
            if set(args)!={'tag','script'} or args['tag'] not in studio.studio_map_bindings.TAGS:raise ValueError('未知地图生命周期')
            if args['script'] is None:value.pop(args['tag'],None)
            else:value[args['tag']]=args['script']
        elif tool=='encounters.replace':
            studio.studio_encounters.validate(studio,id,args.get('value'),extra_species,[i for (t,i),d in {**local,**drafts}.items() if t=='maps' and d.get('value')])
            data['value']=copy.deepcopy(args['value'])
        elif tool in ('world.location','world.paint','world.region'):
            regions=value['regions'];region=next((r for r in regions if r['id']==target),None)
            if tool=='world.region':
                if set(args)-{'name','fill'}:raise ValueError('地区参数无效')
                if region is not None:
                    if 'fill' in args:raise ValueError('已有地区改名不能重置底图')
                    region['name']=args.get('name')
                else:regions.append(dict(id=target,name=args.get('name'),width=20,height=15,cells=[args.get('fill',1)]*300,locations=[]))
            else:
                if region is None:raise ValueError('地区不存在，请先创建地区')
                if tool=='world.paint':
                    if set(args)-{'material','points','rect'}:raise ValueError('底图画笔参数无效')
                    material=args.get('material')
                    if type(material) is not int or not 0<=material<len(studio_world_map.PALETTE):raise ValueError('底图颜色编号无效')
                    for x,y in points(args,20,15):region['cells'][y*20+x]=material
                else:
                    if set(args)-{'value','replace'} or type(args.get('replace',False)) is not bool:raise ValueError('地点参数无效')
                    location=args.get('value')
                    if not isinstance(location,dict):raise ValueError('需要完整地点对象')
                    existing=any(l['id']==location.get('id') for r in regions for l in r['locations'])
                    if existing and not args.get('replace',False):raise FileExistsError('地点标识已存在，明确 replace=true 才可替换')
                    if existing:
                        for r in regions:r['locations']=[l for l in r['locations'] if l['id']!=location['id']]
                    region['locations'].append(copy.deepcopy(location))
        elif tool=='world.replace':
            if set(args)!={'value'}:raise ValueError('地区大地图替换需要完整 value')
            data['value']=copy.deepcopy(args['value'])
        elif tool=='region.place':
            data['value']=studio_region_tools.place(value,target,args,{**local,**drafts})
        elif tool=='region.connect':
            data['value']=studio_region_tools.connect(value,target,args,{**local,**drafts})
        elif tool=='map.trim-materials':
            data['value']=__import__('studio_material_trim').edit(studio,id,value,args,{k:d['value'] for k,d in {**local,**drafts}.items()})
        elif tool=='map.tileset':
            if not value:raise ValueError('请先创建地图')
            data['value']=studio.studio_tilesets.migrate(studio,id,value,args.get('source'),args.get('mapping'))
        elif tool=='cave.resize':
            events=(drafts.get(('events',id)) or local.get(('events',id)) or read_target('events',id))['value']
            data['value']=studio.resize_cave_map(id,value,args.get('width'),args.get('height'),args.get('fill','#'),events)
        elif tool=='cave.border':
            if not value or not value.get('source_document'):raise ValueError('此地图没有洞穴源图层')
            from johto_cave_border import validate as validate_border
            validate_border(args)
            value['source_document']['border']=copy.deepcopy(args)
        elif tool=='map.border':
            if value is None:raise ValueError('请先创建地图')
            if value.get('source_document'):raise ValueError('洞穴源图层暂不支持独立边界图案')
            info=studio.read_map(value.get('template_map',id))
            _,valid=studio.atlas(studio.map_info(value.get('template_map',id)),value.get('extra',[]),mounts=value.get('custom_tilesets',[]))
            studio.studio_layouts.validate_border(args,set(valid))
            value['border_pattern']=copy.deepcopy(args)
        elif tool=='map.shift':
            if data['revision']=='new':raise ValueError('请先保存新地图，再执行整图位移')
            event_key=('events',id);current=drafts.get(event_key) or local.get(event_key);saved_events=read_target(*event_key)
            if current and (current['revision']!=saved_events['revision'] or current['value']!=saved_events['value']):raise ValueError('请先保存事件修改，再执行整图位移')
            if studio_map_shift.MARKER in value:raise ValueError('每组只位移一次，请先保存本组')
            saved_map=read_target('maps',id)['value']
            if (value['width'],value['height'])!=(saved_map['width'],saved_map['height']):raise ValueError('请先保存尺寸修改，再执行整图位移')
            shifted,moved=studio_map_shift.shift(value,saved_events['value'],args)
            marker={k:args[k] for k in ('dx','dy')};shifted[studio_map_shift.MARKER]=marker;moved[studio_map_shift.MARKER]=copy.deepcopy(marker)
            data['value']=shifted;saved_events['before']=copy.deepcopy(saved_events['value']);saved_events['value']=moved;drafts[event_key]=saved_events
            warnings.append('地形、碰撞、高度和显式地图事件同步循环位移；脚本中的固定坐标、相邻地图连接偏移和游戏存档位置需另行检查。')
        elif tool=='map.create':
            if value is not None:raise FileExistsError('地图标识已存在或已有草稿')
            data['value']=studio.new_map_value(id,args.get('template'),args.get('width'),args.get('height'),args.get('fill'),args.get('kind','tiles'))
        elif tool=='growth.replace':
            studio.studio_growth.validate(studio,id,args.get('value'),extra_moves,extra_species,extra_items)
            data['value']=copy.deepcopy(args['value'])
            if 'egg_moves' not in data['value'] or 'tutors' not in data['value']:
                baseline=value
                if baseline is None:
                    parent=drafts.get(('species',id)) or local.get(('species',id))
                    if parent:baseline=studio.studio_growth.read(studio,parent['value']['template_species'])['value']
                for field in ('egg_moves','tutors'):
                    if field not in data['value']:data['value'][field]=copy.deepcopy((baseline or {}).get(field,[]))
        elif tool=='species.create':
            if data['revision']!='new' or value is not None:raise FileExistsError('宝可梦标识已存在或已在此方案中创建')
            data['value']=studio.studio_species.create(studio,id,args.get('template'),args.get('changes'),[d['value'] for (t,i),d in drafts.items() if t=='assets' and d['value'] and not studio.studio_record_removal.pending(d['value'])],[i for (t,i),d in {**local,**drafts}.items() if t=='audio' and d.get('value') and not studio.studio_record_removal.pending(d['value']) and d['value']['kind']=='sfx'],extra_abilities)
        elif tool=='item.create':
            if data['revision']!='new' or value is not None:raise FileExistsError('道具标识已存在或已在此方案中创建')
            data['value']=studio.studio_items.create(studio,id,args.get('template'),args.get('changes'),extra_moves,extra_species)
        elif tool=='ability.create':
            if data['revision']!='new' or value is not None:raise FileExistsError('特性标识已存在或已有草稿')
            data['value']=studio.studio_abilities.create(studio,id,args.get('value'))
        elif tool=='move.create':
            if data['revision']!='new' or value is not None:raise FileExistsError('招式标识已存在或已在此方案中创建')
            data['value']=studio.studio_moves.create(studio,id,args.get('template'),args.get('changes'))
        elif tool=='trainer.create':
            if data['revision']!='new' or value is not None:raise FileExistsError('训练师标识已存在或已在此方案中创建')
            data['value']=studio.create_trainer(id,args.get('template'),args.get('party'),args.get('name'),extra_moves,extra_species,extra_items)
        elif tool=='trainer.party':
            if value is None:raise ValueError('请先创建训练师')
            studio.validate_trainer_party(args.get('party'),extra_moves,extra_species,extra_items)
            if value.get('double_battle') and len(args['party'])<2:raise ValueError('双打训练师至少需要两只宝可梦')
            value['party']=copy.deepcopy(args['party'])
        elif tool=='species.bind-art':
            if 'asset' not in args or set(args)-{'asset','sprite','slot'}:raise ValueError('需要明确的 asset（恢复原图用 null）、slot 和可选 sprite')
            if value is None:raise ValueError('请先创建宝可梦')
            fields={'front':'front_sprite','back':'back_sprite','icon':'icon_sprite','footprint':'footprint_sprite'}
            if args.get('slot') not in fields:raise ValueError('图片位置需要 front/back/icon/footprint')
            field=fields[args['slot']]
            if args.get('asset') is None:
                if args.get('sprite') is not None:raise ValueError('恢复原图时不指定精灵')
                value[field]=''
            else:
                asset_id=args['asset'];studio_assets.identifier(asset_id);asset_key=('assets',asset_id)
                if asset_key in local and asset_key not in drafts:
                    source=read_target('assets',asset_id)
                    if source['revision']!=local[asset_key]['revision']:raise FileExistsError('图片素材源版本已变化，请重新载入')
                    source['before']=copy.deepcopy(local[asset_key]['value']);source['value']=copy.deepcopy(local[asset_key]['value']);drafts[asset_key]=source
                asset=(drafts.get(asset_key) or read_target('assets',asset_id))['value']
                if not asset:raise ValueError('图片素材不存在，请先创建素材')
                studio_assets.validate(asset);sprite=args.get('sprite');studio_assets.identifier(sprite)
                value[field]=studio_ow.name(asset_id,sprite)
                studio.studio_species.studio_species_art.validate(studio.ROOT,value,[asset,*extra_assets])
        elif tool=='item.bind-art':
            if value is None:raise ValueError('请先创建道具')
            asset_id=args.get('asset');asset_key=('assets',asset_id)
            if asset_key in local and asset_key not in drafts:
                source=read_target('assets',asset_id)
                if source['revision']!=local[asset_key]['revision']:raise FileExistsError('图标素材源版本已变化，请重新载入')
                source['before']=copy.deepcopy(local[asset_key]['value']);source['value']=copy.deepcopy(local[asset_key]['value']);drafts[asset_key]=source
            asset=(drafts.get(asset_key) or read_target('assets',asset_id))['value']
            if not asset:raise ValueError('图标素材不存在，请先创建素材')
            studio_assets.validate(asset)
            key=studio_ow.name(asset_id,args.get('sprite',''))
            studio.studio_item_art.validate(studio.ROOT,key,[asset])
            value['icon']=key
        elif tool=='trainer.bind-art':
            if value is None:raise ValueError('请先创建训练师')
            asset_id=args.get('asset');asset_key=('assets',asset_id)
            if asset_key in local and asset_key not in drafts:
                source=read_target('assets',asset_id)
                if source['revision']!=local[asset_key]['revision']:raise FileExistsError('立绘素材源版本已变化，请重新载入')
                source['before']=copy.deepcopy(local[asset_key]['value']);source['value']=copy.deepcopy(local[asset_key]['value']);drafts[asset_key]=source
            asset=(drafts.get(asset_key) or read_target('assets',asset_id))['value']
            if not asset:raise ValueError('立绘素材不存在，请先创建素材')
            studio_assets.validate(asset)
            key=studio_ow.name(asset_id,args.get('sprite',''))
            studio.studio_trainer_art.validate(studio.ROOT,key,[asset])
            value['pic']=key
        elif tool=='npc.identify':
            if args:raise ValueError('建立 NPC 稳定标识不接受自定义名称或编号参数')
            data['value']=studio.studio_npcs.identify(value)
            warnings.append('只补充缺失标识与原编号；不修改位置、外观或剧情。删除原无名 NPC 前请先保存标识。')
        elif tool=='npc.bind-ow':
            asset_id=args.get('asset')
            asset_key=('assets',asset_id)
            if asset_key in local and asset_key not in drafts:
                source=read_target('assets',asset_id)
                if source['revision']!=local[asset_key]['revision']:raise FileExistsError('OW 素材源版本已变化，请重新载入')
                source['before']=copy.deepcopy(local[asset_key]['value'])
                source['value']=copy.deepcopy(local[asset_key]['value'])
                drafts[asset_key]=source
            asset=(drafts.get(asset_key) or read_target('assets',asset_id))['value']
            if not asset:raise ValueError('OW 素材不存在，请先创建素材')
            studio_assets.validate(asset)
            sprite=next((s for s in asset.get('sprites',[]) if s['id']==args.get('sprite')),None)
            if not sprite or not studio_ow.compatible(sprite):raise ValueError('NPC 外观宽高需为 8–128 像素，单帧或九帧精灵')
            targets=[n for n in value.get('objects',[]) if n.get('local_id')==args.get('local_id')]
            if len(targets)!=1:raise ValueError('NPC local_id 不存在或不唯一')
            targets[0]['graphics_id']='OBJ_EVENT_GFX_'+studio_ow.name(asset['id'],sprite['id']).upper()
        elif tool=='npc.remove':
            baseline=read_target('events',id)['value']
            data['value']=studio.studio_npc_removal.remove(studio,id,args.get('local_id'),value,baseline,{k:d['value']for k,d in {**local,**drafts}.items()})
            if not any(n.get('local_id')==args.get('local_id')for n in (baseline or {}).get('objects',[])):
                pending_cancellations.append((id,copy.deepcopy(next(n for n in value['objects']if n.get('local_id')==args.get('local_id')))))
        elif tool=='npc.bind-prize':
            if set(args)!={'local_id','kind'} or args['kind'] not in (*studio.studio_prizes.KINDS,None):raise ValueError('柜台绑定需要 local_id 和有效 kind/null')
            targets=[n for n in value.get('objects',[]) if n.get('local_id')==args['local_id']]
            if len(targets)!=1:raise ValueError('NPC local_id 不存在或不唯一')
            if args['kind'] is None:targets[0].pop('prize_counter',None)
            else:targets[0]['prize_counter']=args['kind']
        elif tool=='npc.update':
            changes=args.get('changes')
            if not isinstance(changes,dict) or not changes or set(changes)-{'graphics_id','movement_type','movement_range_x','movement_range_y','x','y','elevation','flag'}:raise ValueError('NPC 修改字段无效')
            targets=[n for n in value.get('objects',[]) if n.get('local_id')==args.get('local_id')]
            if len(targets)!=1:raise ValueError('NPC local_id 不存在或不唯一')
            event=targets[0]
            if 'graphics_id' in changes and changes['graphics_id'] not in studio_npcs.graphics(studio.ROOT):raise ValueError('未知 NPC 外观')
            if 'movement_type' in changes and changes['movement_type'] not in studio_npcs.MOVEMENTS:raise ValueError('未知 NPC 移动方式')
            for field in ('x','y','elevation'):
                if field in changes and type(changes[field]) is not int:raise ValueError('NPC 坐标和高度需要整数')
            if 'flag' in changes:studio_npcs.visibility_flag(changes['flag'])
            studio_npcs.ranges({**event,**changes})
            event.update(changes)
            layout=(drafts.get(('maps',id)) or local.get(('maps',id)) or read_target('maps',id))['value']
            if not 0<=event['x']<layout['width'] or not 0<=event['y']<layout['height'] or not 0<=event.get('elevation',0)<=15:raise ValueError('NPC 坐标或高度超出范围')
        elif tool=='warp.remove':
            if any(studio_warp_removal.MARKER in d.get('value',{}) for (t,i),d in {**local,**drafts}.items() if t=='events' and isinstance(d.get('value'),dict)):
                raise ValueError('每组只能删除一个出口；请先保存本组')
            for (table,name),pending in {**local,**drafts}.items():
                if table!='events' or not isinstance(pending.get('value'),dict):continue
                saved=read_target('events',name)['value'] or {}
                old_warps=saved.get('warps',[]);new_warps=pending['value'].get('warps',[])
                if old_warps!=new_warps and (name==id or any(w.get('dest_map_name')==id for w in old_warps+new_warps)):
                    raise ValueError('请先保存关联出口草稿：'+name)
            changes=studio_warp_removal.prepare(studio,id,args)
            for name,warps in changes.items():
                k=('events',name)
                if k not in drafts:
                    other=read_target(*k);current=local.get(k)
                    if current:
                        if current['revision']!=other['revision']:raise FileExistsError('关联地图已变化：'+name)
                        other['value']=copy.deepcopy(current['value'])
                    other['before']=copy.deepcopy(other['value']);drafts[k]=other
                saved=read_target(*k)['value']
                if drafts[k]['value'].get('warps',[])!=saved.get('warps',[]):raise ValueError('请先保存已有出口草稿：'+name)
                drafts[k]['value']['warps']=warps
            data['value'][studio_warp_removal.MARKER]=copy.deepcopy(args)
            warnings.append('出口删除涉及 '+str(len(changes))+' 张地图；需整组保存，关联入口编号会同步调整。')
        elif tool=='warp.connect':
            destination=args.get('destination')
            if not isinstance(destination,str) or destination==id:raise ValueError('双向出口需要另一张目标地图')
            other_key=('events',destination)
            if other_key not in drafts:
                other=read_target(*other_key);current=local.get(other_key)
                if current:
                    if current['revision']!=other['revision']:raise FileExistsError('目标事件源版本已变化')
                    other['value']=copy.deepcopy(current['value'])
                other['before']=copy.deepcopy(other['value'])
                if other['value'] is None:
                    parent=drafts.get(('maps',destination)) or local.get(('maps',destination))
                    if not parent or parent['revision']!='new':raise ValueError('请先创建目标地图')
                    other['value']=json.loads(parent['value']['events_json'])
                drafts[other_key]=other
            other=drafts[other_key]['value']
            left=(drafts.get(('maps',id)) or local.get(('maps',id)) or read_target('maps',id))['value']
            right=(drafts.get(('maps',destination)) or local.get(('maps',destination)) or read_target('maps',destination))['value']
            a,b=len(value.get('warps',[])),len(other.get('warps',[]))
            source=studio.studio_events.warp(args.get('x'),args.get('y'),args.get('elevation',0),destination,b,left,value)
            target=studio.studio_events.warp(args.get('dest_x'),args.get('dest_y'),args.get('dest_elevation',0),id,a,right,other)
            value.setdefault('warps',[]).append(source);other.setdefault('warps',[]).append(target)
            warnings.append('出口事件已双向连接；两端需绘制对应的门、梯子或传送地形才能在游戏中触发。')
        elif tool=='event.remove':
            baseline=read_target('events',id)['value']
            data['value']=studio.studio_events.remove(args.get('group'),args.get('index'),value,baseline)
        elif tool=='event.update':
            layout=(drafts.get(('maps',id)) or local.get(('maps',id)) or read_target('maps',id))['value']
            scripts=studio.studio_script_flow.event_scripts(studio.ROOT)
            scripts.update({i:d['value'] for (t,i),d in {**local,**drafts}.items() if t in studio.studio_script_flow.TABLES and d['value']})
            group,index=args.get('group'),args.get('index')
            event=studio.studio_events.update(group,index,args.get('changes'),layout,value,scripts)
            value[group][index]=event
        elif tool in ('hidden-item.create','hidden-item.update'):
            layout=(drafts.get(('maps',id)) or local.get(('maps',id)) or read_target('maps',id))['value']
            items=[v['name'] for v in studio.table_root('items')[3]]+[d['value']['name'] for (t,i),d in {**local,**drafts}.items() if t=='items' and d.get('value')]
            if tool=='hidden-item.create':value.setdefault('bg_events',[]).append(studio.studio_hidden_items.create(id,args,layout,value,items))
            else:value['bg_events'][args.get('index')]=studio.studio_hidden_items.update(args.get('index'),args.get('changes'),layout,value,items)
        elif tool=='event.create':
            layout=(drafts.get(('maps',id)) or local.get(('maps',id)) or read_target('maps',id))['value']
            scripts=studio.studio_script_flow.event_scripts(studio.ROOT)
            scripts.update({i:d['value'] for (t,i),d in {**local,**drafts}.items() if t in studio.studio_script_flow.TABLES and d['value']})
            group,event=studio.studio_events.create(args,layout,value,scripts)
            value.setdefault(group,[]).append(event)
        elif tool=='npc.create':
            layout=(drafts.get(('maps',id)) or local.get(('maps',id)) or read_target('maps',id))['value']
            scripts=dict(studio.table_root('scripts')[3])
            scripts.update({i:d['value'] for (t,i),d in {**local,**drafts}.items() if t=='scripts' and d['value']})
            known=value
            cancelled=[event for name,event in pending_cancellations if name==id]
            if cancelled:
                known=copy.deepcopy(value);known.setdefault('retired_objects',[]).extend(dict(local_id=e['local_id'],object_id=e['object_id'])for e in cancelled)
            value.setdefault('objects',[]).append(studio_npcs.create(studio.ROOT,args,layout,known,scripts,extra_assets))
        elif tool=='script.rename-label':
            data['value']=studio.studio_script_flow.rename_label(id,value,args.get('old'),args.get('new'))
        elif tool=='script.program':
            if value is not None and args.get('replace') is not True:raise FileExistsError('替换已有脚本需要 replace=true')
            if value is None and args.get('replace'):raise ValueError('要替换的脚本不存在')
            data['value']=dict(gap=None,runnable=True,studio_flow=True,stmts=copy.deepcopy(args.get('stmts')))
        elif tool=='script.condition':
            if value is not None:
                if args.get('replace') is not True:raise FileExistsError('脚本标签已存在；修改需要 replace=true')
                if not studio_dialogue.condition_template(id,value):raise ValueError('只能替换已有的条件对话模板')
            elif args.get('replace'):raise ValueError('要修改的条件对话不存在')
            known=set(studio.table_root('texts')[3])|{i for (t,i),d in drafts.items() if t=='texts' and isinstance(d['value'],str) and d['value'].strip()}
            data['value']=studio_dialogue.validate_script(id,studio_dialogue.condition_script(id,args.get('condition'),args.get('matched'),args.get('otherwise')),known,[])
        elif tool=='script.choice':
            if value is not None:
                if args.get('replace') is not True:raise FileExistsError('脚本标签已存在；修改需要 replace=true')
                if not studio_dialogue.choice_template(id,value):raise ValueError('只能替换已有的分支对话模板')
            elif args.get('replace'):raise ValueError('要修改的分支对话不存在')
            known=set(studio.table_root('texts')[3])|{i for (t,i),d in drafts.items() if t=='texts' and isinstance(d['value'],str) and d['value'].strip()}
            data['value']=studio_dialogue.validate_script(id,studio_dialogue.choice_script(id,args.get('question'),args.get('yes'),args.get('no'),args.get('yes_actions'),args.get('no_actions')),known,[])
        elif tool=='script.ferry':
            if data['revision']!='new' or value is not None:raise FileExistsError('脚本标签已存在或已有草稿')
            data['value']=studio.studio_ferry_routes.script(studio,id,args)
        elif tool=='script.menu':
            if data['revision']!='new' or value is not None:raise FileExistsError('脚本标签已存在或已有草稿')
            if set(args)!={'menu','responses','cancel'}:raise ValueError('菜单剧情需要 menu、responses 和 cancel')
            menu_id=str(args['menu']);studio.studio_menus.identity(menu_id)
            menu=(drafts.get(('menus',menu_id)) or local.get(('menus',menu_id)) or read_target('menus',menu_id))['value']
            if not menu:raise ValueError('菜单不存在')
            data['value']=studio.studio_menus.script(id,menu,args['responses'],args['cancel'])
        elif tool=='script.trade':
            if data['revision']!='new' or value is not None:raise FileExistsError('脚本标签已存在或已有草稿')
            if set(args)!={'trade','question','thanks','after','declined','wrong'}:raise ValueError('交换脚本需要交换编号和五个对话标签')
            trade=str(args['trade']);studio.studio_trades.identity(trade)
            pending=drafts.get(('trades',trade)) or local.get(('trades',trade))
            if not (pending and pending.get('value')) and trade not in studio.table_root('trades')[3]:raise ValueError('交换编号不存在')
            data['value']=studio.studio_trades.script(id,trade,args['question'],args['thanks'],args['after'],args['declined'],args['wrong'])
        elif tool=='script.mon-gift':
            if data['revision']!='new' or value is not None:raise FileExistsError('脚本标签已存在或已有草稿')
            import studio_mon_gifts
            data['value']=studio_mon_gifts.script(id,args)
        elif tool=='script.gift':
            if data['revision']!='new' or value is not None:raise FileExistsError('脚本标签已存在或已有草稿')
            known=set(studio.table_root('texts')[3])|{i for (t,i),d in drafts.items() if t=='texts' and isinstance(d['value'],str) and d['value'].strip()}
            items=list(studio.table_root('items')[3])+[d['value'] for (t,i),d in drafts.items() if t=='items' and d.get('value')]
            data['value']=studio_dialogue.validate_script(id,studio_dialogue.studio_gifts.script(id,args.get('item'),args.get('quantity'),args.get('received'),args.get('after'),args.get('full')),known,[],items)
        elif tool=='script.trainer':
            if data['revision']!='new' or value is not None:raise FileExistsError('脚本标签已存在或已在此方案中创建')
            known=set(studio.table_root('texts')[3])|{i for (t,i),d in drafts.items() if t=='texts' and isinstance(d['value'],str) and d['value'].strip()}
            trainers={t['id']:t for t in studio.table_root('trainers')[3] if not t.get('studio_retired')}
            trainers.update({d['value']['id']:d['value'] for (t,i),d in drafts.items() if t=='trainers' and d['value'] and not studio.studio_record_removal.pending(d['value'])})
            for (t,i),d in drafts.items():
                if t=='trainers' and studio.studio_record_removal.pending(d['value']):
                    rows=studio.table_root('trainers')[3];trainers.pop(rows[studio.studio_record_removal.trainer_index(rows,i)]['id'],None)
            data['value']=studio_dialogue.validate_script(id,studio_dialogue.trainer_script(id,args.get('trainer'),args.get('intro'),args.get('defeat'),args.get('after'),args.get('not_enough')),known,trainers.values())
        elif tool=='script.dialogue':
            if data['revision']!='new' or data['value'] is not None:raise FileExistsError('脚本标签已存在或已在此方案中创建')
            text=args.get('text');studio_dialogue.label(text)
            known=set(studio.table_root('texts')[3])|{i for (t,i),d in drafts.items() if t=='texts' and isinstance(d['value'],str) and d['value'].strip()}
            data['value']=studio_dialogue.validate(id,studio_dialogue.script(id,text),known)
        elif tool=='npc.bind-script':
            script=args.get('script');studio_dialogue.label(script)
            record=drafts.get(('scripts',script)) or local.get(('scripts',script)) or read_target('scripts',script)
            if not isinstance(record['value'],dict) or not record['value'].get('runnable'):raise ValueError('NPC 必须绑定可执行脚本')
            objects=value.get('objects',[])
            if args.get('local_id') is not None:targets=[n for n in objects if n.get('local_id')==args['local_id']]
            elif type(args.get('index')) is int and 0<=args['index']<len(objects):targets=[objects[args['index']]]
            else:targets=[]
            if len(targets)!=1:raise ValueError('NPC 标识或对象索引不存在或不唯一')
            targets[0]['script']=script
            binding=studio_dialogue.trainer_binding(script,record['value'],args.get('sight',0))
            if args.get('sight',0) and not binding:raise ValueError('主动挑战需要训练师战斗模板')
            targets[0].update(binding)
            warnings.append(f"{id} / {args.get('local_id',args.get('index'))} 的原交互将替换为 {script}；原脚本保留。")
        elif tool=='text.create':
            if data['revision']!='new' or data['value']!='':raise FileExistsError('对话标签已存在或已在此方案中创建')
            value=args.get('value')
            if not isinstance(value,str) or not value.strip() or len(value)>32768:raise ValueError('新对话需要 1–32768 字符')
            data['value']=value
        elif tool=='record.patch':
            baseline=data['before'] if data['before'] is not None else copy.deepcopy(value)
            path=args.get('path')
            if table=='credits' and (not isinstance(path,list) or len(path)!=3 or path[0]!='pages' or type(path[1]) is not int or not 0<=path[1]<len(value['pages']) or path[2] not in ('title','names')):raise ValueError('职员页 record.patch 只修改指定页的 title/names；结构修改请用 credits.replace 并保留既有 id')
            if not isinstance(path,list) or len(path)>20:raise ValueError('需要明确的字段路径')
            if not path:
                value=copy.deepcopy(args['value'])
                studio.validate_record_value(table,baseline,value,extra_moves,extra_species,extra_assets,extra_mail,extra_abilities,extra_items,extra_animations)
                data['value']=value;continue
            obj=value
            for k in path[:-1]:obj=obj[k]
            k=path[-1]
            if isinstance(obj,dict) and k not in obj:raise ValueError('不能新增未知字段')
            obj[k]=copy.deepcopy(args['value'])
            studio.validate_record_value(table,baseline,value,extra_moves,extra_species,extra_assets,extra_mail,extra_abilities,extra_items,extra_animations)
        elif tool in ('assets.copy-metatile','assets.copy-pattern'):
            if data['revision']!='new' or value is not None:raise FileExistsError('复制元瓦片需要新的素材集标识')
            import studio_metatile_copy
            name=args.get('map')
            if not isinstance(name,str)or not name:raise ValueError('需要来源地图')
            source=(drafts.get(('maps',name))or local.get(('maps',name))or read_target('maps',name))['value']
            if not isinstance(source,dict):raise ValueError('来源地图不存在')
            info=studio.studio_tilesets.info(studio,studio.map_info(source.get('template_map',name)),source)
            data['value']=(studio_metatile_copy.pattern if tool=='assets.copy-pattern' else studio_metatile_copy.create)(studio,id,args,info=info)
        elif tool in ('assets.remove-item','assets.remove-frame'):
            if value is None:raise ValueError('请先创建素材集')
            if tool=='assets.remove-item':
                kind=args.get('kind');identity=args.get('id')
                if set(args)!={'kind','id'} or kind not in ('tiles','metatiles','prefabs','sprites'):raise ValueError('需要素材类型 kind 和标识 id')
                if not any(v['id']==identity for v in value[kind]):raise ValueError('未知素材')
                refs=[m['name'] for m in value['metatiles'] if any(p and p['tile']==identity for p in m['tiles'])] if kind=='tiles' else [p['name'] for p in value['prefabs'] if identity in p['cells']] if kind=='metatiles' else ['战斗背景 '+terrain for terrain,prefab in value.get('battle_backgrounds',{}).items() if prefab==identity] if kind=='prefabs' else []
                if refs:raise ValueError('素材仍被组合使用：'+', '.join(refs))
                value[kind]=[v for v in value[kind] if v['id']!=identity]
            else:
                sprite=next((v for v in value['sprites'] if v['id']==args.get('sprite')),None);index=args.get('frame')
                if set(args)!={'sprite','frame'} or sprite is None or type(index) is not int or not 0<=index<len(sprite['frames']):raise ValueError('精灵或帧编号无效')
                if len(sprite['frames'])<=1:raise ValueError('精灵至少保留一帧')
                del sprite['frames'][index]
            studio_assets.validate(value)
        elif tool=='assets.recolor':
            if value is None:raise ValueError('请先创建素材集')
            colors=args.get('colors')
            if set(args)-{'colors','palette_index'} or not isinstance(colors,dict) or not colors:raise ValueError('需要非空 colors 调色板修改')
            source=value.get('source_resource');source=source if isinstance(source,dict) else {}
            opaque_zero=source.get('ui_tiles') in ('party','learn_move','hatch_trade','ferry_water','battle_healthbox_colors','battle_message_colors') or any(value.get('ui_tile_banks',{}).get(slot) for slot in ('party','learn_move','hatch_trade','ferry_water','battle_healthbox_colors','battle_message_colors'))
            for index,color in colors.items():
                if index not in {str(i) for i in range(0 if opaque_zero else 1,16)}:raise ValueError('可改色索引为 1–15；索引 0 保持透明')
                if not isinstance(color,str) or not re.fullmatch(r'#[0-9a-fA-F]{6}',color):raise ValueError('颜色需要 #RRGGBB')
            palette_index=args.get('palette_index',0);palettes=[value['palette'],*value.get('extra_palettes',[])]
            if type(palette_index) is not int or not 0<=palette_index<len(palettes):raise ValueError('未知调色板编号')
            for index,color in colors.items():palettes[palette_index][int(index)]=color
            studio_assets.validate(value)
            warnings.append('素材集 '+id+' 的共用调色板已调整，所有引用此素材集的图块和精灵会一起换色。')
        elif tool=='assets.metatile-properties':
            if value is None:raise ValueError('请先创建素材集')
            ids=args.get('metatiles');changes=args.get('changes');limits={'layer':2,'collision':3,'elevation':15,'behavior':511}
            if set(args)!={'metatiles','changes'} or not isinstance(ids,list) or not 1<=len(ids)<=1024 or any(not isinstance(i,str)for i in ids) or len(ids)!=len(set(ids)) or not isinstance(changes,dict) or not changes or set(changes)-set(limits):raise ValueError('需要元瓦片标识和明确的属性修改')
            selected={m['id']:m for m in value['metatiles']}
            if any(i not in selected for i in ids):raise ValueError('未知元瓦片')
            for k,v in changes.items():
                if type(v)is not int or not 0<=v<=limits[k]:raise ValueError('无效元瓦片属性 '+k)
            for i in ids:selected[i].update(changes)
            studio_assets.validate(value)
        elif tool=='assets.sprite-to-prefab':
            if value is None:raise ValueError('素材集不存在')
            import studio_sprite_prefab
            data['value']=studio_sprite_prefab.convert(value,args)
        elif tool=='assets.copy-intro-portrait':
            if data['revision']!='new' or value is not None:raise FileExistsError('复制开场人物需要新的素材集标识')
            import studio_intro_art
            data['value']=studio_intro_art.create(studio,id,args)
        elif tool=='assets.bind-intro-portrait':
            import studio_intro_art
            if value is None:raise ValueError('请先创建素材集')
            if set(args)!={'slot','prefabs'} or not isinstance(args['slot'],str) or args['slot'] not in studio_intro_art.SLOTS:raise ValueError('需要有效 slot 和 prefabs')
            if args['prefabs'] is None:value.setdefault('intro_portraits',{}).pop(args['slot'],None)
            else:value.setdefault('intro_portraits',{})[args['slot']]=args['prefabs']
            studio_assets.validate(value)
        elif tool=='assets.copy-screen':
            if data['revision']!='new' or value is not None:raise FileExistsError('复制界面图片需要新的素材集标识')
            import studio_screen_art
            data['value']=studio_screen_art.create(studio,id,args)
        elif tool=='assets.bind-screen':
            import studio_screen_art
            if value is None:raise ValueError('请先创建素材集')
            if set(args)!={'slot','prefabs'} or not isinstance(args['slot'],str) or args['slot'] not in studio_screen_art.SLOTS:raise ValueError('需要有效 slot 和 prefabs')
            if args['prefabs'] is None:value.setdefault('screen_layers',{}).pop(args['slot'],None)
            else:value.setdefault('screen_layers',{})[args['slot']]=args['prefabs']
            studio_assets.validate(value)
        elif tool=='assets.bind-title':
            import studio_title_art
            if value is None:raise ValueError('请先创建素材集')
            if set(args)!={'slot','prefabs'} or not isinstance(args['slot'],str) or args['slot'] not in studio_title_art.SLOTS:raise ValueError('需要有效 slot 和 prefabs')
            if args['prefabs'] is None:value.setdefault('title_layers',{}).pop(args['slot'],None)
            else:value.setdefault('title_layers',{})[args['slot']]=args['prefabs']
            studio_assets.validate(value)
        elif tool=='assets.copy-title':
            if data['revision']!='new' or value is not None:raise FileExistsError('复制标题需要新的素材集标识')
            import studio_title_art
            data['value']=studio_title_art.create(studio,id,args)
        elif tool=='assets.copy-window':
            if data['revision']!='new' or value is not None:raise FileExistsError('复制窗口需要新的素材集标识')
            import studio_window_art
            data['value']=studio_window_art.create(studio,id,args)
        elif tool=='assets.bind-window':
            import studio_window_art
            if value is None:raise ValueError('素材集不存在')
            if set(args)!={'slot','sprite'} or args['slot'] not in studio_window_art.SLOTS:raise ValueError('需要有效 slot 和 sprite')
            if args['sprite'] is None:value.setdefault('window_frames',{}).pop(args['slot'],None)
            else:value.setdefault('window_frames',{})[args['slot']]=args['sprite']
            studio_assets.validate(value)
        elif tool=='assets.paint-ui-layout':
            if value is None:raise ValueError('素材集不存在')
            import studio_ui_tiles
            data['value']=studio_ui_tiles.paint(studio,value,args)
        elif tool=='assets.copy-ui-tiles':
            if data['revision']!='new' or value is not None:raise FileExistsError('复制界面图块需要新素材集标识')
            import studio_ui_tiles
            data['value']=studio_ui_tiles.create(studio,id,args)
        elif tool=='assets.bind-ui-tiles':
            import studio_ui_tiles
            if value is None:raise ValueError('素材集不存在')
            if set(args)!={'slot','tiles'} or args['slot'] not in studio_ui_tiles.SLOTS:raise ValueError('需要有效 slot 和 tiles')
            if args['tiles'] is None:value.setdefault('ui_tile_banks',{}).pop(args['slot'],None)
            else:value.setdefault('ui_tile_banks',{})[args['slot']]=args['tiles']
            studio_assets.validate(value)
        elif tool=='assets.copy-ui-icons':
            if data['revision']!='new' or value is not None:raise FileExistsError('复制图标需要新素材集标识')
            import studio_ui_art
            data['value']=studio_ui_art.create(studio,id,args)
        elif tool=='assets.bind-ui-icons':
            import studio_ui_art
            if value is None:raise ValueError('素材集不存在')
            if set(args)!={'slot','sprite'} or args['slot'] not in studio_ui_art.SLOTS:raise ValueError('需要有效 slot 和 sprite')
            if args['sprite'] is None:value.setdefault('ui_icons',{}).pop(args['slot'],None)
            else:value.setdefault('ui_icons',{})[args['slot']]=args['sprite']
            studio_assets.validate(value)
        elif tool in ('assets.tile-animation','assets.paint-tile-frame'):
            if value is None:raise ValueError('素材集不存在')
            import studio_tile_animation
            (studio_tile_animation.configure if tool=='assets.tile-animation' else studio_tile_animation.paint)(value,args)
        elif tool=='assets.copy-door':
            if data['revision']!='new' or value is not None:raise FileExistsError('复制门动画需要新的素材集标识')
            import studio_door_art
            name=args.get('map');source=(drafts.get(('maps',name))or local.get(('maps',name))or read_target('maps',name))['value']
            if not isinstance(source,dict):raise ValueError('来源地图不存在')
            info=studio.studio_tilesets.info(studio,studio.map_info(source.get('template_map',name)),source)
            data['value']=studio_door_art.create(studio,id,args,info)
        elif tool=='assets.bind-door':
            if value is None:raise ValueError('请先创建素材集')
            data['value']=__import__('studio_door_art').bind(value,args)
        elif tool=='assets.copy-tileset-animation':
            if data['revision']!='new' or value is not None:raise FileExistsError('复制地图动画需要新的素材集标识')
            import studio_tileset_animation_art
            data['value']=studio_tileset_animation_art.create(studio,id,args)
        elif tool=='assets.bind-tileset-animation':
            import studio_tileset_animation_art
            if value is None:raise ValueError('素材集不存在')
            if set(args)!={'slot','sprite'} or args['slot'] not in studio_tileset_animation_art.SLOTS:raise ValueError('需要有效 slot 和 sprite')
            if args['sprite'] is None:value.setdefault('tileset_animations',{}).pop(args['slot'],None)
            else:value.setdefault('tileset_animations',{})[args['slot']]=args['sprite']
            studio_assets.validate(value)
        elif tool=='assets.paint-sprite':
            import studio_tileset_animation_art
            if value is None:raise ValueError('素材集不存在')
            studio_tileset_animation_art.paint_sprite(value,args)
        elif tool=='assets.copy-player':
            if data['revision']!='new' or value is not None:raise FileExistsError('复制主角需要新的素材集标识')
            import studio_player_art
            data['value']=studio_player_art.create(studio,id,args)
        elif tool=='assets.bind-player':
            import studio_player_art
            if value is None:raise ValueError('素材集不存在')
            if set(args)!={'slot','sprite'} or args['slot'] not in studio_player_art.SLOTS:raise ValueError('需要 slot 和 sprite')
            if args['sprite'] is None:value.setdefault('player_sheets',{}).pop(args['slot'],None)
            else:value.setdefault('player_sheets',{})[args['slot']]=args['sprite']
            studio_assets.validate(value)
        elif tool=='assets.bind-battle-background':
            import studio_battle_art
            if value is None:raise ValueError('素材集不存在')
            terrain=args.get('terrain');prefab=args.get('prefab')
            if terrain not in studio_battle_art.TERRAINS:raise ValueError('未知战斗背景')
            if prefab is None:value.setdefault('battle_backgrounds',{}).pop(terrain,None)
            else:value.setdefault('battle_backgrounds',{})[terrain]=prefab
            studio_assets.validate(value)
        elif tool=='assets.copy-battle-background':
            if data['revision']!='new' or value is not None:raise FileExistsError('复制背景需要新的素材集标识')
            import studio_battle_art
            data['value']=studio_battle_art.create(studio,id,args)
        elif tool=='assets.copy-resource':
            if data['revision']!='new' or value is not None:raise FileExistsError('复制资源需要新的素材集标识')
            import studio_resource_copy
            data['value']=studio_resource_copy.create(studio,id,args)
        elif tool=='assets.replace':
            value=copy.deepcopy(args['value']);studio_assets.validate(value)
            if value['id']!=id:raise ValueError('素材集目标与标识不一致')
            data['value']=value
        else:
            if value is None:raise ValueError('地图不存在，请先使用 map.create')
            source=value.get('template_map',id) if data['revision']=='new' else id
            info=studio.read_map(source,value)
            event_draft=drafts.get(('events',id)) or local.get(('events',id))
            if event_draft:info['events']=event_draft['value']
            elif data['revision']=='new':info['events']=json.loads(value['events_json'])
            if tool=='map.palette':
                data['value']=__import__('studio_map_palettes').patch(value,args);continue
            if tool=='map.unmount':
                if set(args)!={'asset'} or not isinstance(args['asset'],str):raise ValueError('卸载需要 asset')
                data['value']=studio.unmount_asset(source,value,args['asset']);continue
            if tool=='map.mount':
                asset_id=args.get('asset')
                if not isinstance(asset_id,str):raise ValueError('需要素材集标识')
                asset=drafts.get(('assets',asset_id)) or local.get(('assets',asset_id)) or read_target('assets',asset_id)
                if not asset['value']:raise ValueError('未知素材集')
                data['value']=studio.mount_asset(source,value,asset_id,asset['value'])['value'];continue
            if value.get('custom_tilesets'):
                compiled=studio_assets.compile_mounts(studio.studio_tilesets.info(studio,studio.map_info(source),value),value.get('extra',[]),value['custom_tilesets']);info['custom_start']=compiled['start']
                for bundle in value['custom_tilesets']:
                    pack=next(p for p in compiled['packs'] if p['id']==bundle['id']);metas={m['id']:m for m in bundle['metatiles']}
                    for prefab in bundle['prefabs']:
                        cells=[None if c is None else pack['metatiles'][c]|(metas[c].get('collision',0)<<10)|(metas[c].get('elevation',0)<<12) for c in prefab['cells']]
                        info['prefabs']['items'].append(dict(name=bundle['id']+':'+prefab['id'],pattern=dict(width=prefab['width'],height=prefab['height'],cells=cells,fromMap=True)))
            if tool.startswith('cave.'):
                if not value.get('source_document'):raise ValueError('此地图没有洞穴源图层')
                doc=value['source_document']
                if tool=='cave.stamp':
                    mode=args.get('mode');allowed={'prefab','mode'}|({'points'} if mode=='points' else {'rect'} if mode=='rect' else {'start','global'} if mode=='fill' else set())
                    if set(args)-allowed or not isinstance(args.get('prefab'),str) or args['prefab'].count(':')!=1 or mode not in ('points','rect','fill'):raise ValueError('需要已挂载 prefab、mode 和对应坐标')
                    if mode in ('points','rect'):points({k:v for k,v in args.items() if k in ('points','rect')},doc['width'],doc['height'])
                    else:
                        start=args.get('start')
                        if not isinstance(start,list) or len(start)!=2 or any(type(n)is not int for n in start) or not 0<=start[0]<doc['width'] or not 0<=start[1]<doc['height'] or 'global' in args and type(args['global'])is not bool:raise ValueError('桶填需要有效 start 和 global')
                    data['value']=node_edit(tool,value,info,args)
                elif tool=='cave.terraces':
                    from johto_editor_model import cave_cells
                    from johto_rock_terraces import resolve_upper,terrace_footprint
                    if args.get('repair'):doc['upper'],_=resolve_upper(cave_cells(doc),doc['upper'])
                    else:
                        mask=terrace_footprint(cave_cells(doc));doc['upper']=[''.join('1' if (x,y) in mask else '0' for x in range(doc['width']*2)) for y in range(doc['height']*2)]
                    data['value']=__import__('johto_editor_model').source_layout(value,doc)
                else:
                    material=args.get('material');allowed={m['value'] for m in info['authoring']['materials']}|{'~','erase-upper','prop:-','clear-custom'}
                    if material not in allowed:raise ValueError('未知洞穴素材')
                    scale=2 if 'upper' in material else 1;args['points']=points(args,doc['width']*scale,doc['height']*scale)
                    data['value']=node_edit(tool,value,info,args)
            else:
                if value.get('source_document') and tool=='map.stamp':
                    import studio_cave_mounts,johto_editor_model as model
                    doc=studio_cave_mounts.stamp(value['source_document'],args);data['value']=model.source_layout(value,doc);data['value']['source_document']=doc;continue
                if value.get('source_document'):raise ValueError('洞穴源地图请使用 cave 工具')
                if tool in ('map.paint','map.smart-path'):args['points']=points(args,value['width'],value['height'])
                if tool=='map.smart-path':
                    tiles=args.get('tiles')
                    if not isinstance(tiles,list) or len(tiles)!=9 or any(type(v) is not int or v not in info['valid'] for v in tiles):raise ValueError('智能路径需要九个有效元瓦片')
                if tool=='map.resize' and (type(args.get('fill')) is not int or not 0<=args['fill']<=65535 or args['fill']&1023 not in info['valid']):raise ValueError('无效图外填充')
                if tool=='map.maze':
                    if 'rect' not in args:raise ValueError('迷宫需要 rect')
                    points(args,value['width'],value['height'])
                    if args.get('brush') not in ('forest','walls'):raise ValueError('迷宫需要 forest 或 walls')
                    if type(args.get('seed')) is not int or not 0<=args['seed']<=4294967295:raise ValueError('迷宫需要无符号整数 seed')
                    if type(args.get('floor')) is not int or args['floor'] not in info['valid']:raise ValueError('无效迷宫地面')
                    if args['brush']=='walls':
                        tiles=args.get('tiles')
                        if not isinstance(tiles,list) or len(tiles)!=9 or any(type(v) is not int or v not in info['valid'] for v in tiles):raise ValueError('墙体需要九个有效元瓦片')
                if tool=='map.building':
                    if 'rect' not in args:raise ValueError('建筑拉伸需要 rect')
                    points(args,value['width'],value['height'])
                    prefab=next((p for p in info['prefabs']['items'] if p['name']==args.get('prefab')),None)
                    if prefab is None:raise ValueError('未知建筑预制件')
                    l,t,r,b=args['rect'];pattern=prefab['pattern']
                    if r-l+1<pattern['width'] or b-t+1<pattern['height']:raise ValueError('建筑区域不能小于原始预制件')
                if tool=='map.stamp':
                    for k in ('x','y'):
                        if type(args.get(k)) is not int:raise ValueError('放置位置需要整数')
                data['value']=node_edit(tool,value,info,args)
    final_scopes={k:d['value']for k,d in {**local,**drafts}.items()}
    for name,event in pending_cancellations:
        events=final_scopes.get(('events',name),{})
        refs=studio.studio_npc_removal.references(studio,name,events,event,event['object_id'],final_scopes)
        if refs:raise ValueError('取消后的 NPC '+event['local_id']+' 在方案后续仍被引用：'+'；'.join(refs[:12]))
    # Promote the authored transport graph's unsaved dependencies as one group.
    def transport_dependency(key):
        if key in drafts or key not in local:return False
        current=local[key];dependency=read_target(*key)
        if dependency['revision']!=current['revision']:raise FileExistsError('关联内容源版本已变化')
        dependency.update(before=copy.deepcopy(current['value']),value=copy.deepcopy(current['value']));drafts[key]=dependency;return True
    changed=True
    while changed:
        changed=False
        for (table,key),d in list(drafts.items()):
            if studio.studio_record_removal.pending(d['value']):continue
            import studio_pending_dependencies
            for dependency in sorted(studio_pending_dependencies.references(table,key,d['value'],local)):
                changed=transport_dependency(dependency) or changed
            if table=='regions':
                for region in d['value']['regions']:
                    for name in region['positions']:
                        pending=local.get(('maps',name))
                        if pending and pending['revision']=='new':changed=transport_dependency(('maps',name)) or changed
            elif table=='maps' and d['revision']=='new':
                for related in ('events','encounters','map-settings','map-bindings'):changed=transport_dependency((related,key)) or changed
            if table=='events':
                labels={row.get('script') for group in ('objects','bg_events','coord_events') for row in d['value'].get(group,[]) if isinstance(row,dict)}
                for pending,current in local.items():
                    if pending[0] in studio.studio_script_flow.TABLES and current['revision']=='new' and labels & ({pending[1]}|set((current.get('value') or {}).get('stmts',{}))):changed=transport_dependency(pending) or changed
            if table=='events' and any(n.get('prize_counter') for n in d['value'].get('objects',[])):
                changed=transport_dependency(('prizes',key)) or changed
                changed=transport_dependency(('maps',key)) or changed
            elif table=='prizes':
                changed=transport_dependency(('maps',key)) or changed
                for pending,current in local.items():
                    if not isinstance(current.get('value'),dict):continue
                    name=current['value'].get('name')
                    if pending[0]=='species' and name in d['value'].get('mons',{}) or pending[0]=='items' and name in {*d['value'].get('items',{}),*d['value'].get('tms',{})}:changed=transport_dependency(pending) or changed
            elif table=='new-game':
                config=d['value'];changed=transport_dependency(('maps',config['spawn']['map'])) or changed
                refs={'species':{m['species'] for m in config['party']},'moves':{n for m in config['party'] for n in m['moves']},'items':{r['item'] for field in ('bag','pc_items') for r in config[field]}|{m['held_item'] for m in config['party']}}
                for pending,current in local.items():
                    if pending[0] in refs and isinstance(current.get('value'),dict) and current['value'].get('name') in refs[pending[0]]:changed=transport_dependency(pending) or changed
            elif table=='items':
                species=d['value'].get('machine_compatibility',{}).get('species',[])
                for pending,current in local.items():
                    if not isinstance(current.get('value'),dict):continue
                    name=current['value'].get('name')
                    if pending[0]=='species' and name in species or pending[0]=='moves' and name==d['value'].get('teach'):changed=transport_dependency(pending) or changed
            elif table=='ferry-ports':changed=transport_dependency(('maps',d['value'].get('map') if isinstance(d['value'].get('map'),str) else None)) or changed
            elif table=='ferry-routes':
                for port in studio.studio_ferry_routes.identity(studio,key):changed=transport_dependency(('ferry-ports',port)) or changed
                for requirement in d['value'].get('requirements',[]) if isinstance(d['value'].get('requirements',[]),list) else []:
                    if isinstance(requirement,dict) and requirement.get('kind')=='item':
                        for pending,current in local.items():
                            if pending[0]=='items' and isinstance(current.get('value'),dict) and 'ITEM_'+str(current['value'].get('name'))==requirement.get('item'):changed=transport_dependency(pending) or changed
            elif table in studio.studio_script_flow.TABLES and d.get('value'):
                commands=[command for rows in d['value'].get('stmts',{}).values() for command in rows]
                if d['revision']=='new':
                    for op,args in commands:
                        if op in ('msgbox','message','messageautoscroll','braillemessage','giveitem_msg','msgreceiveditem') and args and local.get(('texts',args[0]),{}).get('revision')=='new':changed=transport_dependency(('texts',args[0])) or changed
                        ref=studio.studio_script_flow.target([op,args])
                        if ref:
                            for pending,current in local.items():
                                if pending[0] in studio.studio_script_flow.TABLES and current['revision']=='new' and ref in ({pending[1]}|set((current.get('value') or {}).get('stmts',{}))):changed=transport_dependency(pending) or changed
                if any(op=='special' and args==['DrawStudioFerryDestinationMenu'] for op,args in commands):
                    for op,args in commands:
                        if op=='msgbox' and args:changed=transport_dependency(('texts',args[0])) or changed
                        if op=='setvar' and len(args)==2 and args[0]=='VAR_0x8004':
                            origin=args[1];changed=transport_dependency(('ferry-ports',origin)) or changed
                            for pending in local:
                                if pending[0]=='ferry-routes' and pending[1].split(':')[0]==origin:changed=transport_dependency(pending) or changed
    final_values={k:d['value'] for k,d in {**local,**drafts}.items()}
    __import__('studio_material_trim').validate_scopes(studio,final_values)
    for (table,identity),value in final_values.items():
        studio.studio_record_removal.reject_retired_references(studio,table,value)
    import studio_battle_art
    studio_battle_art.validate_library(studio.ROOT,{i:v for (t,i),v in final_values.items() if t=='assets'})
    import studio_player_art
    studio_player_art.validate_library(studio.ROOT,{i:v for (t,i),v in final_values.items() if t=='assets'})
    import studio_tileset_animation_art
    studio_tileset_animation_art.validate_library(studio.ROOT,{i:v for (t,i),v in final_values.items() if t=='assets'})
    import studio_window_art
    studio_window_art.validate_library(studio.ROOT,{i:v for (t,i),v in final_values.items() if t=='assets'})
    import studio_title_art
    studio_title_art.validate_library(studio.ROOT,{i:v for (t,i),v in final_values.items() if t=='assets'})
    import studio_screen_art
    studio_screen_art.validate_library(studio.ROOT,{i:v for (t,i),v in final_values.items() if t=='assets'})
    import studio_intro_art
    studio_intro_art.validate_library(studio.ROOT,{i:v for (t,i),v in final_values.items() if t=='assets'})
    import studio_ui_art
    studio_ui_art.validate_library(studio.ROOT,{i:v for (t,i),v in final_values.items() if t=='assets'})
    import studio_ui_tiles
    studio_ui_tiles.validate_library(studio.ROOT,{i:v for (t,i),v in final_values.items() if t=='assets'})
    studio.studio_credits_timeline.validate_scopes(studio,final_values)
    studio.studio_ferry_routes.validate_scopes(studio,final_values)
    studio.studio_prizes.validate_scopes(studio,final_values)
    studio.studio_ferry_ports.validate_scopes(studio,final_values)
    studio.studio_heal_locations.validate_scopes(studio,final_values)
    studio_audio_bindings.validate_scopes(studio,final_values)
    studio.studio_new_game.validate_scopes(studio,final_values)
    studio.studio_easy_chat.validate_scopes(studio,final_values)
    studio_world_map.validate_scopes(final_values)
    studio.studio_movements.validate_scopes(studio,final_values)
    for (table,id),d in drafts.items():
        if studio.studio_record_removal.pending(d['value']):studio.studio_record_removal.validate(studio,table,id,d['value'],final_values)
        if table=='map-bindings':
            studio.studio_map_bindings.validate(studio,id,d['value'],d['before'],[i for (t,i),v in {**local,**drafts}.items() if t=='maps' and v.get('value')],{i:v['value'] for (t,i),v in {**local,**drafts}.items() if t in ('scripts','map-scripts') and v.get('value')})
    # Keep pending held items in the same reversible/saveable trainer group.
    for (table,key),entry in list(drafts.items()):
        if table=='trainers' and not studio.studio_record_removal.pending(entry['value']):
            names={m.get('held_item','NONE') for m in entry['value']['party']}
            for pending,current in local.items():
                if pending[0]=='items' and isinstance(current.get('value'),dict) and current['value'].get('name') in names:transport_dependency(pending)
    proposed_movements={i for (t,i),d in {**local,**drafts}.items() if t=='movements' and d.get('value')}
    studio.studio_move_animations.validate_scopes(studio,{k:d['value'] for k,d in drafts.items()})
    proposed_labels={label for (table,id),d in {**local,**drafts}.items() if table in studio.studio_script_flow.TABLES and d.get('value') for label in d['value'].get('stmts',{})}
    for (table,id),d in drafts.items():
        if table in studio.studio_script_flow.TABLES and not studio.studio_record_removal.pending(d['value']):studio.studio_record_removal.validate_trainer_references(studio,d['value'])
        if table in studio.studio_script_flow.TABLES and d.get('value',{}).get('studio_flow'):
            texts=set(studio.table_root('texts')[3])|{i for (t,i),v in {**local,**drafts}.items() if t=='texts'}
            studio.studio_script_flow.validate_program(studio.ROOT,d['value'],d.get('before'),texts,proposed_labels,id,programs=[v['value'] for k,v in {**local,**drafts}.items() if k!=(table,id) and v.get('value')],movement_extra=proposed_movements)
        if table in studio.studio_script_flow.TABLES and d.get('before') and not studio.studio_record_removal.pending(d['value']):
            studio.studio_script_flow.validate_changes(studio.ROOT,d['before'],d['value'],proposed_labels,proposed_movements)
    import studio_script_operands
    studio_script_operands.validate_scopes(studio,{k:v['value'] for k,v in {**local,**drafts}.items()},targets=set(drafts))
    studio.studio_shops.validate_batch(studio.ROOT,list(drafts.values()),list(local.values()))
    def map_events(name,after=False):
        current=({**local,**drafts} if after else local).get(('events',name))
        if current is not None:return {} if studio.studio_record_removal.pending(current['value']) else current['value']
        if name not in studio.map_registry():return {}
        layer=studio.studio_layouts.entry(studio.ROOT,name) or {}
        return json.loads(layer.get('events_json') or studio.map_info(name)['events'].read_text())
    before_bundles=[d['value'] for (t,i),d in local.items() if t=='assets' and d['value'] and not studio.studio_record_removal.pending(d['value'])]
    after_bundles=[d['value'] for (t,i),d in {**local,**drafts}.items() if t=='assets' and d['value'] and not studio.studio_record_removal.pending(d['value'])]
    extra_abilities=[i for (t,i),d in {**local,**drafts}.items() if t=='abilities' and d.get('value') and not studio.studio_record_removal.pending(d['value']) and not d['value'].get('studio_retired')]
    final_species=[d['value']['name'] for (t,i),d in {**local,**drafts}.items() if t=='species' and d.get('value') and not studio.studio_record_removal.pending(d['value'])]
    for data in drafts.values():
        if studio.studio_record_removal.pending(data['value']):continue
        if data['table']=='species':studio.studio_species.studio_species_art.validate(studio.ROOT,data['value'],after_bundles)
        if data['table']=='items':studio.studio_items.validate(studio,data['value'],extra_moves,after_bundles,final_species)
        if data['table']=='trainers':studio.studio_trainer_art.validate(studio.ROOT,data['value'].get('pic'),after_bundles)
        if data['table']=='audio':
            data['audio_metadata'],raw=studio_audio_import.validate(studio.ROOT,data['id'],data['value'])
            data['audio_waveform']=studio_audio_import.waveform(raw)
            if data.get('before',{}):
                _,before_raw=studio_audio_import.validate(studio.ROOT,data['id'],studio_audio_import.payload(data['before']))
                data['before_audio_waveform']=studio_audio_import.waveform(before_raw)
        if data['table']=='assets':
            import studio_resource_copy
            for field,bundle in [('before_image',data['before']),('image',data['value'])]:
                image=studio_resource_copy.preview(bundle)
                if image:data[field]=image
            if data.get('image'):warnings.append('素材预览展示所有 tile 与每个精灵的首帧；完整动画和预制件请在像素编辑器中检查。')
        if data['table']=='world-maps':
            studio_world_map.validate(data['value'],extra_maps={i:d['value'] for (t,i),d in {**local,**drafts}.items() if t=='maps' and d.get('value') and not studio.studio_record_removal.pending(d['value'])})
        elif data['table']=='regions':
            studio_region_tools.regions.validate(data['value'],studio_region_tools.current({**local,**drafts}))
        elif data['table']=='species' and data['value'].get('template_species'):
            from PIL import Image
            studio.studio_species.validate(studio,data['value'],after_bundles,[i for (t,i),d in {**local,**drafts}.items() if t=='audio' and d.get('value') and not studio.studio_record_removal.pending(d['value']) and d['value']['kind']=='sfx'],extra_abilities)
            art=studio.studio_species.studio_species_art.sprites(studio.ROOT,after_bundles)
            sprite=art.get(data['value'].get('front_sprite'))
            if sprite:data['image']=studio.png(Image.frombytes('RGBA',(sprite['size'],sprite['size']),sprite['frames'][0]))
        elif data['table']=='species' and 'cry' in data['value']:
            studio.studio_species.validate_cry(studio.ROOT,data['value']['cry'],data['value']['name'],[i for (t,i),d in {**local,**drafts}.items() if t=='audio' and d.get('value') and not studio.studio_record_removal.pending(d['value']) and d['value']['kind']=='sfx'])
        elif data['table']=='maps' and data['value'].get('source_document'):

            import johto_editor_model as model
            __import__('studio_cave_mounts').protect(data['value']['source_document'],map_events(data['id'],True))
            p=model.preview(data['value']['source_document'])
            if p['errors']:raise ValueError('；'.join(p['errors']))
            warnings.extend(p.get('warnings',[]));data['border_image']=p.get('border_image')
            if data['before']:
                before_preview=model.preview(data['before']['source_document']);data['before_border_image']=before_preview.get('border_image')
            import studio_regions
            data['image']=studio_regions.draft_thumbnail(data['id'],data['value'],map_events(data['id'],True),after_bundles)['image']
            if data['before']:data['before_image']=studio_regions.draft_thumbnail(data['id'],data['before'],map_events(data['id']),before_bundles)['image']
        elif data['table']=='maps':
            source=data['value'].get('template_map',data['id']) if data['revision']=='new' else data['id']
            if data['before'] is not None:data['before_image']=map_preview(source,data['before'],map_events(data['id']),before_bundles)
            data['image']=map_preview(source,data['value'],map_events(data['id'],True),after_bundles)
        elif data['table']=='events':
            layout=(drafts.get(('maps',data['id'])) or local.get(('maps',data['id'])) or read_target('maps',data['id']))['value']
            if data['revision']=='new':studio.studio_layouts.bounds(data['value'],layout['width'],layout['height'])
            source=layout.get('template_map',data['id']) if data['revision']=='new' else data['id']
            data['before_image']=map_preview(source,layout,data['before'] or {},before_bundles);data['image']=map_preview(source,layout,data['value'],after_bundles)
    return dict(summary=plan.get('summary',''),drafts=list(drafts.values()),images=images,notes=plan.get('notes',[])+warnings)


def save_batch(drafts):
    if not isinstance(drafts,list) or not 1<=len(drafts)<=100:raise ValueError('保存批次需要 1–100 个目标')
    import studio_workspace
    drafts=studio_workspace.prepare(studio,drafts,read_target)
    scope_overrides={(d['table'],d['id']):d['value'] for d in drafts}
    import studio_script_operands
    studio_script_operands.validate_scopes(studio,scope_overrides)
    __import__('studio_material_trim').validate_scopes(studio,scope_overrides)
    import studio_battle_art
    battle_overrides={i:v for (t,i),v in scope_overrides.items() if t=='assets'}
    studio_battle_art.validate_library(studio.ROOT,battle_overrides)
    import studio_player_art
    studio_player_art.validate_library(studio.ROOT,battle_overrides)
    import studio_tileset_animation_art
    studio_tileset_animation_art.validate_library(studio.ROOT,battle_overrides)
    import studio_window_art
    studio_window_art.validate_library(studio.ROOT,battle_overrides)
    import studio_title_art
    studio_title_art.validate_library(studio.ROOT,battle_overrides)
    import studio_screen_art
    studio_screen_art.validate_library(studio.ROOT,battle_overrides)
    import studio_intro_art
    studio_intro_art.validate_library(studio.ROOT,battle_overrides)
    import studio_ui_art
    studio_ui_art.validate_library(studio.ROOT,battle_overrides)
    import studio_ui_tiles
    studio_ui_tiles.validate_library(studio.ROOT,battle_overrides)
    studio.studio_move_animations.validate_scopes(studio,scope_overrides)
    studio.studio_credits_timeline.validate_scopes(studio,scope_overrides)
    studio.studio_ferry_routes.validate_scopes(studio,scope_overrides)
    studio.studio_prizes.validate_scopes(studio,scope_overrides)
    studio.studio_ferry_ports.validate_scopes(studio,scope_overrides)
    studio.studio_heal_locations.validate_scopes(studio,scope_overrides)
    studio_audio_bindings.validate_scopes(studio,scope_overrides)
    studio.studio_new_game.validate_scopes(studio,scope_overrides)
    studio.studio_easy_chat.validate_scopes(studio,scope_overrides)
    studio_world_map.validate_scopes(scope_overrides)
    studio.studio_movements.validate_scopes(studio,scope_overrides)
    studio.studio_shops.validate_batch(studio.ROOT,drafts,read=read_target)
    shifts=studio_map_shift.validate_batch(studio,drafts)
    warp_shapes=studio_warp_removal.validate_batch(studio,drafts)
    backups={};keys=set()
    for d in drafts:
        key=(d['table'],d['id'])
        identity=studio.studio_record_removal.target_identity(studio,*key)
        if identity in keys:raise ValueError('批次目标重复（编号与标识可能指向同一记录）')
        keys.add(identity);fresh=read_target(*key)
        if fresh['revision']!=d['revision']:raise FileExistsError(f'{key[0]}:{key[1]} 已变化；整组未保存')
        if d['table']=='maps' and studio.studio_record_removal.pending(d['value']):paths=studio.studio_record_removal.studio_map_removal.paths(studio)
        elif d['table']=='world-maps':paths=[studio_world_map.path()]
        elif d['table']=='regions':paths=[studio_region_tools.regions.path(),studio.studio_layouts.path(studio.ROOT)]
        elif d['table']=='growth':paths=[studio.ROOT/'assets'/name for name in studio.studio_growth.FILES]
        elif d['table']=='assets':paths=[studio_assets.path(studio.ROOT)]
        elif d['table']=='audio-bindings':paths=[studio_audio_bindings.path(studio.ROOT)]
        elif d['table']=='audio':paths=[studio_audio_import.path(studio.ROOT),studio_audio_import.wav_path(studio.ROOT,d['id'])]
        elif d['table']=='maps' or d['table']=='events' and (d['revision']=='new' or d['id'].startswith('Johto_') or studio.studio_layouts.entry(studio.ROOT,d['id'])):
            paths=[studio.studio_layouts.path(studio.ROOT)]
            if d['table']=='maps' and d['value'].get('source_document') and not __import__('studio_cave_source').independent(d['value']['source_document']):
                import johto_editor_model as model
                paths.append(model.project_path(d['value']['source_document']['id']))
        elif d['table']=='events':paths=[studio.map_info(d['id'])['events']]
        else:paths=[studio.table_root(d['table'])[0]]
        if d['table']=='species':paths.extend(studio.ROOT/'assets'/name for name in __import__('studio_species_records').FILES)
        if d['table']=='items':paths.append(studio.ROOT/'assets/item_icons.json')
        if d['table']=='moves':paths.append(studio.ROOT/'assets/move_anims.json')
        for p in paths:
            if p not in backups:backups[p]=p.read_bytes() if p.exists() else None
    try:
        # Dependencies must be available before script validation and NPC binding.
        for d in sorted(drafts,key=lambda d:100 if studio.studio_record_removal.pending(d['value']) else {'abilities':-5,'trade-mail':0,'audio':-4,'audio-bindings':-3.5,'assets':-3,'movements':2.5,'species':-2,'moves':-1,'items':-0.5,'texts':0,'trainers':0,'scripts':1,'map-scripts':1,'trigger-scripts':1,'map-bindings':3,'map-settings':3,'prizes':2.75,'heal-locations':4,'ferry-ports':4,'ferry-routes':5,'events':3,'encounters':3,'regions':4,'world-maps':5}.get(d['table'],2)):
            table,id,value=d['table'],d['id'],copy.deepcopy(d['value']);expected=read_target(table,id)['revision']
            if isinstance(value,dict):value.pop(studio_map_shift.MARKER,None)
            if table=='events':value.pop(studio_warp_removal.MARKER,None)
            if studio.studio_record_removal.pending(value):studio.studio_record_removal.save(studio,table,id,value,expected,{(v['table'],v['id']):v['value'] for v in drafts})
            elif table=='world-maps':studio_world_map.save(value,expected)
            elif table=='regions':studio_region_tools.regions.save(value,expected)
            elif table=='assets':studio_assets.save(studio.ROOT,value,expected,battle_overrides=battle_overrides,timeline_value=scope_overrides.get(('credits-timeline','overview')))
            elif table=='audio-bindings':studio_audio_bindings.save(studio.ROOT,value,expected)
            elif table=='audio':studio_audio_import.save(studio.ROOT,id,value,expected)
            elif table=='maps':
                if expected=='new':
                    if value.get('tileset')!=studio.studio_layouts.signature(studio.map_info(value.get('template_map'))):raise FileExistsError('地图模板素材已变化，请重新生成方案')
                    studio.create_map(id,value.get('template_map'),value['width'],value['height'],(studio.atlas(studio.map_info(value['template_map']))[1][0]|0x3000) if value.get('tileset_map') else value.get('border_fill'),'cave' if __import__('studio_cave_source').independent(value.get('source_document')) else 'tiles')
                    expected=read_target(table,id)['revision']
                studio.save_map(id,value['blocks'],expected,value['width'],value['height'],value.get('extra'),value.get('border_fill'),value.get('source_document'),value.get('custom_tilesets'),event_shift=shifts.get(id),border_pattern=value.get('border_pattern'),tileset_map=value.get('tileset_map'),tileset_revision=value.get('tileset_revision'),world_value=scope_overrides.get(('world-maps','overview')),timeline_value=scope_overrides.get(('credits-timeline','overview')),heal_values=scope_overrides,palette_overrides=value.get('palette_overrides',{}),material_trim=value.get('material_trim'))
            elif table=='events' and warp_shapes:studio.save_record(table,id,value,expected,event_targets={v['id']:v['value'] for v in drafts if v['table']=='events'},warp_shape=warp_shapes.get(id),scope_overrides=scope_overrides)
            elif table=='events' and any(d['table']=='events' and len(d['value'].get('warps',[]))>len((d.get('before') or {}).get('warps',[])) for d in drafts):studio.save_record(table,id,value,expected,event_targets={d['id']:d['value'] for d in drafts if d['table']=='events'},scope_overrides=scope_overrides)
            elif table in studio.studio_script_flow.TABLES:studio.save_record(table,id,value,expected,script_targets={label for d in drafts if d['table'] in studio.studio_script_flow.TABLES for label in d['value'].get('stmts',{})},movement_targets={d['id'] for d in drafts if d['table']=='movements' and d['value']},scope_overrides=scope_overrides)
            else:studio.save_record(table,id,value,expected,scope_overrides=scope_overrides)
    except Exception:
        for p,raw in backups.items():
            if raw is None:p.unlink(missing_ok=True)
            else:
                tmp=p.with_suffix(p.suffix+'.rollback');tmp.write_bytes(raw);tmp.replace(p)
        raise
    return dict(saved=[dict(table=d['table'],id=d['id'],revision=read_target(d['table'],d['id'])['revision']) for d in drafts])


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('command',choices=['describe','catalog','records','read','context','preview','image-import','audio','audio-draft','art-sources','map-capacity']);p.add_argument('--table');p.add_argument('--id');p.add_argument('--input',type=Path);p.add_argument('--group',default='objects',choices=['map','objects','warps','coord_events','bg_events']);p.add_argument('--index',type=int,default=0)
    p.add_argument('--audio',type=Path);p.add_argument('--loop-start-frame',type=int,default=0);p.add_argument('--image',type=Path);p.add_argument('--provider',choices=['manual','codex-imagegen'],default='manual');a=p.parse_args()
    if a.command=='describe':result=dict(tools=TOOLS,schema=SCHEMA,read_tools={'map-capacity':'CLI: map-capacity --id MAP [--input draft.json]. Read-only native/terrain/mounted metatile, deduplicated tile, animation destination and palette budget. Input is the full current unsaved map value; visible usage is not a safe deletion list.'},tileset_animation_slots=__import__('studio_tileset_animation_art').catalog())
    elif a.command=='map-capacity':
        if not a.id:p.error('map-capacity 需要 --id 地图标识')
        result=__import__('studio_material_capacity').read(studio,a.id,json.loads(a.input.read_text()) if a.input else None)
    elif a.command=='catalog':result=studio.catalog()
    elif a.command=='art-sources':
        import studio_art_sources
        result=studio_art_sources.catalog(studio.ROOT,a.table,a.id)
    elif a.command=='audio-draft':
        import base64
        if not a.audio or not a.id or a.table not in ('bgm','sfx'):p.error('audio-draft 需要 --audio WAV路径 --id 新标识 --table bgm|sfx')
        with a.audio.open('rb') as source:raw=source.read(studio_audio_import.MAX_BYTES+1)
        value=dict(kind=a.table,wav_base64=base64.b64encode(raw).decode(),loop_start_frame=a.loop_start_frame)
        studio_audio_import.validate(studio.ROOT,a.id,value)
        result=dict(summary='导入音频 '+a.id,operations=[dict(tool='audio.import',target=a.id,args_json=json.dumps(value))],notes=[])
    elif a.command=='audio':
        import studio_audio
        rows=studio_audio.catalog(studio.ROOT,a.table or 'bgm');result=[r for r in rows if not a.id or r['id']==a.id]
    elif a.command=='records':result=studio.records(a.table)
    elif a.command=='read':result=read_target(a.table,a.id)
    elif a.command=='context':
        if not a.id:p.error('context 需要 --id 地图标识')
        result=studio.studio_links.context(studio,a.id,a.group,a.index,json.loads(a.input.read_text()) if a.input else None)
    elif a.command=='image-import':
        from studio_images import import_draft
        if not a.image or not a.input:p.error('image-import 需要 --image PNG路径 和 --input 草稿说明.json')
        with a.image.open('rb') as source:raw=source.read(40*1024*1024+1)
        result=import_draft(studio.ROOT,raw,json.loads(a.input.read_text()),a.provider)
        result.pop('image',None)
    else:result=preview(json.loads(a.input.read_text() if a.input else sys.stdin.read()))
    print(json.dumps(result,ensure_ascii=False))
if __name__=='__main__':main()
