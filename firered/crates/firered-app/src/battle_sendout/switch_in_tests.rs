use super::super::{assets, LiveParty, NativeFlags, Opening, TaskFunction};
use super::*;
use crate::{
    field_tasks::{FieldTasks, Function},
    sfx::SfxBus,
};
use firered_data::{Growth, Mon, Pokedex};

struct Probe {
    b: u8,
    flags: u16,
    phase: u8,
    events: u64,
}
impl Probe {
    fn mark(&mut self, event: u8) {
        self.events = (self.events << 4) | u64::from(event);
    }
}
impl Services for Probe {
    fn tried_shiny(&self, b: u8) -> bool {
        assert_eq!(b, self.b);
        self.flags & 1 != 0
    }
    fn ball_active(&self, b: u8) -> bool {
        assert_eq!(b, self.b);
        self.flags & 2 != 0
    }
    fn controller_sprite_idle(&self, b: u8) -> bool {
        assert_eq!(b, self.b);
        self.flags & 4 != 0
    }
    fn healthbox_idle(&self, b: u8) -> bool {
        assert_eq!(b, self.b);
        self.flags & 8 != 0
    }
    fn shiny_finished(&self, b: u8) -> bool {
        assert_eq!(b, self.b);
        self.flags & 16 != 0
    }
    fn behind_substitute(&self, b: u8) -> bool {
        assert_eq!(b, self.b);
        self.flags & 32 != 0
    }
    fn special_active(&self, b: u8) -> bool {
        assert_eq!(b, self.b);
        self.flags & 64 != 0
    }
    fn cry_playing(&mut self) -> bool {
        self.mark(15);
        self.flags & 128 != 0
    }
    fn try_shiny(&mut self, b: u8) {
        assert_eq!(b, self.b);
        self.flags |= 1;
        self.mark(1);
    }
    fn destroy_controller_sprite(&mut self, b: u8) {
        assert_eq!(b, self.b);
        self.mark(2);
    }
    fn update_healthbox(&mut self, b: u8) {
        assert_eq!(b, self.b);
        self.mark(3);
    }
    fn slide_healthbox(&mut self, b: u8) {
        assert_eq!(b, self.b);
        self.mark(4);
    }
    fn show_healthbox(&mut self, b: u8) {
        assert_eq!(b, self.b);
        self.mark(5);
    }
    fn copy_invisibility(&mut self, b: u8) {
        assert_eq!(b, self.b);
        self.mark(6);
    }
    fn clear_shiny_flags(&mut self, b: u8) {
        assert_eq!(b, self.b);
        self.flags &= !(1 | 16);
    }
    fn free_shiny_graphics(&mut self) {
        self.mark(7);
        self.mark(8);
    }
    fn show_substitute(&mut self, b: u8) {
        assert_eq!(b, self.b);
        self.mark(9);
    }
    fn restore_bgm_volume(&mut self) {
        self.mark(10);
    }
    fn low_hp_music(&mut self, b: u8) {
        assert_eq!(b, self.b);
        self.mark(11);
    }
    fn complete(&mut self, b: u8) {
        assert_eq!(b, self.b);
        self.mark(12);
        self.phase = 4;
    }
    fn set_shadow(&mut self, b: u8) {
        assert_eq!(b, self.b);
        self.mark(13);
    }
    fn restart_mon_image(&mut self, b: u8) {
        assert_eq!(b, self.b);
        self.mark(14);
    }
    fn next(&mut self, b: u8, phase: Phase) {
        assert_eq!(b, self.b);
        self.phase = phase as u8;
    }
}

