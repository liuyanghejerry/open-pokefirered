use super::*;

type FieldTilePalettes = [[Rgba; 16]; 16];

pub(super) struct FieldRenderScratch {
    pub(super) bg_rgba: FrameBuffer,
    pub(super) bg_prio: Vec<u8>,
    pub(super) objects: FrameBuffer,
    pub(super) sprite_layer: FrameBuffer,
    pub(super) priorities: Vec<u8>,
    pub(super) slice_row: Option<FrameBuffer>,
    pub(super) palettes: Vec<(*const GameMap, FieldTilePalettes)>,
    pub(super) sprite_order: Vec<(u8, i32, i32, usize, FieldSprite)>,
}

impl FieldRenderScratch {
    fn new_boxed() -> Box<Self> {
        let px = (SCREEN_W * SCREEN_H) as usize;
        Box::new(Self {
            bg_rgba: FireRedGame::transparent_field_layer(),
            bg_prio: vec![u8::MAX; px],
            objects: FireRedGame::transparent_field_layer(),
            sprite_layer: FireRedGame::transparent_field_layer(),
            priorities: vec![u8::MAX; px],
            slice_row: None,
            palettes: Vec::with_capacity(8),
            sprite_order: Vec::with_capacity(32),
        })
    }
}

// SAFETY: `palettes` is cleared before and after every single-frame borrow and
// never retains pointers across calls.
unsafe impl Send for FieldRenderScratch {}
unsafe impl Sync for FieldRenderScratch {}

impl FireRedGame {
    /// Zero-filled RGBA is already transparent; FrameBuffer::new would clear
    /// the same allocation a second time, pixel by pixel in debug builds.
    pub(super) fn transparent_field_layer() -> FrameBuffer {
        FrameBuffer {
            data: vec![0; (SCREEN_W * SCREEN_H * 4) as usize],
            width: SCREEN_W as u32,
            height: SCREEN_H as u32,
            dirty_region: dotzuki_engine::render::DirtyRegion::full(SCREEN_W as u32, SCREEN_H as u32),
        }
    }

    /// Draw one 4-tile half of a metatile (`base` = 0 bottom layer, 4 top layer).
    /// `map` is the source map (the neighbor for connection-edge tiles, which
    /// carry their own tileset and palettes).
    /// Current positive gamma; entry scripts and Continue share the saved
    /// weather. Negative drought/fog tables have separate paths to port.
    pub(super) fn field_gamma_index(&self) -> u8 { self.weather_gamma.index() }

    pub(super) fn field_sprite_gamma(&self,sprite:FieldSprite)->crate::field_weather::GammaType {
        let graphics=firered_data::object_graphics::ObjectGraphics::shared();
        let slot=match sprite {
            FieldSprite::Player=>graphics.palette_slot(self.player_graphics_id(),&self.vars),
            FieldSprite::Npc(i)=>{
                let npc=&self.npcs[i];
                let id=npc.graphics_id.unwrap_or_else(||graphics.num(&format!("OBJ_EVENT_GFX_{}",npc.sprite_name.to_uppercase())).unwrap_or(16));
                graphics.palette_slot(id,&self.vars)
            }
            // TAG_NONE shadow templates use OBJ palette0. General field
            // effects allocate beyond reserved objects plus weather palette12;
            // all those remaining banks have GAMMA_NORMAL.
            FieldSprite::Shadow(_)|FieldSprite::FlyBird=>0,
            FieldSprite::Ground(i)=>self.ground_sprite_palette(self.ground_sprites.sprites[i]),
            FieldSprite::SsAnne(_)=>10,
            FieldSprite::Rustle(_)|FieldSprite::Dust(_)=>return crate::field_weather::GammaType::Normal,
        };
        crate::field_weather::bank_type(16+slot,Some(12),None,self.teleport_weather_palette_state==1)
    }

    pub(super) fn sweet_scent_colour(&self,c:Rgba,obj:bool) -> Rgba {
        let coeff=self.sweet_scent.as_ref().map(|s|
            if obj {s.fade.obj_coeff()} else {s.fade.bg_coeff()}).unwrap_or(0);
        crate::fade::blend_rgb_target(c,[31,0,0],coeff)
    }

    pub(super) fn draw_half(&self, fb: &mut FrameBuffer, map: &GameMap, entries: &[u16; 8], base: usize, ox: i32, oy: i32) {
        self.draw_half_paletted(fb, map, entries, base, ox, oy, None);
    }

