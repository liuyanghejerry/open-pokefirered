"""Optional chapter variant using editable art drafts, never production saves."""
import argparse
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / 'tools'))
import studio_authoring as authoring
import studio_content_tools as content
import studio_packages as packages


def main(with_ui=False):
    if with_ui:
        import build_ui_package
        build_ui_package.main()
    plan = json.loads((HERE / ('proposal-ui.json' if with_ui else 'proposal.json')).read_text())
    operations = json.loads(plan['operations'][0]['args_json'])['operations']
    art = [('finch-front-indexed.json', 'battle_front', 'STUDIO_SPRING_FINCH'),
           ('finch-back-indexed.json', 'battle_back', 'STUDIO_SPRING_FINCH'),
           ('finch-icon-indexed.json', 'species_icon', 'STUDIO_SPRING_FINCH')]
    if with_ui:
        art.append(('tonic-icon-indexed.json', 'item_icon', 'STUDIO_SPRING_TONIC'))
        art.append(('gardener-indexed.json', 'npc', 'OBJ_EVENT_GFX_STUDIO_SPRING_GARDENER'))
    for filename, kind, target in art:
        asset = json.loads((HERE / 'art-drafts' / filename).read_text())
        if kind == 'npc':
            asset['sprites'][0]['npc_graphics'] = target
            events = next(op['value'] for op in operations if op['table']=='events' and op['id']=='Studio_AI_SpringGarden')
            keeper = next(npc for npc in events['objects'] if npc['local_id']=='STUDIO_SPRING_KEEPER')
            keeper['graphics_id'] = target
        else:
            asset['sprites'][0]['resource'] = {'kind': kind, 'target': target}
        operations.append({'action': 'create', 'table': 'assets', 'id': asset['id'], 'value': asset})
    plan['summary'] += ' / 正背面与图标美术草稿版'
    plan['notes'] = [
        '正面和菜单图标为真实 ImageGen 经像素编辑器导入的草稿，仍需用户精修。',
        '背面现为按正面造型重新逐像素编排的独立草稿，保留六层Aseprite工程与Studio索引源；不是图像生成产物。',
        ('园丁九帧外观和药剂图标均为逐像素编排的独立素材，含可编辑源。' if with_ui else '园丁与药剂图标仍为占位。') + '导入本包创建草稿，不自动保存或确认美术终稿。',
        '本包包含基础章节全部内容；与其他章节变体选择一个导入，不能叠加创建同名记录。',
        '菜单集成为人工编排；图片来自已保留的真实 ImageGen 草稿，不是本次重新生成。',
    ]
    plan['operations'][0]['args_json'] = json.dumps({'operations': operations}, ensure_ascii=False)
    content.preview(plan)
    package = packages.export(operations, authoring.read()['revision'], 'Spring Garden / quest menu and art drafts' if with_ui else 'Spring Garden / art draft variant')
    scenario = json.loads((HERE / ('playthrough-ui.json' if with_ui else 'playthrough.json')).read_text())
    if with_ui:
        # Capture the selected medicine in the bag before opening its action menu.
        index = next(i for i, step in enumerate(scenario['steps'])
                     if step.get('expect', {}).get('menu_item') == 'STUDIO_SPRING_TONIC')
        assert scenario['steps'][index-3:index-1] == [
            {'kind': 'tap', 'button': 'A'}, {'kind': 'tap', 'button': 'A'}]
        scenario['steps'].insert(index-3, {'kind': 'screenshot'})
    # Keep the menu/medicine route's exact HP and party assertions intact.
    # The standalone art route additionally inspects the new species' party icon.
    if not with_ui:
        scenario['start']['party'].append({'species': 'STUDIO_SPRING_FINCH', 'level': 10,
                                           'moves': ['STUDIO_SPRING_GUST']})
        for step in scenario['steps']:
            expect = step.get('expect', {})
            if 'party' in expect:
                expect['party'].append('STUDIO_SPRING_FINCH')
            if 'party_moves' in expect:
                expect['party_moves'].append([['STUDIO_SPRING_GUST', 35]])
        scenario['steps'].extend([
            {'kind': 'tap', 'button': 'Start'}, {'kind': 'wait', 'frames': 40},
            {'kind': 'assert', 'expect': {'menu': 'Root'}},
            {'kind': 'tap', 'button': 'Down'}, {'kind': 'wait', 'frames': 10},
            {'kind': 'tap', 'button': 'A'}, {'kind': 'wait', 'frames': 40},
            {'kind': 'assert', 'expect': {'menu': 'Party', 'party': ['CHARMANDER', 'STUDIO_SPRING_FINCH']}},
            {'kind': 'screenshot'},
        ])
    suffix = 'combined' if with_ui else 'art-draft'
    for name, data in [(f'proposal-{suffix}.json', plan), (f'chapter-{suffix}.firered.json', package),
                       (f'playthrough-{suffix}.json', scenario)]:
        (HERE / name).write_text(json.dumps(data, ensure_ascii=False, indent=2) + '\n')
    print(json.dumps({'operations': len(operations), 'validated': True, 'status': 'art draft'}))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--with-ui', action='store_true', help='Compose the quest menu, item-use route and art drafts in one chapter')
    main(with_ui=parser.parse_args().with_ui)
