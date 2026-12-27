import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_authoring as a
import studio_map_callbacks as callbacks
import test_studio_authoring_transactions as transactions

class MapCallbacks(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown

    def ops(self):
        label='Studio_Callback_Test'
        return [dict(action='create',table='scripts',id=label,value=dict(runnable=True,gap=None,stmts={label:[['setvar',['VAR_STUDIO_CALLBACK','1']],['end',[]]]})),dict(action='put',table='map_settings',id='PalletTown',value=dict(callbacks={'on_transition':label,'on_load':None,'on_frame':[dict(var='VAR_STUDIO_CALLBACK',value=0,script=label)]}))]

    def test_projection_and_saved_roundtrip(self):
        ops=self.ops();before=a.read()['revision']
        preview=a.projected_maps_preview(ops,['PalletTown'])
        self.assertEqual(preview['layouts']['PalletTown']['settings']['callbacks'],ops[-1]['value']['callbacks'])
        self.assertEqual(a.projected_events_preview(ops,['PalletTown'])['script_roots'],['Studio_Callback_Test'])
        self.assertEqual(a.read()['revision'],before)
        a.save(dict(operations=ops),before)
        self.assertEqual(a.projected_record('map_settings','PalletTown')['value'],ops[-1]['value'])
        with self.assertRaises(ValueError):a.plan([dict(action='delete',table='scripts',id='Studio_Callback_Test')])

    def test_saved_callback_script_and_variable_renames(self):
        ops=self.ops()
        ops.insert(0,dict(action='create',table='states',id='VAR_STUDIO_CALLBACK',value=dict(kind='variable',label='Keep VAR_STUDIO_CALLBACK prose',description='VAR_STUDIO_CALLBACK')))
        ops[-1]['value']['callbacks']['on_frame'][0]['value']='VAR_STUDIO_CALLBACK'
        a.save(dict(operations=ops),a.read()['revision'])
        renames=[dict(action='rename',table='scripts',id='Studio_Callback_Test',new_id='Studio_Callback_Renamed'),dict(action='rename',table='states',id='VAR_STUDIO_CALLBACK',new_id='VAR_STUDIO_CALLBACK_NEW')]
        a.save(dict(operations=renames),a.read()['revision'])
        saved=a.projected_record('map_settings','PalletTown')['value']['callbacks']
        self.assertEqual(saved['on_transition'],'Studio_Callback_Renamed')
        self.assertEqual(saved['on_frame'],[dict(var='VAR_STUDIO_CALLBACK_NEW',value='VAR_STUDIO_CALLBACK_NEW',script='Studio_Callback_Renamed')])
        self.assertIsNone(saved['on_load'])
        state=a.projected_record('states','VAR_STUDIO_CALLBACK_NEW')['value']
        self.assertEqual(state['description'],'VAR_STUDIO_CALLBACK')
        self.assertEqual(a.projected_events_preview([],['PalletTown'])['script_roots'],['Studio_Callback_Renamed'])
        with self.assertRaises(ValueError):a.plan([dict(action='delete',table='scripts',id='Studio_Callback_Renamed')])

    def test_shape_and_reference_errors(self):
        ops=self.ops()
        for binding in [None,[],{'on_dive_warp':None},{'on_load':[]},{'on_frame':'Studio_Callback_Test'}, {'on_load':'Missing'}, {'on_frame':[dict(var='FLAG_BAD',value=0,script='Studio_Callback_Test')]}, {'on_frame':[dict(var='VAR_OK',value=True,script='Studio_Callback_Test')]}, {'on_frame':[dict(var='VAR_OK',value=65536,script='Studio_Callback_Test')]}]:
            bad=copy.deepcopy(ops);bad[-1]['value']['callbacks']=binding
            with self.subTest(binding=binding),self.assertRaises(ValueError):a.plan(bad)

    def test_inherit_disable_and_ordered_conditions(self):
        scripts={'Studio_Test':dict(runnable=True)}
        for value in [{},{phase:None for phase in callbacks.IMMEDIATE+callbacks.CONDITIONAL},{'on_frame':[]},{'on_frame':[dict(var='VAR_A',value='VAR_B',script='Studio_Test'),dict(var='VAR_A',value=65535,script='Studio_Test')]}]:callbacks.validate(value,scripts)
        with self.assertRaises(ValueError):callbacks.validate({'on_load':'Studio_Test'},{'Studio_Test':dict(runnable=False)})
        with self.assertRaises(ValueError):callbacks.validate({'on_frame':[dict(var='VAR_A',value=0,script='Studio_Test')]*65},scripts)

if __name__=='__main__':unittest.main()
