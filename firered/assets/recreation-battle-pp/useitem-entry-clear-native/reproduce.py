#!/usr/bin/env python3
import argparse,hashlib,json,re,subprocess,tempfile
from pathlib import Path
HERE=Path(__file__).resolve().parent
EXPECTED='9135af94325fe32b845c988d249ce33de359f892cb87061032a6e9fd62ff1868'
def sha(b):return hashlib.sha256(b).hexdigest()
def main():
 ap=argparse.ArgumentParser();ap.add_argument('--output',type=Path,required=True);ap.add_argument('--reference',type=Path);a=ap.parse_args()
 if a.output.exists():raise SystemExit('fresh receipt path required; never overwrite prior results')
 m=json.loads((HERE/'literal-manifest.json').read_text());records=m['functions'];assert len(records)==2
 assert (HERE/'original-functions.c').read_text()=='\n\n'.join(x['text']for x in records)+'\n'
 for x in records:assert sha(x['text'].encode())==x['sha256']
 if a.reference:
  assert subprocess.check_output(['git','rev-parse','HEAD'],cwd=a.reference,text=True).strip()==m['reference_commit']
  for x in records:
   text=(a.reference/x['source']).read_text();actual='\n'.join(text.splitlines()[x['start_line']-1:x['end_line']]);assert actual==x['text']
  for name,source in [('original-battle-constants.h','include/constants/battle.h'),('original-items.h','include/constants/items.h')]:assert (HERE/name).read_bytes()==(a.reference/source).read_bytes()
 runs=[]
 with tempfile.TemporaryDirectory(prefix='native-useitem-entry-')as tmp:
  for opt in ['0','2']:
   exe=Path(tmp)/('oracle-O'+opt);p=subprocess.run(['cc','-std=gnu11','-O'+opt,str(HERE/'driver.c'),'-o',str(exe)],capture_output=True);assert p.returncode==0,p.stderr.decode();p=subprocess.run([str(exe)],capture_output=True);assert p.returncode==0,p.stderr.decode();assert sha(p.stdout)==EXPECTED;rows=[json.loads(x)for x in p.stdout.splitlines()];assert len(rows)==192
   assert sum(x['suite']=='literal-full-UseItem-ball-entry'for x in rows)==160
   assert {x['input_fury']for x in rows}=={0,1,2,3,4,5,128,255}
   assert {x['actor']for x in rows}=={0,1,2,3}
   runs.append({'optimization':'O'+opt,'compile_exit':0,'run_exit':0,'rows':len(rows),'trace_sha256':sha(p.stdout)})
 result={'status':'complete_original_useitem_entry_clear_reproduced','reference_commit':m['reference_commit'],'literal_functions':2,'source_text_checked':bool(a.reference),'runs':runs,'O0_O2_byte_identical':True,'no_cargo':True,'no_game_launch':True,'scope':'Declared original full UseItem ball-entry and direct Clear command states, not whole Bag/capacity/AI/capture battle VM.'};a.output.write_text(json.dumps(result,indent=2)+'\n');print(json.dumps(result))
if __name__=='__main__':main()
