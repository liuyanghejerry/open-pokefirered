#!/usr/bin/env python3
"""Rebuild frozen normal C fixtures; no ROM, checkout, Rust, or external Python packages."""
from pathlib import Path
from collections import Counter
import hashlib,json,os,re,subprocess,tempfile
P=Path(__file__).resolve().parent
H=lambda b:hashlib.sha256(b).hexdigest()
FLAGS=['-std=c11','-O0','-Wall','-Wextra','-Werror','-Wno-sign-compare','-Wno-unused-parameter','-Wno-unused-function','-Wno-unused-variable']
def run(cmd):
 r=subprocess.run(cmd,cwd=P,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
 if r.returncode: raise RuntimeError(json.dumps({'cmd':list(map(str,cmd)),'exit':r.returncode,'stderr':r.stderr.decode(errors='replace')}))
 return r

def check_literal(source,item):
 name=re.escape(item['symbol']);kind=item['kind']
 if kind=='function':pat=r'^(?:static )?(?:void|u8|u16|bool8) '+name+r'\([^;\n]*\)[^\n]*\n\{'
 elif kind=='struct':pat=r'^struct '+name+r'\n\{'
 elif kind=='callbacktable':pat=r'^static void \(\*const '+name+r'\[\]\)\(void\) =\n\{'
 else:pat=r'^const (?:u8|struct BattleMove) '+name+r'\[[^\n]*\] =\n\{'
 m=re.search(pat,source,re.M);assert m,item['symbol'];depth=0
 for e in range(source.index('{',m.start()),len(source)):
  if source[e]=='{':depth+=1
  elif source[e]=='}':
   depth-=1
   if not depth:break
 if kind!='function':e+=1;assert source[e]==';'
 text=source[m.start():e+1].encode();assert len(text)==item['bytes'] and H(text)==item['sha256'],item['symbol']

def validate(strict,address):
 counts={}
 for label,rows in [('strict',strict),('address',address)]:
  conv=[x for x in rows if 'last_move'in x]
  for r in conv:
   assert type(r['source_is_two_turns'])is bool
   assert r['rng_calls']==len(r['random16'])
   state=r['seed']
   for value in r['random16']:
    state=(state*1103515245+24691)&0xffffffff
    assert value==state>>16
   assert state==r['rng_state']
   assert len(r['types_after'])==2 and len(r['text_buffer'])==16
   assert len(r['last_type_after'])==4 and all(0<=x<=65535 for x in r['last_type_after'])
   if r['qualification_gate']!='random-resistance':
    assert not r['domain_gap'] and r['rng_calls']==0 and r['pc']=='failure'
   if r['domain_gap']:
    assert label=='strict' and r['pc']=='entry' and r['random16'][-1]%128==112
   else:
    assert r['pc']in ('entry+5','failure')
   if label=='address':
    assert not r['domain_gap'] and r['table_reads']==len(r['read_offsets'])==len(r['read_values'])
    assert r['one_past_reads']==sum(x>=336 for x in r['read_offsets'])
  counts[label]={'rows':len(rows),'suites':dict(Counter(x['suite']for x in rows)),'conversion_rows':len(conv),'domain_gap_rows':sum(x['domain_gap']for x in conv),'zero_draw_rows':sum(x['rng_calls']==0 for x in conv),'pc':dict(Counter(x['pc']for x in conv))}
 # Rows not requiring the explicit address adapter must agree semantically.
 common=[r for r in address if r['suite']not in ('last-action-real-RAM','last-action-outer-dispatch')]
 assert len(strict)==len(common)
 ignored={'domain','table_reads','one_past_reads','read_offsets','read_values'}
 compared=0
 for a,b in zip(strict,common):
  if a.get('domain_gap'):continue
  assert {k:v for k,v in a.items()if k not in ignored}=={k:v for k,v in b.items()if k not in ignored},a['suite']
  compared+=1
 counts['strict_address_defined_rows_equal']=compared
 return counts

def main():
 provenance=json.loads((P/'provenance.json').read_text())
 for name,meta in provenance['files'].items():
  data=(P/name).read_bytes();assert len(data)==meta['bytes'] and H(data)==meta['sha256'],name
 source=(P/'oracle.c').read_text();fm=json.loads((P/'functions.json').read_text())
 for item in fm['literal_sources']:check_literal(source,item)
 cc=os.environ.get('CC','cc');builds=[];runs=[]
 with tempfile.TemporaryDirectory(prefix='firered-original-c-')as tmp:
  for domain in ('strict','address'):
   binary=Path(tmp)/('oracle-'+domain)
   cmd=[cc,*FLAGS,*(['-DADDRESS_DOMAIN']if domain=='address'else[]),str(P/'oracle.c'),'-o',str(binary)]
   c=run(cmd);builds.append({'domain':domain,'exit':c.returncode,'flags':FLAGS+(['-DADDRESS_DOMAIN']if domain=='address'else[])})
   result=run([str(binary)]);expected=(P/('trace-'+domain+'.jsonl')).read_bytes();assert result.stdout==expected,domain+' trace differs'
   runs.append({'domain':domain,'exit':result.returncode,'bytes':len(result.stdout),'sha256':H(result.stdout)})
   if domain=='strict':
    prefix=run([str(binary),'prefix']);assert prefix.stdout==(P/'caller-lcg-prefix.jsonl').read_bytes()
    runs.append({'domain':'literal-LCG-prefix-only','exit':prefix.returncode,'sha256':H(prefix.stdout)})
  binary=Path(tmp)/'dump-table';c=run([cc,*FLAGS,str(P/'dump-original-type-table.c'),'-o',str(binary)]);result=run([str(binary)])
  assert result.stdout==(P/'type-effectiveness-and-next.bin').read_bytes()[:336]
  builds.append({'domain':'literal-table-dump','exit':c.returncode,'flags':FLAGS})
  runs.append({'domain':'literal-table-dump','exit':result.returncode,'bytes':len(result.stdout),'sha256':H(result.stdout)})
 strict=[json.loads(x)for x in (P/'trace-strict.jsonl').read_text().splitlines()]
 address=[json.loads(x)for x in (P/'trace-address.jsonl').read_text().splitlines()]
 report={'status':'PASS','reference_commit':provenance['reference_commit'],'compiler':run([cc,'--version']).stdout.decode().splitlines()[0],'builds':builds,'runs':runs,'checks':validate(strict,address),'diagnostics_rerun':False,'source_checkout_required':False,'private_ROM_required':False}
 print(json.dumps(report,indent=2))
if __name__=='__main__':main()
