//! Current-map click navigation. Commands go through the ordinary field input.
use dotzuki_engine::overworld::navigation::{find_route_matching, NavNode, NavigationWorld};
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

/// Replan through the engine at settled tiles, using current game collision.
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
    struct World<F>(F);
    impl<F: Fn(Tile, Direction) -> Option<Tile>> NavigationWorld for World<F> {
        fn transition(&self, from: NavNode, direction: Direction) -> Option<NavNode> {
            (self.0)((from.x, from.y), direction).map(node)
        }
    }

    find_route_matching(
        &World(transition),
        node(start),
        |p| goal((p.x, p.y)),
        16_384,
    )
    .map(|route| route.front().map(|step| step.direction))
    .map_err(|_| ())
}

fn node((x, y): Tile) -> NavNode {
    // The game's transition callback owns elevation, directional warps and NPC
    // occupancy; this adapter preserves its existing two-coordinate search state.
    NavNode { x, y, level: 0 }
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
