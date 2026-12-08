//! Real GBA 128 KiB Flash 1M (`FLASH1M_V103`) cartridge persistence driver.
//!
//! All Flash command/erase/program bus cycles execute from `.iwram` (`0x0300_0000`)
//! with interrupts masked so real GBA hardware never fetches instructions from ROM
//! (`0x0800_0000`) while `0x0E00_0000` is in JEDEC command or erase/program mode.

use alloc::boxed::Box;
use alloc::string::String;
use firered_data::platform::std_shim::sync::atomic::{AtomicBool, Ordering};
use firered_app::storage::{BareMetalSaveBackend, register_bare_metal_save_backend};
use firered_data::SaveState;
use firered_data::gba_sav::{
    FlashMedia, SECTOR_SIZE, clear_gba_sav_streaming_with_scratch, has_valid_gba_sav_with_scratch,
    read_gba_sav_hof_streaming_with_scratch, read_gba_sav_streaming_boxed_with_scratch,
    write_gba_sav_streaming_with_scratch,
};

static FLASH_KNOWN_BLANK: AtomicBool = AtomicBool::new(false);

const REG_IME: *mut u16 = 0x0400_0208 as *mut u16;
const REG_WAITCNT: *mut u16 = 0x0400_0204 as *mut u16;

const FLASH_BASE: usize = 0x0E00_0000;
const FLASH_CMD_5555: *mut u8 = 0x0E00_5555 as *mut u8;
const FLASH_CMD_2AAA: *mut u8 = 0x0E00_2AAA as *mut u8;
const FLASH_CMD_0000: *mut u8 = 0x0E00_0000 as *mut u8;

