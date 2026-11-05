//! ENDTURN_YAWN admission. Initial move admission is a different script:
//! Safeguard and a substitute gained after becoming drowsy do not stop expiry.
pub fn expires(ticks: &mut u8, statused: bool, ability: Option<&str>, uproar: bool) -> bool {
    if *ticks == 0 {
        return false;
    }
    *ticks -= 1;
    *ticks == 0
        && !statused
        && !matches!(ability, Some("VITAL_SPIRIT" | "INSOMNIA"))
        && (ability == Some("SOUNDPROOF") || !uproar)
}

#[cfg(test)]
mod tests;
