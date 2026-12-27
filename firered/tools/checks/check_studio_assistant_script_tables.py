#!/usr/bin/env python3
"""Ask the actual in-editor Codex worker for a three-table script proposal."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,time
from pathlib import Path
import studio_assistant as assistant
from check_studio_assistant_batch import hashes
PROMPT='''请为编辑器生成一组可审阅的工具提案，不写文件、不保存。此任务用于验证三张脚本表和分支重命名。
先读取当前工具说明。创建 Custom_ScriptFlow：PalletTown 模板，8x8，草地原始 block 0x3001。
创建文本 Studio_Flow_Text="The new flow works.$"、Studio_Flow_Wrong="Wrong branch.$"。
创建对象结构脚本 Studio_Flow_Runtime：lock、faceplayer，将 VAR_STUDIO_FLOW 设为2，call Studio_Flow_Runtime_Add；返回后若变量等于5跳转 Studio_Flow_Runtime_Done，否则显示错误文本并release/end。Add分支加3后return。Done分支显示正确文本、设置FLAG_STUDIO_FLOW、release/end。
使用 script.rename-label 将 Add 分支重命名为 Studio_Flow_Runtime_Increment，将 Done 分支重命名为 Studio_Flow_Runtime_Finished。请实际调用这两个操作，不直接从新名开始。
在地图(3,3)创建LOCALID_FLOW，OBJ_EVENT_GFX_BOY，朝下，绑定上述对象脚本。
用 script.program 创建 map-scripts:Studio_Flow_Load，将VAR_STUDIO_LOAD设为11后end；绑定 Custom_ScriptFlow 的on_load。
用 script.program 创建 trigger-scripts:Studio_Flow_Step，将VAR_STUDIO_STEP设为55后end；在地图(3,5)创建不附加变量条件的踩格事件绑定它。
再创建 trigger-scripts:Studio_Flow_Sign，将VAR_STUDIO_SIGN设为77后end；在(6,5)创建按键交互的sign事件绑定它。
仅创建上述内容，不改其他地图，不生成图片。按依赖顺序组织同组operations，保留全部标识和变量值。'''

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--output',type=Path,required=True);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=False)
    before=hashes();job=assistant.start(PROMPT,{'drafts':[]});last=None
    (a.output/'prompt.txt').write_text(PROMPT)
    while job['running']:
        if job['phase']!=last:print(job['phase'],flush=True);last=job['phase']
        time.sleep(1);job=assistant.get(job['id'])
    (a.output/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2)+'\n')
    unchanged=hashes()==before
    (a.output/'source-check.json').write_text(json.dumps({'monitored_source_unchanged':unchanged}))
    assert unchanged,'proposal changed project content'
    assert not job.get('error'),job.get('error')
    drafts={(d['table'],d['id']):d['value'] for d in job['proposal']['drafts']}
    for key in [('maps','Custom_ScriptFlow'),('scripts','Studio_Flow_Runtime'),('map-scripts','Studio_Flow_Load'),('trigger-scripts','Studio_Flow_Step'),('trigger-scripts','Studio_Flow_Sign'),('events','Custom_ScriptFlow'),('map-bindings','Custom_ScriptFlow')]:assert key in drafts,key
    script=drafts['scripts','Studio_Flow_Runtime']['stmts']
    assert 'Studio_Flow_Runtime_Increment' in script and 'Studio_Flow_Runtime_Add' not in script
    assert 'Studio_Flow_Runtime_Finished' in script and 'Studio_Flow_Runtime_Done' not in script
    assert sum(op['tool']=='script.rename-label' for op in job['plan']['operations'])==2
    report=dict(passed=True,real_codex=True,preview_validated=True,monitored_source_unchanged=True,scope='Actual in-editor Codex worker generated three script tables, label rename operations and linked map/NPC/coordinate/sign events. Runtime verification is separate and must consume the unmodified plan.')
    (a.output/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
