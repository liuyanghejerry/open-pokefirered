#!/usr/bin/env python3
"""Local MVP map editor and the same validated authoring workflow for CLI use."""
import argparse
import base64
import json
import subprocess
import threading
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlparse, parse_qs
from johto_editor_model import (ROOT, PROJECTS, read_document, save_document, validate,
                                diagnostics, preview, cave_cells, project_path, corner_lab, material_catalog)
from johto_rock_terraces import terrace_footprint, resolve_upper
import firered_studio as studio
import studio_assistant as assistant
import studio_content_tools as content
import studio_images
import studio_regions
import studio_world_map

WEB = ROOT / 'crates/firered-web'
LOCK = threading.RLock()
assistant.CONTENT_LOCK = LOCK
JOB = dict(running=False, phase='尚未构建', error=None)


def export_game_assets():
    """Validate the complete tileset budget before writing any game assets."""
    studio_world_map.validate(studio_world_map.read()["value"])
    import build_johto_maps as compiler
    pending = {}
    for project in PROJECTS:
        doc,_=read_document(project);validate(doc)
        issues=diagnostics(doc)
        if issues: raise ValueError('；'.join(issues))
    writer=compiler.write_asset
    compiler.NAMES.clear();compiler.BORDER_SIZES.clear();compiler.MAP_WRITES.clear()
    try:
        compiler.write_asset=lambda path,data:pending.__setitem__(path,data)
        compiler.build()
    finally:
        compiler.write_asset=writer
    for name,layer in studio.studio_layouts.document(ROOT)['maps'].items():
        if layer.get('source_project'):continue
        info=studio.map_info(name)
        raw=b''.join(pending.get(info[k],info[k].read_bytes()) for k in ('tiles','palettes','metatiles_primary','metatiles_secondary','attributes_primary','attributes_secondary'))
        if studio.revision(raw)!=layer['tileset']: raise ValueError(name+' 的生成素材集已变化；请迁移已保存的编辑图层后再构建')
    for path,data in pending.items():
        path.parent.mkdir(parents=True,exist_ok=True)
        temp=path.with_suffix(path.suffix+'.editor-tmp')
        temp.write_bytes(data);temp.replace(path)
    return len(pending)


def build_game():
    try:
        steps=[('导出地图与组件',[__import__('sys').executable,__file__,'export']),
               ('构建本地试玩',['make','-C',str(WEB),'debug'])]
        log=Path('/tmp/johto-map-editor-build.log')
        with log.open('w') as out:
            for phase,cmd in steps:
                with LOCK:JOB.update(phase=phase)
                subprocess.run(cmd,cwd=ROOT,stdout=out,stderr=subprocess.STDOUT,check=True)
        with LOCK:JOB.update(running=False,phase='试玩已更新',error=None)
    except Exception as e:
        detail=Path('/tmp/johto-map-editor-build.log').read_text()[-2500:]
        with LOCK:JOB.update(running=False,phase='构建失败',error=f'{e}\n{detail}')


