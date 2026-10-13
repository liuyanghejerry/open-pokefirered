#!/usr/bin/env python3
"""Read game content and preview typed, reviewable Studio change sets."""
import argparse
import copy
import json
import subprocess
import sys
from pathlib import Path
import firered_studio as studio
import studio_assets

TOOLS={
 'record.patch':'target=table:id; args={path:[field,index,...],value:...}. Existing typed fields only.',
 'map.paint':'target=map name; args={brush:grass|path|pond|forest,points:[[x,y],...]} or {brush,rect:[left,top,right,bottom]}.',
 'map.resize':'target=map name; args={width,height,fill:raw_u16_block}. Events cannot be cropped.',
 'map.stamp':'target=map name; args={prefab:existing prefab name or mounted asset-id:prefab-id,x,y}.',
 'map.mount':'target=map name; args={asset:tileset id}. Mount a saved tileset or one created earlier in this proposal.',
 'cave.paint':'target=Johto_Azalea_SlowpokeWell_B1F; args={material:"#"|"~"|"."|","|":"|";"|"s"|"p"|"upper"|"erase-upper"|"prop:r"...,points or rect}. Upper coordinates are 8px; other coordinates 16px.',
 'cave.terraces':'target=cave map; args={repair:true|false}. Generate or repair supported upper terraces.',
 'assets.replace':'target=tileset id; args={value:complete version=1 indexed tileset}. May create a new tileset; use studio_assets.validate schema.',
 'image.generate':'target=descriptive draft name; args={prompt,kind:"ow"|"tile"|"reference",columns:1..16,rows:1..16,frame_width:8..128,frame_height:8..128}. Generates a draft only; user refines and accepts pixels.'}
SCHEMA={'type':'object','properties':{'summary':{'type':'string'},'operations':{'type':'array','items':{'type':'object','properties':{'tool':{'type':'string','enum':list(TOOLS)},'target':{'type':'string'},'args_json':{'type':'string'}},'required':['tool','target','args_json'],'additionalProperties':False}},'notes':{'type':'array','items':{'type':'string'}}},'required':['summary','operations','notes'],'additionalProperties':False}


def read_target(table,id):
    if table=='maps':
        data=studio.read_map(id)
        value={k:data[k] for k in ('width','height','blocks','extra','border_fill','custom_tilesets')}
        if data.get('authoring'):value['source_document']=data['authoring']['document']
        return dict(table=table,id=id,value=value,revision=data['revision'])
    if table=='assets':
        try:data=studio_assets.read(studio.ROOT,id)
        except ValueError:return dict(table=table,id=id,value=None,revision='new')
    else:data=studio.read_record(table,id)
    return dict(table=table,id=id,value=data['value'],revision=data['revision'])


def points(args,width,height):
    if 'rect' in args:
        rect=args['rect']
        if not isinstance(rect,list) or len(rect)!=4 or any(type(v) is not int for v in rect):raise ValueError('rect 需要四个整数')
        l,t,r,b=rect
        if not 0<=l<=r<width or not 0<=t<=b<height or (r-l+1)*(b-t+1)>16384:raise ValueError('矩形超出地图')
        return [[x,y] for y in range(t,b+1) for x in range(l,r+1)]
    result=args.get('points')
    if not isinstance(result,list) or len(result)>16384 or any(not isinstance(p,list) or len(p)!=2 or any(type(v) is not int for v in p) or not 0<=p[0]<width or not 0<=p[1]<height for p in result):raise ValueError('画笔坐标无效')
    return result


def node_edit(tool,value,info,args):
    script="""const fs=require('fs'),d=JSON.parse(fs.readFileSync(0,'utf8')),T=require('./firered/crates/firered-web/web/studio/terrain-tools.js'),M=require('./firered/crates/firered-web/web/studio/map-tools.js'),C=require('./firered/crates/firered-web/web/studio/cave-tools.js');
const p=new Set(['objects','warps','coord_events','bg_events'].flatMap(k=>(d.info.events[k]||[]).map(e=>e.y*d.value.width+e.x)));let out=d.value;
if(d.tool==='map.paint'){const brush=d.info.terrain.find(b=>b.id===d.args.brush);if(!brush)throw Error('Unknown terrain brush');out=T.paint(out,d.info,brush,d.args.points,p,true);}
if(d.tool==='map.resize')out=T.resize(out,d.args.width,d.args.height,d.args.fill,d.info.events);
if(d.tool==='map.stamp'){const prefab=d.info.prefabs.items.find(p=>p.name===d.args.prefab);if(!prefab)throw Error('Unknown prefab');M.stamp(out.blocks,{...d.info,width:out.width,height:out.height},prefab.pattern,d.args.x,d.args.y,{layer:'tiles',copyAttributes:true,protected:p});}
if(d.tool==='cave.paint'){for(const i of [317,227,87,46,296])p.add(i);for(const [x,y]of d.args.points)C.setCell(out.source_document,x,y,d.args.material,p);}
process.stdout.write(JSON.stringify(out));"""
    data=dict(tool=tool,value=value,info={k:info[k] for k in ('events','terrain','extra_start','custom_start','prefabs','width','height')},args=args)
    result=subprocess.run(['node','-e',script],input=json.dumps(data),text=True,capture_output=True,cwd=Path(__file__).resolve().parents[2],timeout=30)
    if result.returncode:raise ValueError('地图操作失败：'+result.stderr.splitlines()[0][:200])
    return json.loads(result.stdout)


