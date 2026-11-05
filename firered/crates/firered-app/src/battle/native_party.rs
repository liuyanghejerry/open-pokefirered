//! Native controller indexes name physical party rows, independently of the
//! single engine's active-first Vec and the opponent's remaining queue.
use firered_data::Mon;

pub(super) fn player<'a>(live: &'a Mon, party: &'a [Mon], origin: &[usize]) -> Vec<&'a Mon> {
    if party.is_empty() {
        return vec![live];
    }
    let mut rows = vec![None; party.len()];
    for (index, mon) in party.iter().enumerate() {
        let physical = origin.get(index).copied().unwrap_or(index);
        assert!(rows[physical].is_none(), "duplicate player party identity");
        rows[physical] = Some(if index == 0 { live } else { mon });
    }
    rows.into_iter()
        .map(|m| m.expect("missing player party identity"))
        .collect()
}

pub(super) fn enemy<'a>(
    live: &'a Mon,
    slot: u8,
    queue: &'a [Mon],
    slots: &[u8],
    retired: &'a [(u8, Mon)],
) -> Vec<&'a Mon> {
    assert_eq!(queue.len(), slots.len());
    let mut rows = vec![None; 1 + queue.len() + retired.len()];
    rows[usize::from(slot)] = Some(live);
    for (physical, mon) in slots
        .iter()
        .copied()
        .zip(queue)
        .chain(retired.iter().map(|(id, m)| (*id, m)))
    {
        assert!(
            rows[usize::from(physical)].is_none(),
            "duplicate opponent party identity"
        );
        rows[usize::from(physical)] = Some(mon);
    }
    rows.into_iter()
        .map(|m| m.expect("missing opponent party identity"))
        .collect()
}
