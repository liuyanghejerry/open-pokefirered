// Read-only observations of actual player/boulder held executors.
fn native_player_in_place(g:&FireRedGame)->Option<(Direction,u32)> {
    if g.held_state(ObjectSlotOwner::Player)!=Some(HeldMovement::Running) {return None;}
    let t=g.native_held_executors().find(|t|t.owner()==ObjectSlotOwner::Player)?;
    let firered_data::movement::Instruction::WalkInPlace{dir,..}=*t.seq.first()? else {return None;};
    let dir=match dir {firered_data::movement::Dir::Down=>Direction::Down,firered_data::movement::Dir::Up=>Direction::Up,
        firered_data::movement::Dir::Left=>Direction::Left,firered_data::movement::Dir::Right=>Direction::Right};
    Some((dir,t.timer))
}
fn native_held_timer(g:&FireRedGame,owner:ObjectSlotOwner)->u32 {
    g.native_held_executors().find(|t|t.owner()==owner).expect("actual named held executor").timer
}
