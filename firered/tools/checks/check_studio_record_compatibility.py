"""Read-only compatibility audit of every saved gameplay record through Studio."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,time
from pathlib import Path
import firered_studio as studio

def main():
    p=argparse.ArgumentParser();p.add_argument('--output',type=Path,required=True);args=p.parse_args();report={};started=time.monotonic()
    for table in ('items','moves','species','trainers'):
        rows=studio.table_root(table)[3];errors=[];skipped=0;cards=0
        for i,row in enumerate(rows):
            if row.get('studio_retired'):skipped+=1;continue
            try:
                record=studio.read_record(table,str(i));studio.validate_record_value(table,record['value'],record['value'])
                if table=='moves':studio.studio_moves.validate(studio,record['value'])
                cards+=len(record.get('resources',{}).get('cards',[]))
            except Exception as e:errors.append(dict(index=i,name=row.get('name',row.get('id')),error=str(e)))
        report[table]=dict(records=len(rows),retired_skipped=skipped,resource_cards=cards,errors=errors);print(table,json.dumps(report[table]),flush=True)
    result=dict(passed=all(not r['errors'] for r in report.values()),tables=report,seconds=round(time.monotonic()-started,2),scope='Read every active saved record through Studio, validate unchanged form data and generate available resource previews. No writes, not a runtime verification of every mechanic.')
    args.output.parent.mkdir(parents=True,exist_ok=True);args.output.write_text(json.dumps(result,ensure_ascii=False,indent=2)+'\n');return 0 if result['passed'] else 1
if __name__=='__main__':raise SystemExit(main())
