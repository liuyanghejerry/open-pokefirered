import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import shutil
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

class TrainerPartyTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name)
        (self.root/'assets').mkdir();(self.root/'crates').symlink_to(studio.ROOT/'crates')
        for source in (studio.ROOT/'assets').iterdir():
            target=self.root/'assets'/source.name
            if source.name=='trainers.json':shutil.copy2(source,target)
            else:target.symlink_to(source)
        self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
        self.before=(self.root/'assets/trainers.json').read_bytes()
    def tearDown(self):self.patch.stop();self.temp.cleanup()
    def member(self):return dict(species='PIKACHU',level=20,iv=128,moves=['THUNDER_SHOCK','QUICK_ATTACK'],held_item='NONE')
    def test_ai_preview_save_expand_and_shrink(self):
        party=[self.member() for _ in range(6)]
        proposal=content.preview(dict(operations=[dict(tool='trainer.party',target='0',args_json=json.dumps(dict(party=party)))]))
        self.assertEqual((self.root/'assets/trainers.json').read_bytes(),self.before)
        content.save_batch(proposal['drafts'])
        records=json.loads((self.root/'assets/trainers.json').read_text());old=json.loads(self.before)
        self.assertEqual(records[0],dict(old[0],party=party));self.assertEqual(records[1:],old[1:])
        data=studio.read_record('trainers','0');data['value']['party']=party[:1];data['value']['party'][0]['moves']=[]
        studio.save_record('trainers','0',data['value'],data['revision'])
        self.assertEqual(studio.read_record('trainers','0')['value']['party'],party[:1])
    def test_new_trainer_clone_preview_save_and_duplicate(self):
        key='Custom_Trainer_Test'
        ops=[dict(tool='trainer.create',target=key,args_json=json.dumps(dict(template='0'))),dict(tool='trainer.party',target=key,args_json=json.dumps(dict(party=[self.member()])))]
        proposal=content.preview(dict(operations=ops))
        self.assertEqual(studio.read_record('trainers',key)['revision'],'new')
        self.assertEqual((self.root/'assets/trainers.json').read_bytes(),self.before)
        content.save_batch(proposal['drafts'])
        rows=json.loads((self.root/'assets/trainers.json').read_text())
        self.assertEqual(rows[:-1],json.loads(self.before))
        self.assertEqual(rows[-1]['id'],key);self.assertEqual(rows[-1]['party'],[self.member()])
        saved=studio.read_record('trainers',key)
        self.assertEqual(saved['value'],rows[-1])
        saved['value']['party'][0]['level']=40
        studio.save_record('trainers',key,saved['value'],saved['revision'])
        self.assertEqual(studio.read_record('trainers',key)['value']['party'][0]['level'],40)
        with self.assertRaises(FileExistsError):content.preview(dict(operations=ops))
        with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])
    def test_new_trainer_rejects_missing_template_and_bad_resource(self):
        with self.assertRaises(ValueError):studio.create_trainer('Custom_Test','NoSuchTrainer')
        value=studio.create_trainer('Custom_Test','0');value['pic']='TRAINER_PIC_MISSING'
        with self.assertRaises(ValueError):studio.save_record('trainers','Custom_Test',value,'new')
        self.assertEqual((self.root/'assets/trainers.json').read_bytes(),self.before)

    def test_invalid_party_never_writes(self):
        bad=[[],[self.member()]*7]
        for field,value in [('level',0),('level',101),('iv',256),('iv',True),('species','UNKNOWN'),('moves',['UNKNOWN']),('moves',['TACKLE']*2),('moves',['TACKLE','GROWL','TAIL_WHIP','QUICK_ATTACK','THUNDER_SHOCK'])]:
            member=self.member();member[field]=value;bad.append([member])
        for party in bad:
            with self.subTest(party=party):
                data=studio.read_record('trainers','0');data['value']['party']=party
                with self.assertRaises(ValueError):studio.save_record('trainers','0',data['value'],data['revision'])
                self.assertEqual((self.root/'assets/trainers.json').read_bytes(),self.before)
    def test_trainer_identity_remains_stable(self):
        data=studio.read_record('trainers','0');data['value']['id']='NEW_ID';data['value']['party'].append(self.member())
        with self.assertRaises(ValueError):studio.save_record('trainers','0',data['value'],data['revision'])
        self.assertEqual((self.root/'assets/trainers.json').read_bytes(),self.before)

if __name__=='__main__':unittest.main()
