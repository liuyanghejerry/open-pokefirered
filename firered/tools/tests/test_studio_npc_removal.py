import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace
import studio_npc_removal as removal
import studio_npcs

class NpcReferenceTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory();self.root=Path(self.tmp.name)
        (self.root/'assets/scripts').mkdir(parents=True)
        self.studio=SimpleNamespace(ROOT=self.root)
        self.event=dict(local_id='LOCALID_TEST',object_id=7,script='Talk')
        self.events=dict(objects=[self.event])
    def tearDown(self):self.tmp.cleanup()
    def scripts(self,commands,bind=True):
        doc=dict(maps={'Test':{'on_load':'Entry'}} if bind else {},scripts={'Entry':dict(stmts={'Entry':commands})})
        (self.root/'assets/scripts/map_scripts.json').write_text(json.dumps(doc))
    def test_named_and_indirect_references(self):
        for command in (['removeobject',['7']],['applymovement',['VAR_TEMP_4','Walk']],['setvar',['VAR_TEMP_4','LOCALID_TEST']]):
            with self.subTest(command=command):
                self.scripts([command]);self.assertTrue(removal.references(self.studio,'Test',self.events,self.event,7))
    def test_unrelated_map_numbers_and_owner_handle_are_not_references(self):
        self.scripts([['removeobject',['7']]],bind=False)
        self.assertFalse(removal.references(self.studio,'Test',self.events,self.event,7))
        self.scripts([['applymovement',['VAR_LAST_TALKED','Walk']]])
        self.assertFalse(removal.references(self.studio,'Test',self.events,self.event,7))
    def test_native_opaque_special_requires_review(self):
        (self.root/'assets/local_ids.json').write_text(json.dumps(dict(local_ids={'LOCALID_TEST':7})))
        self.scripts([['special',['EngineScene']]])
        self.assertTrue(removal.references(self.studio,'Test',self.events,self.event,7))
    def test_retired_number_is_not_reallocated(self):
        self.assertEqual(studio_npcs.next_object_id([{'object_id':2}],[{'object_id':1},{'object_id':3}]),4)
        with self.assertRaises(ValueError):studio_npcs.next_object_id([{'object_id':2}],[{'object_id':2}])

if __name__=='__main__':unittest.main()
