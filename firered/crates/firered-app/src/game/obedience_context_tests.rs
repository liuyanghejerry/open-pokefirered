    use super::*;
    #[test]
    fn obedience_context_reads_real_badges_and_ot() {
        let mut g = FireRedGame::new("PalletTown").unwrap();
        g.player_name = "RED".into(); g.trainer_id = 123;
        let mut mon = firered_data::Mon::new(&g.pokedex, "CHARMANDER", 100, &["SCRATCH"]);
        mon.ot_id = 456; mon.ot_name = "LEAF".into();
        assert_eq!(g.obedience_context().limit(&mon), Some(10));
        for (flag, level) in [("FLAG_BADGE02_GET", 30), ("FLAG_BADGE04_GET", 50), ("FLAG_BADGE06_GET", 70)] {
            g.flags.set(flag); assert_eq!(g.obedience_context().limit(&mon), Some(level));
        }
        g.flags.set("FLAG_BADGE08_GET"); assert_eq!(g.obedience_context().limit(&mon), None);
        let mut b = crate::battle::Battle::new(&g.pokedex, vec![mon.clone()], "RATTATA", 5, 1);
        g.stamp_battle_loss_context(&mut b);
        assert_eq!(b.obedience.identity, Some((123, "RED".into())));
        assert!(b.obedience.badge08);
    }
