use crate::mail_read::controller;
#[path = "mail_read_original_replay/mail_read_oracle_trace.rs"]
mod oracle_trace;
#[path = "mail_read_original_replay/mail_read_replay_services.rs"]
mod replay_services;
use controller::{native::NativeMail, *};
use replay_services::HostServices;

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }
    fn take(&mut self, n: usize) -> &'a [u8] {
        let b = &self.bytes[self.at..self.at + n];
        self.at += n;
        b
    }
    fn array<const N: usize>(&mut self) -> [u8; N] {
        self.take(N).try_into().unwrap()
    }
    fn u8(&mut self) -> u8 {
        self.array::<1>()[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.array())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.array())
    }
    fn text(&mut self) -> String {
        let n = self.u16() as usize;
        String::from_utf8(self.take(n).to_vec()).unwrap()
    }
    fn finish(&self) {
        assert_eq!(self.at, self.bytes.len())
    }
}
#[derive(Debug)]
struct ResourceSnapshot {
    fields: [u8; 7],
    show: String,
    saved: String,
    layout: [u8; 5],
    author: [u8; 12],
    lines: [[u8; 26]; 8],
}
#[derive(Debug)]
struct Snapshot {
    main: String,
    state: u16,
    vblank: String,
    counts: [u32; 4],
    new: u16,
    held: u16,
    link: bool,
    dma: u16,
    queue: u16,
    fade_busy: bool,
    fade_active: bool,
    transfer_disabled: bool,
    gender: u8,
    room: u8,
    allocations: u32,
    frees: u32,
    mail: NativeMail,
    palette: [u16; 4],
    resource: Option<ResourceSnapshot>,
    effects: String,
}
impl Snapshot {
    fn read(r: &mut Reader) -> Self {
        let main = r.text();
        let state = r.u16();
        let vblank = r.text();
        let counts = std::array::from_fn(|_| r.u32());
        let new = r.u16();
        let held = r.u16();
        let link = r.u8() != 0;
        let dma = r.u16();
        let queue = r.u16();
        let fade_busy = r.u8() != 0;
        let fade_active = r.u8() != 0;
        let transfer_disabled = r.u8() != 0;
        let gender = r.u8();
        let room = r.u8();
        let allocations = r.u32();
        let frees = r.u32();
        let mail = NativeMail(r.array());
        let palette = std::array::from_fn(|_| r.u16());
        let resource = if r.u8() != 0 {
            Some(ResourceSnapshot {
                fields: r.array(),
                show: r.text(),
                saved: r.text(),
                layout: r.array(),
                author: r.array(),
                lines: std::array::from_fn(|_| r.array()),
            })
        } else {
            None
        };
        let effects = r.text();
        Self {
            main,
            state,
            vblank,
            counts,
            new,
            held,
            link,
            dma,
            queue,
            fade_busy,
            fade_active,
            transfer_disabled,
            gender,
            room,
            allocations,
            frees,
            mail,
            palette,
            resource,
            effects,
        }
    }
    fn assert_matches(&self, c: &mut MailReader<HostServices>, prefix: &str, label: &str) {
        let events = c.drain_events();
        let emitted: Vec<_> = events
            .iter()
            .filter_map(|e| match e {
                TraceEvent::Request(r) => Some(r.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(
            emitted,
            std::mem::take(&mut c.services.seen),
            "{label} adapter receives ordered typed requests"
        );
        let effects = prefix.to_string() + &oracle_trace::project(&events, c.services.intl_label());
        assert_eq!(effects, self.effects, "{label} complete ordered effects");
        assert_eq!(c.main.name(), self.main, "{label} main");
        assert_eq!(u16::from(c.main_state), self.state, "{label} init state");
        assert_eq!(c.vblank.name(), self.vblank, "{label} VBlank");
        assert_eq!(
            [
                c.main_calls,
                c.init_entries,
                c.init_exits,
                c.do_init_entries
            ],
            self.counts,
            "{label} callback boundaries"
        );
        assert_eq!(
            (c.new_keys, c.held_keys),
            (self.new, self.held),
            "{label} keys"
        );
        assert_eq!(
            (
                c.services.link,
                c.services.dma_remaining,
                c.services.queue_remaining,
                c.services.fade_busy
            ),
            (self.link, self.dma, self.queue, self.fade_busy),
            "{label} controlled leaves"
        );
        assert_eq!(
            (c.fade_active, c.palette_transfer_disabled),
            (self.fade_active, self.transfer_disabled),
            "{label} palette flags"
        );
        assert_eq!(
            (c.gender, c.not_in_room, c.allocations, c.frees),
            (self.gender, self.room, self.allocations, self.frees),
            "{label} environment/resources"
        );
        assert_eq!(c.mail, self.mail, "{label} full raw 34B caller mail");
        assert_eq!(
            [
                c.palette_unfaded[10],
                c.palette_unfaded[11],
                c.palette_unfaded[250],
                c.palette_unfaded[251]
            ],
            self.palette,
            "{label} selected palette"
        );
        assert_eq!(
            c.palette_unfaded, c.palette_faded,
            "{label} both buffers receive identical native writes"
        );
        match (&c.resources, &self.resource) {
            (None, None) => {}
            (Some(r), Some(e)) => {
                assert_eq!(
                    [
                        r.stationery,
                        r.icon.raw(),
                        r.sprite_id,
                        r.message_exists as u8,
                        r.arrangement.raw(),
                        r.unused,
                        r.name_x
                    ],
                    e.fields,
                    "{label} resource scalar fields"
                );
                assert_eq!(
                    (r.show.name(), r.saved.name()),
                    (e.show.as_str(), e.saved.clone()),
                    "{label} resource callbacks"
                );
                assert_eq!(
                    [
                        r.layout.rows,
                        r.layout.name_y,
                        r.layout.name_x,
                        r.layout.top,
                        r.layout.left
                    ],
                    e.layout,
                    "{label} original layout"
                );
                assert_eq!(r.author, e.author, "{label} complete author retained bytes");
                assert_eq!(
                    r.lines, e.lines,
                    "{label} all 8x26B lines including unused/stale bytes"
                );
                assert_eq!((r.bg1.len(), r.bg2.len()), (0x800, 0x800));
                assert!(
                    r.bg1.iter().chain(r.bg2.iter()).all(|x| *x == 0),
                    "bounded host leaves do not mutate BG arrays"
                );
            }
            _ => panic!("{label} resource presence mismatch"),
        }
    }
}

#[test]
fn replay_all_1187_cases_and_21585_original_c_read_rows() {
    replay(
        include_bytes!("../../../../../assets/recreation-mailbox/drafts/mail-read-controller/read-view-original-002-replay.bin"),
        false,
    )
}
#[test]
fn replay_independent_changed_word_font_icon_and_internationalization_services() {
    replay(
        include_bytes!("../../../../../assets/recreation-mailbox/drafts/mail-read-controller/read-view-services-original-001-replay.bin"),
        true,
    )
}

fn replay(bytes: &[u8], alternate: bool) {
    let mut input = Reader::new(bytes);
    assert_eq!(input.take(8), b"MREAD002");
    assert_eq!((input.u32(), input.u32()), (21585, 1187));
    let mut current: Option<MailReader<HostServices>> = None;
    let mut previous_case = 0;
    let mut case_count = 0;
    let mut initial_message = false;
    let mut nonlink_callbacks = 0;
    let mut linked_callbacks = 0;
    for row in 0..21585 {
        let n = input.u32() as usize;
        let mut r = Reader::new(input.take(n));
        let case = r.u32();
        let step = r.u16();
        let group = r.text();
        let action = r.text();
        let message = r.u8() != 0;
        let e = Snapshot::read(&mut r);
        r.finish();
        let label = format!("row={row} case={case} step={step} group={group} action={action}");
        let mut prefix = String::new();
        if action == "FIXTURE" {
            assert!(current.as_ref().map_or(true, |c| c.resources.is_none()));
            assert_eq!(case, previous_case + 1);
            assert_eq!(step, 0);
            previous_case = case;
            case_count += 1;
            initial_message = message;
            let mut c =
                MailReader::new(HostServices::new(alternate), e.mail, e.gender, e.room).unwrap();
            c.main_state = 99;
            c.palette_unfaded.fill(0xa55a);
            c.palette_faded.fill(0xa55a);
            // The complete C fixture effect is declared initial driver metadata;
            // it is not a controller or engine request.
            prefix = e.effects.clone();
            current = Some(c);
        } else {
            let c = current.as_mut().unwrap();
            assert_eq!(case, previous_case);
            match action.as_str() {
                "READ_MAIL" => c
                    .read_mail(
                        MainCallback::Owner(if case & 1 != 0 { 0 } else { 1 }),
                        initial_message,
                    )
                    .unwrap(),
                "BUSY_LEAVES_CONFIGURED" | "LINK_DIAGNOSTIC_CONFIGURED" => {
                    assert_eq!(c.main, MainCallback::Init);
                    assert_eq!(c.main_state, 0);
                    c.services.dma_remaining = e.dma;
                    c.services.queue_remaining = e.queue;
                    c.services.link = e.link;
                }
                "DIAGNOSTIC_3X3_LAYOUT" => c.diagnostic_layout_3x3().unwrap(),
                "WORD_LOOKUP_EDGE_INPUT" => {
                    let mut mail = c.mail;
                    let word = e.mail.word(0);
                    assert!([20, 65534].contains(&word));
                    mail.set_word(0, word);
                    assert_eq!(mail, e.mail, "diagnostic modifies exactly first word");
                    c.update_external_mail(mail).unwrap();
                }
                "FADE_ACK" => {
                    c.services.acknowledge_fade();
                    c.acknowledge_fade();
                    prefix = "SERVICE.FADE_ACK;".into();
                }
                "VBLANK_AFTER_INIT" | "VBLANK_DURING_EXIT" | "VBLANK_AFTER_TEARDOWN" => {
                    c.vblank_tick().unwrap()
                }
                "INIT_CALLBACK"
                | "FRESH_A_DURING_FADE"
                | "FRESH_B_DURING_FADE"
                | "FADE_READY_WITH_FRESH_A"
                | "HELD_AB_NO_FRESH"
                | "OTHER_FRESH_KEY"
                | "FRESH_EXIT_KEY"
                | "TEARDOWN_FADE_WAIT"
                | "TEARDOWN_FADE_WAIT_AGAIN"
                | "TEARDOWN_READY"
                | "SAVED_CALLBACK_NEXT_MAIN" => {
                    // Only declared external keyboard inputs are copied. No
                    // target callback/resource/state is ever loaded after fixture.
                    let before = c.do_init_entries;
                    c.main_tick(e.new, e.held).unwrap();
                    if action == "INIT_CALLBACK" {
                        if c.services.link {
                            linked_callbacks += 1;
                            assert_eq!(c.do_init_entries - before, 1);
                        } else {
                            nonlink_callbacks += 1;
                            assert!(c.do_init_entries - before >= 19);
                            assert_eq!(c.main, MainCallback::Show);
                        }
                    }
                }
                other => panic!("unknown action {other}"),
            }
        }
        e.assert_matches(current.as_mut().unwrap(), &prefix, &label);
    }
    input.finish();
    assert_eq!(case_count, 1187);
    assert_eq!(nonlink_callbacks, 1178);
    assert!(linked_callbacks >= 9 * 19);
    println!("independent original C read replay alternate={alternate}: {case_count} cases / 21585 rows; nonlink={nonlink_callbacks} complete initializations, diagnostic link callbacks={linked_callbacks}");
}

fn fixture_mail(item: u16, species: u16) -> NativeMail {
    let mut m = NativeMail([0; 34]);
    for i in 0..9 {
        m.set_word(i, 65535);
    }
    m.0[18] = 255;
    m.set_item(item);
    m.set_species(species);
    m
}
#[test]
fn resource_and_out_of_domain_boundaries_are_explicit() {
    let mut c = MailReader::new(HostServices::new(false), fixture_mail(121, 201), 0, 0).unwrap();
    assert_eq!(
        c.read_mail(MainCallback::Owner(0), true),
        Err(Error::UnencodedUnownIcon)
    );
    assert_eq!(c.allocations, 0);
    assert!(c.events.is_empty());
    c.mail.set_species(25);
    c.services.allocation_success = false;
    c.services.allocation_bytes = 12000;
    assert_eq!(
        c.read_mail(MainCallback::Owner(0), true),
        Err(Error::AllocationFailed)
    );
    assert!(c.resources.is_none());
    assert!(matches!(
        c.events.last(),
        Some(TraceEvent::Request(Request::Allocate {
            host_bytes: 12000,
            success: false
        }))
    ));
    c.services.allocation_success = true;
    c.read_mail(MainCallback::Owner(0), true).unwrap();
    assert_eq!(
        c.read_mail(MainCallback::Owner(0), true),
        Err(Error::ResourceAlreadyOpen)
    );
    let mut bad = c.mail;
    bad.set_species(201);
    assert_eq!(
        c.update_external_mail(bad),
        Err(Error::MailChangedToUnsafeSpecies)
    );
    assert!(matches!(
        MailReader::new(HostServices::new(false), bad, 2, 0),
        Err(Error::InvalidGender(2))
    ));
    assert!(matches!(
        MailReader::new(HostServices::new(false), bad, 0, 2),
        Err(Error::InvalidRoom(2))
    ));
    c.mail.set_word(0, 700);
    assert_eq!(c.main_tick(0, 0), Err(Error::WordLeafOutOfDomain(700))); // native dictionary is intentionally NOT this controlled leaf
}
#[test]
fn full_palette_writes_owner_vblank_replacement_and_unacknowledged_fade() {
    let mut services = HostServices::new(true);
    services.allocation_bytes = 16000;
    services.icon_id = 42;
    services.from_width = 300;
    let mut c = MailReader::new(services, fixture_mail(127, 25), 1, 1).unwrap();
    c.read_mail(MainCallback::Owner(9), true).unwrap();
    c.main_tick(0, 0).unwrap();
    assert_eq!(c.main_calls, 1);
    assert_eq!(c.do_init_entries, 19);
    assert_eq!(c.resources.as_ref().unwrap().sprite_id, 42);
    for i in 0..16 {
        if i != 10 && i != 11 {
            assert_eq!(c.palette_unfaded[i], c.services.palettes[6][i]);
            assert_eq!(c.palette_unfaded[240 + i], 0x2000 + i as u16);
        }
    }
    assert_eq!(c.palette_unfaded[10..12], [17916, 14548]);
    assert_eq!(c.palette_unfaded[250..252], [32767, 17969]);
    let events = c.drain_events();
    assert!(events.iter().any(|e| matches!(
        e,
        TraceEvent::Request(Request::Allocate {
            host_bytes: 16000,
            ..
        })
    )));
    assert!(events.iter().any(|e|matches!(e,TraceEvent::Request(Request::Text{window:1,x,..})if *x==20u8.wrapping_add(300u16 as u8))));
    for _ in 0..100 {
        c.main_tick(3, 3).unwrap();
        assert_eq!(c.resources.as_ref().unwrap().show, ShowCallback::WaitFadeIn);
    }
    c.services.acknowledge_fade();
    c.acknowledge_fade();
    c.main_tick(3, 3).unwrap();
    assert_eq!(c.resources.as_ref().unwrap().show, ShowCallback::WaitButton);
    c.main_tick(0, 3).unwrap();
    assert_eq!(c.resources.as_ref().unwrap().show, ShowCallback::WaitButton);
    c.main_tick(2, 3).unwrap();
    assert_eq!(c.resources.as_ref().unwrap().show, ShowCallback::Teardown);
    c.main_tick(0, 0).unwrap();
    assert!(c.resources.is_some());
    c.services.acknowledge_fade();
    c.acknowledge_fade();
    c.main_tick(0, 0).unwrap();
    assert!(c.resources.is_none());
    assert_eq!(c.main, MainCallback::Owner(9));
    assert_eq!(c.vblank, VBlankCallback::Mail);
    c.drain_events();
    c.vblank_tick().unwrap();
    assert_eq!(oracle_trace::project(&c.drain_events(),"mutation_leaf"),"ENTER.VBlankCB_ShowMail;LoadOam;ProcessSpriteCopyRequests;TransferPlttBuffer;EXIT.VBlankCB_ShowMail;");
    c.set_vblank(VBlankCallback::Owner(9));
    c.drain_events();
    c.vblank_tick().unwrap();
    assert_eq!(
        c.drain_events(),
        vec![TraceEvent::Request(Request::OwnerVBlank(9))]
    );
}
#[test]
fn nonlink_budget_is_an_explicit_host_guard_and_link_is_diagnostic() {
    let mut c = MailReader::new(HostServices::new(false), fixture_mail(121, 25), 0, 0).unwrap();
    c.read_mail(MainCallback::Owner(0), true).unwrap();
    c.services.dma_remaining = 50;
    assert_eq!(
        c.main_tick_bounded(0, 0, 15),
        Err(Error::InitBudgetExceeded)
    );
    assert_eq!(c.main_state, 9);
    assert_eq!(c.main, MainCallback::Init);
    c.main_tick(0, 0).unwrap();
    assert_eq!(c.main, MainCallback::Show);
    assert_eq!(c.main_calls, 2);
    assert_eq!(c.do_init_entries, 69);
}
#[test]
fn ignored_engine_returns_and_live_mail_pointer_semantics_remain_explicit() {
    let mut services = HostServices::new(false);
    services.windows_success = false;
    services.fade_begin_response = (false, false, false);
    let mut c = MailReader::new(services, fixture_mail(127, 25), 0, 0).unwrap();
    c.read_mail(MainCallback::Owner(0), true).unwrap();
    // The original mail pointer is live: data replacement after ReadMail changes
    // words/name/icon conversion later, while initial mail type/icon category
    // are already chosen. Synchronization here is explicit rather than aliased.
    let mut replacement = c.mail;
    replacement.set_species(30027);
    replacement.set_word(0, 3);
    replacement.set_item(121);
    replacement.0[18] = 0xbb;
    replacement.0[19] = 255;
    c.update_external_mail(replacement).unwrap();
    c.main_tick(0, 0).unwrap();
    let r = c.resources.as_ref().unwrap();
    assert_eq!((r.stationery, r.icon, r.sprite_id), (6, Icon::Bead, 5));
    assert_eq!(&r.lines[0][..2], &[0xbe, 0]);
    assert!(!c.fade_active);
    assert!(c.events.iter().any(|e| matches!(
        e,
        TraceEvent::Request(Request::InitWindows { success: false, .. })
    )));
    assert!(c.events.iter().any(|e| matches!(
        e,
        TraceEvent::Request(Request::CreateIcon { species: 439, .. })
    )));
    assert!(c.events.iter().any(|e| matches!(
        e,
        TraceEvent::Request(Request::BeginFade {
            accepted: false,
            ..
        })
    )));
    c.main_tick(3, 3).unwrap();
    assert_eq!(c.resources.as_ref().unwrap().show, ShowCallback::WaitButton);
    // No fallthrough from fade-ready to exit; the following fresh key exits.
    c.main_tick(3, 3).unwrap();
    assert_eq!(c.resources.as_ref().unwrap().show, ShowCallback::Teardown);
    c.main_tick(0, 0).unwrap();
    assert!(c.resources.is_none());
}

#[test]
fn invalid_service_sprite_slot_is_rejected_before_native_sprite_dereference() {
    let mut services = HostServices::new(false);
    services.icon_id = 64;
    let mut c = MailReader::new(services, fixture_mail(127, 25), 0, 0).unwrap();
    c.read_mail(MainCallback::Owner(0), true).unwrap();
    assert_eq!(c.main_tick(0, 0), Err(Error::SpriteIndexOutOfRange(64)));
    assert_eq!(c.main_state, 17);
    assert_eq!(c.resources.as_ref().unwrap().sprite_id, 0);
    assert!(!c
        .events
        .iter()
        .any(|e| matches!(e, TraceEvent::Request(Request::DestroyIcon(_)))));
}
