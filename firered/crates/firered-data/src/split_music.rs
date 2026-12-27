//! Lossless continuations of long music files. The host supplies bytes, never
//! playback commands. Completing a download cannot restart an old voice.
use std::sync::OnceLock;

mod delta;

#[cfg(target_arch = "wasm32")]
include!(concat!(env!("OUT_DIR"), "/music_web.rs"));

#[cfg(not(target_arch = "wasm32"))]
pub static MUSIC_FILES: &[MusicFile] = &[];

#[derive(Debug)]
pub struct MusicFile {
    pub file: &'static str,
    pub wav: &'static [u8],
    pub tail: Option<Continuation>,
}

#[derive(Debug)]
pub struct Continuation {
    pub name: &'static str,
    hash: u64,
    len: usize,
    full: OnceLock<Box<[u8]>>,
}

impl Continuation {
    pub const fn new(name: &'static str, hash: u64, len: usize) -> Self {
        Self {
            name,
            hash,
            len,
            full: OnceLock::new(),
        }
    }

    pub fn full(&self) -> Option<&[u8]> {
        self.full.get().map(AsRef::as_ref)
    }
}

impl MusicFile {
    pub fn available(&self) -> &[u8] {
        self.tail
            .as_ref()
            .and_then(Continuation::full)
            .unwrap_or(self.wav)
    }

    pub fn install(&self, bytes: &[u8]) -> Result<(), &'static str> {
        let tail = self.tail.as_ref().ok_or("music is already embedded")?;
        let remaining = tail.len.saturating_sub(self.wav.len());
        if self.wav.len() < 44
            || remaining == 0
            || remaining % delta::BLOCK != 0
            || bytes.len() != remaining / delta::BLOCK * delta::FILTERED
        {
            return Err("invalid music continuation size");
        }
        let mut wav = vec![0; tail.len];
        wav[..self.wav.len()].copy_from_slice(self.wav);
        delta::decode(bytes, &mut wav[self.wav.len()..]);
        wav[4..8].copy_from_slice(&((tail.len - 8) as u32).to_le_bytes());
        wav[40..44].copy_from_slice(&((tail.len - 44) as u32).to_le_bytes());
        if crate::text_lines::fnv1a_64(&wav) != tail.hash {
            return Err("music continuation does not match the embedded opening");
        }
        let _ = tail.full.set(wav.into_boxed_slice());
        Ok(())
    }
}

pub fn continuation(wav: &[u8]) -> Option<&'static Continuation> {
    MUSIC_FILES
        .iter()
        .find(|f| std::ptr::eq(f.wav, wav))?
        .tail
        .as_ref()
}
