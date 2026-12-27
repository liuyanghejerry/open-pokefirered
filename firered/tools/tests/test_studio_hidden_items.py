import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import unittest
import studio_hidden_items as hidden

class HiddenItemTests(unittest.TestCase):
    def setUp(self):
        self.layout=dict(width=4,height=4,blocks=[0x3001]*16)
        self.args=dict(id='CACHE',item='POTION',x=2,y=2,quantity=2,underfoot=False)
    def create(self,**changes):return hidden.create('Test',{**self.args,**changes},self.layout,dict(bg_events=[]),['POTION'])
    def test_flags_are_stable_map_scoped_and_reserved_after_removal(self):
        event=self.create();self.assertEqual(event['flag'],self.create()['flag'])
        other=hidden.create('Other',self.args,self.layout,dict(bg_events=[]),['POTION']);self.assertNotEqual(event['flag'],other['flag'])
        for events in (dict(bg_events=[event]),dict(bg_events=[],retired_hidden_flags=[event['flag']])):
            with self.assertRaises(ValueError):hidden.create('Test',self.args,self.layout,events,['POTION'])
    def test_pickup_validation_and_blocked_underfoot(self):
        for change in (dict(quantity=0),dict(quantity=100),dict(quantity=True),dict(x=-1),dict(underfoot=1),dict(item='NONE'),dict(id='../bad')):
            with self.subTest(change=change):
                with self.assertRaises(ValueError):self.create(**change)
        self.layout['blocks'][10]=0x3c01
        self.create() # Facing a hidden spot in a blocking object is valid.
        with self.assertRaises(ValueError):self.create(underfoot=True)
    def test_retired_flags_cannot_be_rewritten_as_normal_fields(self):
        import firered_studio
        with self.assertRaises(ValueError):firered_studio.validate_shape({'retired_hidden_flags':['FLAG_OLD']},{'retired_hidden_flags':['FLAG_OTHER']})

    def test_underfoot_cannot_share_a_warp(self):
        with self.assertRaises(ValueError):hidden.create('Test',{**self.args,'underfoot':True},self.layout,dict(bg_events=[],warps=[dict(x=2,y=2)]),['POTION'])

    def test_update_cannot_change_collection_identity(self):
        event=self.create();events=dict(bg_events=[event])
        result=hidden.update(0,dict(item='ITEM_POTION',quantity=3),self.layout,events,['POTION'])
        self.assertEqual(result['flag'],event['flag']);self.assertEqual(result['id'],event['id'])
        for changes in (dict(flag='FLAG_OTHER'),dict(id='OTHER'),dict(type='sign')):
            with self.assertRaises(ValueError):hidden.update(0,changes,self.layout,events,['POTION'])

if __name__=='__main__':unittest.main()
