//! FireRed's independent movement direction over the shared Dotzuki actor.
use dotzuki_engine::overworld::{actor::{OverworldActor, OverworldCollision}, types::Direction};
use std::ops::{Deref, DerefMut};

#[derive(Debug, Clone)]
pub(crate) struct FireRedActor {
    actor: OverworldActor,
    movement_direction: Direction,
    facing_locked: bool,
}

impl FireRedActor {
    pub fn new(x: i32, y: i32, tile: i32) -> Self {
        let mut actor = OverworldActor::new(x, y, tile);
        actor.set_movement_speeds(1.0, 2.0);
        Self { actor, movement_direction: Direction::Down, facing_locked: false }
    }

    pub fn set_facing(&mut self, direction: Direction) {
        self.movement_direction = direction;
        if !self.facing_locked { self.actor.set_facing(direction); }
    }

    pub fn set_facing_locked(&mut self, locked: bool) { self.facing_locked = locked; }
    pub fn set_running(&mut self, running: bool) { self.actor.set_running(running); }
    pub fn movement_direction(&self) -> Direction { self.movement_direction }
    pub fn set_movement_direction(&mut self, direction: Direction) { self.movement_direction = direction; }

    pub fn place(&mut self, x: i32, y: i32, direction: Direction) {
        self.actor.place(x, y, direction);
        if !self.facing_locked { self.movement_direction = direction; }
    }

    pub fn update(&mut self, held: Option<Direction>, map: &impl OverworldCollision) -> Option<(i32, i32)> {
        if !self.actor.is_moving() {
            if let Some(direction) = held { self.movement_direction = direction; }
        }
        let facing = self.actor.facing();
        let arrived = self.actor.update(held, map);
        if self.facing_locked { self.actor.set_facing(facing); }
        arrived
    }
}

impl Deref for FireRedActor {
    type Target = OverworldActor;
    fn deref(&self) -> &Self::Target { &self.actor }
}
impl DerefMut for FireRedActor {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.actor }
}
