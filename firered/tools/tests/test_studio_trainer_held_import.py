import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,importlib.util,json,tempfile,unittest
from pathlib import Path
from studio_trainer_held_import import reconcile,write_versioned
ROOT=Path(__file__).resolve().parents[2]
def module(name,path):
 spec=importlib.util.spec_from_file_location(name,path);obj=importlib.util.module_from_spec(spec);spec.loader.exec_module(obj);return obj
class ImportTests(unittest.TestCase):
 def test_four_party_structs_moves_order_and_dummy_macro_have_independent_parser_oracle(self):
  converter=module('trainer_converter_test',ROOT/'tools/firered-asset-converter/convert.py');verifier=module('trainer_verifier_test',ROOT/'scripts/verify_trainers_data.py')
  with tempfile.TemporaryDirectory()as temp:
   root=Path(temp);(root/'src/data/text').mkdir(parents=True);(root/'include/constants').mkdir(parents=True);out=root/'out';out.mkdir()
   (root/'src/data/text/trainer_class_names.h').write_text('[TRAINER_CLASS_TEST] = _("TEST"),\n');(root/'include/constants/battle_ai.h').write_text('#define AI_SCRIPT_CHECK_BAD_MOVE (1 << 0)\n');(root/'src/battle_main.c').write_text('gTrainerMoneyTable[] = { {TRAINER_CLASS_TEST, 5}, };')
   cases=[('NoItemDefaultMoves','NONE',False),('NoItemCustomMoves','NONE',True),('ItemDefaultMoves','FOCUS_BAND',False),('ItemCustomMoves','SITRUS_BERRY',True)]
   parties=[];trainers=[]
   for i,(kind,item,moves)in enumerate(cases):
    body='        .iv = 128,\n        .lvl = 20,\n        .species = SPECIES_RATTATA,\n'
    if moves:body+='        .moves = {MOVE_TACKLE, MOVE_GROWL, MOVE_NONE, MOVE_NONE},\n'
    if kind.startswith('Item'):body+=f'        .heldItem = ITEM_{item},\n'
    parties.append(f'static const struct TrainerMon{kind} sParty_{i}[] = {{\n    {{\n'+body+'    },\n};\n')
    trainers.append(f'    [TRAINER_TEST_{i}] = {{\n        .trainerName = _("TEST"),\n        .trainerClass = TRAINER_CLASS_TEST,\n        .aiFlags = AI_SCRIPT_CHECK_BAD_MOVE,\n        .party = {kind}(sParty_{i}),\n    }},\n')
   parties.append('static const struct TrainerMonNoItemDefaultMoves sParty_Dummy[] = {DUMMY_TRAINER_MON_IV};\n')
   trainers.append('    [TRAINER_DUMMY] = {\n        .trainerName = _("DUMMY"),\n        .trainerClass = TRAINER_CLASS_TEST,\n        .aiFlags = AI_SCRIPT_CHECK_BAD_MOVE,\n        .party = NoItemDefaultMoves(sParty_Dummy),\n    },\n')
   (root/'src/data/trainer_parties.h').write_text(''.join(parties));(root/'src/data/trainers.h').write_text(''.join(trainers));converter.extract_trainers(root,out);got=json.loads((out/'trainers.json').read_text());expected=verifier.expected_roster(root)
   self.assertEqual(len(got),5)
   for actual,want in zip(got,expected):
    for key,value in want.items():self.assertEqual(actual[key],value,(key,actual))
   self.assertEqual([r['party'][0]['held_item']for r in got],['NONE','NONE','FOCUS_BAND','SITRUS_BERRY','NONE']);self.assertEqual(got[3]['party'][0]['moves'],['TACKLE','GROWL'])
   # Braces in comments must not change nested initializer boundaries.
   f=root/'src/data/trainer_parties.h';f.write_text(f.read_text().replace('.iv = 128,','.iv = 128, /* } stray { .heldItem = ITEM_NUGGET */'));converter.extract_trainers(root,out);self.assertEqual(json.loads((out/'trainers.json').read_text()),got)
 def fixture(self):
  mon=dict(species='RATTATA',level=20,iv=128,moves=['TACKLE']);return [dict(id='NATIVE',party=[mon])],[dict(id='NATIVE',party=[dict(mon,held_item='BLACK_BELT')])]
 def test_absent_restored_without_mutating_input_and_custom_records_preserved(self):
  current,ref=self.fixture();current.append(dict(id='CUSTOM',party=[]));before=copy.deepcopy(current);result,changes,conflicts,overrides=reconcile(current,ref,{'BLACK_BELT'});self.assertEqual(current,before);self.assertEqual(result[0]['party'][0]['held_item'],'BLACK_BELT');self.assertEqual(result[1],current[1]);self.assertEqual((len(changes),conflicts,overrides),(1,[],[]))
 def test_explicit_clear_custom_choice_and_edited_party_never_overwritten(self):
  for choice in ['NONE','AI_CUSTOM']:
   current,ref=self.fixture();current[0]['party'][0]['held_item']=choice;result,changes,conflicts,overrides=reconcile(current,ref,{'BLACK_BELT'});self.assertEqual(result,current);self.assertFalse(changes);self.assertFalse(conflicts);self.assertEqual(len(overrides),1)
  current,ref=self.fixture();current[0]['party'][0]['level']=21;result,changes,conflicts,_=reconcile(current,ref,{'BLACK_BELT'});self.assertEqual(result,current);self.assertFalse(changes);self.assertEqual(len(conflicts),1)
 def test_duplicate_identity_and_unknown_native_item_fail(self):
  current,ref=self.fixture()
  with self.assertRaises(ValueError):reconcile(current,ref,set())
  with self.assertRaises(ValueError):reconcile(current*2,ref,{'BLACK_BELT'})
 def test_versioned_write_preserves_concurrent_edit_and_file_mode(self):
  with tempfile.TemporaryDirectory()as temp:
   p=Path(temp)/'trainers.json';p.write_bytes(b'old');p.chmod(0o640);write_versioned(p,b'old',b'new');self.assertEqual(p.read_bytes(),b'new');self.assertEqual(p.stat().st_mode&0o777,0o640)
   with self.assertRaises(FileExistsError):write_versioned(p,b'old',b'wrong')
   self.assertEqual(p.read_bytes(),b'new');self.assertEqual(list(Path(temp).glob('*.held-import-*')),[])
if __name__=='__main__':unittest.main()
