#!/usr/bin/env python3
"""Local FireRed Studio HTTP server and validated authoring export workflow."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parent; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse
import base64
import json
import subprocess
import threading
import studio_pending_revisions
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlparse, parse_qs
from studio_cave_model import (ROOT, validate, diagnostics, preview, cave_cells, corner_lab, material_catalog)
from studio_rock_terraces import terrace_footprint, resolve_upper
import firered_studio as studio
import studio_assistant as assistant
import studio_content_tools as content
import studio_animation_preview
import studio_images
import studio_authoring
import studio_regions
import studio_world_map
import studio_asset_removal

WEB = ROOT / 'crates/firered-web'
LOCK = threading.RLock()
assistant.CONTENT_LOCK = LOCK
JOB = dict(running=False, phase='尚未构建', error=None)


def export_game_assets():
    """Validate authored Studio maps and world maps before writing layout overlays."""
    studio_world_map.validate(studio_world_map.read()["value"])
    pending = {}
    layout_doc = studio.studio_layouts.document(ROOT)
    changed = False
    import studio_cave_source
    for name, layer in layout_doc['maps'].items():
        doc = layer.get('source_document')
        if not studio_cave_source.independent(doc):
            continue
        if doc['id'] != 'cave:' + name or layer.get('template_map') != studio_cave_source.TEMPLATE:
            raise ValueError('独立洞穴源项目与地图不匹配')
        events = json.loads(layer.get('events_json') or '{}')
        __import__('studio_cave_mounts').protect(doc, events)
        studio.studio_layouts.bounds(events, doc['width'], doc['height'])
        layout_doc['maps'][name] = dict(layer, **studio_cave_source.compile(doc))
        changed = True
    if changed:
        pending[studio.studio_layouts.path(ROOT)] = (json.dumps(layout_doc, ensure_ascii=False, indent=2) + '\n').encode()
    for name, layer in studio.studio_layouts.document(ROOT)['maps'].items():
        if layer.get('source_project'):
            continue
        info = studio.map_info(name)
        if layer.get('material_trim'):
            import studio_material_trim
            studio_material_trim.validate(studio, name, layer)
            trimmed = info
            info = studio_material_trim.raw_info(studio, info, layer)
            layout_doc['maps'][name] = dict(layer, source_tileset=studio_material_trim.packet(trimmed))
            changed = True
        raw = b''.join(pending.get(info[k], info[k].read_bytes()) for k in ('tiles', 'palettes', 'metatiles_primary', 'metatiles_secondary', 'attributes_primary', 'attributes_secondary'))
        if studio.revision(raw) != layer['tileset']:
            raise ValueError(name + ' 的生成素材集已变化；请迁移已保存的编辑图层后再构建')
    if changed:
        pending[studio.studio_layouts.path(ROOT)] = (json.dumps(layout_doc, ensure_ascii=False, indent=2) + '\n').encode()
    for path, data in pending.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        temp = path.with_suffix(path.suffix + '.editor-tmp')
        temp.write_bytes(data)
        temp.replace(path)
    return len(pending)


def build_game():
    log = ROOT / 'target/studio-build.log'
    try:
        steps = [
            ('导出地图与组件', [__import__('sys').executable, __file__, 'export']),
            ('构建本地试玩', ['make', '-C', str(WEB), 'debug']),
        ]
        log.parent.mkdir(parents=True, exist_ok=True)
        with log.open('w') as out:
            for phase, cmd in steps:
                with LOCK:
                    JOB.update(phase=phase)
                subprocess.run(cmd, cwd=ROOT, stdout=out, stderr=subprocess.STDOUT, check=True)
        with LOCK:
            JOB.update(running=False, phase='试玩已更新', error=None)
    except Exception as e:
        detail = log.read_text()[-2500:] if log.exists() else ''
        with LOCK:
            JOB.update(running=False, phase='构建失败', error=f'{e}\n{detail}')


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(WEB / 'web/pkg'), **kwargs)

    def end_headers(self):
        self.send_header('Cache-Control', 'no-store')
        self.send_header('X-Content-Type-Options', 'nosniff')
        super().end_headers()

    def reply(self, data, status=200):
        raw = json.dumps(data, ensure_ascii=False).encode()
        self.send_response(status)
        self.send_header('Content-Type', 'application/json; charset=utf-8')
        self.send_header('Content-Length', str(len(raw)))
        self.end_headers()
        self.wfile.write(raw)

    def do_GET(self):
        url = urlparse(self.path)
        query = parse_qs(url.query)
        try:
            if url.path == '/api/studio/animation-preview-job':
                return self.reply(studio_animation_preview.get(query.get('id', [''])[0]))
            if url.path == '/api/studio/animation-preview-frame':
                raw = studio_animation_preview.image(query.get('id', [''])[0], int(query.get('image', ['-1'])[0]))
                self.send_response(200)
                self.send_header('Content-Type', 'image/png')
                self.send_header('Content-Length', str(len(raw)))
                self.end_headers()
                return self.wfile.write(raw)
            if url.path.startswith('/api/studio/'):
                with LOCK:
                    if url.path == '/api/studio/authoring-schema':
                        return self.reply(studio_authoring.schema())
                    if url.path == '/api/studio/authoring-template':
                        return self.reply(dict(value=studio_authoring.record_template(query['table'][0], query['template'][0], query['id'][0])))
                    if url.path == '/api/studio/art-sources':
                        import studio_art_sources
                        return self.reply(studio_art_sources.catalog(studio.ROOT, query.get('family', [None])[0], query.get('slot', [None])[0]))
                    if url.path == '/api/studio/art-source-preview':
                        import studio_art_sources
                        return self.reply(studio_art_sources.preview(studio.ROOT, query.get('family', [''])[0], query.get('slot', [''])[0]))
                    if url.path == '/api/studio/audio-catalog':
                        import studio_audio
                        return self.reply(studio_audio.catalog(studio.ROOT, query.get('kind', ['bgm'])[0]))
                    if url.path == '/api/studio/audio':
                        import studio_audio
                        raw = studio_audio.wav(studio.ROOT, query.get('kind', ['bgm'])[0], query.get('id', [''])[0], original=query.get('original', ['0'])[0] == '1')
                        try:
                            start, end, partial = studio_audio.byte_range(self.headers.get('Range'), len(raw))
                        except ValueError:
                            self.send_response(416)
                            self.send_header('Content-Range', f'bytes */{len(raw)}')
                            self.end_headers()
                            return
                        self.send_response(206 if partial else 200)
                        self.send_header('Content-Type', 'audio/wav')
                        self.send_header('Accept-Ranges', 'bytes')
                        self.send_header('Cache-Control', 'no-store')
                        self.send_header('Content-Length', str(end - start + 1))
                        if partial:
                            self.send_header('Content-Range', f'bytes {start}-{end}/{len(raw)}')
                        self.end_headers()
                        return self.wfile.write(raw[start:end + 1])
                    if url.path == '/api/studio/tileset-preview':
                        info = studio.map_registry(native_only=True).get(query.get('id', [''])[0])
                        if info is None:
                            raise ValueError('未知原生素材来源')
                        atlas, valid = studio.atlas(info)
                        return self.reply(dict(atlas=studio.png(atlas), valid=valid))
                    if url.path == '/api/studio/world-maps':
                        return self.reply(studio_world_map.read())
                    if url.path == '/api/studio/regions':
                        return self.reply(studio_regions.read())
                    if url.path == '/api/studio/map-thumbnail':
                        id_ = query.get('id', [''])[0]
                        return self.reply(dict(image=studio_regions.thumbnail(id_)))
                    if url.path == '/api/studio/assistant-jobs':
                        return self.reply(dict(jobs=assistant.recent_jobs()))
                    if url.path == '/api/studio/assistant-status':
                        return self.reply(assistant.status())
                    if url.path == '/api/studio/assistant-job':
                        try:
                            return self.reply(assistant.get(query.get('id', [''])[0]))
                        except ValueError:
                            return self.reply(dict(error='助手任务已不存在，服务可能已重启；已应用的内容草稿仍保留。', code='assistant_job_missing'), 404)
                    if url.path == '/api/studio/image-drafts':
                        return self.reply(studio_images.drafts(ROOT))
                    if url.path == '/api/studio/image-draft':
                        return self.reply(studio_images.read(ROOT, query.get('id', [''])[0]))
                    if url.path == '/api/studio/content':
                        return self.reply(content.read_target(query.get('table', [''])[0], query.get('id', [''])[0]))
                    if url.path == '/api/studio/assets':
                        return self.reply(dict(tilesets=[dict(id=b['id'], name=b['name']) for b in studio.studio_assets.library(ROOT)['tilesets']], tileset_animation_slots=__import__('studio_tileset_animation_art').catalog()))
                    if url.path == '/api/studio/asset-references':
                        return self.reply(dict(references=studio_asset_removal.references(ROOT, query.get('id', [''])[0]), locations=studio_asset_removal.locations(ROOT, query.get('id', [''])[0])))
                    if url.path == '/api/studio/asset':
                        return self.reply(studio.studio_assets.read(ROOT, query.get('id', [''])[0]))
                    if url.path == '/api/studio/context':
                        return self.reply(studio.studio_links.context(studio, query.get('id', [''])[0], query.get('group', ['objects'])[0], int(query.get('index', ['0'])[0])))
                    if url.path == '/api/studio/catalog':
                        return self.reply(studio.catalog())
                    if url.path == '/api/studio/event-script-options':
                        return self.reply([dict(id=k, label=k) for k in studio.studio_script_flow.event_scripts(studio.ROOT)])
                    if url.path == '/api/studio/hidden-item-options':
                        return self.reply(studio.studio_hidden_items.options(studio))
                    if url.path == '/api/studio/npc-options':
                        return self.reply(studio.studio_npcs.options(studio.ROOT))
                    if url.path == '/api/studio/records':
                        return self.reply(studio.records(query.get('table', [''])[0]))
                    if url.path == '/api/studio/record':
                        return self.reply(studio.read_record(query.get('table', [''])[0], query.get('id', [''])[0]))
                    if url.path == '/api/studio/map':
                        return self.reply(studio.read_map(query.get('id', [''])[0]))
                return self.reply(dict(error='未知编辑接口'), 404)
            if url.path == '/studio' or url.path.startswith('/studio/'):
                name = url.path.removeprefix('/studio').lstrip('/') or 'index.html'
                allowed = {'script-flow-native.js': 'text/javascript; charset=utf-8', 'animation-scene.js': 'text/javascript; charset=utf-8', 'card-layout-editor.js': 'text/javascript; charset=utf-8', 'scene-setup.js': 'text/javascript; charset=utf-8', 'asset-review.js': 'text/javascript; charset=utf-8', 'ui-animation.js': 'text/javascript; charset=utf-8', 'preview-reader.js': 'text/javascript; charset=utf-8', 'scene-preview.html': 'text/html; charset=utf-8', 'scene-preview.js': 'text/javascript; charset=utf-8', 'animation-preview.html': 'text/html; charset=utf-8', 'animation-preview.js': 'text/javascript; charset=utf-8', 'index.html': 'text/html; charset=utf-8', 'studio.js': 'text/javascript; charset=utf-8', 'related.js': 'text/javascript; charset=utf-8', 'terrain-tools.js': 'text/javascript; charset=utf-8', 'cave-tools.js': 'text/javascript; charset=utf-8', 'pixel-tools.js': 'text/javascript; charset=utf-8', 'assistant.js': 'text/javascript; charset=utf-8', 'region-editor.js': 'text/javascript; charset=utf-8', 'battle-actions-editor.js': 'text/javascript; charset=utf-8', 'shop-editor.js': 'text/javascript; charset=utf-8', 'pc-editor.js': 'text/javascript; charset=utf-8', 'summary-editor.js': 'text/javascript; charset=utf-8', 'interface-editor.js': 'text/javascript; charset=utf-8', 'party-editor.js': 'text/javascript; charset=utf-8', 'content-authoring.js': 'text/javascript; charset=utf-8', 'content-packages.js': 'text/javascript; charset=utf-8', 'project-check.js': 'text/javascript; charset=utf-8', 'project-draft.js': 'text/javascript; charset=utf-8', 'script-flow.js': 'text/javascript; charset=utf-8', 'script-debugger.js': 'text/javascript; charset=utf-8', 'map-tools.js': 'text/javascript; charset=utf-8', 'studio.css': 'text/css; charset=utf-8', 'assistant-history.js': 'text/javascript; charset=utf-8', 'map-capacity.js': 'text/javascript; charset=utf-8', 'map-palette-editor.js': 'text/javascript; charset=utf-8', 'content-equality.js': 'text/javascript; charset=utf-8', 'field-animation-editor.js': 'text/javascript; charset=utf-8', 'move-animation-editor.js': 'text/javascript; charset=utf-8', 'mon-gift-dialog.js': 'text/javascript; charset=utf-8', 'new-game-editor.js': 'text/javascript; charset=utf-8', 'easy-chat-editor.js': 'text/javascript; charset=utf-8', 'machine-compatibility-editor.js': 'text/javascript; charset=utf-8', 'prize-editor.js': 'text/javascript; charset=utf-8', 'record-identity.js': 'text/javascript; charset=utf-8', 'ability-hit-filter.js': 'text/javascript; charset=utf-8', 'ferry-editor.js': 'text/javascript; charset=utf-8', 'heal-location-editor.js': 'text/javascript; charset=utf-8', 'ability-damage-editor.js': 'text/javascript; charset=utf-8', 'credits-timeline-editor.js': 'text/javascript; charset=utf-8', 'credits-scenes-editor.js': 'text/javascript; charset=utf-8', 'credits-editor.js': 'text/javascript; charset=utf-8', 'move-stat-editor.js': 'text/javascript; charset=utf-8', 'battle-preview.js': 'text/javascript; charset=utf-8', 'starter-editor.js': 'text/javascript; charset=utf-8', 'menu-editor.js': 'text/javascript; charset=utf-8', 'trade-editor.js': 'text/javascript; charset=utf-8', 'audio-tools.js': 'text/javascript; charset=utf-8', 'border-editor.js': 'text/javascript; charset=utf-8', 'tileset-editor.js': 'text/javascript; charset=utf-8', 'growth-editor.js': 'text/javascript; charset=utf-8', 'choice-editor.js': 'text/javascript; charset=utf-8', 'trainer-party.js': 'text/javascript; charset=utf-8'}
                if name not in allowed:
                    self.send_error(404)
                    return
                raw = (WEB / 'web/studio' / name).read_bytes()
                self.send_response(200)
                self.send_header('Content-Type', allowed[name])
                self.send_header('Content-Length', str(len(raw)))
                self.end_headers()
                return self.wfile.write(raw)
            if url.path == '/api/editor/materials':
                with LOCK:
                    return self.reply(dict(materials=material_catalog()))
            if url.path == '/api/editor/projects':
                return self.reply(dict(projects=[]))
            if url.path == '/api/editor/job':
                with LOCK:
                    return self.reply(JOB)
            return super().do_GET()
        except (ValueError, KeyError) as e:
            self.reply(dict(error=str(e)), 400)

    def do_POST(self):
        try:
            host = self.headers.get('Host', '')
            if host.split(':')[0] not in ('127.0.0.1', 'localhost'):
                return self.reply(dict(error='仅允许本机请求'), 403)
            if self.headers.get('Origin') not in (None, 'http://' + host):
                return self.reply(dict(error='跨站请求被拒绝'), 403)
            if self.headers.get_content_type() != 'application/json':
                raise ValueError('需要 JSON 请求')
            path = urlparse(self.path).path
            size = int(self.headers.get('Content-Length', '0'))
            request_path = urlparse(self.path).path
            large_content = {'/api/studio/validate-asset', '/api/studio/authoring-records', '/api/studio/authoring-maps-preview', '/api/studio/authoring-events-preview', '/api/studio/authoring-npc-preview', '/api/studio/authoring-music-preview', '/api/studio/authoring-items-preview', '/api/studio/authoring-pokemon-preview', '/api/studio/content-preview', '/api/studio/content-save', '/api/studio/assistant-start', '/api/studio/authoring-map', '/api/studio/authoring-regions', '/api/studio/authoring-world-maps', '/api/studio/authoring-references', '/api/studio/authoring-record', '/api/studio/project-check', '/api/studio/package-export', '/api/studio/package-preview'}
            large_content.update({'/api/studio/resize-cave', '/api/studio/trade-preview', '/api/studio/prizes-preview', '/api/studio/species-preview', '/api/studio/credits-scene-preview', '/api/studio/trainer-preview', '/api/studio/context', '/api/studio/animation-preview', '/api/studio/events-preview', '/api/studio/item-preview', '/api/studio/image-generate', '/api/studio/assistant-start', '/api/studio/map-palettes', '/api/studio/assistant-cancel', '/api/studio/linked-resources', '/api/studio/image-import', '/api/studio/credits-timeline-preview', '/api/studio/move-preview', '/api/studio/npc-options'})
            limit = 256 * 1024 * 1024 if request_path in large_content else 32 * 1024 * 1024 if request_path == '/api/studio/audio-import' else 12 * 1024 * 1024 if request_path == '/api/studio/image-import' else 4194304 if request_path.startswith('/api/studio/') else 262144
            if not 0 < size <= limit:
                raise ValueError('请求过大或为空')
            data = json.loads(self.rfile.read(size))
            if path == '/api/studio/assistant-start':
                return self.reply(assistant.start(data['prompt'], data.get('context', {}), data.get('history', []), request_id=data.get('request_id')))
            if path == '/api/studio/assistant-cancel':
                return self.reply(assistant.cancel(data['id']))
            if path == '/api/studio/image-import':
                return self.reply(studio_images.import_draft(ROOT, data['request'], data['image']))
            if path == '/api/studio/animation-preview' and 'steps' not in data:
                with LOCK:
                    return self.reply(studio_animation_preview.start(studio, data))
            if path == '/api/studio/animation-preview':
                import studio_move_animation
                return self.reply(studio_move_animation.preview(data['steps'], data.get('assets')))
            if path == '/api/studio/image-check':
                return self.reply(studio_images.check_connection())
            if path == '/api/studio/image-generate':
                return self.reply(assistant.start_images(data['requests'], provider=data.get('provider', 'openai-images'), request_id=data.get('request_id')))
            if path == '/api/studio/package-export':
                import studio_packages
                with LOCK:
                    return self.reply(studio_packages.export(data['operations'], data['revision'], data.get('name', '游戏内容包')))
            if path == '/api/studio/package-preview':
                import studio_packages
                with LOCK:
                    return self.reply(studio_packages.preview(data['package'], data.get('operations'), data.get('revision')))
            if path == '/api/studio/project-check':
                import studio_integrity
                with LOCK:
                    return self.reply(studio_integrity.report(data.get('operations'), data.get('revision')))
            if path == '/api/studio/authoring-maps-preview':
                with LOCK:
                    return self.reply(studio_authoring.projected_maps_preview(data.get('operations'), data.get('maps')))
            if path == '/api/studio/authoring-events-preview':
                with LOCK:
                    return self.reply(studio_authoring.projected_events_preview(data.get('operations'), data.get('maps')))
            if path == '/api/studio/authoring-npc-preview':
                with LOCK:
                    return self.reply(studio_authoring.projected_npc_preview(data.get('operations')))
            if path == '/api/studio/authoring-music-preview':
                with LOCK:
                    return self.reply(studio_authoring.projected_music_preview(data.get('operations'), data.get('maps'), data.get('music')))
            if path == '/api/studio/authoring-items-preview':
                with LOCK:
                    return self.reply(studio_authoring.projected_items_preview(data.get('operations'), data.get('items')))
            if path == '/api/studio/authoring-pokemon-preview':
                with LOCK:
                    return self.reply(studio_authoring.projected_pokemon_preview(data.get('operations'), data.get('species')))
            if path == '/api/studio/authoring-records':
                with LOCK:
                    return self.reply(studio_authoring.projected_records(data.get('requests'), data.get('operations')))
            if path == '/api/studio/authoring-record':
                with LOCK:
                    return self.reply(studio_authoring.projected_record(data['table'], data['id'], data.get('operations')))
            if path == '/api/studio/authoring-references':
                with LOCK:
                    return self.reply(studio_authoring.reference_report(data['id'], data.get('operations')))
            if path == '/api/studio/audio-import':
                import studio_audio
                return self.reply(dict(value=studio_audio.import_wav(data['wav'], data['name'], data.get('kind', 'cry'))))
            if path == '/api/studio/authoring-regions':
                with LOCK:
                    return self.reply(studio_authoring.preview_regions(data['operations']))
            if path == '/api/studio/authoring-world-maps':
                with LOCK:
                    return self.reply(studio_authoring.preview_world_map(data['operations']))
            if path == '/api/studio/authoring-map':
                with LOCK:
                    return self.reply(studio_authoring.preview_map(data['operations'], data['id']))
            if path == '/api/studio/linked-resources':
                from studio_draft_links import DraftLinks
                with LOCK:
                    view = DraftLinks(studio, data.get('context', {}))
                    view.add({k: data[k] for k in ('table', 'id', 'value', 'revision')}, active=True)
                    return self.reply(view.read(data['table'], data['id']).get('resources', dict(cards=[])))
            if path == '/api/studio/context':
                with LOCK:
                    return self.reply(studio.studio_links.context(studio, data['id'], data.get('group', 'objects'), int(data.get('index', 0)), data.get('context', {})))
            if path == '/api/studio/credits-timeline-preview':
                import studio_credits_timeline_preview
                with LOCK:
                    return self.reply(studio_credits_timeline_preview.preview(studio, data['value'], data.get('index', 0), data.get('tick', 0), data.get('female', False), data.get('context')))
            if path == '/api/studio/credits-scene-preview':
                with LOCK:
                    return self.reply(studio.studio_credits_scenes.preview(studio, data['value'], data.get('page', 0), data.get('tick', 0)))
            if path == '/api/studio/resize-cave':
                with LOCK:
                    return self.reply(studio.resize_cave_map(data['id'], data['value'], data['width'], data['height'], data.get('fill', '#')))
            if path == '/api/studio/prizes-preview':
                with LOCK:
                    studio.studio_prizes.validate(studio, data['value'])
                    return self.reply(studio.studio_resources.record_resources(studio.ROOT, 'prizes', data['id'], data['value']))
            if path == '/api/studio/trade-preview':
                with LOCK:
                    old = studio.read_record('trades', data['id'])['value']
                    studio.validate_record_value('trades', old or data['value'], data['value'])
                    return self.reply(studio.studio_resources.record_resources(studio.ROOT, 'trades', data['id'], data['value']))
            if path == '/api/studio/species-preview':
                from studio_draft_links import DraftLinks
                with LOCK:
                    links = DraftLinks(studio, data.get('context'))
                    links.check_resource('species', data['value']['name'])
                    extra = [d['value'] for (table, key), d in links.local.items() if table == 'assets' and not links.removed(d['value'])]
                    if 'template_species' in data['value']:
                        studio.studio_species.validate(studio, data['value'], asset_overrides=extra)
                    else:
                        old = studio.read_record('species', data['id'])['value']
                        studio.validate_record_value('species', old, data['value'], extra_assets=extra)
                        if 'cry' in data['value']:
                            studio.studio_species.validate_cry(studio.ROOT, data['value']['cry'], old['name'])
                    return self.reply(links.resources('species', data['id'], data['value']))
            if path == '/api/studio/item-preview':
                with LOCK:
                    if 'behavior' in data['value']:
                        studio.studio_items.validate(studio, data['value'])
                    else:
                        old = studio.read_record('items', data['id'])['value']
                        studio.validate_record_value('items', old, data['value'])
                    return self.reply(studio.studio_resources.record_resources(studio.ROOT, 'items', data['id'], data['value']))
            if path == '/api/studio/move-preview':
                with LOCK:
                    from studio_draft_links import DraftLinks
                    chosen = data['value'].get('animation')
                    links = DraftLinks(studio, data.get('context'))
                    pending = links.pending('move-animations', chosen)
                    if pending and pending['revision'] == 'new':
                        fresh = content.read_target('move-animations', chosen)
                        if fresh['revision'] != 'new':
                            raise FileExistsError('独立动画源版本已变化')
                        parent = links.pending('moves', chosen)
                        studio.studio_move_animations.validate_scopes(studio, {('move-animations', chosen): pending['value'], ('moves', chosen): parent['value'] if parent else None})
                        studio.studio_moves.validate(studio, data['value'], [chosen])
                        return self.reply(dict(cards=[], note='独立动画脚本尚未保存，请整组保存并构建试玩查看动画。'))
                    studio.studio_moves.validate(studio, data['value'])
                    return self.reply(studio.studio_resources.record_resources(studio.ROOT, 'moves', data['id'], data['value']))
            if path == '/api/studio/trainer-preview':
                with LOCK:
                    old = studio.read_record('trainers', data['id'])['value']
                    if old is None:
                        studio.validate_new_trainer(data['id'], data['value'])
                    else:
                        studio.validate_record_value('trainers', old, data['value'])
                    return self.reply(studio.studio_resources.record_resources(studio.ROOT, 'trainers', data['id'], data['value']))
            if path == '/api/studio/map-palettes':
                with LOCK:
                    import studio_map_palettes
                    value = data['value']
                    overrides = studio_map_palettes.validate(studio_map_palettes.overrides(value))
                    if value.get('source_document'):
                        banks = preview(value['source_document'])['native_palettes']
                    else:
                        banks = studio_map_palettes.catalog(studio.studio_tilesets.info(studio, studio.map_info(data['id']), value))
                    return self.reply(dict(banks=banks, overrides=overrides))
            if path == '/api/studio/npc-options':
                with LOCK:
                    return self.reply(studio.studio_npcs.options(studio.ROOT, data.get('bundles', [])))
            if path == '/api/studio/events-preview':
                with LOCK:
                    return self.reply(dict(npcs=studio.studio_resources.npc_sprites(studio.ROOT, data['value'], data.get('bundles', []))))
            if path == '/api/studio/content-preview':
                with LOCK:
                    return self.reply(content.preview(data['plan'], data.get('context', {})))
            if path == '/api/studio/content-save':
                with LOCK:
                    if JOB['running']:
                        raise FileExistsError('正在构建，请完成后保存')
                    return self.reply(studio_pending_revisions.commit(studio, data.get('pending_records', []), lambda: content.save_batch(data['drafts'])))
            if path == '/api/studio/map-draft-thumbnail':
                with LOCK:
                    return self.reply(studio_regions.draft_thumbnail(data['id'], data.get('value'), data.get('events'), data.get('bundles', [])))
            if path == '/api/studio/map-capacity':
                with LOCK:
                    return self.reply(__import__('studio_material_capacity').read(studio, data['id'], data.get('value')))
            if path == '/api/studio/preview-mounts':
                with LOCK:
                    return self.reply(studio.preview_mounts(data['id'], data['value']))
            if path == '/api/studio/save-world-maps':
                with LOCK:
                    if JOB['running']:
                        raise FileExistsError('正在构建，请稍后保存地区大地图')
                    return self.reply(studio_pending_revisions.commit(studio, data.get('pending_records', []), lambda: studio_world_map.save(data['value'], data['revision'])))
            if path == '/api/studio/save-regions':
                with LOCK:
                    if JOB['running']:
                        raise FileExistsError('正在构建，请稍后保存区域')
                    return self.reply(studio_pending_revisions.commit(studio, data.get('pending_records', []), lambda: studio_regions.save(data['value'], data['revision'])))
            if path == '/api/studio/map-draft':
                value = data.get('value')
                name = data.get('id')
                import studio_cave_source
                if not isinstance(value, dict) or not studio_cave_source.independent(value.get('source_document')) or value['source_document']['id'] != 'cave:' + str(name) or value.get('template_map') != studio_cave_source.TEMPLATE:
                    raise ValueError('需要独立洞穴地图草稿')
                return self.reply(studio.read_map(studio_cave_source.TEMPLATE, value))
            if path == '/api/studio/create-map':
                with LOCK:
                    if JOB['running']:
                        raise FileExistsError('正在构建，请稍后新建地图')
                    return self.reply(studio.create_map(data['id'], data.get('template'), data['width'], data['height'], data.get('fill'), data.get('kind', 'tiles')))
            if path == '/api/studio/validate-asset':
                if 'revision' in data:
                    with LOCK:
                        return self.reply(studio_authoring.preview_asset_change(data['value'], data['revision'], data.get('operations')))
                return self.reply(dict(valid=bool(studio.studio_assets.validate(data['value']))))
            if path == '/api/studio/save-asset':
                with LOCK:
                    if JOB['running']:
                        raise FileExistsError('正在构建，请完成后保存')
                    return self.reply(studio_pending_revisions.commit(studio, data.get('pending_records', []), lambda: studio.studio_assets.save(ROOT, data['value'], data['revision'])))
            if path == '/api/studio/remove-asset':
                with LOCK:
                    if JOB['running']:
                        raise FileExistsError('正在构建，请完成后删除素材')
                    return self.reply(studio_asset_removal.remove(ROOT, data['id'], data['revision']))
            if path == '/api/studio/mount-asset':
                with LOCK:
                    return self.reply(studio.mount_asset(data['id'], data['value'], data['asset']))
            if path == '/api/studio/save-prefab':
                with LOCK:
                    result = studio.save_prefab(data['id'], data['name'], data['pattern'], data['revision'])
                return self.reply(result)
            if path in ('/api/studio/save-record', '/api/studio/save-map'):
                with LOCK:
                    if JOB['running']:
                        raise FileExistsError('正在构建，请完成后保存')
                    def write_record():
                        if path.endswith('save-map'):
                            if '_studio_map_shift' in data:
                                raise ValueError('整图位移请通过助手面板同时保存地图和事件')
                            revision = studio.save_map(data['id'], data['blocks'], data['revision'], data.get('width'), data.get('height'), data.get('extra'), data.get('border_fill'), data.get('source_document'), data.get('custom_tilesets'), border_pattern=data.get('border_pattern'), tileset_map=data.get('tileset_map'), tileset_revision=data.get('tileset_revision'), palette_overrides=data.get('palette_overrides', {}), material_trim=data.get('material_trim'))
                        else:
                            revision = studio.save_record(data['table'], data['id'], data['value'], data['revision'])
                        return dict(revision=revision)
                    return self.reply(studio_pending_revisions.commit(studio, data.get('pending_records', []), write_record))
            if path == '/api/editor/preview':
                with LOCK:
                    result = preview(data['document'])
                return self.reply(result)
            if path == '/api/editor/lab':
                with LOCK:
                    result = corner_lab(data['document'], data.get('shape', 'elbow'))
                return self.reply(result)
            if path == '/api/editor/repair-upper':
                doc = validate(data['document'])
                doc['upper'], _ = resolve_upper(cave_cells(doc), doc['upper'])
                return self.reply(dict(document=doc))
            if path == '/api/editor/terraces':
                doc = validate(data['document'])
                mask = terrace_footprint(cave_cells(doc))
                doc['upper'] = [''.join('1' if (x, y) in mask else '0' for x in range(doc['width'] * 2)) for y in range(doc['height'] * 2)]
                return self.reply(dict(document=doc))
            if path == '/api/editor/build':
                with LOCK:
                    if JOB['running']:
                        raise FileExistsError('已有构建正在运行')
                    JOB.update(running=True, phase='准备导出', error=None)
                    threading.Thread(target=build_game, daemon=True).start()
                return self.reply(dict(running=True))
            self.reply(dict(error='未知操作'), 404)
        except FileExistsError as e:
            self.reply(dict(error=str(e)), 409)
        except (ValueError, KeyError, TypeError, AssertionError) as e:
            self.reply(dict(error=str(e)), 400)
        except Exception as e:
            import traceback
            traceback.print_exc()
            self.reply(dict(error='预览失败：' + str(e)), 500)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest='command', required=True)
    server = sub.add_parser('serve')
    server.add_argument('--port', type=int, default=8080)
    sub.add_parser('export')
    for name in ('preview', 'validate'):
        p = sub.add_parser(name)
        p.add_argument('--input', type=Path, required=True)
        if name == 'preview':
            p.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    if args.command == 'serve':
        print(f'FireRed Studio: http://127.0.0.1:{args.port}/studio/', flush=True)
        ThreadingHTTPServer(('127.0.0.1', args.port), Handler).serve_forever()
    elif args.command == 'export':
        print('Exported', export_game_assets(), 'assets')
    else:
        doc = json.loads(args.input.read_text())
        validate(doc)
        if args.command == 'preview':
            result = preview(doc)
            args.output.parent.mkdir(parents=True, exist_ok=True)
            args.output.write_bytes(base64.b64decode(result['image'].split(',', 1)[1]))
            print(json.dumps({k: v for k, v in result.items() if k not in ('image', 'components')}, ensure_ascii=False))
        else:
            issues = diagnostics(doc)
            if issues:
                raise SystemExit('\n'.join(issues))
            preview(doc)
            print('Valid project:', doc['id'])


if __name__ == '__main__':
    main()
