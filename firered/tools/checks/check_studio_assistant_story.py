#!/usr/bin/env python3
"""Real Codex proposal for linked choice and conditional interactions."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,time
from pathlib import Path
import studio_assistant as assistant
import studio_dialogue as dialogue
from check_studio_assistant_batch import hashes
PROMPT='''这是实际 Codex 编辑器联动验收。生成一个完整方案供预览，不直接写文件或调用保存接口。
先读取工具描述，使用现有内容工具。以 PalletTown 为模板创建 Custom_AI_Story，大小 12x10，填充可通行草地原始 block 0x3001。
创建三个文本：AI_Story_Question 为 Will you help?$，AI_Story_Yes 为 Thank you!$，AI_Story_No 为 Maybe next time.$。
创建 AI_Story_Choice 是/否脚本，问题和两个回应分别引用上述文本。选择是后把 VAR_AI_STORY 设置为 7、开启 FLAG_AI_STORY；选择否或取消后变量设为 2、清除该标记。
创建 AI_Story_Condition 条件脚本，VAR_AI_STORY 等于 7 时显示 AI_Story_Yes，否则显示 AI_Story_No。
在新地图 (3,4) 创建面朝下的 OBJ_EVENT_GFX_BOY，local_id=LOCALID_AI_CHOOSER，绑定 AI_Story_Choice。
在 (7,4) 创建面朝下的 OBJ_EVENT_GFX_LITTLE_GIRL，local_id=LOCALID_AI_RESPONDER，绑定 AI_Story_Condition。
仅创建这些内容，不改已有地图，不生成图片。返回可由编辑器审阅、整组保存的结构化方案。'''
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--output',type=Path,required=True);a=p.parse_args();a.output.mkdir(parents=True,exist_ok=False)
    before=hashes();job=assistant.start(PROMPT,{'drafts':[]});last=None
    while job['running']:
        if job['phase']!=last:print(job['phase'],flush=True);last=job['phase']
        time.sleep(1);job=assistant.get(job['id'])
    (a.output/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2)+'\n')
    unchanged=hashes()==before
    (a.output/'source-check.json').write_text(json.dumps(dict(monitored_source_unchanged=unchanged,monitored_directories=['assets/editor','assets/text','assets/scripts'])))
    assert unchanged,'proposal changed monitored source content'
    assert not job.get('error'),job.get('error')
    drafts={(d['table'],d['id']):d['value'] for d in job['proposal']['drafts']}
    assert dialogue.choice_template('AI_Story_Choice',drafts['scripts','AI_Story_Choice'])==['AI_Story_Question','AI_Story_Yes','AI_Story_No']
    assert dialogue.condition_template('AI_Story_Condition',drafts['scripts','AI_Story_Condition'])==['AI_Story_Yes','AI_Story_No']
    layout=drafts['maps','Custom_AI_Story'];assert (layout['width'],layout['height'])==(12,10)
    events=drafts['events','Custom_AI_Story'];npcs={n['local_id']:n for n in events['objects']}
    for local,x,script in [('LOCALID_AI_CHOOSER',3,'AI_Story_Choice'),('LOCALID_AI_RESPONDER',7,'AI_Story_Condition')]:
        n=npcs[local];assert (n['x'],n['y'],n['script'])==(x,4,script)
    report=dict(passed=True,real_codex=True,preview_validated=True,monitored_source_unchanged=True,monitored_directories=['assets/editor','assets/text','assets/scripts'],scope='Actual Codex authored a map, texts, choice and conditional scripts and two linked NPCs; runtime behavior is checked separately using the unmodified returned plan.')
    (a.output/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