class Handler(SimpleHTTPRequestHandler):
    def __init__(self,*args,**kwargs): super().__init__(*args,directory=str(WEB/'web/pkg'),**kwargs)

    def end_headers(self):
        self.send_header('Cache-Control','no-store')
        self.send_header('X-Content-Type-Options','nosniff')
        super().end_headers()

    def reply(self,data,status=200):
        raw=json.dumps(data,ensure_ascii=False).encode()
        self.send_response(status);self.send_header('Content-Type','application/json; charset=utf-8')
        self.send_header('Content-Length',str(len(raw)));self.end_headers();self.wfile.write(raw)

    def do_GET(self):
        url=urlparse(self.path);query=parse_qs(url.query)
        try:
            if url.path.startswith('/api/studio/'):
                with LOCK:
                    if url.path=='/api/studio/world-maps':return self.reply(studio_world_map.read())
                    if url.path=='/api/studio/regions':return self.reply(studio_regions.read())
                    if url.path=='/api/studio/map-thumbnail':
                        id=query.get('id',[''])[0];return self.reply(dict(image=studio_regions.thumbnail(id)))
                    if url.path=='/api/studio/assistant-status':return self.reply(assistant.status())
                    if url.path=='/api/studio/assistant-job':return self.reply(assistant.get(query.get('id',[''])[0]))
                    if url.path=='/api/studio/image-drafts':return self.reply(studio_images.drafts(ROOT))
                    if url.path=='/api/studio/image-draft':return self.reply(studio_images.read(ROOT,query.get('id',[''])[0]))
                    if url.path=='/api/studio/content':return self.reply(content.read_target(query.get('table',[''])[0],query.get('id',[''])[0]))
                    if url.path=='/api/studio/assets':return self.reply(dict(tilesets=[dict(id=b['id'],name=b['name']) for b in studio.studio_assets.library(ROOT)['tilesets']]))
                    if url.path=='/api/studio/asset':return self.reply(studio.studio_assets.read(ROOT,query.get('id',[''])[0]))
                    if url.path=='/api/studio/context':return self.reply(studio.studio_links.context(studio,query.get('id',[''])[0],query.get('group',['objects'])[0],int(query.get('index',['0'])[0])))
                    if url.path=='/api/studio/catalog':return self.reply(studio.catalog())
                    if url.path=='/api/studio/records':return self.reply(studio.records(query.get('table',[''])[0]))
                    if url.path=='/api/studio/record':return self.reply(studio.read_record(query.get('table',[''])[0],query.get('id',[''])[0]))
                    if url.path=='/api/studio/map':return self.reply(studio.read_map(query.get('id',[''])[0]))
                return self.reply(dict(error='未知编辑接口'),404)
            if url.path=='/studio' or url.path.startswith('/studio/'):
                name=url.path.removeprefix('/studio').lstrip('/') or 'index.html'
                allowed={'index.html':'text/html; charset=utf-8','studio.js':'text/javascript; charset=utf-8','related.js':'text/javascript; charset=utf-8','terrain-tools.js':'text/javascript; charset=utf-8','cave-tools.js':'text/javascript; charset=utf-8','pixel-tools.js':'text/javascript; charset=utf-8','assistant.js':'text/javascript; charset=utf-8','region-editor.js':'text/javascript; charset=utf-8','map-tools.js':'text/javascript; charset=utf-8','studio.css':'text/css; charset=utf-8'}
                if name not in allowed:self.send_error(404);return
                raw=(WEB/'web/studio'/name).read_bytes()
                self.send_response(200);self.send_header('Content-Type',allowed[name]);self.send_header('Content-Length',str(len(raw)))
                self.end_headers();return self.wfile.write(raw)
            if url.path=='/api/editor/materials':
                with LOCK:return self.reply(dict(materials=material_catalog()))
            if url.path=='/api/editor/projects':
                return self.reply(dict(projects=[dict(id=k,label=v[0],kind=v[1]) for k,v in PROJECTS.items()]))
            if url.path=='/api/editor/document':
                with LOCK:doc,revision=read_document(query.get('id',['slowpoke-well'])[0])
                return self.reply(dict(document=doc,revision=revision))
            if url.path=='/api/editor/job':
                with LOCK:return self.reply(JOB)
            if url.path=='/api/editor/reference':
                refs={'house':ROOT/'assets/johto/source_art/azalea-house-concept-v1.png',
                      'cave':ROOT/'docs/references/johto/gen3-cave-tiering-reference.png'}
                path=refs.get(query.get('id',[''])[0])
                if path is None:raise ValueError('未知参考图')
                raw=path.read_bytes();self.send_response(200);self.send_header('Content-Type','image/png')
                self.send_header('Content-Length',str(len(raw)));self.end_headers();return self.wfile.write(raw)
            # Editor source is served directly, so editing its UI needs no WASM build.
            if url.path=='/editor' or url.path.startswith('/editor/'):
                name=url.path.removeprefix('/editor').lstrip('/') or 'index.html'
                allowed={'index.html':'text/html; charset=utf-8','editor.js':'text/javascript; charset=utf-8','editor.css':'text/css; charset=utf-8'}
                if name not in allowed:self.send_error(404);return
                raw=(WEB/'web/editor'/name).read_bytes()
                self.send_response(200);self.send_header('Content-Type',allowed[name]);self.send_header('Content-Length',str(len(raw)))
                self.end_headers();return self.wfile.write(raw)
            return super().do_GET()
        except (ValueError,KeyError) as e:self.reply(dict(error=str(e)),400)

    def do_POST(self):
        try:
            host=self.headers.get('Host','')
            if host.split(':')[0] not in ('127.0.0.1','localhost'):return self.reply(dict(error='仅允许本机请求'),403)
            if self.headers.get('Origin') not in (None,'http://'+host):return self.reply(dict(error='跨站请求被拒绝'),403)
            if self.headers.get_content_type()!='application/json':raise ValueError('需要 JSON 请求')
            size=int(self.headers.get('Content-Length','0'))
            if not 0<size<=(4194304 if urlparse(self.path).path.startswith('/api/studio/') else 262144):raise ValueError('请求过大或为空')
            data=json.loads(self.rfile.read(size));path=urlparse(self.path).path
            if path=='/api/studio/assistant-start':return self.reply(assistant.start(data['prompt'],data.get('context',{}),data.get('history',[])))
            if path=='/api/studio/assistant-cancel':return self.reply(assistant.cancel(data['id']))
            if path=='/api/studio/image-generate':return self.reply(assistant.start_images(data['requests']))
            if path=='/api/studio/content-preview':
                with LOCK:return self.reply(content.preview(data['plan'],data.get('context',{})))
            if path=='/api/studio/content-save':
                with LOCK:
                    if JOB['running']:raise FileExistsError('正在构建，请完成后保存')
                    return self.reply(content.save_batch(data['drafts']))
            if path=='/api/studio/preview-mounts':
                with LOCK:return self.reply(studio.preview_mounts(data['id'],data['value']))
            if path=='/api/studio/save-world-maps':
                with LOCK:
                    if JOB['running']:raise FileExistsError('正在构建，请稍后保存地区大地图')
                    return self.reply(studio_world_map.save(data['value'],data['revision']))
            if path=='/api/studio/save-regions':
                with LOCK:
                    if JOB['running']:raise FileExistsError('正在构建，请稍后保存区域')
                    return self.reply(studio_regions.save(data['value'],data['revision']))
            if path=='/api/studio/create-map':
                with LOCK:
                    if JOB['running']:raise FileExistsError('正在构建，请稍后新建地图')
                    return self.reply(studio.create_map(data['id'],data['template'],data['width'],data['height'],data['fill']))
            if path=='/api/studio/validate-asset':
                return self.reply(dict(valid=bool(studio.studio_assets.validate(data['value']))))
            if path=='/api/studio/save-asset':
                with LOCK:
                    if JOB['running']:raise FileExistsError('正在构建，请完成后保存')
                    return self.reply(studio.studio_assets.save(ROOT,data['value'],data['revision']))
            if path=='/api/studio/mount-asset':
                with LOCK:return self.reply(studio.mount_asset(data['id'],data['value'],data['asset']))
            if path=='/api/studio/save-prefab':
                with LOCK: result=studio.save_prefab(data['id'],data['name'],data['pattern'],data['revision'])
                return self.reply(result)
            if path in ('/api/studio/save-record','/api/studio/save-map'):
                with LOCK:
                    if JOB['running']:raise FileExistsError('正在构建，请完成后保存')
                    if path.endswith('save-map'):
                        revision=studio.save_map(data['id'],data['blocks'],data['revision'],data.get('width'),data.get('height'),data.get('extra'),data.get('border_fill'),data.get('source_document'),data.get('custom_tilesets'))
                    else:
                        revision=studio.save_record(data['table'],data['id'],data['value'],data['revision'])
                return self.reply(dict(revision=revision))
            if path=='/api/editor/preview':
                with LOCK:result=preview(data['document'])
                return self.reply(result)
            if path=='/api/editor/lab':
                with LOCK:result=corner_lab(data['document'],data.get('shape','elbow'))
                return self.reply(result)
            if path=='/api/editor/repair-upper':
                doc=validate(data['document'])
                if doc['kind']!='cave':raise ValueError('岩台修整仅适用于洞穴')
                doc['upper'],_=resolve_upper(cave_cells(doc),doc['upper'])
                return self.reply(dict(document=doc))
            if path=='/api/editor/terraces':
                doc=validate(data['document'])
                if doc['kind']!='cave':raise ValueError('岩层生成仅适用于洞穴')
                mask=terrace_footprint(cave_cells(doc))
                doc['upper']=[''.join('1' if (x,y) in mask else '0' for x in range(40)) for y in range(36)]
                return self.reply(dict(document=doc))
            if path=='/api/editor/save':
                with LOCK:
                    if JOB['running']:raise FileExistsError('正在构建，请完成后保存')
                    revision=save_document(data['document'],data['revision'])
                return self.reply(dict(revision=revision))
            if path=='/api/editor/build':
                with LOCK:
                    if JOB['running']:raise FileExistsError('已有构建正在运行')
                    JOB.update(running=True,phase='准备导出',error=None)
                    threading.Thread(target=build_game,daemon=True).start()
                return self.reply(dict(running=True))
            self.reply(dict(error='未知操作'),404)
        except FileExistsError as e:self.reply(dict(error=str(e)),409)
        except (ValueError,KeyError,TypeError,AssertionError) as e:self.reply(dict(error=str(e)),400)
        except Exception as e:
            import traceback;traceback.print_exc()
            self.reply(dict(error='预览失败：'+str(e)),500)


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    sub=parser.add_subparsers(dest='command',required=True)
    server=sub.add_parser('serve');server.add_argument('--port',type=int,default=8080)
    sub.add_parser('init');sub.add_parser('export')
    for name in ('preview','import','validate'):
        p=sub.add_parser(name);p.add_argument('--input',type=Path,required=True)
        if name=='preview':p.add_argument('--output',type=Path,required=True)
    args=parser.parse_args()
    if args.command=='serve':
        print(f'MVP + map editor: http://127.0.0.1:{args.port}/editor/',flush=True)
        ThreadingHTTPServer(('127.0.0.1',args.port),Handler).serve_forever()
    elif args.command=='init':
        for project in PROJECTS:
            if not project_path(project).exists():
                doc,revision=read_document(project);save_document(doc,revision)
                print('Initialized',project)
    elif args.command=='export':print('Exported',export_game_assets(),'assets')
    else:
        doc=json.loads(args.input.read_text());validate(doc)
        if args.command=='preview':
            result=preview(doc);args.output.parent.mkdir(parents=True,exist_ok=True)
            args.output.write_bytes(base64.b64decode(result['image'].split(',',1)[1]))
            print(json.dumps({k:v for k,v in result.items() if k not in ('image','components')},ensure_ascii=False))
        elif args.command=='import':
            _,revision=read_document(doc['id']);print(save_document(doc,revision))
        else:
            issues=diagnostics(doc)
            if issues:raise SystemExit('\n'.join(issues))
            preview(doc);print('Valid project:',doc['id'])


if __name__=='__main__':main()