def map_preview(id,value):
    from PIL import Image
    import base64,io
    w,h=value.get('width'),value.get('height');blocks=value.get('blocks')
    if any(type(n) is not int or not 1<=n<=255 for n in (w,h)) or w*h>16384 or not isinstance(blocks,list) or len(blocks)!=w*h:raise ValueError('地图草稿尺寸错误')
    atlas,valid=studio.atlas(studio.map_info(id),value.get('extra',[]),mounts=value.get('custom_tilesets',[]));valid=set(valid)
    if any(type(b) is not int or not 0<=b<=65535 or b&1023 not in valid for b in blocks):raise ValueError('地图草稿包含无效元瓦片')
    image=Image.new('RGBA',(w*16,h*16),(38,49,57,255))
    for i,b in enumerate(blocks):
        t=b&1023;x=t%16*16;y=t//16*16;tile=atlas.crop((x,y,x+16,y+16));image.alpha_composite(tile,(i%w*16,i//w*16))
    info=studio.read_map(id)
    for npc in sorted(info['npcs'],key=lambda n:n['y']):
        if npc.get('missing'):continue
        sprite=Image.open(io.BytesIO(base64.b64decode(npc['image'].split(',',1)[1]))).convert('RGBA');image.alpha_composite(sprite,(npc['x']*16,npc['y']*16+16-npc['height']))
    return studio.png(image)


def preview(plan,context=None):
    if not isinstance(plan,dict) or not isinstance(plan.get('operations'),list) or len(plan['operations'])>100:raise ValueError('修改方案最多 100 个操作')
    drafts={};images=[];warnings=[];context=context or {}
    local={}
    for d in context.get('drafts',[]):
        if isinstance(d,dict) and all(k in d for k in ('table','id','value','revision')):local[(d['table'],d['id'])]=d
    if all(k in context for k in ('table','id','value','revision')):local[(context['table'],context['id'])]=context
    for op in plan['operations']:
        tool=op.get('tool');target=op.get('target');args=json.loads(op.get('args_json','{}'))
        if tool not in TOOLS or not isinstance(target,str) or not isinstance(args,dict):raise ValueError('未知编辑工具或参数')
        if tool=='image.generate':
            from studio_images import validate_request
            images.append(validate_request(dict(args,name=target)));continue
        if tool=='record.patch':
            if ':' not in target:raise ValueError('记录目标使用 table:id')
            table,id=target.split(':',1)
        else:table,id=('assets' if tool=='assets.replace' else 'maps'),target
        key=(table,id)
        if key not in drafts:
            data=read_target(table,id);current=local.get(key)
            if current:
                if current['revision']!=data['revision']:raise FileExistsError(f'{table}:{id} 源版本已变化，请重新载入')
                data['value']=copy.deepcopy(current['value'])
            data['before']=copy.deepcopy(data['value']);drafts[key]=data
        data=drafts[key];value=data['value']
        if tool=='record.patch':
            path=args.get('path')
            if not isinstance(path,list) or not path or len(path)>20:raise ValueError('需要明确的字段路径')
            obj=value
            for k in path[:-1]:obj=obj[k]
            k=path[-1]
            if isinstance(obj,dict) and k not in obj:raise ValueError('不能新增未知字段')
            obj[k]=copy.deepcopy(args['value'])
            studio.validate_shape(data['before'],value);studio.validate_references(value)
        elif tool=='assets.replace':
            value=copy.deepcopy(args['value']);studio_assets.validate(value)
            if value['id']!=id:raise ValueError('素材集目标与标识不一致')
            data['value']=value
        else:
            info=studio.read_map(id)
            if tool=='map.mount':
                asset_id=args.get('asset')
                if not isinstance(asset_id,str):raise ValueError('需要素材集标识')
                asset=drafts.get(('assets',asset_id)) or local.get(('assets',asset_id)) or read_target('assets',asset_id)
                if not asset['value']:raise ValueError('未知素材集')
                data['value']=studio.mount_asset(id,value,asset_id,asset['value'])['value'];continue
            if value.get('custom_tilesets'):
                compiled=studio_assets.compile_mounts(studio.map_info(id),value.get('extra',[]),value['custom_tilesets']);info['custom_start']=compiled['start']
                for bundle in value['custom_tilesets']:
                    pack=next(p for p in compiled['packs'] if p['id']==bundle['id']);metas={m['id']:m for m in bundle['metatiles']}
                    for prefab in bundle['prefabs']:
                        cells=[None if c is None else pack['metatiles'][c]|(metas[c].get('collision',0)<<10)|(metas[c].get('elevation',0)<<12) for c in prefab['cells']]
                        info['prefabs']['items'].append(dict(name=bundle['id']+':'+prefab['id'],pattern=dict(width=prefab['width'],height=prefab['height'],cells=cells,fromMap=True)))
            if tool.startswith('cave.'):
                if not value.get('source_document'):raise ValueError('此地图没有洞穴源图层')
                doc=value['source_document']
                if tool=='cave.terraces':
                    from johto_editor_model import cave_cells
                    from johto_rock_terraces import resolve_upper,terrace_footprint
                    if args.get('repair'):doc['upper'],_=resolve_upper(cave_cells(doc),doc['upper'])
                    else:
                        mask=terrace_footprint(cave_cells(doc));doc['upper']=[''.join('1' if (x,y) in mask else '0' for x in range(doc['width']*2)) for y in range(doc['height']*2)]
                else:
                    material=args.get('material');allowed={m['value'] for m in info['authoring']['materials']}|{'~','erase-upper','prop:-'}
                    if material not in allowed:raise ValueError('未知洞穴素材')
                    scale=2 if 'upper' in material else 1;args['points']=points(args,doc['width']*scale,doc['height']*scale)
                    data['value']=node_edit(tool,value,info,args)
            else:
                if value.get('source_document'):raise ValueError('洞穴源地图请使用 cave 工具')
                if tool=='map.paint':args['points']=points(args,value['width'],value['height'])
                if tool=='map.resize' and (type(args.get('fill')) is not int or not 0<=args['fill']<=65535 or args['fill']&1023 not in info['valid']):raise ValueError('无效图外填充')
                if tool=='map.stamp':
                    for k in ('x','y'):
                        if type(args.get(k)) is not int:raise ValueError('放置位置需要整数')
                data['value']=node_edit(tool,value,info,args)
    for data in drafts.values():
        if data['table']=='maps' and data['value'].get('source_document'):
            import johto_editor_model as model
            p=model.preview(data['value']['source_document'])
            if p['errors']:raise ValueError('；'.join(p['errors']))
            warnings.extend(p.get('warnings',[]));data['image']=p['image'];data['before_image']=model.preview(data['before']['source_document'])['image']
        elif data['table']=='maps':
            data['before_image']=map_preview(data['id'],data['before']);data['image']=map_preview(data['id'],data['value'])
    return dict(summary=plan.get('summary',''),drafts=list(drafts.values()),images=images,notes=plan.get('notes',[])+warnings)


