use super::*;

#[test]
fn input_platform_slots_maximum_wager_uses_r_and_ignores_select() {
    for coins in [1, 2, 3, 20] {
        let mut machine = SlotMachine::new(0);
        let mut balance = coins;
        let mut rng = EncounterRng::new(0x525);
        let mut sfx = crate::sfx::SfxBus::new();
        let mut host = SlotsHost {
            coins: &mut balance,
            rng: &mut rng,
            sfx: &mut sfx,
        };
        let select = InputState::from_explicit_channels(4, 0, 4);
        machine.tick_betting(&select, &mut host);
        assert_eq!(
            (machine.bet, *host.coins),
            (0, coins),
            "SELECT has no wager action"
        );
        assert_eq!(machine.stage(), SlotsStage::Betting);
        let r = InputState::from_explicit_channels(0x100, 0, 0x100);
        machine.tick_betting(&r, &mut host);
        assert_eq!(u32::from(machine.bet), coins.min(3));
        assert_eq!(*host.coins, coins.saturating_sub(3));
        assert_eq!(machine.stage(), SlotsStage::Spinning);
    }
}
