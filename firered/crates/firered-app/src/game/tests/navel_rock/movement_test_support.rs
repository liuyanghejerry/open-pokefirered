// Test-only canonical completion observation. Never executed by the product.
fn native_movement_pending(g:&FireRedGame)->bool {
    let program=g.native_field_tasks.pool.slots.iter().any(|task| {
        if !task.active||task.function!=crate::field_tasks::Function::ScriptMovement {return false;}
        (0..16).any(|i| {
            let object=((task.data[1+i/2] as u16)>>((i%2)*8)) as u8;
            object!=255&&(task.data[0] as u16&(1u16<<i))==0
        })
    });
    program||g.object_held.iter().enumerate().any(|(slot,held)|
        *held==Some(HeldMovement::Running)&&g.native_held_actions[slot].is_some())
        ||!g.movements.is_empty()
}
