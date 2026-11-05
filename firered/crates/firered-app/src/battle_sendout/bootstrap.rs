//! Compatibility POST-GREETING handoff and isolated resource fixtures.
//! Game's ordinary/legendary/Safari/roaming opening uses initialization and
//! wild_intro instead; this seed does not reproduce those earlier callbacks.
use super::{assets,ball,Host,Kind,PictureKind,SpriteFunction};
use super::sprites::Slot;
use firered_data::sprite_anims::AnimCmd;
impl Host<'_> {
    pub fn seed_post_greeting_single(&mut self) {
        assert!(!self.state.flags.double()&&!self.state.flags.trainer()
            &&self.state.flags.0&(2|0x200|0x800|0x8000|0x10000)==0,
            "this post-greeting handoff supports ordinary/FRLG legendary/Safari single");
        assert!(self.tasks.pool.slots.iter().all(|t|!t.active),"real battle ResetTasks boundary required before handoff");
        // This post-greeting handoff already has BG0..3 enabled in DISPCNT.
        // Keep the compositor's layer gates consistent with that hardware
        // state, so a later monbg remains visible when its OBJ is hidden.
        for (plane,hardware_bg) in [(0,1),(1,2),(2,0),(3,3)] {
            self.state.backgrounds.planes[plane].enabled=
                self.state.backgrounds.dispcnt&(0x100<<hardware_bg)!=0;
        }
        self.state.healthbox_palette=self.load_palette(55039,&assets::palette("interface/healthbox"));
        self.state.healthbar_palette=self.load_palette(55044,&assets::palette("interface/healthbar"));
        self.palettes.load(0,&assets::palette("interface/textbox"));
        let terrain=firered_data::BattleTerrain::from_id(self.state.terrain).asset_name();
        self.palettes.load(32,&assets::palette(&format!("terrain/{terrain}")));
        self.state.backgrounds.load_battle_terrain(self.state.terrain,self.palettes)
            .expect("post-greeting native BG3 terrain handoff");
        // BattleLoadAllHealthBoxesGfx allocates ALL sheets before creating any
        // sprite. Preserve the original declared allocation sizes/order.
        let safari=self.state.flags.safari();
        let player_sheet=self.load_tagged_sheet_reserved(if safari{55051}else{55039},
            assets::art(if safari{"interface/healthbox_safari"}else{"interface/healthbox_singles_player"}),0x1000);
        let foe_sheet=self.load_tagged_sheet_reserved(55041,assets::art("interface/healthbox_singles_opponent"),0x1000);
        self.state.healthbox_tiles[0]=Some((player_sheet,128));self.state.healthbox_tiles[1]=Some((foe_sheet,128));
        self.state.healthbar_tiles[0]=Some(self.load_tagged_sheet(55044,&[0;0x100]));
        self.state.healthbar_tiles[1]=Some(self.load_tagged_sheet(55045,&[0;0x120]));
        self.create_healthbox(0);self.create_healthbox(1);
        self.update_healthbox(0);self.update_healthbox(1);
        self.create_enemy_shadow(1);
        let gender=if self.state.player_gender==0{"red"}else{"leaf"};
        let key=format!("trainer_back/{gender}");let bytes=assets::art(&key);
        let mut trainer=Slot::new(64,64,80,80,30);trainer.using_sheet=false;trainer.frame_bytes=2048;
        trainer.frames=bytes.chunks_exact(2048).map(<[u8]>::to_vec).collect();trainer.palette=0;trainer.priority=2;
        trainer.matrix=Some(self.sprites.alloc_matrix());trainer.start_affine(super::ball_host::affine(ball::Affine::MonNormal),0);
        trainer.start_image(vec![AnimCmd::frame(0,1),AnimCmd::End]);
        self.palettes.load(256,&assets::palette(&key));
        let player=self.sprites.create(trainer);self.state.mon_sprites[0]=player;
        self.load_mon_picture(1);
        let mut foe=Slot::new(64,64,self.coord(1,ball::Coord::X2),self.coord(1,ball::Coord::DefaultY),40);
        foe.using_sheet=false;foe.frame_bytes=2048;foe.image_bank=Some(1);foe.palette=1;foe.priority=2;
        foe.matrix=Some(self.sprites.alloc_matrix());foe.start_affine(super::ball_host::affine(ball::Affine::MonNormal),0);
        foe.start_image(vec![AnimCmd::frame(0,1),AnimCmd::End]);
        let foe_id=self.sprites.create(foe);self.state.mon_sprites[1]=foe_id;
        self.set_shadow(1);
        self.update_healthbox(1);self.show_healthbox(1);
        self.state.kinds[0]=if safari{Kind::Safari}else{Kind::Player};self.state.kinds[1]=Kind::Opponent;
        // No Seen event here: DrawTrainers precedes this bounded handoff.
    }
    pub(super) fn create_enemy_shadow(&mut self,b:u8) {
        let tag=55129;let tile=if let Some(start)=self.sheet(tag){start}else{self.load_tagged_sheet(tag,assets::art("interface/enemy_mon_shadow"))};
        let mut s=Slot::new(32,8,self.coord(b,ball::Coord::X),self.coord(b,ball::Coord::Y)+29,200);
        s.tile_num=tile;s.sheet_start=tile;s.palette=self.state.healthbox_palette;s.priority=3;s.invisible=true;s.data[0]=i16::from(b);
        s.callback=SpriteFunction::SetInvisible;
        self.state.shadow_sprites[usize::from(b)]=self.sprites.create(s);
    }
    pub fn set_shadow(&mut self,b:u8) {
        if self.side(b)==0{return;}let id=self.state.shadow_sprites[usize::from(b)];
        let transformed=self.state.transform_species[usize::from(b)];
        let species=if transformed==0{self.mon(self.party_mon(b)).species_data()}else{self.state.species_name(transformed)};
        let (_,elevation)=firered_data::battle_bg::mon_coords(self.state.graphics_source(species));
        self.sprites.slot_mut(id).callback=if elevation!=0{SpriteFunction::EnemyShadow}else{SpriteFunction::SetInvisible};
    }
    pub fn shadow_sprite_callback(&mut self,id:u8) {
        if self.sprites.slot(id).callback==SpriteFunction::SetInvisible{self.sprites.slot_mut(id).invisible=true;return;}
        let b=self.sprites.slot(id).data[0]as u8;let mon_id=self.state.mon_sprites[usize::from(b)];
        if !self.sprites.slot(mon_id).in_use||self.mon(self.party_mon(b)).hp==0{
            self.sprites.slot_mut(id).callback=SpriteFunction::SetInvisible;return;
        }
        let mon=self.sprites.slot(mon_id);let(x,x2,hidden)=(mon.x,mon.x2,mon.invisible);
        let mut invisible=self.state.battle_animation_active||hidden||self.state.behind_substitute[usize::from(b)];
        let species=self.state.transform_species[usize::from(b)];
        if species!=0&&firered_data::battle_bg::mon_coords(self.state.graphics_source(self.state.species_name(species))).1==0{invisible=true;}
        if self.state.behind_substitute[usize::from(b)]{invisible=true;}
        let s=self.sprites.slot_mut(id);s.x=x;s.x2=x2;s.invisible=invisible;
    }
}

