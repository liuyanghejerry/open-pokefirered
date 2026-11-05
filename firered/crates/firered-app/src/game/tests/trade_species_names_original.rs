#[test]
fn ingame_trade_species_info_uses_original_printable_names_in_both_buffers() {
    // trade_scene.c:GetInGameTradeSpeciesInfo copies gSpeciesNames, whose
    // punctuation/gender bytes come from src/data/text/species_names.h.
    // These are FireRed's nine sInGameTrades entries, in native ID order.
    let names = [
        ("ABRA", "MR. MIME"), ("POLIWHIRL", "JYNX"),
        ("NIDORAN♂", "NIDORAN♀"), ("SPEAROW", "FARFETCH'D"),
        ("NIDORINO", "NIDORINA"), ("GOLDUCK", "LICKITUNG"),
        ("RAICHU", "ELECTRODE"), ("VENONAT", "TANGELA"),
        ("PONYTA", "SEEL"),
    ];
    let mut g = game_on("Route2_House", 5, 6);
    for (id, (requested, offered)) in names.into_iter().enumerate() {
        g.vars.set("VAR_0x8004", id as u16);
        g.script_strings[2] = "UNCHANGED".into();
        let species = g.value_special("GetInGameTradeSpeciesInfo").unwrap();
        let trade = firered_data::ingame_trades::TradeDb::load().get(id as u16).unwrap();
        assert_eq!(Some(species), g.pokedex.native_species_id(&trade.requested_species));
        assert_eq!(*g.script_strings, [requested, offered, "UNCHANGED"].map(str::to_owned), "trade {id}");
        let context = g.script_field_text_context().expect("native printable species names");
        assert_eq!(context.strings[0], firered_data::field_text_native::literal_buffer(requested).unwrap());
        assert_eq!(context.strings[1], firered_data::field_text_native::literal_buffer(offered).unwrap());
        let raw = firered_data::field_text_native::line("Trade_Text_LookingForMonWannaTradeForMon", &context).unwrap();
        assert!(crate::mail_message::MailMessage::admit_field_raw(&raw, 2, 2).is_ok());
        assert_eq!(g.vars.get("VAR_0x8004"), id as u16, "query leaves its argument intact");
    }
}