#[test]
fn all_switch_in_callbacks_match_original_c_service_order_and_short_circuits() {
    let csv = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/forced_switch_native/controllers.csv"
    ));
    let mut cases = 0;
    for line in csv.lines().skip(1) {
        let row: Vec<u64> = line.split(',').map(|n| n.parse().unwrap()).collect();
        let [b, phase, flags, next, tried, finished, events] = row[..] else {
            panic!("{line}")
        };
        let mut host = Probe {
            b: b as u8,
            phase: phase as u8,
            flags: flags as u16,
            events: 0,
        };
        let phase = [
            Phase::TryShiny,
            Phase::ShowHealthbox,
            Phase::ShowSubstitute,
            Phase::Sound,
        ][phase as usize];
        step(
            &mut host,
            b as u8,
            if b & 1 == 0 {
                Kind::Player
            } else {
                Kind::Opponent
            },
            phase,
        );
        assert_eq!(
            (
                host.phase as u64,
                u64::from(host.flags & 1 != 0),
                u64::from(host.flags & 16 != 0),
                host.events
            ),
            (next, tried, finished, events),
            "{line}"
        );
        cases += 1;
    }
    assert_eq!(cases, 3584);
}

fn host<'a>(
    o: &'a mut Opening,
    tasks: &'a mut FieldTasks,
    sfx: &'a mut SfxBus,
    player: &'a [Mon],
    enemy: &'a [Mon],
    growth: &'a Growth,
) -> Host<'a> {
    Host {
        state: &mut o.state,
        sprites: &mut o.sprites,
        palettes: &mut o.palettes,
        tasks,
        sfx,
        mons: LiveParty {
            player: player.iter().collect(),
            enemy: enemy.iter().collect(),
        },
        growth,
        dex_seen: &[],
        dex_caught: &[],
    }
}

// Declare the source controller's precondition: existing four mon/healthbox
// resources, before ReturnMonToBall. No callback result or timer is injected.
fn prepare_resources(h: &mut Host<'_>) {
    h.state.healthbox_palette = h.load_palette(55039, &assets::palette("interface/healthbox"));
    h.state.healthbar_palette = h.load_palette(55044, &assets::palette("interface/healthbar"));
    for b in 0..4usize {
        let name = if b & 1 == 0 {
            "interface/healthbox_doubles_player"
        } else {
            "interface/healthbox_doubles_opponent"
        };
        let sheet =
            h.load_tagged_sheet_reserved([55039, 55041, 55040, 55042][b], assets::art(name), 0x800);
        h.state.healthbox_tiles[b] = Some((sheet, 64));
        h.state.healthbar_tiles[b] = Some(h.load_tagged_sheet(
            55044 + b as u16,
            &vec![0; if b & 1 == 0 { 0x100 } else { 0x120 }],
        ));
    }
    for b in 0..4u8 {
        h.create_healthbox(b);
        h.update_healthbox(b);
        h.show_healthbox(b);
    }
    for b in [1, 3] {
        h.create_enemy_shadow(b);
    }
    for b in 0..4u8 {
        h.load_mon_picture(b);
        let x = h.coord(b, ball::Coord::X2);
        let y = h.coord(b, ball::Coord::DefaultY);
        let id = BallServices::create_mon_sprite(h, b, 0, x, y);
        h.state.mon_sprites[usize::from(b)] = id;
        h.sprites.slot_mut(id).palette = b;
        h.sprites.slot_mut(id).callback = SpriteFunction::IdleMon;
    }
}

