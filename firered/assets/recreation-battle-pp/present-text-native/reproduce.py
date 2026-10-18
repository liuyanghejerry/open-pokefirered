#!/usr/bin/env python3
"""Encode the frozen original C literals with the frozen original charmap."""
import argparse,pathlib,re,json,hashlib
p=argparse.ArgumentParser();p.add_argument('--output',type=pathlib.Path,required=True);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=False)
base=pathlib.Path(__file__).resolve().parent
mapping={}
for line in (base/'charmap.txt').read_text().splitlines():
 m=re.match(r"^'(.*)'\s*=\s*([A-Fa-f0-9]{2})\s*$",line)
 if m:
  key=m[1].replace(r"\'","'")
  if len(key)==1:mapping[key]=int(m[2],16)
mapping['\n']=0xfe
symbols={r['symbol']:r for r in json.loads((base/'provenance.json').read_text())['strings']}
rows=[]
for line in (base/'original-strings.c').read_text().splitlines():
 m=re.match(r'^static const u8 (\w+)\[\] = _\("(.*)"\);$',line);assert m
 symbol,body=m.groups();id=symbols[symbol]['id']
 values={'B_ATK_NAME_WITH_PREFIX':'DELIBIRD','B_DEF_NAME_WITH_PREFIX':'Foe RATTATA','B_DEF_ABILITY':'WONDER GUARD','B_BUFF2':'PRESENT!','B_LAST_ITEM':'FOCUS BAND'}
 if id==221:values['B_DEF_NAME_WITH_PREFIX']='Foe RHYHORN'
 text=body.replace(r'\n','\n')
 for key,val in values.items():text=text.replace('{'+key+'}',val)
 assert '{' not in text
 raw=bytes([mapping[c] for c in text]+[0xff]);rows.append({'id':id,'symbol':symbol,'text':text,'raw':list(raw),'raw_hex':raw.hex(),'placeholder_inputs':values})
trace=''.join(json.dumps(row,ensure_ascii=False,separators=(',',':'))+'\n' for row in rows).encode()
(a.output/'trace.jsonl').write_bytes(trace);frozen=base/'trace.jsonl';verified=frozen.exists() and frozen.read_bytes()==trace
receipt={'verified':verified,'rows':len(rows),'trace_sha256':hashlib.sha256(trace).hexdigest(),'scope':'Source-literal/charmap encoding; placeholder inputs admitted; full original text expander not compiled.'}
(a.output/'receipt.json').write_text(json.dumps(receipt,indent=2)+'\n');print(json.dumps(receipt))
raise SystemExit(0 if verified else 1)