    pub(super) fn field_tile_palette(&self, map: &GameMap, bank: u8) -> [Rgba; 16] {
        let gamma=self.field_gamma_index();
        let ty=crate::field_weather::bank_type(bank,Some(12),None,false);
        let white=self.deoxys_rock_burst.as_ref().filter(|b| b.frame >= 122)
            .map_or(0, |b| 16 - ((b.frame - 122) / 2).min(16) as u16);
        let scent=self.sweet_scent.as_ref().map_or(0, |s| s.fade.bg_coeff());
        let league_override;
        let source = if bank == 7
            && std::ptr::eq(map, &self.map)
            && is_league_lighting_map(map.name())
        {
            if let Some((champ, step)) = self.league_lighting_bank7 {
                league_override = league_lighting_palette(champ, step);
                &league_override
            } else {
                map.palette(bank)
            }
        } else {
            map.palette(bank)
        };
        std::array::from_fn(|index| {
            let mut c=if self.quest_log_playback.is_some() {
                self.quest_log_gamma_color(self.quest_log_palette_color(source[index],
                    usize::from(bank)*16+index),ty,gamma)
            } else {crate::field_weather::colour(source[index],ty,gamma)};
            if white != 0 {
                for ch in [&mut c.r, &mut c.g, &mut c.b] {
                    *ch = (*ch as u16 + ((255 - *ch as u16) * white / 16)) as u8;
                }
            }
            crate::fade::blend_rgb_target(c,[31,0,0],scent)
        })
    }