/// Standard 4-byte-aligned Nintendo Flash 1M ID string (`FLASH1M_V103\0\0\0\0`).
/// Instructs mGBA, hardware flashcarts, and ROM patchers to provision 128 KiB Flash.
#[repr(align(4))]
pub struct Flash1mMarker(#[allow(dead_code)] pub [u8; 16]);

#[used]
pub static FLASH1M_MARKER: Flash1mMarker = Flash1mMarker(*b"FLASH1M_V103\0\0\0\0");

/// Configure `WAITCNT` (`0x0400_0204`):
/// - Bits `0..=1` = `0b11` (8 waitstates for `0x0E00_0000` Flash/SRAM, required by GBA spec)
/// - Bits `2..=4` = `0b101` (WS0 3/1 fast ROM access)
/// - Bit `14` = `1` (Enable Game Pak Prefetch Buffer — critical for real GBA CPU speed!)
pub fn configure_cartridge_waitstates() {
    core::hint::black_box(&FLASH1M_MARKER);
    unsafe {
        core::ptr::write_volatile(REG_WAITCNT, 0x4317);
    }
}

pub fn install_save_backend() {
    configure_cartridge_waitstates();
    let mut probe = HardwareFlash1M::new();
    let is_blank = probe.is_all_28_sectors_blank();
    FLASH_KNOWN_BLANK.store(is_blank, Ordering::Relaxed);
    register_bare_metal_save_backend(BareMetalSaveBackend {
        has_save: hw_has_save,
        read_state: hw_read_state,
        read_hall_of_fame_state: hw_read_hof_state,
        write_state: hw_write_state,
        clear_save: hw_clear_save,
    });
}

pub fn has_cartridge_save() -> bool {
    hw_has_save()
}

#[inline(never)]
fn hw_has_save() -> bool {
    if FLASH_KNOWN_BLANK.load(Ordering::Relaxed) {
        return false;
    }
    let mut media = HardwareFlash1M::new();
    crate::video_hw::with_mode3_scratch(|scratch| has_valid_gba_sav_with_scratch(&mut media, scratch))
}

#[inline(never)]
fn hw_read_state() -> Option<Result<Box<SaveState>, String>> {
    if FLASH_KNOWN_BLANK.load(Ordering::Relaxed) {
        return None;
    }
    crate::audio_hw::pause_dma_for_flash();
    let mut media = HardwareFlash1M::new();
    let res = crate::video_hw::with_mode3_scratch(|scratch| {
        read_gba_sav_streaming_boxed_with_scratch(&mut media, scratch)
    });
    crate::audio_hw::resume_dma_after_flash();
    if res.is_none() {
        FLASH_KNOWN_BLANK.store(true, Ordering::Relaxed);
    }
    res
}

#[inline(never)]
fn hw_read_hof_state() -> Result<Box<SaveState>, String> {
    crate::audio_hw::pause_dma_for_flash();
    let mut media = HardwareFlash1M::new();
    let res = crate::video_hw::with_mode3_scratch(|scratch| {
        read_gba_sav_hof_streaming_with_scratch(&mut media, scratch).map(Box::new)
    });
    crate::audio_hw::resume_dma_after_flash();
    res
}

#[inline(never)]
fn hw_write_state(
    state: &SaveState,
    include_hof: bool,
    overwrite_different_file: bool,
) -> Result<(), String> {
    FLASH_KNOWN_BLANK.store(false, Ordering::Relaxed);
    crate::audio_hw::pause_dma_for_flash();
    let mut media = HardwareFlash1M::new();
    let res = crate::video_hw::with_mode3_scratch(|scratch| {
        write_gba_sav_streaming_with_scratch(
            &mut media,
            state,
            include_hof,
            overwrite_different_file,
            scratch,
        )
    });
    crate::audio_hw::resume_dma_after_flash();
    res
}

#[inline(never)]
fn hw_clear_save() -> Result<(), String> {
    crate::audio_hw::pause_dma_for_flash();
    let mut media = HardwareFlash1M::new();
    let res = crate::video_hw::with_mode3_scratch(|scratch| {
        clear_gba_sav_streaming_with_scratch(&mut media, scratch)
    });
    crate::audio_hw::resume_dma_after_flash();
    if res.is_ok() {
        FLASH_KNOWN_BLANK.store(true, Ordering::Relaxed);
    }
    res
}

struct HardwareFlash1M {
    current_bank: u8,
}

impl HardwareFlash1M {
    const fn new() -> Self {
        Self {
            current_bank: u8::MAX,
        }
    }

    fn select_bank(&mut self, bank: u8) {
        let b = bank & 1;
        if self.current_bank != b {
            unsafe { flash_switch_bank_iwram(b) };
            self.current_bank = b;
        }
    }

    fn is_all_28_sectors_blank(&mut self) -> bool {
        self.select_bank(0);
        if !unsafe { flash_bank_is_blank_iwram(16 * SECTOR_SIZE) } {
            return false;
        }
        self.select_bank(1);
        unsafe { flash_bank_is_blank_iwram(12 * SECTOR_SIZE) }
    }
}

impl FlashMedia for HardwareFlash1M {
    fn read_sector(&mut self, phys_sector: usize, out: &mut [u8; SECTOR_SIZE]) {
        if phys_sector >= 32 {
            out.fill(0xFF);
            return;
        }
        let bank = (phys_sector >> 4) as u8;
        let offset = (phys_sector & 15) * SECTOR_SIZE;
        self.select_bank(bank);
        unsafe { flash_read_sector_iwram(offset, out) };
    }

    fn write_sector(&mut self, phys_sector: usize, data: &[u8; SECTOR_SIZE]) -> Result<(), &'static str> {
        if phys_sector >= 32 {
            return Err("Flash sector out of range (0..32)");
        }
        let bank = (phys_sector >> 4) as u8;
        let offset = (phys_sector & 15) * SECTOR_SIZE;
        self.select_bank(bank);
        let ok = unsafe { flash_erase_and_program_sector_iwram(offset, data) };
        if ok {
            Ok(())
        } else {
            Err("Flash 1M sector erase/program timeout")
        }
    }
}

#[link_section = ".iwram"]
#[inline(never)]
unsafe fn flash_switch_bank_iwram(bank: u8) {
    unsafe {
        let prev_ime = core::ptr::read_volatile(REG_IME);
        core::ptr::write_volatile(REG_IME, 0);

        core::ptr::write_volatile(FLASH_CMD_5555, 0xAA);
        core::ptr::write_volatile(FLASH_CMD_2AAA, 0x55);
        core::ptr::write_volatile(FLASH_CMD_5555, 0xB0);
        core::ptr::write_volatile(FLASH_CMD_0000, bank & 1);

        core::ptr::write_volatile(REG_IME, prev_ime);
    }
}

