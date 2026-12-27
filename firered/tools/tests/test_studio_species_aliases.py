import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
from pathlib import Path
import unittest
import studio_species as species

class SpeciesAliases(unittest.TestCase):
    root=Path('/isolated-species-project')
    def state(self,aliases=None):
        doc={'species':{'STUDIO_NEW':{'custom':True}}}
        if aliases is not None:doc['aliases']=aliases
        return {'docs':{self.root/'assets/editor/species.json':doc},
                'tables':{'species':[{'name':'BULBASAUR'},{'name':'STUDIO_NEW'}]}}
    def test_flattened_aliases_and_legacy_projects(self):
        for aliases in (None,{}, {'STUDIO_OLD':'STUDIO_NEW','STUDIO_MIDDLE':'STUDIO_NEW'}):
            state=self.state(aliases);before=copy.deepcopy(state)
            species.validate_aliases(self.root,state)
            self.assertEqual(state,before)
    def test_invalid_aliases_are_rejected(self):
        for aliases in ([], {'bad name':'STUDIO_NEW'}, {'STUDIO_NEW':'STUDIO_NEW'},
                        {'STUDIO_OLD':'UNKNOWN'}, {'STUDIO_OLD':'BULBASAUR'},
                        {'STUDIO_OLD':'STUDIO_MIDDLE','STUDIO_MIDDLE':'STUDIO_NEW'},
                        {'STUDIO_OLD':None}):
            with self.subTest(aliases=aliases), self.assertRaises(ValueError):
                species.validate_aliases(self.root,self.state(aliases))
    def retired_state(self):
        state=self.state({'STUDIO_OLD':'STUDIO_NEW'})
        state['tables']['species'][1]['studio_retired']=True
        state['docs'][self.root/'assets/editor/species.json']['retired']={
            'STUDIO_NEW':{'index':1,'replacement':'BULBASAUR','growth_rate':'GROWTH_FAST'}}
        return state
    def test_retirement_preserves_identity_and_reserves_name(self):
        state=self.retired_state();before=copy.deepcopy(state)
        species.validate_aliases(self.root,state)
        for create in (True,False):
            with self.assertRaises(ValueError):species.apply(self.root,state,'STUDIO_NEW',{},create)
        self.assertEqual(state,before)
    def test_invalid_retirement_metadata_is_rejected(self):
        for key,value in [('index',True),('index',0),('index',99),
                          ('replacement','NONE'),('replacement','STUDIO_NEW'),
                          ('replacement','STUDIO_OLD'),('replacement','UNKNOWN'),
                          ('replacement',[]),('growth_rate',[]),('growth_rate','bad')]:
            state=self.retired_state()
            state['docs'][self.root/'assets/editor/species.json']['retired']['STUDIO_NEW'][key]=value
            with self.subTest(key=key,value=value),self.assertRaises(ValueError):
                species.validate_aliases(self.root,state)
        for missing in ('policy','tombstone','custom'):
            state=self.retired_state();doc=state['docs'][self.root/'assets/editor/species.json']
            if missing=='policy':doc.pop('retired')
            elif missing=='tombstone':state['tables']['species'][1].pop('studio_retired')
            else:doc['species']['STUDIO_NEW']['custom']=False
            with self.subTest(missing=missing),self.assertRaises(ValueError):species.validate_aliases(self.root,state)

    def test_reserved_old_id_cannot_be_reused(self):
        state=self.state({'STUDIO_OLD':'STUDIO_NEW'});before=copy.deepcopy(state)
        for create in (True,False):
            with self.assertRaisesRegex(ValueError,'旧存档别名'):
                species.apply(self.root,state,'STUDIO_OLD',{},create)
        self.assertEqual(state,before)

if __name__=='__main__':unittest.main()
