//! Current-map click navigation. Commands go through the ordinary field input.
use std::collections::{HashMap, VecDeque};

use dotzuki_engine::overworld::types::Direction;

pub(crate) type Tile = (i32, i32);

#[derive(Default)]
pub(crate) struct Navigation {
    pub target: Option<Tile>,
    pub failure: Option<(Tile, u8)>,
    pub intent: Intent,
    pub attempts: u8,
}

#[derive(Clone, Copy, Default)]
pub(crate) enum Intent {
    #[default]
    Walk,
    Npc(usize),
    Interact,
    Enter,
    /// Reach a directional warp mat, then hold its exit direction.
    StepWarp(Direction),
}

/// Bounded BFS with fixed neighbor order. Recomputed at settled tiles so moving
/// NPCs and changed map collision are checked before every movement command.
pub(crate) fn first_direction(
    start: Tile,
    goal: Tile,
    transition: impl Fn(Tile, Direction) -> Option<Tile>,
) -> Result<Option<Direction>, ()> {
    first_direction_matching(start, |tile| tile == goal, transition)
}

/// Find the closest reachable approach, rather than walking onto an object.
pub(crate) fn first_direction_matching(
    start: Tile,
    goal: impl Fn(Tile) -> bool,
    transition: impl Fn(Tile, Direction) -> Option<Tile>,
) -> Result<Option<Direction>, ()> {
    if goal(start) {
        return Ok(None);
    }
    let mut seen = HashMap::from([(start, None)]);
    let mut queue = VecDeque::from([start]);
    while let Some(from) = queue.pop_front() {
        for dir in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            let Some(to) = transition(from, dir) else {
                continue;
            };
            if seen.contains_key(&to) {
                continue;
            }
            if seen.len() >= 16_384 {
                return Err(());
            }
            let first = seen[&from].unwrap_or(dir);
            if goal(to) {
                return Ok(Some(first));
            }
            seen.insert(to, Some(first));
            queue.push_back(to);
        }
    }
    Err(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detours_and_respects_directed_edges() {
        let transition = |(x, y): Tile, d| {
            let (dx, dy) = match d {
                Direction::Up => (0, -1),
                Direction::Down => (0, 1),
                Direction::Left => (-1, 0),
                Direction::Right => (1, 0),
            };
            let to = (x + dx, y + dy);
            ((0..3).contains(&to.0)
                && (0..2).contains(&to.1)
                && !((x, y) == (0, 0) && to == (1, 0)))
                .then_some(to)
        };
        assert_eq!(
            first_direction((0, 0), (2, 0), transition),
            Ok(Some(Direction::Down))
        );
        assert_eq!(
            first_direction((1, 0), (0, 0), transition),
            Ok(Some(Direction::Left))
        );
        assert_eq!(first_direction((0, 0), (0, 0), transition), Ok(None));
    }

    #[test]
    fn unreachable_and_unbounded_worlds_terminate() {
        assert_eq!(first_direction((0, 0), (1, 1), |_, _| None), Err(()));
        assert_eq!(
            first_direction((0, 0), (-1, 0), |(x, y), _| Some((x + 1, y))),
            Err(())
        );
    }
}
