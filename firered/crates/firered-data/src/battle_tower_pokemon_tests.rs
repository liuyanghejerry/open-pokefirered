use super::*;
use std::io::Read;

#[derive(Default)]
struct Recorder {
    bytes: Vec<u8>,
    calls: usize,
    fail_at: Option<usize>,
}
impl Recorder {
    fn emit(&mut self, bytes: &[u8]) -> Result<(), usize> {
        let index = self.calls;
        if self.fail_at == Some(index) {
            return Err(index);
        }
        self.calls += 1;
        self.bytes.extend_from_slice(bytes);
        Ok(())
    }
}
fn native_id(field: ByteField) -> u8 {
    match field {
        ByteField::PpBonuses => 21,
        ByteField::Friendship => 32,
        ByteField::HpEv => 26,
        ByteField::AttackEv => 27,
        ByteField::DefenseEv => 28,
        ByteField::SpeedEv => 29,
        ByteField::SpAttackEv => 30,
        ByteField::SpDefenseEv => 31,
        ByteField::AbilityNum => 46,
        ByteField::HpIv => 39,
        ByteField::AttackIv => 40,
        ByteField::DefenseIv => 41,
        ByteField::SpeedIv => 42,
        ByteField::SpAttackIv => 43,
        ByteField::SpDefenseIv => 44,
    }
}
impl Services for Recorder {
    type Error = usize;
    fn create_mon(&mut self, args: CreateMon) -> Result<(), usize> {
        let mut raw = vec![0];
        raw.extend(args.species.to_le_bytes());
        raw.extend([
            args.level,
            args.fixed_iv,
            u8::from(args.has_fixed_personality),
        ]);
        raw.extend(args.personality.to_le_bytes());
        raw.push(args.ot_id_type);
        raw.extend(args.ot_id.to_le_bytes());
        self.emit(&raw)
    }
    fn set_move_slot(&mut self, slot: u8, move_id: u16) -> Result<(), usize> {
        let [lo, hi] = move_id.to_le_bytes();
        self.emit(&[1, slot, lo, hi])
    }
    fn set_byte(&mut self, field: ByteField, value: u8) -> Result<(), usize> {
        self.emit(&[2, native_id(field), value])
    }
    fn set_held_item(&mut self, item: u16) -> Result<(), usize> {
        let [lo, hi] = item.to_le_bytes();
        self.emit(&[3, lo, hi])
    }
    fn set_nickname(&mut self, nickname: [u8; 10]) -> Result<(), usize> {
        let mut raw = vec![4];
        raw.extend(nickname);
        self.emit(&raw)
    }
    fn calculate_stats(&mut self) -> Result<(), usize> {
        self.emit(&[5])
    }
}

#[test]
fn all_16068_original_c_records_keep_bitfields_and_each_creation_primitive() {
    let compressed = include_bytes!("../../../assets/battle_tower_pokemon_native/cases.bin.gz");
    let mut raw = Vec::new();
    flate2::read::GzDecoder::new(&compressed[..])
        .read_to_end(&mut raw)
        .unwrap();
    assert_eq!(&raw[..4], b"BTP1");
    let count = u32::from_le_bytes(raw[4..8].try_into().unwrap()) as usize;
    assert_eq!(count, 16068);
    assert_eq!(raw.len(), 8 + count * 135);
    for (index, case) in raw[8..].chunks_exact(135).enumerate() {
        let bytes = case[..44].try_into().unwrap();
        let source = BattleTowerPokemon::from_bytes(bytes);
        let mut recorder = Recorder::default();
        source.create(&mut recorder).unwrap();
        assert_eq!(recorder.bytes, &case[44..], "C record {index}: {bytes:?}");
        assert_eq!(recorder.calls, 23);
        assert_eq!(
            source.as_bytes(),
            &bytes,
            "source cannot be repaired/normalized"
        );
    }
}

#[test]
fn saved_party_keeps_all_three_physical_slots_and_full_nickname_source_bytes() {
    use crate::ereader_trainer::EReaderTrainer;
    let mut raw = [0x93; 188];
    let members = std::array::from_fn::<_, 3, _>(|slot| {
        let mut bytes = std::array::from_fn(|i| (i * 73 + slot * 41 + 19) as u8);
        bytes[..2].copy_from_slice(&(if slot == 1 { 0 } else { 410 + slot as u16 }).to_le_bytes());
        bytes[32..43]
            .copy_from_slice(&[0xfc, 0x15, 0xbb, 255, 0xbc, 0, 0xfd, 0xfe, 0xfa, 0x16, 0x7e]);
        bytes
    });
    for (slot, bytes) in members.iter().enumerate() {
        raw[0x34 + slot * 44..0x34 + (slot + 1) * 44].copy_from_slice(bytes);
    }
    let saved = EReaderTrainer::from_bytes(raw);
    let party = saved.party();
    assert_eq!(
        party[1].species(),
        0,
        "physical empty slot cannot be compacted"
    );
    for slot in 0..3 {
        assert_eq!(party[slot].as_bytes(), &members[slot]);
        assert_eq!(
            party[slot].saved_nickname(),
            [0xfc, 0x15, 0xbb, 255, 0xbc, 0, 0xfd, 0xfe, 0xfa, 0x16, 0x7e]
        );
        let mut recorder = Recorder::default();
        party[slot].create(&mut recorder).unwrap();
        assert_eq!(recorder.calls, 23);
    }
    assert_eq!(saved.as_bytes(), &raw);
}

#[test]
fn spare_iv_bit_is_retained_but_not_converted_into_ability_or_stats() {
    let base = BattleTowerPokemon::from_bytes([0; 44]);
    let mut raw = [0; 44];
    raw[27] = 0x40;
    let spare = BattleTowerPokemon::from_bytes(raw);
    let mut a = Recorder::default();
    let mut b = Recorder::default();
    base.create(&mut a).unwrap();
    spare.create(&mut b).unwrap();
    assert_ne!(base, spare);
    assert_eq!(a.bytes, b.bytes);
    raw[27] = 0x80;
    let ability = BattleTowerPokemon::from_bytes(raw);
    assert_eq!(ability.ability_num(), 1);
    assert_eq!(ability.ivs(), [0; 6]);
    raw[24..28].copy_from_slice(&u32::MAX.to_le_bytes());
    let full = BattleTowerPokemon::from_bytes(raw);
    assert_eq!(full.ivs(), [31; 6]);
    assert_eq!(full.ability_num(), 1);
}

#[test]
fn engine_primitive_failure_stops_before_any_later_write_or_stat_calculation() {
    let source = BattleTowerPokemon::from_bytes(std::array::from_fn(|i| (i * 73 + 19) as u8));
    let mut full = Recorder::default();
    source.create(&mut full).unwrap();
    assert_eq!(full.calls, 23);
    for fail_at in 0..23 {
        let mut recorder = Recorder {
            fail_at: Some(fail_at),
            ..Recorder::default()
        };
        assert_eq!(source.create(&mut recorder), Err(fail_at));
        assert_eq!(recorder.calls, fail_at);
        assert!(full.bytes.starts_with(&recorder.bytes));
    }
}
