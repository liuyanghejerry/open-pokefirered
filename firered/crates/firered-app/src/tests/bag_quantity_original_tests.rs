//! Independent verbatim-original-C quantity callback/format replay.
//! Parent module contract: X, text(u16), visible(bool, Option<u8>).
//! This driver does not qualify actual printer pixels, menu loaders or timing.

use super::{text, visible, X};

const REPLAY: &[u8] = include_bytes!("../../../../../assets/recreation-mailbox/oracle/bag-quantity-original-001/replay.bin");
const GITEMS: &[u8] = include_bytes!("../../../../../assets/recreation-mailbox/oracle/bag-quantity-original-001/original/gitems.bin");
const IDENTITIES: &str =
    include_str!("../../../../../assets/recreation-mailbox/oracle/bag-quantity-original-001/original/item-identities.tsv");
const FORMAT_ROWS: usize = 65536;
const FORMAT_END: usize = 8 + FORMAT_ROWS * 7;

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}
impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }
    fn bytes(&mut self, len: usize) -> &'a [u8] {
        let result = &self.data[self.at..self.at + len];
        self.at += len;
        result
    }
    fn byte(&mut self) -> u8 {
        self.bytes(1)[0]
    }
    fn half(&mut self) -> u16 {
        u16::from_le_bytes(self.bytes(2).try_into().unwrap())
    }
    fn word(&mut self) -> u32 {
        u32::from_le_bytes(self.bytes(4).try_into().unwrap())
    }
    fn finished(&self) {
        assert_eq!(self.at, self.data.len());
    }
}

fn native_text(bytes: &[u8]) -> String {
    assert_eq!(bytes.len(), 5);
    assert_eq!(bytes[4], 0xff, "original quantity string EOS");
    bytes[..4]
        .iter()
        .map(|byte| match byte {
            0x00 => ' ',
            0xb9 => '×',
            0xac => '?',
            0xa1..=0xaa => char::from(b'0' + byte - 0xa1),
            other => panic!("unexpected original quantity glyph {other:02x}"),
        })
        .collect()
}

#[test]
fn bag_quantity_original_all65536_u16_values_keep_native_three_columns_and_overflow_glyph() {
    let mut r = Reader::new(REPLAY);
    assert_eq!(r.bytes(4), b"BQO1");
    assert_eq!(r.word(), FORMAT_ROWS as u32);
    for value in 0..FORMAT_ROWS {
        let count = r.half();
        assert_eq!(usize::from(count), value);
        let expected = native_text(r.bytes(5));
        assert_eq!(
            text(count),
            expected,
            "native ConvertIntToDecimalStringN count={count}"
        );
    }
    assert_eq!(r.at, FORMAT_END);
}

#[test]
fn bag_quantity_original_all5565_callbacks_keep_native_gate_cancel_font_anchor_and_text() {
    let mut r = Reader::new(&REPLAY[FORMAT_END..]);
    assert_eq!(r.word(), 5565);
    let mut categories = [0_usize; 4];
    for case in 0..5565 {
        let tag = r.byte();
        categories[usize::from(tag)] += 1;
        let item = r.half();
        let count = r.half();
        let pocket = r.byte();
        let importance = r.byte();
        let sentinel = r.byte();
        let registered = r.byte();
        let original_location = r.byte();
        let prints = r.byte();
        let badges = r.byte();
        let cursors = r.byte();
        let cursor_color = r.byte();
        let window = r.byte();
        let font = r.byte();
        let local_x = r.byte();
        let y = r.byte();
        let screen_x = r.half();
        let screen_y = r.half();
        let spacing = r.byte();
        let lines = r.byte();
        let speed = r.byte();
        let colors = r.bytes(3);
        let native = r.bytes(5);
        let badge = r.bytes(4);
        assert!(item < 375 && (1..=5).contains(&pocket));
        assert!(prints <= 1 && badges <= 1);
        if sentinel == 0 {
            assert_eq!(visible(pocket == 2, Some(importance)), prints == 1,
                "native callback gate case={case} item={item} pocket={pocket} importance={importance}");
        } else {
            // LIST_CANCEL(-2) and the ordinary terminal index are callback
            // early exits; the small helper intentionally has no row-index arg.
            assert_eq!((prints, badges), (0, 0), "CANCEL case={case}");
        }
        if prints == 1 {
            assert_eq!((window, font, local_x), (0, 0, 110));
            assert_eq!(
                i32::from(screen_x),
                X,
                "window origin88 + original local110"
            );
            assert_eq!(X, 198);
            assert_eq!(screen_y, u16::from(y) + 8);
            assert_eq!((spacing, lines, speed), (0, 0, 255));
            assert_eq!(colors, &[0, 2, 3]);
            assert_eq!(native_text(native), text(count));
            assert_eq!(badges, 0);
        }
        if badges == 1 {
            assert_eq!(prints, 0);
            assert_eq!(registered, 1);
            assert_eq!(badge, &[112, 2 + (item % 6) as u8 * 16, 24, 16]);
            // SELECT badge screen x200 is a different native request.
            assert_eq!(88 + u16::from(badge[0]), 200);
        }
        if original_location == 255 {
            assert_eq!(cursors, 0);
        } else {
            assert_eq!(cursors, 1);
            assert!(cursor_color == 2 || cursor_color == 255);
        }
    }
    r.finished();
    assert_eq!(categories, [4500, 1024, 32, 9]);
}

#[test]
fn bag_quantity_original_all375_catalog_importance_values_match_retail_gitems() {
    assert_eq!(GITEMS.len(), 375 * 44);
    let db = firered_data::ItemDb::load();
    let items: Vec<_> = db.iter().collect();
    assert_eq!(items.len(), 375);
    let mut histogram = [0_usize; 3];
    let mut identities = 0;
    for (index, line) in IDENTITIES.lines().enumerate() {
        let (ordinal, canonical) = line.split_once('\t').unwrap();
        assert_eq!(ordinal.parse::<usize>().unwrap(), index);
        assert_eq!(items[index].name, canonical);
        let expected = GITEMS[index * 44 + 24];
        assert_eq!(
            items[index].importance, expected,
            "gItems[{index}] {canonical}"
        );
        // ItemDb's normal canonical lookup must expose the same native byte;
        // repeated NONE rows all preserve the original importance0.
        assert_eq!(db.get(canonical).unwrap().importance, expected);
        histogram[usize::from(expected)] += 1;
        identities += 1;
    }
    assert_eq!(identities, 375);
    assert_eq!(histogram, [312, 58, 5]);
}

#[test]
fn bag_quantity_unknown_legacy_importance_policy_is_explicitly_outside_original_c() {
    // String-only legacy/unknown identities have no original native record.
    // This assertion documents the separately authorized product policy.
    assert!(visible(false, None));
    assert!(!visible(true, None));
}
