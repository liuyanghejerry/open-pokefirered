"""Storage navigation must preserve individual identity and native panel waits."""

import unittest
from copy import deepcopy

import pc_playthrough as pc


class StorageObservation(unittest.TestCase):
    def test_close_waits_for_script_pc_selector_and_logoff_release(self):
        class Game:
            def __init__(self):
                self.keys = []
                self.phase = 'storage'
                self.state = {'mode': 'pc', 'script': 'EventScript_PC', 'locked': True,
                              'pc_page': 1, 'pc_storage': {'task': 'Main'}}

            def st(self):
                return deepcopy(self.state)

            def tap(self, key):
                self.keys.append(key)
                if self.phase == 'storage' and key == 'b':
                    self.state['pc_storage'].update(task='Exit(false, 2)', choice=1)
                    self.phase = 'question'
                elif self.phase == 'question' and key == 'a':
                    self.state.update(pc_storage=None, pc_page=0)
                    self.phase = 'root'
                elif self.phase == 'root' and key == 'b':
                    self.state.update(mode='dialog', pc_page=None)
                    self.phase = 'returning'
                elif self.phase == 'selector' and key == 'b':
                    self.state['mchoice'] = None
                    self.phase = 'logoff'
                else:
                    raise AssertionError(f'input went to the wrong PC owner: {self.phase}/{key}')

            def step(self, frames):
                if self.phase == 'returning':
                    self.state['mchoice'] = {'cursor': 0, 'items': ["BILL'S PC", 'LOG OFF']}
                    self.phase = 'selector'
                elif self.phase == 'logoff':
                    self.state = {'mode': 'overworld'}
                    self.phase = 'field'
                else:
                    raise AssertionError(f'the driver waited on the wrong PC owner: {self.phase}')

        g = Game()
        pc.close_storage(g)
        self.assertEqual(g.keys, ['b', 'a', 'b', 'b'])
        self.assertEqual(g.phase, 'field')

    def test_close_answers_native_box_prompt_before_leaving_the_terminal(self):
        for choice in (0, 1):
            with self.subTest(choice=choice):
                class Game:
                    def __init__(self):
                        self.keys = []
                        self.state = {'mode': 'pc', 'pc_page': 1, 'pc_leaving': None,
                                      'pc_storage': {'task': 'Main', 'party_steps': 20}}

                    def st(self):
                        return deepcopy(self.state)

                    def tap(self, key):
                        self.keys.append(key)
                        storage = self.state.get('pc_storage')
                        if storage and storage['task'] == 'Main' and key == 'b':
                            storage.update(task='Exit(false, 2)', choice=choice)
                        elif storage and key == 'down':
                            storage['choice'] = 1
                        elif storage and key == 'a' and storage['choice'] == 1:
                            self.state.update(pc_storage=None, pc_page=0)
                        elif key == 'b' and self.state.get('pc_select'):
                            self.state = {'mode': 'overworld'}
                        elif key == 'b' and not storage:
                            self.state['pc_select'] = True
                        else:
                            raise AssertionError(f'input went to the wrong PC owner: {key}')

                    def step(self, frames):
                        raise AssertionError('the driver waited on a suspended PC owner')

                g = Game()
                pc.close_storage(g)
                self.assertEqual(g.keys, ['b'] + (['down'] if choice == 0 else [])
                                 + ['a', 'b', 'b'])
                self.assertEqual(g.st()['mode'], 'overworld')

    def test_panel_shown_is_idle_but_entry_and_animation_are_not(self):
        for endpoint in (0, 20):
            with self.subTest(endpoint=endpoint):
                class Game:
                    frames = 0

                    def st(self):
                        return {'pc_enter': self.frames < 4, 'pc_exit': False,
                                'pc_storage': {
                                    'task': 'Main' if self.frames >= 8 else 'ShowParty(19)',
                                    'steps': 0, 'party_steps': endpoint}}

                    def step(self, frames):
                        self.frames += frames

                g = Game()
                self.assertEqual(pc.idle(g)['party_steps'], endpoint)
                self.assertEqual(g.frames, 8)

    def test_member_uses_physical_slot_map_after_withdrawal_holes(self):
        save = {'pc_boxes': [
            {'slot_positions': [], 'mons': []},
            {'slot_positions': [21, 6, 1], 'mons': [
                {'species': 'MEWTWO', 'personality': 3453379628},
                {'species': 'GLOOM', 'personality': 50},
                {'species': 'MAGNETON', 'personality': 60}]}]}
        original = deepcopy(save)
        for species, slot, identity in [('MEWTWO', 21, 3453379628), ('MAGNETON', 1, 60)]:
            with self.subTest(species=species):
                box_id, physical_slot, mon = pc.box_member(save, species)
                self.assertEqual((box_id, physical_slot, mon['personality']), (1, slot, identity))
        self.assertEqual(save, original)

    def test_ambiguous_or_missing_species_cannot_choose_an_individual(self):
        save = {'pc_boxes': [{'slot_positions': [2, 5], 'mons': [
            {'species': 'MAGNETON'}, {'species': 'MAGNETON'}]}]}
        for species in ('MAGNETON', 'MEWTWO'):
            with self.subTest(species=species):
                with self.assertRaisesRegex(AssertionError, 'expected one boxed'):
                    pc.box_member(save, species)

    def test_empty_and_legacy_dense_boxes_may_omit_the_slot_map(self):
        save = {'pc_boxes': [{'mons': []}, {'mons': [
            {'species': 'MAGNETON'}, {'species': 'MEWTWO'}]}]}
        self.assertEqual(pc.box_member(save, 'MEWTWO')[:2], (1, 1))

    def test_malformed_slot_map_fails_before_selecting_a_member(self):
        for positions in (None, [], [1], [1, 1], [-1, 2], [1, 30], [True, 2]):
            with self.subTest(positions=positions):
                save = {'pc_boxes': [{'slot_positions': positions, 'mons': [
                    {'species': 'MEWTWO'}, {'species': 'MAGNETON'}]}]}
                with self.assertRaisesRegex(AssertionError, 'slot map'):
                    pc.box_member(save, 'MEWTWO')


if __name__ == '__main__':
    unittest.main()
