import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import unittest
import studio_npcs

class NpcIdentityTests(unittest.TestCase):
    def test_allocate_after_native_and_explicit_ids(self):
        self.assertEqual(studio_npcs.next_object_id([]),1)
        self.assertEqual(studio_npcs.next_object_id([{}, {}, {'object_id':11}]),12)
        self.assertEqual(studio_npcs.next_object_id([{'object_id':42}, {'object_id':27}]),43)

    def test_player_and_none_names_are_reserved(self):
        for local in ('LOCALID_PLAYER','LOCALID_NONE'):
            with self.assertRaises(ValueError):studio_npcs.create(None,dict(local_id=local),{},dict(objects=[]),{})

    def test_reject_colliding_invalid_and_exhausted_ids(self):
        for objects in ([{}, {'object_id':1}], [{'object_id':True}], [{'object_id':0}], [{'object_id':255}], [{'object_id':254}]):
            with self.subTest(objects=objects):
                with self.assertRaises(ValueError):studio_npcs.next_object_id(objects)

if __name__=='__main__':unittest.main()
