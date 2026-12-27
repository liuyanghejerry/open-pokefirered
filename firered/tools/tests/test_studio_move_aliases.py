import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
from pathlib import Path
import unittest
import studio_moves as moves

class MoveAliases(unittest.TestCase):
    root=Path('/isolated-move-project')
    def state(self,**meta):return {'tables':{'moves':[{'name':'TACKLE'},{'name':'STUDIO_NEW'}]},'docs':{self.root/'assets/move_anims.json':meta}}
    def test_legacy_and_flattened_aliases(self):
        for state in (self.state(),self.state(custom_moves=['STUDIO_NEW'],aliases={'STUDIO_OLD':'STUDIO_NEW','STUDIO_MIDDLE':'STUDIO_NEW'})):
            before=copy.deepcopy(state);moves.validate_identities(self.root,state);self.assertEqual(before,state)
    def test_invalid_registry_or_aliases_rejected(self):
        for meta in ({'custom_moves':['UNKNOWN']},{'custom_moves':['STUDIO_NEW','STUDIO_NEW']},{'custom_moves':[{}]},
                     {'aliases':[]},{'aliases':{'STUDIO_OLD':'TACKLE'}},
                     {'custom_moves':['STUDIO_NEW'],'aliases':{'STUDIO_NEW':'STUDIO_NEW'}},
                     {'custom_moves':['STUDIO_NEW'],'aliases':{'STUDIO_OLD':'STUDIO_MIDDLE','STUDIO_MIDDLE':'STUDIO_NEW'}}):
            with self.subTest(meta=meta),self.assertRaises(ValueError):moves.validate_identities(self.root,self.state(**meta))
    def test_native_edit_does_not_register_custom_and_old_id_is_reserved(self):
        state=self.state(custom_moves=['STUDIO_NEW'],aliases={'STUDIO_OLD':'STUDIO_NEW'});before=copy.deepcopy(state)
        moves.register_identity(self.root,state,'TACKLE',False);self.assertEqual(state,before)
        for create in (True,False):
            with self.assertRaisesRegex(ValueError,'旧存档别名'):moves.register_identity(self.root,state,'STUDIO_OLD',create)
        self.assertEqual(state,before)
        moves.register_identity(self.root,state,'STUDIO_NEW',True)
        self.assertEqual(state['docs'][self.root/'assets/move_anims.json']['custom_moves'],['STUDIO_NEW'])

    def test_retirement_requires_stable_slot_and_forget_policy(self):
        state=self.state(aliases={'STUDIO_PREVIOUS':'STUDIO_NEW'},retired={'STUDIO_NEW':dict(index=1,save_policy='forget')})
        state['tables']['moves'][1]=moves.tombstone('STUDIO_NEW')
        moves.validate_identities(self.root,state)
        for field,value in [('index',0),('index',True),('save_policy','')]:
            broken=copy.deepcopy(state);broken['docs'][self.root/'assets/move_anims.json']['retired']['STUDIO_NEW'][field]=value
            with self.subTest(field=field,value=value),self.assertRaises(ValueError):moves.validate_identities(self.root,broken)
        for create in (False,True):
            with self.assertRaises(ValueError):moves.register_identity(self.root,state,'STUDIO_NEW',create)
        broken=copy.deepcopy(state);broken['docs'][self.root/'assets/move_anims.json']['moves']={'STUDIO_NEW':{}}
        with self.assertRaisesRegex(ValueError,'动画绑定'):moves.validate_identities(self.root,broken)

if __name__=='__main__':unittest.main()
