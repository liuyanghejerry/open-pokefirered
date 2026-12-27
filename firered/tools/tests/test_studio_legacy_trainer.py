import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,unittest
import firered_studio as studio

class LegacyTrainerTests(unittest.TestCase):
    def test_existing_placeholder_metadata_can_change(self):
        record=studio.read_record('trainers','INTERVIEWER');self.assertIn('队伍不足两只',record['resources']['note']);row=record['value'];value=copy.deepcopy(row);value['money_mult']+=1
        studio.validate_record_value('trainers',row,value)
        value['party'][0]['level']+=1
        with self.assertRaisesRegex(ValueError,'至少需要两只'):studio.validate_record_value('trainers',row,value)
    def test_cannot_turn_single_into_invalid_double(self):
        row=studio.read_record('trainers','YOUNGSTER_BEN')['value'];value=copy.deepcopy(row);value['double_battle']=True;value['party']=value['party'][:1]
        with self.assertRaisesRegex(ValueError,'至少需要两只'):studio.validate_record_value('trainers',row,value)
    def test_creation_still_requires_valid_party(self):
        with self.assertRaisesRegex(ValueError,'至少需要两只'):studio.create_trainer('NEW_INVALID_DOUBLE','INTERVIEWER')

if __name__=='__main__':unittest.main()