#[cfg(test)]
mod terrain_handoff_tests {
    use super::*;
    use super::super::{Opening,NativeFlags,LiveParty};
    use crate::{field_tasks::FieldTasks,sfx::SfxBus};
    use firered_data::{Pokedex,Mon};
    use dotzuki_engine::{render::{FrameBuffer,Rgba},render_config::RenderConfig};
    #[test]
    fn all_ten_post_greeting_terrain_handoffs_publish_the_complete_original_asset_raster() {
        let dex=Pokedex::shared();let growth=dex.growth();let mon=Mon::new(dex,"PORYGON",50,&["TACKLE"]);let enemy=Mon::new(dex,"NIDORINO",31,&["TACKLE"]);
        for terrain in 0..10 {
            let mut o=Opening::new(NativeFlags(0x80),[0,1,2,3],[0;4],0);o.state.terrain=terrain;
            let mut tasks=FieldTasks::default();let mut sfx=SfxBus::new();
            {let mut h=Host{state:&mut o.state,sprites:&mut o.sprites,palettes:&mut o.palettes,tasks:&mut tasks,sfx:&mut sfx,
                mons:LiveParty{player:vec![&mon],enemy:vec![&enemy]},growth:&growth,dex_seen:&[],dex_caught:&[]};
                h.seed_post_greeting_single();
                for s in &mut h.sprites.slots{s.invisible=true;}
                h.sprites.build_oam_buffer();
            }
            o.vblank();
            let mut expected=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);o.draw_terrain(&mut expected);
            let mut actual=FrameBuffer::new(RenderConfig::new(240,160),Rgba::BLACK);o.draw_objects(&mut actual);
            assert_eq!(actual.data,expected.data,"native BG3 must match every asset-derived terrain pixel, terrain{terrain}");
        }
    }
}
