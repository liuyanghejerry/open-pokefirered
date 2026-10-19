#!/usr/bin/env python3
"""Normal local literal C reproduction; no Cargo, game, browser or network."""
import argparse,hashlib,json,subprocess,tempfile
from pathlib import Path
HERE=Path(__file__).resolve().parent
EXPECTED='987b04db7f90ac8d13e9c41e1669b5b80d85a3524680a58e6e3447709f620571'
def sha(x):return hashlib.sha256(x).hexdigest()
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--output',type=Path,required=True);ap.add_argument('--reference',type=Path);a=ap.parse_args()
 if a.output.exists():raise SystemExit('fresh receipt required; preserve prior executions')
 manifest=json.loads((HERE/'literal-manifest.json').read_text());records=manifest['records'];assert len(records)==18
 assert (HERE/'original-functions.c').read_text()=='\n\n'.join(x['text']for x in records[:14])+'\n'
 assert (HERE/'original-sine-table.h').read_text()==records[14]['text']+'\n'
 for record in records:assert sha(record['text'].encode())==record['sha256']
 if a.reference:
  assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=a.reference,text=True).strip()==manifest['reference_commit']
  for record in records:
   text=(a.reference/record['source']).read_text();actual='\n'.join(text.splitlines()[record['start_line']-1:record['end_line']]);assert actual==record['text'],record['name']
  assert (HERE/'original-items.h').read_bytes()==(a.reference/'include/constants/items.h').read_bytes()
 rows=[];runs=[]
 with tempfile.TemporaryDirectory(prefix='trainer-ball-native-')as tmp:
  for opt in ['0','2']:
   exe=Path(tmp)/('oracle-O'+opt);command=['cc','-std=gnu11','-O'+opt,str(HERE/'driver.c'),'-o',str(exe)]
   compiled=subprocess.run(command,capture_output=True,text=True);assert compiled.returncode==0,compiled.stderr
   result=subprocess.run([str(exe)],capture_output=True);assert result.returncode==0,result.stderr.decode()
   assert sha(result.stdout)==EXPECTED
   data=[json.loads(x)for x in result.stdout.splitlines()];assert len(data)==1483
   if rows:assert rows==data
   rows=data;runs.append({'compile_command':command,'compile_exit':0,'run_exit':0,'rows':len(data),'sha256':sha(result.stdout),'stderr':result.stderr.decode()})
 cases=json.loads((HERE/'cases.json').read_text());assert len(cases['full_native_u8_coordinate'])==12 and len(cases['declared_linear_boundary'])==7
 for c in cases['declared_linear_boundary']:
  row=next(x for x in rows if x['suite']=='declared-linear-boundary'and x['case']==c['case']and x['phase']=='before-original-init')
  assert row['data']==c['data_before_original_init']and row['xy']==c['initial_xy']
 result={'status':'literal_native_C_motion_reproduced','reference_commit':manifest['reference_commit'],'literal_records_verified':len(records),'complete_functions':14,'whole_sine_table_entries':320,'reference_text_checked':bool(a.reference),'cases':19,'rows':1483,'runs':runs,'O0_O2_identical':True,'no_cargo':True,'no_game_launch':True,'scope':'Ball motion callback/task subset plus separately declared linear command-boundary vectors; not whole VM, image/OAM/ABI or actual game QA.'}
 a.output.write_text(json.dumps(result,indent=2)+'\n');print(json.dumps({'status':result['status'],'cases':19,'rows':1483,'reference_text_checked':bool(a.reference),'sha256':EXPECTED}))
if __name__=='__main__':main()