#[link_section = ".iwram"]
#[inline(never)]
unsafe fn flash_bank_is_blank_iwram(len: usize) -> bool {
    unsafe {
        let prev_ime = core::ptr::read_volatile(REG_IME);
        core::ptr::write_volatile(REG_IME, 0);
        let src = FLASH_BASE as *const u8;
        let mut ok = true;
        // Check sector footers (`0xFF8..0xFFC`) first so a valid save aborts in < 16 reads!
        let mut s = 0usize;
        while s * SECTOR_SIZE < len {
            let f = s * SECTOR_SIZE + 0xFF8;
            let b0 = core::ptr::read_volatile(src.add(f));
            if b0 != 0xFF && b0 != 0x00 {
                ok = false;
                break;
            }
            s += 1;
        }
        if ok {
            let mut i = 0usize;
            while i < len {
                let b = core::ptr::read_volatile(src.add(i));
                if b != 0xFF && b != 0x00 {
                    ok = false;
                    break;
                }
                i += 1;
            }
        }
        core::ptr::write_volatile(REG_IME, prev_ime);
        ok
    }
}

#[link_section = ".iwram"]
#[inline(never)]
unsafe fn flash_read_sector_iwram(offset: usize, out: &mut [u8; SECTOR_SIZE]) {
    unsafe {
        let prev_ime = core::ptr::read_volatile(REG_IME);
        core::ptr::write_volatile(REG_IME, 0);

        let src = (FLASH_BASE + offset) as *const u8;
        let mut i = 0;
        while i < SECTOR_SIZE {
            out[i] = core::ptr::read_volatile(src.add(i));
            i += 1;
        }

        core::ptr::write_volatile(REG_IME, prev_ime);
    }
}

#[link_section = ".iwram"]
#[inline(never)]
unsafe fn flash_erase_and_program_sector_iwram(offset: usize, data: &[u8; SECTOR_SIZE]) -> bool {
    unsafe {
        let prev_ime = core::ptr::read_volatile(REG_IME);
        core::ptr::write_volatile(REG_IME, 0);

        // Ensure standard 8-cycle SRAM/Flash waitstate is set before erase/program:
        let waitcnt = core::ptr::read_volatile(REG_WAITCNT);
        core::ptr::write_volatile(REG_WAITCNT, waitcnt | 0x0003);

        let sector_ptr = (FLASH_BASE + offset) as *mut u8;

        // 1. 4 KiB Sector Erase (`0x80` -> `0x30`):
        core::ptr::write_volatile(FLASH_CMD_5555, 0xAA);
        core::ptr::write_volatile(FLASH_CMD_2AAA, 0x55);
        core::ptr::write_volatile(FLASH_CMD_5555, 0x80);
        core::ptr::write_volatile(FLASH_CMD_5555, 0xAA);
        core::ptr::write_volatile(FLASH_CMD_2AAA, 0x55);
        core::ptr::write_volatile(sector_ptr, 0x30);

        let mut spins = 0u32;
        while core::ptr::read_volatile(sector_ptr) != 0xFF {
            spins += 1;
            if spins > 2_000_000 {
                core::ptr::write_volatile(FLASH_CMD_0000, 0xF0);
                core::ptr::write_volatile(REG_IME, prev_ime);
                return false;
            }
        }

        // 2. Byte-by-byte Program (`0xA0`), skipping erased `0xFF` bytes:
        let mut i = 0usize;
        while i < SECTOR_SIZE {
            let b = data[i];
            if b != 0xFF {
                let dst = sector_ptr.add(i);
                core::ptr::write_volatile(FLASH_CMD_5555, 0xAA);
                core::ptr::write_volatile(FLASH_CMD_2AAA, 0x55);
                core::ptr::write_volatile(FLASH_CMD_5555, 0xA0);
                core::ptr::write_volatile(dst, b);

                let mut p_spins = 0u32;
                while core::ptr::read_volatile(dst) != b {
                    p_spins += 1;
                    if p_spins > 200_000 {
                        core::ptr::write_volatile(FLASH_CMD_0000, 0xF0);
                        core::ptr::write_volatile(REG_IME, prev_ime);
                        return false;
                    }
                }
            }
            i += 1;
        }

        // Verify written sector in read array mode:
        let mut v = 0usize;
        while v < SECTOR_SIZE {
            if core::ptr::read_volatile(sector_ptr.add(v)) != data[v] {
                core::ptr::write_volatile(FLASH_CMD_0000, 0xF0);
                core::ptr::write_volatile(REG_IME, prev_ime);
                return false;
            }
            v += 1;
        }

        core::ptr::write_volatile(REG_IME, prev_ime);
        true
    }
}