#[test]
fn actual_ball_shiny_healthbox_and_cry_callbacks_release_only_the_replacement() {
    let dex = Pokedex::shared();
    let growth = dex.growth();
    for target in 0..4u8 {
        for (shiny, keep) in [(false, false), (true, false), (false, true), (true, true)] {
            let party: Vec<_> = ["PIKACHU", "BULBASAUR", "SQUIRTLE"]
                .into_iter()
                .map(|name| {
                    let mut m = Mon::new(dex, name, 40, &["TACKLE"]);
                    m.ot_id = 0;
                    m.personality = if shiny { 0 } else { 10000 };
                    m.shiny = shiny;
                    m
                })
                .collect();
            let mut o = Opening::new(NativeFlags(9), [0, 1, 2, 3], [0, 0, 1, 1], 0);
            let mut tasks = FieldTasks::default();
            let mut sfx = SfxBus::new();
            let partner = usize::from(target ^ 2);
            {
                let mut h = host(&mut o, &mut tasks, &mut sfx, &party, &party, &growth);
                prepare_resources(&mut h);
                // A partner with an outstanding ball must not hold this target's
                // ordinary switch-in. Intro's paired controller would stall here.
                h.state.health[partner].ball_active = true;
                h.state.transform_species[usize::from(target)] = 25;
                h.state.behind_substitute[usize::from(target)] = true;
                h.state.forms[usize::from(target)] = 2;
                let old = h.state.mon_sprites[usize::from(target)];
                let other = h.state.mon_sprites[partner];
                h.command_return_to_ball_immediate(target);
                assert!(!h.sprites.slot(old).in_use && h.sprites.slot(other).in_use);
                h.command_switch_in(target, 2, keep);
                assert_eq!(h.state.transform_species[usize::from(target)], 0);
                assert_eq!(h.state.behind_substitute[usize::from(target)], keep);
                assert_eq!(h.state.forms[usize::from(target)], 0);
                assert_eq!(h.state.exec_mask, 1 << target);
            }
            let partner_sprite = o.state.mon_sprites[partner];
            let mut finished = false;
            let mut saw_shiny_task = false;
            let mut saw_substitute = false;
            for frame in 0..2000 {
                o.vblank();
                {
                    let mut h = host(&mut o, &mut tasks, &mut sfx, &party, &party, &growth);
                    // The command callback has already run on frame zero.
                    if frame != 0 {
                        h.run_controllers();
                    }
                    if let Some(special) = &h.state.recall {
                        assert_eq!(special.projection()["label"], "Special_MonToSubstitute");
                        saw_substitute = true;
                    }
                    h.cb2_sprites_and_oam();
                    h.palette_tail();
                    let mut task = h.tasks.pool.first_active();
                    while task < crate::native_tasks::CAPACITY as u8 {
                        let index = usize::from(task);
                        if h.tasks.pool.slots[index].active {
                            if let Function::Battle(function) = h.tasks.pool.slots[index].function {
                                saw_shiny_task |= matches!(
                                    function,
                                    TaskFunction::ShinySpawn | TaskFunction::ShinyWaitChildren
                                );
                                h.task_callback(task, function);
                            } else {
                                panic!("unexpected fixture task");
                            }
                        }
                        task = h.tasks.pool.slots[index].next;
                    }
                }
                // Logical mixer time only; this test never binds an output device.
                sfx.frame_tick();
                assert!(o.state.health[partner].ball_active);
                assert_eq!(o.state.mon_sprites[partner], partner_sprite);
                assert!(o.sprites.slot(partner_sprite).in_use);
                if o.state.exec_mask == 0 {
                    finished = true;
                    assert_eq!(o.state.completed_mask, 1 << target);
                    assert!(!o.state.health[usize::from(target)].ball_active);
                    assert_eq!(o.state.party_indexes[usize::from(target)], 2);
                    let id = o.state.mon_sprites[usize::from(target)];
                    assert!(o.sprites.slot(id).in_use && !o.sprites.slot(id).invisible);
                    // The controller can return before a ball palette task;
                    // replacement entry retains those resources until it ends.
                    if tasks.pool.slots.iter().all(|t| !t.active) {break;}
                }
            }
            assert!(
                finished,
                "target{target}, shiny{shiny}: {:?}",
                o.state.controllers
            );
            assert_eq!(saw_shiny_task, shiny);
            assert_eq!(saw_substitute, keep);
            assert!(tasks.pool.slots.iter().all(|t| !t.active));
            if keep {
                let picture = super::super::assets::indexed_picture(if target & 1 == 0 {
                    include_bytes!("../../../../assets/battle_substitute/back.rgba")
                } else {
                    include_bytes!("../../../../assets/battle_substitute/front.rgba")
                });
                assert_eq!(o.sprites.image_banks[usize::from(target)], vec![picture.frames[0].clone(); 4]);
            }
        }
    }
}
