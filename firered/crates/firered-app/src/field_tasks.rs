//! The original 16-slot task list and the field wing-flap task.
//!
//! Other field/menu task owners have not yet migrated to this registry. The
//! linked list, allocation, partial destruction and callback traversal below
//! retain task.c's behavior so those owners can share the pool as they migrate.

pub(crate) use crate::native_tasks::{Task,TaskPool,CAPACITY,HEAD,TAIL};
const WING_ATTACK: u16 = 150;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Function {
    #[default]
    Dummy,
    WingFlapSound,
    ScriptMovement,
    FreezePlayer,
    FreezeSelected,
    BoulderPush,
    Battle(crate::battle_sendout::TaskFunction),
    DrawFieldMessage,
    FieldYesNo,
    FieldMultichoice,
    FieldMultichoiceGrid,
    CableLinkup,
    ScriptShowMonPic,
    WaitMuseumFossilPic,
    ListMenuDummy,
    ScriptListCreate,
    ScriptListInput,
    ScriptListSuspend,
    ScriptListRedraw,
    ScriptListArrows,
    ScreenShake,
    ElevatorShake,
    ElevatorWindow,
    SsAnneInit,
    SsAnneRun,
    SsAnneFinish,
    ShopMenu,
    ShopGoToBuyOrSell,
    ShopReturnMessage,
    ContinueScript,
    ExitNonDoor,
    DiplomaInit,
    DiplomaInput,
    DeoxysInteraction,
    DeoxysWait,
    DeoxysMove,
    InitEasyChat,
    RunEasyChat,
    HandleDaycareLevelMenuInput,
    GameCornerRecords,
    ChoosePartyMon,
    InitMoveRelearner,
    TrainerApproach,
    DestroyTrainerApproach,
    FieldPoisonWhiteOut,
    FieldPoisonEffect,
    EggHatch,
    InGameTrade,
    FlashUpdate,
    FlashWait,
    FlashShowMon,
    FieldMoveBanner,
    QuestLogOpenStartMenu,
    MapNamePopup,
}

impl<F:Copy+Default> TaskPool<F> {
    pub(crate) fn wing_callback(&mut self, id: u8, count: u16, delay: u16) -> Option<u16> {
        let data = &mut self.slots[id as usize].data;
        data[1] = data[1].wrapping_add(1);
        // C promotes signed task data and unsigned 16-bit variables to int.
        // Comparing through u16 would incorrectly make -1 equal to 65535.
        let sound = if i32::from(data[1]) == i32::from(delay) {
            data[0] = data[0].wrapping_add(1);
            data[1] = 0;
            Some(WING_ATTACK)
        } else {
            None
        };
        if i32::from(data[0]) == i32::from(count) - 1 {
            self.destroy(id);
        }
        sound
    }
}

#[derive(Debug, Default)]
pub(crate) struct FieldTasks {
    pub(crate) pool: TaskPool<Function>,
    pub(crate) bg_mosaic: u8,
    pub(crate) map_name_popup: Option<crate::game::map_banner::MapNamePopup>,
    pub(crate) cb1_walking: bool,
    pub(crate) cb1_camera_slice: bool,
    pub(crate) vblank_bg_dma_lines: u8,
    pub(crate) next_vblank_bg_dma_lines: u8,
    pub(crate) connection_slice_lag: u8,
    pub(crate) deferred_slice_countdown: u8,
}

impl FieldTasks {
    pub(crate) fn reset(&mut self) {
        self.pool.reset();
        self.bg_mosaic = 0;
        self.map_name_popup = None;
        self.cb1_walking = false;
        self.cb1_camera_slice = false;
        self.vblank_bg_dma_lines = 0;
        self.next_vblank_bg_dma_lines = 0;
        self.connection_slice_lag = 0;
        self.deferred_slice_countdown = 0;
    }

    pub(crate) fn poison_active(&self) -> bool {
        self.pool.slots.iter().any(|task| task.active && task.function == Function::FieldPoisonEffect)
    }

    /// Task_FieldPoisonEffect, revision 0. State 2 destroys the task one
    /// callback after the zero register write.
    pub(crate) fn tick_poison(&mut self, id: u8) {
        let data = &mut self.pool.slots[usize::from(id)].data;
        match data[0] {
            0 => {
                data[1] += 1;
                if data[1] > 4 { data[0] = 1; }
            }
            1 => {
                data[1] -= 1;
                if data[1] == 0 { data[0] = 2; }
            }
            _ => { self.pool.destroy(id); return; }
        }
        self.bg_mosaic = data[1] as u8;
    }

    /// The special plays the initial sound even when CreateTask cannot allocate.
    pub(crate) fn loop_wing_flap_sound(&mut self) -> u16 {
        self.pool.create(Function::WingFlapSound, 8);
        WING_ATTACK
    }

    /// Run at the field RunTasks site, with the current special variables.
    pub(crate) fn tick(&mut self, count: u16, delay: u16) -> Vec<u16> {
        let mut sounds = Vec::new();
        self.pool
            .run(|pool, id| match pool.slots[id as usize].function {
                Function::Dummy|Function::ListMenuDummy|Function::ScriptListCreate|Function::ScriptListInput|Function::ScriptListSuspend|Function::ScriptListRedraw|Function::ScriptListArrows|Function::FieldMultichoice|Function::FieldMultichoiceGrid|Function::GameCornerRecords|Function::HandleDaycareLevelMenuInput|Function::ChoosePartyMon|Function::InitMoveRelearner|Function::ScriptMovement|Function::FreezePlayer
                    |Function::FreezeSelected|Function::BoulderPush|Function::DrawFieldMessage|Function::FieldYesNo|Function::TrainerApproach|Function::DestroyTrainerApproach|Function::FieldPoisonWhiteOut|Function::EggHatch|Function::InGameTrade|Function::FlashUpdate|Function::FlashWait|Function::FlashShowMon|Function::FieldMoveBanner|Function::ScriptShowMonPic|Function::WaitMuseumFossilPic|Function::QuestLogOpenStartMenu|Function::MapNamePopup => {}
                Function::FieldPoisonEffect|Function::ScreenShake|Function::ElevatorShake|Function::ElevatorWindow => {},
                Function::SsAnneInit|Function::SsAnneRun|Function::SsAnneFinish|Function::CableLinkup => {},
                Function::ShopMenu|Function::ShopGoToBuyOrSell|Function::ShopReturnMessage => {},
                Function::ContinueScript|Function::ExitNonDoor|Function::DiplomaInit|Function::DiplomaInput => {},
                Function::DeoxysInteraction|Function::DeoxysWait|Function::DeoxysMove => {},
                Function::InitEasyChat|Function::RunEasyChat => {},
                Function::Battle(_) => unreachable!("battle task reached a field RunTasks callback"),
                Function::WingFlapSound => {
                    if let Some(sound) = pool.wing_callback(id, count, delay) {
                        sounds.push(sound);
                    }
                }
            });
        sounds
    }

    pub(crate) fn active_count(&self) -> usize {
        self.pool.slots.iter().filter(|task|task.active && task.function==Function::WingFlapSound).count()
    }
    pub(crate) fn total_active_count(&self)->usize {
        self.pool.slots.iter().filter(|task|task.active).count()
    }
}

#[cfg(test)]
#[path = "tests/field_tasks_tests.rs"]
mod tests;
