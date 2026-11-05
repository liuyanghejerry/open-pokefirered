//! Silph Scope's General animation and Type255 graphics change on shared owners.
//! Transform/Castform and this task use the same original mosaic callback.
use super::{reaction::Reaction, Host, PictureKind, TaskFunction};
use crate::move_anim::MonMosaicChange;

impl Host<'_> {
    pub fn command_ghost_unveil(&mut self, b: u8) {
        assert_eq!(b, 1);
        assert!(self.state.flags.ghost() && !self.state.flags.ghost_without_scope());
        self.command_general_animation(b, super::GeneralAnimation::SilphScoped);
    }

    pub(super) fn begin_ghost_transform(&mut self, r: &mut Reaction, priority: u8) {
        assert_eq!(self.state.animation_battlers[0], 1);
        assert!(r.transform.is_none());
        self.create_task(TaskFunction::GhostTransform, priority);
        // Cmd_createvisualtask executes phase0 immediately, before incrementing
        // the visual count. Later callbacks run in the real priority2 task.
        self.state.backgrounds.mosaic = 0;
        self.state.backgrounds.planes[0].gpu.mosaic = true;
        r.transform = Some(MonMosaicChange::ghost_unveil(1, self.state.forms[1]));
        r.visual = r.visual.wrapping_add(1);
    }

    pub(super) fn ghost_transform_task(&mut self, task: u8) {
        let (running, changed, actor, mosaic) = {
            let t = self
                .state
                .reaction
                .as_mut()
                .unwrap()
                .transform
                .as_mut()
                .unwrap();
            let previous = t.applied;
            let running = t.step();
            (running, !previous && t.applied, t.actor as u8, t.mosaic)
        };
        self.state.backgrounds.mosaic = u16::from(mosaic) * 0x11;
        if changed {
            self.unveil_ghost_picture(actor);
        }
        if !running {
            self.state.backgrounds.planes[0].gpu.mosaic = false;
            self.state.reaction.as_mut().unwrap().visual -= 1;
            self.tasks.pool.destroy(task);
            // The original only sets a new shadow for type0 (Transform).
        }
    }

    fn unveil_ghost_picture(&mut self, b: u8) {
        let mut request = self.request_picture(b);
        request.kind = PictureKind::RealMon;
        let applied = self.replace_battler_picture(b, request);
        // HandleSpeciesGfxDataChange type255 copies OBJ immediately; image
        // animation and monbg keep their existing sprite, task and banks.
        let start = usize::from(self.sprites.slot(applied.sprite_id).tile_num) * 32;
        self.sprites.obj_vram[start..start + 0x800]
            .copy_from_slice(&self.sprites.image_banks[usize::from(b)][0][..0x800]);
        let mut shown = self.mon(self.party_mon(b)).clone();
        shown.nickname.clear();
        self.update_healthbox_from(b, &shown);
        let form = usize::from(self.state.forms[usize::from(b)]);
        self.state.backgrounds.anim_tiles[..0x800]
            .copy_from_slice(&self.sprites.image_banks[usize::from(b)][form][..0x800]);
        self.state.backgrounds.queue_anim_tiles(0x4000, 0x800);
    }
}