    fn draw_half_paletted(&self, fb: &mut FrameBuffer, map: &GameMap, entries: &[u16; 8], base: usize,
        ox: i32, oy: i32, palettes: Option<&FieldTilePalettes>) {
        for q in 0..4 {
            let e = TileEntry::decode(entries[base + q]);
            let Some(tile) = map.tile(e.tile) else {
                continue;
            };
            if tile == &[0u8; 64] {
                continue;
            }
            let qx = ox + (q as i32 % 2) * TILE_I;
            let qy = oy + (q as i32 / 2) * TILE_I;
            if qx >= SCREEN_W || qx + 8 <= 0 || qy >= SCREEN_H || qy + 8 <= 0 {continue;}
            let computed;
            let pal=if let Some(palettes)=palettes {&palettes[usize::from(e.pal)]}
                else {computed=self.field_tile_palette(map,e.pal); &computed};
            // Clip once per tile, then write contiguous RGBA spans. This keeps
            // the same transparent-index and flip rules without a framebuffer
            // bounds check and coordinate conversion for every pixel.
            let x0=(-qx).clamp(0,8) as usize;
            let x1=(fb.width.min(SCREEN_W as u32) as i32-qx).clamp(0,8) as usize;
            let y0=(-qy).clamp(0,8) as usize;
            let y1=(fb.height.min(SCREEN_H as u32) as i32-qy).clamp(0,8) as usize;
            if x0 >= x1 || y0 >= y1 {continue;}
            for row in y0..y1 {
                let py = qy + row as i32;
                let sy = if e.vflip { 7 - row } else { row };
                let start=(py as usize*fb.width as usize+(qx+x0 as i32) as usize)*4;
                for (col,pixel) in (x0..x1).zip(fb.data[start..start+(x1-x0)*4].chunks_exact_mut(4)) {
                    let ci = tile[sy * 8 + if e.hflip { 7 - col } else { col }];
                    if ci == 0 {
                        continue; // transparent
                    }
                    let c = pal[ci as usize];
                    if c.a == 0 {
                        continue;
                    }
                    pixel.copy_from_slice(&[c.r,c.g,c.b,c.a]);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_half_paletted_prio(
        &self,
        fb: &mut FrameBuffer,
        bg_prio: &mut [u8],
        layer_prio: u8,
        map: &GameMap,
        plane: &[u16; 4],
        ox: i32,
        oy: i32,
        palettes: &FieldTilePalettes,
    ) {
        let w = SCREEN_W as usize;
        for q in 0..4 {
            let e = TileEntry::decode(plane[q]);
            let Some(tile) = map.tile(e.tile) else {
                continue;
            };
            if tile == &[0u8; 64] {
                continue;
            }
            let qx = ox + (q as i32 % 2) * TILE_I;
            let qy = oy + (q as i32 / 2) * TILE_I;
            if qx >= SCREEN_W || qx + 8 <= 0 || qy >= SCREEN_H || qy + 8 <= 0 {
                continue;
            }
            let pal = &palettes[usize::from(e.pal)];
            let x0 = (-qx).clamp(0, 8) as usize;
            let x1 = (SCREEN_W - qx).clamp(0, 8) as usize;
            let y0 = (-qy).clamp(0, 8) as usize;
            let y1 = (SCREEN_H - qy).clamp(0, 8) as usize;
            if x0 >= x1 || y0 >= y1 {
                continue;
            }
            for row in y0..y1 {
                let py = (qy + row as i32) as usize;
                let sy = if e.vflip { 7 - row } else { row };
                let px_base = py * w + (qx + x0 as i32) as usize;
                let span_len = x1 - x0;
                let prio_span = &mut bg_prio[px_base..px_base + span_len];
                let rgba_span = &mut fb.data[px_base * 4..(px_base + span_len) * 4];
                for ((col, prio_slot), pixel) in
                    (x0..x1).zip(prio_span.iter_mut()).zip(rgba_span.chunks_exact_mut(4))
                {
                    let ci = tile[sy * 8 + if e.hflip { 7 - col } else { col }];
                    if ci == 0 {
                        continue;
                    }
                    let c = pal[ci as usize];
                    if c.a == 0 {
                        continue;
                    }
                    *prio_slot = layer_prio;
                    pixel.copy_from_slice(&[c.r, c.g, c.b, c.a]);
                }
            }
        }
    }

    /// The map and local coordinates a world-space metatile `(mx, my)` renders
    /// from: the current map when in bounds, else the connected neighbor map at
    /// its translated coordinate (the GBA's map-connection edge rendering —
    /// `FillSouthConnection` etc. copy neighbor rows into the scroll window, so
    /// walking toward an edge shows the neighbor's tiles, not a border wrap).
    /// Off-neighbor coordinates fall back to that map's own border blocks
    /// (`block_at` wraps), matching the real border band beyond connections.
    pub(super) fn tile_source(&self, mx: i32, my: i32) -> (&GameMap, i32, i32) {
        let w = self.map.map_width() as i32;
        let h = self.map.map_height() as i32;
        if self.map.saved_padding_at(mx, my).is_some() {
            // Native LoadSavedMapView overwrote this virtual connection cell.
            return (&self.map, mx, my);
        }
        if mx >= 0 && my >= 0 && mx < w && my < h {
            return (&self.map, mx, my);
        }
        let dims = |name: &str| self.registry.dimensions_of(name);
        if let Some((name, nx, ny)) = firered_data::events::resolve_connection_view(
            &self.events, w, h, mx, my, &dims) {
            if let Some(m) = self.registry.find(name) {
                return (m, nx, ny);
            }
        }
        (&self.map, mx, my)
    }

    /// `--debug-tilemap`: the visible window's own entries, one line per 8x8
    /// tile — `tx ty mx my metatile slot tile palette hflip vflip`, with the
    /// bottom layer's slots first (0..3) and the middle layer's after (4..7).
    /// This is the port's answer to "which tile and palette does this screen
    /// cell use", so it can be compared cell by cell with the ROM's own BG
    /// tilemaps (`tools/mgba/pond_probe.lua` dumps BG1/BG3 + the palettes).
    pub fn debug_tilemap(&self) -> String {
        let cam_x = firered_data::platform::round_f32_i32(self.camera.position.x);
        let cam_y = firered_data::platform::round_f32_i32(self.camera.position.y);
        let mut out = String::new();
        out.push_str(&format!(
            "map {} cam {cam_x} {cam_y}\n",
            self.map.name()
        ));
        let mx0 = cam_x.div_euclid(MT) - 1;
        let my0 = cam_y.div_euclid(MT) - 1;
        let mx1 = (cam_x + SCREEN_W).div_euclid(MT) + 1;
        let my1 = (cam_y + SCREEN_H).div_euclid(MT) + 1;
        for my in my0..=my1 {
            for mx in mx0..=mx1 {
                let (map, lx, ly) = self.tile_source(mx, my);
                let block = map.block_at(lx, ly);
                let id = GameMap::block_metatile_id(block);
                let Some(metatile) = map.metatile(id) else {
                    continue;
                };
                for slot in 0..8usize {
                    let e = TileEntry::decode(metatile.entries[slot]);
                    if e.tile == 0 {
                        continue;
                    }
                    let tx = (mx * MT - cam_x + (slot as i32 % 2) * 8) / 8;
                    let ty = (my * MT - cam_y + (slot as i32 / 2) * 8) / 8;
                    let layer = if slot < 4 { 'b' } else { 'm' };
                    out.push_str(&format!(
                        "{tx} {ty} {layer} {mx} {my} {id} {} {} {} {} {}\n",
                        e.tile,
                        e.pal,
                        u8::from(e.hflip),
                        u8::from(e.vflip),
                        map.name()
                    ));
                }
            }
        }
        out
    }

    /// Draw a metatile's contribution to one pass (`over` = the layer in front of
    /// the player). See [`LayerType`] for the bottom/middle/top mapping.
    /// M1012: the `x` the field's own map layers have to be scrolled by on this
    /// frame — `Some` only while a wild transition is playing `Slice` and its
    /// push is showing (`tEffectX > 0`: during the 32 blink frames and the
    /// `Slice_Init` frame the field's rows are untouched). The ROM scrolls
    /// `BG1/2/3HOFS` and leaves the OBJ layer alone, so this goes into the
    /// field's own two metatile passes, never over the finished frame.
    pub(super) fn slice_shift(&self) -> Option<i32> {
        let intro = self.encounter_intro.as_ref()?;
        if intro.transition != firered_data::battle_transition::Transition::Slice {
            return None;
        }
        (intro.slice.effect_x > 0).then_some(intro.slice.effect_x)
    }

    /// `Slice`'s own screen row 0 (M1012, `docs/regression-m1012` §1.3): of the
    /// 160 rows the transition's HBlank callback feeds, row 0 is the one it
    /// cannot — the callback runs *after* its row is drawn, so row 0 keeps the
    /// previous frame's last write, and its `WIN0H` is the HBlank DMA's last
    /// transfer (the row-159 window of the frame before, see
    /// [`slice_transition`]). The ROM's row 0 comes out scrolled to
    /// `DISPLAY_WIDTH - tEffectX` — an exact pixel fit over the body's 37
    /// frames — and that is content the port's own frame does not hold (it
    /// reaches ~176 px past the screen's right edge), so the row is rendered
    /// here from the map's own metatiles, with the same two passes the field
    /// uses and no sprites (the ROM's OBJ layer is not scrolled, but nothing
    /// is on row 0 in this state either).
    pub(super) fn slice_row0(&self, fb: &mut FrameBuffer, cam_y: i32, scroll: i32) {
        #[cfg(target_os = "none")]
        {
            let mut row_fb = FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, 1),
                Rgba::BLACK,
            );
            let my0 = cam_y.div_euclid(MT) - 1;
            let my1 = cam_y.div_euclid(MT) + 1;
            let mx0 = scroll.div_euclid(MT) - 1;
            let mx1 = (scroll + SCREEN_W).div_euclid(MT) + 1;
            for my in my0..=my1 {
                for mx in mx0..=mx1 {
                    self.draw_metatile(&mut row_fb, mx, my, scroll, cam_y, false);
                }
            }
            if self.overlay_top {
                for my in my0..=my1 {
                    for mx in mx0..=mx1 {
                        self.draw_metatile(&mut row_fb, mx, my, scroll, cam_y, true);
                    }
                }
            }
            if let (Some(src), Some(dst)) = (row_fb.row_slice(0), fb.row_slice_mut(0)) {
                dst.copy_from_slice(src);
            }
            return;
        }
        #[cfg(not(target_os = "none"))]
        {
        let mut pool = self
            .field_render_scratch
            .lock()
            .unwrap()
            .take()
            .unwrap_or_else(FieldRenderScratch::new_boxed);
        let slice_row = pool.slice_row.get_or_insert_with(|| {
            FrameBuffer::new(
                dotzuki_engine::render_config::RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
                Rgba::BLACK,
            )
        });
        slice_row.clear(Rgba::BLACK);
        let my0 = cam_y.div_euclid(MT) - 1;
        let my1 = cam_y.div_euclid(MT) + 1;
        let mx0 = scroll.div_euclid(MT) - 1;
        let mx1 = (scroll + SCREEN_W).div_euclid(MT) + 1;
        for my in my0..=my1 {
            for mx in mx0..=mx1 {
                self.draw_metatile(slice_row, mx, my, scroll, cam_y, false);
            }
        }
        if self.overlay_top {
            for my in my0..=my1 {
                for mx in mx0..=mx1 {
                    self.draw_metatile(slice_row, mx, my, scroll, cam_y, true);
                }
            }
        }
        if let (Some(src), Some(dst)) = (slice_row.row_slice(0), fb.row_slice_mut(0)) {
            dst.copy_from_slice(src);
        }
        *self.field_render_scratch.lock().unwrap() = Some(pool);
        }
    }

    pub(super) fn draw_metatile(&self, fb: &mut FrameBuffer, mx: i32, my: i32, cam_x: i32, cam_y: i32, over: bool) {
        let (map, lx, ly) = self.tile_source(mx, my);
        let block = map.block_at(lx, ly);
        let id = GameMap::block_metatile_id(block);
        let Some(metatile) = map.metatile(id) else {
            return;
        };
        let ox = mx * MT - cam_x;
        let oy = my * MT - cam_y;
        if over {
            // Top half draws over the player for NORMAL/SPLIT metatiles.
            if metatile.layer != LayerType::Covered {
                self.draw_half(fb, map, &metatile.entries, 4, ox, oy);
            }
        } else {
            // Bottom half always behind the player; COVERED's top half too.
            self.draw_half(fb, map, &metatile.entries, 0, ox, oy);
            if metatile.layer == LayerType::Covered {
                self.draw_half(fb, map, &metatile.entries, 4, ox, oy);
            }
        }
    }

    pub(super) fn draw_metatile_bg(&self, fb:&mut FrameBuffer, mx:i32,my:i32,cam_x:i32,cam_y:i32,bg:usize) {
        let (map,lx,ly)=self.tile_source(mx,my);
        let Some(tile)=map.metatile(GameMap::block_metatile_id(map.block_at(lx,ly))) else {return;};
        let plane=tile.layer.bg_entries(&tile.entries)[bg];
        let entries=[plane[0],plane[1],plane[2],plane[3],0,0,0,0];
        self.draw_half(fb,map,&entries,0,mx*MT-cam_x,my*MT-cam_y);
    }

    /// Resolve OBJ first in native OAM order, then compare the winning OBJ
    /// pixel's priority with the nearest opaque BG. Equal priority favors OBJ.
    /// NPC subsprites use cached table numbers and per-piece priorities.
    /// FireRed ground callbacks do not select long-grass tables (predicate FALSE).
    /// Special subsprite modes and global OAM ordering still need verification.
    pub(super) fn draw_native_field(&self, fb:&mut FrameBuffer, cam_x:i32,cam_y:i32,
        bounds:(i32,i32,i32,i32),doors:&[(i32,i32)],door:Option<(i32,i32,usize,&firered_data::DoorAnim)>) {
        self.draw_native_field_banked(fb,cam_x,cam_y,bounds,doors,door,None);
    }
    pub(super) fn draw_native_field_banked(&self,fb:&mut FrameBuffer,cam_x:i32,cam_y:i32,
        bounds:(i32,i32,i32,i32),doors:&[(i32,i32)],door:Option<(i32,i32,usize,&firered_data::DoorAnim)>,mut object_pixels:Option<&mut [bool]>) {
        #[cfg(target_os = "none")]
        {
            // Zero-extra-buffer 3-pass field painter on GBA (`0 B` scratch vs `525 KiB` FieldRenderScratch),
            // precomputing the 16 palette banks ONCE per source map instead of per 8×8 quadrant!
            fb.clear(Rgba::BLACK);
            let cur_pals: FieldTilePalettes =
                core::array::from_fn(|bank| self.field_tile_palette(&self.map, bank as u8));
            let mut nb_cache: Option<(*const GameMap, FieldTilePalettes)> = None;
            let (mx0, my0, mx1, my1) = bounds;
            for over in [false, true] {
                if over && !self.overlay_top {
                    break;
                }
                for my in my0..=my1 {
                    for mx in mx0..=mx1 {
                        if doors.contains(&(mx, my)) {
                            continue;
                        }
                        let (map, lx, ly) = self.tile_source(mx, my);
                        let id = GameMap::block_metatile_id(map.block_at(lx, ly));
                        let Some(metatile) = map.metatile(id) else {
                            continue;
                        };
                        let pals: &FieldTilePalettes = if core::ptr::eq(map, &self.map) {
                            &cur_pals
                        } else {
                            let mptr = map as *const GameMap;
                            if nb_cache.as_ref().is_none_or(|(p, _)| *p != mptr) {
                                nb_cache = Some((
                                    mptr,
                                    core::array::from_fn(|bank| {
                                        self.field_tile_palette(map, bank as u8)
                                    }),
                                ));
                            }
                            &nb_cache.as_ref().unwrap().1
                        };
                        let ox = mx * MT - cam_x;
                        let oy = my * MT - cam_y;
                        if over {
                            if metatile.layer != LayerType::Covered {
                                self.draw_half_paletted(
                                    fb,
                                    map,
                                    &metatile.entries,
                                    4,
                                    ox,
                                    oy,
                                    Some(pals),
                                );
                            }
                        } else {
                            self.draw_half_paletted(
                                fb,
                                map,
                                &metatile.entries,
                                0,
                                ox,
                                oy,
                                Some(pals),
                            );
                            if metatile.layer == LayerType::Covered {
                                self.draw_half_paletted(
                                    fb,
                                    map,
                                    &metatile.entries,
                                    4,
                                    ox,
                                    oy,
                                    Some(pals),
                                );
                            }
                        }
                    }
                }
                if !over {
                    if let Some((dx, dy, img, sheet)) = door {
                        self.draw_door_anim(fb, cam_x, cam_y, dx, dy, img, sheet);
                    }
                    self.draw_field_sprite_regions_with_layer(
                        fb, cam_x, cam_y, None, true, None, None,
                    );
                }
            }
            let (fade_target, bg_fade, _obj_fade) = self.field_palette_fade();
            if bg_fade != 0 {
                for px in fb.data.chunks_exact_mut(4) {
                    let c = crate::fade::blend_rgb(
                        Rgba::new(px[0], px[1], px[2], px[3]),
                        fade_target,
                        bg_fade,
                    );
                    px.copy_from_slice(&[c.r, c.g, c.b, c.a]);
                }
            }
            if let Some(banks) = object_pixels.as_deref_mut() {
                banks.fill(false);
            }
            return;
        }
        #[cfg(not(target_os = "none"))]
        {
        let mut scratch = self
            .field_render_scratch
            .lock()
            .unwrap()
            .take()
            .unwrap_or_else(FieldRenderScratch::new_boxed);
        scratch.bg_prio.fill(u8::MAX);
        scratch.priorities.fill(u8::MAX);
        scratch.palettes.clear();
        // Neighbor maps can have different palettes. Cache by source map only
        // for this draw so weather, animated tiles and script fades stay live.
        let (mx0,my0,mx1,my1)=bounds;
        for my in my0..=my1 {for mx in mx0..=mx1 {
            if doors.contains(&(mx,my)){continue;}
            let (map,lx,ly)=self.tile_source(mx,my);
            let Some(tile)=map.metatile(GameMap::block_metatile_id(map.block_at(lx,ly))) else {continue;};
            let map_ptr = map as *const GameMap;
            let index=scratch.palettes.iter().position(|(source,_)|*source==map_ptr).unwrap_or_else(|| {
                scratch.palettes.push((map_ptr,std::array::from_fn(|bank|self.field_tile_palette(map,bank as u8))));
                scratch.palettes.len()-1
            });
            let planes = tile.layer.bg_entries(&tile.entries);
            let ox = mx * MT - cam_x;
            let oy = my * MT - cam_y;
            let FieldRenderScratch {
                bg_rgba,
                bg_prio,
                palettes,
                ..
            } = &mut *scratch;
            let pal = &palettes[index].1;
            // Paint BG3 (prio 3), then BG2 (prio 2), then BG1 (prio 1) so the
            // highest-priority opaque BG pixel wins in a single RGBA + prio plane.
            for bg in [2usize, 1, 0] {
                self.draw_half_paletted_prio(bg_rgba, bg_prio, (bg + 1) as u8, map, &planes[bg], ox, oy, pal);
            }
        }}
        scratch.palettes.clear();
        // DrawDoorMetatile places door imagery on BG2 (COVERED mapping, prio 2).
        if let Some((x,y,image,sheet))=door {
            let FieldRenderScratch { bg_rgba, bg_prio, .. } = &mut *scratch;
            self.draw_door_anim_prio(bg_rgba, bg_prio, cam_x, cam_y, x, y, image, sheet);
        }
        {
            let FieldRenderScratch {
                objects,
                sprite_layer,
                priorities,
                sprite_order,
                ..
            } = &mut *scratch;
            self.draw_field_sprites_with_priorities_and_layer(
                objects,
                cam_x,
                cam_y,
                Some(priorities.as_mut_slice()),
                Some(sprite_layer),
                Some(sprite_order),
            );
        }
        let (fade_target,bg_fade,obj_fade)=self.field_palette_fade();
        let fog=self.weather_gamma.fog.map(|f|f.sample(cam_x,cam_y));
        let block = usize::from(self.native_field_tasks.bg_mosaic) + 1;
        {
            let FieldRenderScratch {
                bg_rgba,
                bg_prio,
                objects,
                priorities,
                ..
            } = &mut *scratch;
            if block == 1
                && obj_fade == 0
                && bg_fade == 0
                && fog.is_none()
                && object_pixels.is_none()
                && fb.width == SCREEN_W as u32
                && fb.height >= SCREEN_H as u32
            {
                let total_bytes = (SCREEN_W * SCREEN_H * 4) as usize;
                for (((dst, obj_px), &op), (&bp, bg_px)) in fb.data[..total_bytes]
                    .chunks_exact_mut(4)
                    .zip(objects.data.chunks_exact(4))
                    .zip(priorities.iter())
                    .zip(bg_prio.iter().zip(bg_rgba.data.chunks_exact(4)))
                {
                    if op < u8::MAX && op <= bp {
                        dst.copy_from_slice(obj_px);
                    } else if bp < u8::MAX {
                        dst.copy_from_slice(bg_px);
                    } else {
                        dst.copy_from_slice(&[0, 0, 0, 255]);
                    }
                }
            } else {
                for (index, pixel) in objects.data.chunks_exact_mut(4).enumerate() {
                    let px_idx = if block == 1 {
                        index
                    } else {
                        let width = SCREEN_W as usize;
                        let (x, y) = (index % width, index / width);
                        (y - y % block) * width + x - x % block
                    };
                    let bp = bg_prio[px_idx];
                    let bg = if bp < u8::MAX {
                        &bg_rgba.data[px_idx * 4..px_idx * 4 + 4]
                    } else {
                        &[0, 0, 0, 255][..]
                    };
                    let is_obj = priorities[index] < u8::MAX && priorities[index] <= bp;
                    if !is_obj {
                        pixel.copy_from_slice(bg);
                    }
                    let coeff = if is_obj { obj_fade } else { bg_fade };
                    if coeff != 0 {
                        let colour = crate::fade::blend_rgb(
                            Rgba::new(pixel[0], pixel[1], pixel[2], pixel[3]),
                            fade_target,
                            coeff,
                        );
                        pixel.copy_from_slice(&[colour.r, colour.g, colour.b, colour.a]);
                    }
                    if let Some(fog) = fog.filter(|_| bp >= 2 && (!is_obj || priorities[index] > 2)) {
                        let c = crate::fade::blend_rgb(Rgba::rgb(bg[0], bg[1], bg[2]), fade_target, bg_fade);
                        fog.blend(index, &[c.r, c.g, c.b], pixel, obj_fade, fade_target);
                    }
                    if let Some(banks) = object_pixels.as_deref_mut() {
                        banks[index] = is_obj;
                    }
                }
                let width = fb.width.min(SCREEN_W as u32) as usize * 4;
                for y in 0..fb.height.min(SCREEN_H as u32) as usize {
                    let source = y * SCREEN_W as usize * 4;
                    let target = y * fb.width as usize * 4;
                    fb.data[target..target + width]
                        .copy_from_slice(&objects.data[source..source + width]);
                }
            }
        }
        *self.field_render_scratch.lock().unwrap() = Some(scratch);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_door_anim_prio(
        &self,
        fb: &mut FrameBuffer,
        bg_prio: &mut [u8],
        cam_x: i32,
        cam_y: i32,
        dx: i32,
        dy: i32,
        img: usize,
        sheet: &firered_data::DoorAnim,
    ) {
        let fh = sheet.frame_h;
        let gamma = self.field_gamma_index();
        let top = if sheet.double { dy * MT - MT } else { dy * MT };
        for row in 0..fh {
            let py = top + row as i32 - cam_y;
            if py < 0 || py >= SCREEN_H {
                continue;
            }
            for col in 0..16 {
                let ci = sheet.pixels[(img * fh + row) * 16 + col] & 15;
                if ci == 0 {
                    continue;
                }
                let quarter = (row / 8) * 2 + (col / 8);
                let bank = sheet.palettes[quarter];
                let c = if self.quest_log_playback.is_some() {
                    self.quest_log_gamma_color(
                        self.quest_log_palette_color(
                            self.map.palette(bank)[ci as usize],
                            usize::from(bank) * 16 + usize::from(ci),
                        ),
                        crate::field_weather::bank_type(bank, Some(12), None, false),
                        gamma,
                    )
                } else {
                    crate::field_weather::colour(
                        self.map.palette(bank)[ci as usize],
                        crate::field_weather::bank_type(bank, Some(12), None, false),
                        gamma,
                    )
                };
                if c.a == 0 {
                    continue;
                }
                let px = dx * MT + col as i32 - cam_x;
                if px < 0 || px >= SCREEN_W {
                    continue;
                }
                let idx = py as usize * SCREEN_W as usize + px as usize;
                if bg_prio[idx] >= 2 {
                    bg_prio[idx] = 2;
                    fb.data[idx * 4..idx * 4 + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                }
            }
        }
    }

    /// Draw one door-warp anim frame (field_door.c DrawCurrentDoorAnimFrame):
    /// the sheet's frame `img` painted over the door tile — for 1x2 doors the
    /// frame's top metatile covers `(dx, dy-1)` and the bottom covers
    /// `(dx, dy)`. Palette indices resolve per 8×8 tile quarter against the
    /// map's own tileset palettes; index 0 stays transparent.
    pub(super) fn draw_door_anim(
        &self,
        fb: &mut FrameBuffer,
        cam_x: i32,
        cam_y: i32,
        dx: i32,
        dy: i32,
        img: usize,
        sheet: &firered_data::DoorAnim,
    ) {
        let fh = sheet.frame_h;
        let gamma=self.field_gamma_index();
        let top = if sheet.double { dy * MT - MT } else { dy * MT };
        for row in 0..fh {
            let py = top + row as i32 - cam_y;
            if py < 0 || py >= SCREEN_H {
                continue;
            }
            for col in 0..16 {
                let ci = sheet.pixels[(img * fh + row) * 16 + col] & 15;
                if ci == 0 {
                    continue;
                }
                let quarter = (row / 8) * 2 + (col / 8);
                let bank=sheet.palettes[quarter];
                let c=if self.quest_log_playback.is_some() {self.quest_log_gamma_color(self.quest_log_palette_color(self.map.palette(bank)[ci as usize],usize::from(bank)*16+usize::from(ci)),crate::field_weather::bank_type(bank,Some(12),None,false),gamma)} else {crate::field_weather::colour(self.map.palette(bank)[ci as usize],
                    crate::field_weather::bank_type(bank,Some(12),None,false),gamma)};
                if c.a == 0 {
                    continue;
                }
                let px = dx * MT + col as i32 - cam_x;
                if px < 0 || px >= SCREEN_W {
                    continue;
                }
                fb.set_pixel(px as u32, py as u32, c);
            }
        }
    }

    pub(super) fn draw_debug(&self, fb: &mut FrameBuffer, cam_x: i32, cam_y: i32, mx0: i32, my0: i32, mx1: i32, my1: i32) {
        // Outline blocked metatiles in red, the player's tile in green.
        for my in my0..=my1 {
            for mx in mx0..=mx1 {
                if !self.map.is_blocked(mx, my) {
                    continue;
                }
                self.outline(fb, mx * MT - cam_x, my * MT - cam_y, Rgba::rgb(0xE0, 0x20, 0x20));
            }
        }
        let (ptx, pty) = self.actor.tile();
        self.outline(
            fb,
            ptx * MT - cam_x,
            pty * MT - cam_y,
            Rgba::rgb(0x20, 0xE0, 0x20),
        );
    }

    pub(super) fn outline(&self, fb: &mut FrameBuffer, ox: i32, oy: i32, color: Rgba) {
        for i in 0..MT {
            for &(px, py) in &[(ox + i, oy), (ox + i, oy + MT - 1), (ox, oy + i), (ox + MT - 1, oy + i)] {
                if px >= 0 && px < SCREEN_W && py >= 0 && py < SCREEN_H {
                    fb.set_pixel(px as u32, py as u32, color);
                }
            }
        }
    }
}
