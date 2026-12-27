#!/usr/bin/env python3
"""Ask the actual in-editor Codex worker for a map settings and tileset proposal."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,time
from pathlib import Path
import studio_assistant as assistant
from check_studio_assistant_batch import hashes
PROMPT='''请生成可审阅的编辑器工具提案，不写文件、不保存。先读取最新工具说明。
创建 Custom_AI_SettingsRoom，以 PalletTown 为模板，8×8，全部填充可通行的高度3草地 block=12289。
实际使用 map.tileset 将它的素材来源切换为 ViridianCity，所有使用图块（含边界）的编号映射为1→1。
实际使用 map.settings 将该地图类型设置为 MAP_TYPE_INDOOR，战斗背景 MAP_BATTLE_SCENE_GYM，音乐 MUS_ROUTE1，禁止跑步和骑车。
创建 Custom_AI_SettingsField，也以 PalletTown 为模板，8×8，填充12289；使用 map.settings 设置 MAP_TYPE_ROUTE、MAP_BATTLE_SCENE_NORMAL、MUS_PALLET，允许跑步和骑车。
创建文本 Studio_Settings_Text="The map settings work.$" 以及对话脚本 Studio_Settings_Script。
在房间(3,3)创建 LOCALID_SETTINGS，OBJ_EVENT_GFX_BOY、MOVEMENT_TYPE_FACE_DOWN，绑定这个脚本。
全部放入同一组 operations，按依赖顺序。仅创建上述内容，不修改其他地图，不生成图片。'''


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
    expected={('maps','Custom_AI_SettingsRoom'),('maps','Custom_AI_SettingsField'),('map-settings','Custom_AI_SettingsRoom'),('map-settings','Custom_AI_SettingsField'),('texts','Studio_Settings_Text'),('scripts','Studio_Settings_Script'),('events','Custom_AI_SettingsRoom')}
    assert set(drafts)==expected,sorted(set(drafts)^expected)
    room=drafts['maps','Custom_AI_SettingsRoom']
    assert room['tileset_map']=='ViridianCity'
    settings=drafts['map-settings','Custom_AI_SettingsRoom']
    assert settings==dict(map_type='MAP_TYPE_INDOOR',battle_scene='MAP_BATTLE_SCENE_GYM',music='MUS_ROUTE1',allow_running=False,allow_cycling=False)
    assert drafts['map-settings','Custom_AI_SettingsField']['allow_running'] is True
    for tool in ('map.create','map.tileset','map.settings','text.create','script.dialogue','npc.create'):assert any(op['tool']==tool for op in job['plan']['operations']),tool
    report=dict(passed=True,real_codex=True,preview_validated=True,monitored_source_unchanged=True,scope='Actual in-editor Codex worker created two maps, explicit material migration, independent headers and an NPC dialogue. Runtime verification must consume the unmodified plan.')
    (a.output/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report),flush=True)
if __name__=='__main__':main()
