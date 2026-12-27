import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import unittest
import studio_authoring as authoring
import studio_content_tools as content

class AssistantDeltaTests(unittest.TestCase):
    def test_delta_preserves_existing_creations_and_edits_staged_value(self):
        context=content.read_target('project','content')
        context['value']={'operations':[
            dict(action='create',table='texts',id='Studio_Delta_Keep',value='KEEP$'),
            dict(action='put',table='texts',id='Route3_Text_BenIntro',value='OLD$')]}
        before=copy.deepcopy(context)
        plan=dict(summary='Delta',operations=[dict(tool='content.batch',target='project',args_json=json.dumps(dict(operations=[dict(action='put',table='texts',id='Route3_Text_BenIntro',value='NEW$')])))] ,notes=[])
        result=content.preview(plan,context)
        draft=result['drafts'][0]
        self.assertEqual(draft['before'],before['value'])
        self.assertEqual(draft['value']['operations'][:2],before['value']['operations'])
        self.assertEqual(len(draft['value']['operations']),3)
        self.assertEqual(authoring.projected_record('texts','Route3_Text_BenIntro',draft['value']['operations'])['value'],'NEW$')
        self.assertEqual(context,before)
        duplicate=copy.deepcopy(plan)
        duplicate['operations'][0]['args_json']=json.dumps(before['value'])
        with self.assertRaisesRegex(ValueError,'已存在'):
            content.preview(duplicate,context)

if __name__=='__main__':unittest.main()
