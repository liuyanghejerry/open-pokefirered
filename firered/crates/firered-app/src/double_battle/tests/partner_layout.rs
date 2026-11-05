use super::*;
    use dotzuki_engine::render_config::RenderConfig;

    fn dex() -> Pokedex {
        Pokedex::load()
    }

    fn mon(species: &str, level: u8, moves: &[&str]) -> Mon {
        let mut m = Mon::new(&dex(), species, level, moves);
        m.speed = 50;
        m.max_hp = 200;
        m.hp = 200;
        m
    }

    /// A board parked on slot 0's action menu (the oracle's `double_battle`
    /// frame): a Charmander pair against the young couple's Nidoran.
    fn at_menu() -> DoubleBattle {
        let d = dex();
        let c = TypeChart::load();
        let mut b = DoubleBattle::new_trainer(
            &d,
            &[
                mon("CHARMANDER", 6, &["SCRATCH", "GROWL"]),
                mon("CHARMANDER", 6, &["SCRATCH", "GROWL"]),
            ],
            "YOUNG_COUPLE_GIA_JES",
            "GIA & JES",
            20,
            vec![
                mon("NIDORAN_M", 24, &["TACKLE"]),
                mon("NIDORAN_F", 24, &["TACKLE"]),
            ],
            7,
        );
        settle_intro(&mut b, &d, &c);
        // Long enough for the boxes' slide-in and both send-outs to be over
        // (the sprites must be at their calibrated places, not mid-emergence).
        for _ in 0..400 {
            b.update_ui(&d, &c, &InputState::new());
        }
        assert!(matches!(b.phase, DPhase::Choose { slot: 0 }), "the menu is up");
        b
    }

    fn frame(b: &DoubleBattle) -> FrameBuffer {
        let mut fb = FrameBuffer::new(
            RenderConfig::new(SCREEN_W as u32, SCREEN_H as u32),
            Rgba::BLACK,
        );
        b.draw(&mut fb);
        fb
    }

    /// The two player sprites are the same art at the slots' origins (58, 8)
    /// apart, and the ROM's own frame shows them **pixel-identical** once that
    /// delta is accounted for: no menu ever bounces the partner, so its sprite
    /// carries the ROM's permanent `y2 = 0` lift, one pixel above the art's
    /// calibrated (`y2 = 1`) place — the same rule the single battle's
    /// `bounce_off` implements for "no bounce running". Dropping that lift
    /// leaves the partner a pixel low: the M538/M539 `double_battle` oracle
    /// diff (253px, all of it on the right-hand sprite).
    ///
    /// Compared through the art's own opaque mask — the terrain gradient under
    /// the two slots differs, so a screen-space window would compare
    /// background — and with the bounces off (`bounce_t = None`), when both
    /// sprites must carry the lift.
    #[test]
    fn the_partner_mon_carries_the_roms_y2_zero_lift() {
        let mut b = at_menu();
        assert_eq!(b.bouncing_slot(), Some(0), "slot 0 is commanded");
        b.bounce_t = None;
        assert_eq!(b.bouncing_slot(), None, "no menu up");
        let fb = frame(&b);
        let (lox, loy) = firered_data::battle_bg::player_pic_origin_doubles("CHARMANDER", false);
        let (rox, roy) = firered_data::battle_bg::player_pic_origin_doubles("CHARMANDER", true);
        let art = firered_data::icons::IconDb::shared()
            .back_for("CHARMANDER", b.player[0].mon.personality)
            .expect("charmander back art");
        let mut diff = 0;
        let mut checked = 0;
        // Rows the UI covers: the enemy-right healthbox spans screen y <= 60,
        // i.e. the left sprite's art rows 0..2 (the right sprite sits 8 lower
        // and is clear of it), and the message box starts at y 112.
        for ay in 3..46 {
            for ax in 0..60 {
                if art[(ay * 64 + ax) * 4 + 3] == 0 {
                    continue;
                }
                checked += 1;
                let l = fb.get_pixel((lox + ax as i32) as u32, (loy - 1 + ay as i32) as u32);
                let r = fb.get_pixel((rox + ax as i32) as u32, (roy - 1 + ay as i32) as u32);
                if l != r {
                    diff += 1;
                }
            }
        }
        assert!(checked > 600, "the art mask covers the sprite ({checked} px)");
        assert_eq!(
            diff, 0,
            "the partner's sprite must match the commanded one translated by \
             (58, 8): both carry the y2 = 0 lift when nothing bounces"
        );
    }
