import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest
from pathlib import Path
import studio_card_layout as card
import studio_authoring as authoring
import test_studio_npc_preview as fixtures

class CardLayout(unittest.TestCase):
    setUp=fixtures.NpcPreview.setUp
    tearDown=fixtures.NpcPreview.tearDown
    def test_native_round_trip_and_strict_entries(self):
        v=card.default(self.root);card.validate(v)
        self.assertEqual(set(v['card_maps']),{'background','front','back'})
        for key,file in card.MAPS.items():
            self.assertEqual(b''.join(e.to_bytes(2,'little') for e in v['card_maps'][key]),(self.root/'assets/trainer_card'/file).read_bytes())
        for entry in (True,-1,192,5<<12,65536):
            bad=copy.deepcopy(v);bad['card_maps']['front'][0]=entry
            with self.assertRaises(ValueError):card.validate(bad)
        v['card_maps']['front'][0]=191|(4<<12)|1024|2048;card.validate(v)
        v['card_maps']['back'].pop()
        with self.assertRaises(ValueError):card.validate(v)
    def test_control_positions_bounds_and_legacy_layout(self):
        v=card.default(self.root);card.validate(v)
        legacy=copy.deepcopy(v);legacy.pop('card_positions');card.validate(legacy)
        for key,point in [('unknown',{'x':0,'y':0}),('front_portrait',{'x':177,'y':44}),('front_name',{'x':True,'y':0}),('back_name',{'x':0,'y':145}),('front_time',{'x':-1,'y':0})]:
            bad=copy.deepcopy(v);bad['card_positions']={key:point}
            with self.assertRaises(ValueError):card.validate(bad)
        v['card_positions']={'front_portrait':{'x':0,'y':96}};card.validate(v)

    def test_sparse_ai_positions_preserve_draft_and_reject_invalid(self):
        import json
        import studio_content_tools as tools
        context=authoring.read();v=card.default(self.root);v['enabled']=True
        v['card_positions']['front_id']['x']=148;v['card_maps']['front'][0]=191
        context['value']['operations']=[dict(action='put',table='ui_scenes',id='trainer_card',value=v)]
        original=copy.deepcopy(context)
        def op(points):return dict(tool='ui.card.positions',target='trainer_card',args_json=json.dumps(dict(positions=points)))
        plan={'operations':[op({'front_name':{'x':24,'y':37}}),op({'front_portrait':{'x':157,'y':48}})]}
        result=tools.preview(plan,context)['drafts'][0]['value']['operations']
        expected=copy.deepcopy(v);expected['card_positions']['front_name']={'x':24,'y':37};expected['card_positions']['front_portrait']={'x':157,'y':48}
        self.assertEqual(result[-1]['value'],expected);self.assertEqual(result[0],original['value']['operations'][0]);self.assertEqual(context,original)
        for points in ({},{'invalid':{'x':0,'y':0}},{'front_name':{'x':True,'y':0}},{'front_portrait':{'x':200,'y':44}}):
            with self.assertRaises(ValueError):tools.preview({'operations':[plan['operations'][0],op(points)]},context)
            self.assertEqual(context,original)

    def test_shared_project_save_and_invalid_transaction_no_write(self):
        before=authoring.read();v=card.default(self.root);v['enabled']=True;v['card_maps']['front'][0]=0
        ops=[dict(action='put',table='ui_scenes',id='trainer_card',value=v)]
        plan=authoring.plan(ops,with_state=True)
        self.assertEqual(plan['state']['tables']['ui_scenes']['trainer_card'],v)
        projected=authoring.projected_npc_preview(ops)
        self.assertEqual(projected['card_layout'],v)
        projected['card_layout']['card_maps']['front'][0]=191
        self.assertEqual(v['card_maps']['front'][0],0)
        self.assertEqual(authoring.read()['revision'],before['revision'])
        authoring.save(dict(operations=ops),before['revision'])
        self.assertEqual(authoring.snapshot()['tables']['ui_scenes']['trainer_card'],v)
        current=authoring.read();ops[0]['value']['card_maps']['front'][0]=192
        with self.assertRaises(ValueError):authoring.save(dict(operations=ops),current['revision'])
        self.assertEqual(authoring.read()['revision'],current['revision'])

if __name__=='__main__':unittest.main()
