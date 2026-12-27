import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_events as events

class EventUpdateTests(unittest.TestCase):
    def setUp(self):
        self.layout=dict(width=4,height=4,blocks=[0x3001]*16)
        self.scripts={'New':dict(runnable=True),'Disabled':dict(runnable=False)}
        self.source=dict(bg_events=[dict(type='sign',x=1,y=1,elevation=0,script='Original',text='Fallback',player_facing_dir='BG_EVENT_PLAYER_FACING_ANY')],coord_events=[])

    def test_native_binding_preserves_metadata_without_mutating_source(self):
        before=copy.deepcopy(self.source)
        changed=events.update('bg_events',0,dict(script='New'),self.layout,self.source,self.scripts)
        self.assertEqual(changed,{**before['bg_events'][0],'type':'studio_sign','script':'New'})
        self.assertEqual(self.source,before)
        value={**self.source,'bg_events':[changed]}
        shape=events.validate_updated(copy.deepcopy(self.source),value,self.layout,self.scripts)
        self.assertEqual(shape,value)

    def test_explicit_same_script_binding_can_convert_native_event(self):
        self.source['bg_events'][0]['script']='New'
        value=copy.deepcopy(self.source);value['bg_events'][0]['type']='studio_sign'
        shape=events.validate_updated(copy.deepcopy(self.source),value,self.layout,self.scripts)
        self.assertEqual(shape,value)

    def test_missing_or_nonrunnable_bindings_are_rejected(self):
        for script in ('Missing','Disabled'):
            with self.assertRaises(ValueError):events.update('bg_events',0,dict(script=script),self.layout,self.source,self.scripts)

    def test_special_events_cannot_be_converted(self):
        self.source['bg_events'][0]['type']='hidden_item'
        value=copy.deepcopy(self.source);value['bg_events'][0]['type']='studio_sign'
        with self.assertRaises(ValueError):events.validate_updated(copy.deepcopy(self.source),value,self.layout,self.scripts)

    def test_trigger_conditions_and_position_are_validated(self):
        source=dict(coord_events=[dict(type='studio_trigger',x=1,y=1,elevation=3,script='New',var='VAR_TEST',var_value='1')])
        result=events.update('coord_events',0,dict(var_value='2'),self.layout,source,self.scripts)
        self.assertEqual(result['var_value'],'2')
        for change in (dict(var_value='-1'),dict(var='invalid'),dict(x=99),dict(elevation=True)):
            with self.assertRaises(ValueError):events.update('coord_events',0,change,self.layout,source,self.scripts)
        self.layout['blocks'][6]=0x3c01
        with self.assertRaises(ValueError):events.update('coord_events',0,dict(x=2),self.layout,source,self.scripts)

    def test_existing_event_positions_cannot_overlap(self):
        self.source['bg_events'].append({**self.source['bg_events'][0],'x':2})
        with self.assertRaises(ValueError):events.update('bg_events',0,dict(x=2),self.layout,self.source,self.scripts)

class EventRemovalTests(unittest.TestCase):
    def setUp(self):
        self.first=dict(type='sign',x=1,y=1,script='Shared',text='First')
        self.second=dict(type='sign',x=2,y=1,script='Shared',text='Second')
        self.source=dict(bg_events=[self.first,self.second],coord_events=[])

    def test_remove_first_preserves_survivor_and_source(self):
        value=events.remove('bg_events',0,self.source,self.source)
        self.assertEqual(value['bg_events'],[self.second])
        self.assertEqual(self.source['bg_events'],[self.first,self.second])
        self.assertEqual(events.validate_deletions(self.source,value),value)

    def test_refuse_special_events_and_ambiguous_edits(self):
        for group,kind in [('bg_events','secret_base'),('objects','object'),('warps','warp')]:
            source={group:[dict(type=kind)]}
            with self.assertRaises(ValueError):events.remove(group,0,source,source)
        changed=copy.deepcopy(self.source);changed['bg_events'][1]['x']=3
        with self.assertRaises(ValueError):events.remove('bg_events',0,changed,self.source)
        for index in (-1,2,True):
            with self.assertRaises(ValueError):events.remove('bg_events',index,self.source,self.source)

    def test_sequential_deletions_and_trigger(self):
        value=events.remove('bg_events',0,self.source,self.source)
        value=events.remove('bg_events',0,value,self.source)
        self.assertEqual(value['bg_events'],[])
        source=dict(coord_events=[dict(type='studio_trigger',x=1,y=2)])
        self.assertEqual(events.remove('coord_events',0,source,source)['coord_events'],[])

if __name__=='__main__':unittest.main()