def save_batch(drafts):
    if not isinstance(drafts,list) or not 1<=len(drafts)<=100:raise ValueError('保存批次需要 1–100 个目标')
    backups={};keys=set()
    for d in drafts:
        key=(d['table'],d['id'])
        if key in keys:raise ValueError('批次目标重复')
        keys.add(key);fresh=read_target(*key)
        if fresh['revision']!=d['revision']:raise FileExistsError(f'{key[0]}:{key[1]} 已变化；整组未保存')
        if d['table']=='assets':paths=[studio_assets.path(studio.ROOT)]
        elif d['table']=='maps' or d['table']=='events' and (d['id'].startswith('Johto_') or studio.studio_layouts.entry(studio.ROOT,d['id'])):
            paths=[studio.studio_layouts.path(studio.ROOT)]
            if d['table']=='maps' and d['value'].get('source_document'):
                import johto_editor_model as model
                paths.append(model.project_path(d['value']['source_document']['id']))
        elif d['table']=='events':paths=[studio.map_info(d['id'])['events']]
        else:paths=[studio.table_root(d['table'])[0]]
        for p in paths:
            if p not in backups:backups[p]=p.read_bytes() if p.exists() else None
    try:
        for d in drafts:
            table,id,value=d['table'],d['id'],d['value'];expected=read_target(table,id)['revision']
            if table=='assets':studio_assets.save(studio.ROOT,value,expected)
            elif table=='maps':studio.save_map(id,value['blocks'],expected,value['width'],value['height'],value.get('extra'),value.get('border_fill'),value.get('source_document'),value.get('custom_tilesets'))
            else:studio.save_record(table,id,value,expected)
    except Exception:
        for p,raw in backups.items():
            if raw is None:p.unlink(missing_ok=True)
            else:
                tmp=p.with_suffix(p.suffix+'.rollback');tmp.write_bytes(raw);tmp.replace(p)
        raise
    return dict(saved=[dict(table=d['table'],id=d['id'],revision=read_target(d['table'],d['id'])['revision']) for d in drafts])


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('command',choices=['describe','catalog','records','read','preview']);p.add_argument('--table');p.add_argument('--id');p.add_argument('--input',type=Path);a=p.parse_args()
    if a.command=='describe':result=dict(tools=TOOLS,schema=SCHEMA)
    elif a.command=='catalog':result=studio.catalog()
    elif a.command=='records':result=studio.records(a.table)
    elif a.command=='read':result=read_target(a.table,a.id)
    else:result=preview(json.loads(a.input.read_text() if a.input else sys.stdin.read()))
    print(json.dumps(result,ensure_ascii=False))
if __name__=='__main__':main()
