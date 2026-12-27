#!/usr/bin/env python3
"""Exercise the real local Codex integration; generate a proposal without saving it."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse
import hashlib
import json
from pathlib import Path
import time
import studio_assistant as assistant
import studio_content_tools as content
import firered_studio as studio

PROMPT='''这是编辑器真实接入验收，请生成可预览的完整修改方案，不直接写文件、不调用保存接口。
以 PalletTown 为素材模板创建两张 12×10 的地图 Custom_AI_Courtyard 和 Custom_AI_House，填充可通行草地原始 block 0x3001。
创建一段文本 Custom_AI_Welcome_Text（Welcome to our village.$）和对话脚本 Custom_AI_Welcome。
在庭院 (3,4) 创建面朝下的 OBJ_EVENT_GFX_BOY，local_id 为 LOCALID_AI_GUIDE，并绑定上述脚本。
在庭院 (7,4) 创建告示牌交互，在 (8,7) 创建踩格触发器（VAR_STUDIO_AI_EVENT 等于十进制 1 时触发），两者均绑定上述脚本。
把庭院 (8,2) 和屋内 (2,2) 建为双向出口。两端图块使用 PalletTown 素材里已验证的原生元瓦片 169，加高度 3，保留可通行：block=12457。使用 record.patch 修改这两个新地图的 blocks 对应位置；使用 warp.connect 追加两端出口。
所有内容放进一个方案。不需要连接或修改任何现有地图，不需要生成图片。调用 describe 或读取数据确认工具规则；只输出结构化方案。'''

def hashes():
    paths=[studio.ROOT/'assets'/name for name in ('editor','text','scripts')]
    return {str(p.relative_to(studio.ROOT)):hashlib.sha256(p.read_bytes()).hexdigest()
            for folder in paths for p in folder.rglob('*') if p.is_file()}

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output',type=Path,required=True)
    args=parser.parse_args();args.output.mkdir(parents=True,exist_ok=False)
    before=hashes();job=assistant.start(PROMPT,{'drafts':[]});last=None
    while job['running']:
        if job['phase']!=last:print(job['phase'],flush=True);last=job['phase']
        time.sleep(1);job=assistant.get(job['id'])
    (args.output/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2)+'\n')
    assert not job.get('error'),job.get('error')
    assert before==hashes(),'proposal changed project content'
    drafts={(d['table'],d['id']):d['value'] for d in job['proposal']['drafts']}
    a=drafts['maps','Custom_AI_Courtyard'];b=drafts['maps','Custom_AI_House']
    assert (a['width'],a['height'],b['width'],b['height'])==(12,10,12,10)
    assert a['blocks'][32]==12457 and b['blocks'][26]==12457
    ea=drafts['events','Custom_AI_Courtyard'];eb=drafts['events','Custom_AI_House']
    assert ea['objects'][0]['script']=='Custom_AI_Welcome'
    assert (ea['objects'][0]['x'],ea['objects'][0]['y'])==(3,4)
    assert ea['bg_events'][0]['type']=='studio_sign'
    assert ea['coord_events'][0]['var']=='VAR_STUDIO_AI_EVENT'
    assert ea['coord_events'][0]['var_value']=='1'
    assert ea['warps'][0]['dest_map_name']=='Custom_AI_House' and ea['warps'][0]['dest_warp_id']==0
    assert eb['warps'][0]['dest_map_name']=='Custom_AI_Courtyard' and eb['warps'][0]['dest_warp_id']==0
    assert drafts['texts','Custom_AI_Welcome_Text']=='Welcome to our village.$'
    assert drafts['scripts','Custom_AI_Welcome']['runnable']
    report=dict(passed=True,real_codex=True,preview_validated=True,source_content_unchanged=True,
                draft_count=len(drafts),monitored_directories=['assets/editor','assets/text','assets/scripts'],scope='Real Codex generates two maps, dialogue, NPC, sign, conditional trigger and reciprocal warps. Backend preview verifies the proposal. This check does not apply/save the plan or execute it in game.')
    (args.output/'report.json').write_text(json.dumps(report,indent=2)+'\n')
    print(json.dumps(report),flush=True)

if __name__=='__main__':main()
