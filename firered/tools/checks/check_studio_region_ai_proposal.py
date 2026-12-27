"""Check a real Studio job against its captured selected-location request."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse
import copy
import json
import urllib.request


def check(request, job):
    if job.get('running') or job.get('exit_code') != 0:
        raise ValueError('助手任务尚未成功结束')
    context=request['context'];region=context['region_editor'];editing=context['editing']
    assert editing['table']=='world_maps' and editing['selection_kind']=='location'
    expected=copy.deepcopy(region['value'])
    selected=expected
    for key in editing['path']:selected=selected[key]
    assert selected['id']==editing['selected_id']
    selected['name']='SELECTED GARDEN'
    drafts=job['proposal']['drafts']
    assert len(drafts)==1 and drafts[0]['table']=='project'
    operations=drafts[0]['value']['operations']
    assert len(operations)==1
    operation=operations[0]
    assert (operation['action'],operation['table'],operation['id'])==('put','world_maps','atlas')
    assert operation['value']==expected, '方案未完整保留当前地区/地点/底图快照'
    return {'selected_id':selected['id'],'name':selected['name'],'operations':1,'other_content_preserved':True}

if __name__=='__main__':
    parser=argparse.ArgumentParser();parser.add_argument('request');parser.add_argument('job');args=parser.parse_args()
    print(json.dumps(check(json.load(open(args.request)),json.load(open(args.job))),ensure_ascii=False))
