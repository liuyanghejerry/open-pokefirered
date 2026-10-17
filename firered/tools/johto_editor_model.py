"""Validated authoring documents and previews; no game files written on preview."""
import base64
import hashlib
import io
import json
import re
import struct
from collections import deque
from pathlib import Path
from PIL import Image, ImageDraw
from johto_building_components import PART_SIZES, default_house_document, house_image
from johto_rock_terraces import terrace_footprint, resolve_upper
from johto_cave_catalog import FLOORS, PROPS, GROUND_NAMES

ROOT = Path(__file__).resolve().parents[1]
PROJECTS = {'slowpoke-well': ('呆呆兽之井 · B1F', 'cave'),
            'azalea-houses': ('桧皮镇 · 建筑组件', 'building')}
CELL_NAMES = {'.': 'FLOOR', '#': 'ROCK', '~': 'WATER', 'L': 'LADDER', **{c:'FLOOR_'+c for c in FLOORS if c!='.'}}


def project_path(project):
    if project not in PROJECTS: raise ValueError('未知项目')
    return ROOT / 'assets/johto/editor' / (project + '.json')


def default_cave_document():
    source = json.loads((ROOT / 'assets/johto/source_maps/azalea-crystal.json').read_text())['rooms']['SlowpokeWellB1F']
    cells = [row[:] for row in source['collision']]
    w, h = 20, 18
    outside = {(x, y) for y in range(h) for x in range(w)
               if (x in (0, w-1) or y in (0, h-1)) and cells[y][x] == 'FLOOR'}
    pending = list(outside)
    while pending:
        x, y = pending.pop()
        for nx, ny in ((x-1,y),(x+1,y),(x,y-1),(x,y+1)):
            if 0<=nx<w and 0<=ny<h and cells[ny][nx]=='FLOOR' and (nx,ny) not in outside:
                outside.add((nx,ny)); pending.append((nx,ny))
    for x, y in outside: cells[y][x] = 'ROCK'
    terrain = [''.join('.' if c == 'FLOOR' else '~' if c == 'WATER' else 'L' if c == 'LADDER' else '#' for c in row) for row in cells]
    upper = terrace_footprint(cells)
    return dict(version=1, id='slowpoke-well', kind='cave', width=w, height=h,
                terrain=terrain, upper=[''.join('1' if (x,y) in upper else '0' for x in range(w*2)) for y in range(h*2)],
                corner_mode='legacy')


def default_document(project):
    return default_cave_document() if project == 'slowpoke-well' else default_house_document()


def read_document(project):
    path = project_path(project)
    raw = path.read_bytes() if path.exists() else None
    return (json.loads(raw) if raw else default_document(project),
            hashlib.sha256(raw).hexdigest() if raw else 'new')


def cave_cells(doc):
    return [[CELL_NAMES[c] for c in row] for row in doc['terrain']]


def validate_cave(doc, *, fixed=True):
    """Shared grid validation; fixed Well anchors are a separate policy."""
    __import__('studio_map_palettes').validate(doc.get('palette_overrides',{}))
    from johto_cave_border import validate as validate_border
    validate_border(doc.get('border'))
    width,height=doc.get('width'),doc.get('height')
    minimum=(18,16) if fixed else (1,1)
    if type(width) is not int or type(height) is not int or not minimum[0]<=width<=255 or not minimum[1]<=height<=255 or width*height>16384:
        raise ValueError('井下尺寸需要宽 18–255、高 16–255，最多 16384 格；须保留出口和 NPC 锚点' if fixed else '洞穴宽高应为 1–255 格，最多 16384 格')
    for key,w,h,chars in [('terrain',width,height,''.join(CELL_NAMES)),('upper',width*2,height*2,'01')]:
        rows=doc.get(key)
        if not isinstance(rows,list) or len(rows)!=h or any(not isinstance(r,str) or len(r)!=w or set(r)-set(chars) for r in rows):
            raise ValueError(f'{key} 网格尺寸或内容无效')
    props=doc.get('props',['-'*doc['width']]*doc['height'])
    if not isinstance(props,list) or len(props)!=height or any(not isinstance(r,str) or len(r)!=width or set(r)-set('-'+''.join(PROPS)) for r in props):
        raise ValueError('岩石道具网格需要匹配地图尺寸并使用合法素材')
    if doc.get('corner_mode') not in ('legacy','native'): raise ValueError('未知转角规则')
    __import__('studio_cave_mounts').validate(doc)
    return doc


def validate(doc):
    if __import__('studio_cave_source').independent(doc):return __import__('studio_cave_source').validate(doc)
    if not isinstance(doc, dict) or doc.get('version') != 1: raise ValueError('需要 version=1 的地图项目')
    project = doc.get('id')
    if project in PROJECTS:
        if doc.get('kind') != PROJECTS[project][1]: raise ValueError('项目类型不匹配')
    elif doc.get('kind')!='cave' or not isinstance(project,str) or not re.fullmatch(r'[A-Za-z_][A-Za-z0-9_]{0,127}',project):
        raise ValueError('通用洞穴需要合法地图标识和 cave 类型')
    if doc['kind'] == 'cave':
        w,h=doc.get('width'),doc.get('height')
        if any(type(n) is not int or not 1<=n<=255 for n in (w,h)) or w*h>16384:raise ValueError('洞穴宽高需要 1–255，最多 16384 格')
        width,height=w,h
        for key,w,h,chars in [('terrain',width,height,''.join(CELL_NAMES)),('upper',width*2,height*2,'01')]:
            rows=doc.get(key)
            if not isinstance(rows,list) or len(rows)!=h or any(not isinstance(r,str) or len(r)!=w or set(r)-set(chars) for r in rows):
                raise ValueError(f'{key} 网格尺寸或内容无效')
        props=doc.get('props',['-'*width]*height)
        if not isinstance(props,list) or len(props)!=height or any(not isinstance(r,str) or len(r)!=width or set(r)-set('-'+''.join(PROPS)) for r in props):
            raise ValueError('岩石道具网格尺寸或素材无效')
        if doc.get('corner_mode') not in ('legacy','native'): raise ValueError('未知转角规则')
        validate_cave(doc,fixed=project=="slowpoke-well")
    else:
        if doc.get('style') not in ('legacy','components'): raise ValueError('未知建筑样式')
        pal=doc.get('palette')
        if not isinstance(pal,list) or len(pal)!=16: raise ValueError('建筑调色板需要 16 色')
        for c in pal:
            if not isinstance(c,str) or len(c)!=7 or c[0]!='#': raise ValueError('无效颜色')
            try: int(c[1:],16)
            except ValueError: raise ValueError('无效颜色')
        if type(doc.get('roof_course')) is not int or doc['roof_course'] not in (4,5,6): raise ValueError('瓦片行距应为 4–6 像素')
        if not isinstance(doc.get('parts'),dict) or set(doc['parts'])!=set(PART_SIZES): raise ValueError('缺少建筑组件')
        for name,(w,h) in PART_SIZES.items():
            rows=doc['parts'][name]
            if not isinstance(rows,list) or len(rows)!=h or any(not isinstance(r,str) or len(r)!=w or set(r)-set('0123456789abcdef') for r in rows):
                raise ValueError(f'{name} 组件需要 {w}×{h} 索引像素')
    return doc


def resize_cave(doc,width,height,fill='#',events=None,*,fixed=None):
    import copy
    if fixed is None:fixed=doc.get("id")=="slowpoke-well"
    check=validate
    check(doc)
    if doc['kind']!='cave':raise ValueError('仅洞穴支持此尺寸操作')
    minimum=(18,16) if fixed else (1,1)
    if type(width) is not int or type(height) is not int or not minimum[0]<=width<=255 or not minimum[1]<=height<=255 or width*height>16384:raise ValueError('尺寸会裁掉固定锚点或超出地图预算' if fixed else '洞穴宽高应为 1–255 格，最多 16384 格')
    if fill not in set(FLOORS)|{'#'}:raise ValueError('新增区域请选择岩层或地面')
    oldw,oldh=doc['width'],doc['height']
    for group in ('objects','warps','coord_events','bg_events'):
        for event in (events or {}).get(group,[]):
            x,y=event.get('x',-1),event.get('y',-1)
            if 0<=x<oldw and 0<=y<oldh and (x>=width or y>=height):raise ValueError(f'缩小会裁掉 {group} ({x},{y})')
    result=copy.deepcopy(doc);result.update(width=width,height=height)
    def grid(rows,w,h,c):return [''.join(rows[y][x] if y<len(rows) and x<len(rows[y]) else c for x in range(w)) for y in range(h)]
    result['terrain']=grid(doc['terrain'],width,height,fill)
    if 'props' in doc:result['props']=grid(doc['props'],width,height,'-')
    upper=terrace_footprint(cave_cells(result)) if fill=='#' else set()
    result['upper']=[''.join(doc['upper'][y][x] if y<oldh*2 and x<oldw*2 else '1' if (x,y) in upper else '0' for x in range(width*2)) for y in range(height*2)]
    check(result)
    issues=diagnostics(result,fixed=fixed)
    if issues:raise ValueError('；'.join(issues))
    cave_preview(result,fixed=fixed)
    return result


def source_layout(layout,doc):
    """Editor/event geometry follows semantic source even before game export."""
    if __import__('studio_cave_source').independent(doc):return __import__('studio_cave_source').geometry(layout,doc)
    oldw,oldh=layout['width'],layout['height'];w,h=doc['width'],doc['height']
    props=doc.get('props',['-'*w]*h);blocks=[]
    for y,row in enumerate(doc['terrain']):
        for x,cell in enumerate(row):
            old=layout['blocks'][y*oldw+x] if x<oldw and y<oldh else 0x3000
            blocked=cell not in set(FLOORS)|{'L'} or props[y][x]!='-' or (x,y)==(7,11)
            blocks.append((old&~0xC00)|(0xC00 if blocked else 0))
    for x,y,b in __import__('studio_cave_mounts').blocks(doc):blocks[y*w+x]=b
    return dict(layout,width=w,height=h,blocks=blocks,custom_tilesets=doc.get('custom_tilesets',[]))


def diagnostics(doc, *, fixed=None):
    if fixed is None:fixed=doc.get("id")=="slowpoke-well"
    errors=[]
    if doc['kind']=='cave':
        rows=doc['terrain'];props=doc.get('props',['-'*doc['width']]*doc['height'])
        if fixed and rows[15][17]!='L': errors.append('保留出口梯口 (17,15)')
        if fixed and rows[11][7] not in set(FLOORS)|{'L'}: errors.append('保留 B2F 岩石下的原梯口 (7,11)')
        for y,row in enumerate(doc['upper']):
            for x,c in enumerate(row):
                if c=='1' and rows[y//2][x//2]!='#':
                    errors.append(f'上层岩台 ({x},{y}) 下方不是岩层'); break
            if len(errors)>4: break
        for y,row in enumerate(props):
            for x,c in enumerate(row):
                if c!='-' and (rows[y][x] not in FLOORS or (fixed and (x,y) in ((17,15),(7,11),(7,4),(6,2),(16,14)))):
                    errors.append(f'道具 ({x},{y}) 需要普通地面，且不能覆盖入口或 NPC')
        if fixed:
            custom_blocked={(x,y) for x,y,b in __import__('studio_cave_mounts').blocks(doc) if b&0xC00}
            walk={(x,y) for y,row in enumerate(rows) for x,c in enumerate(row) if c in set(FLOORS)|{'L'} and props[y][x]=='-'}-{(7,11)}-custom_blocked
            reached={(17,15)}&walk; pending=deque(reached)
            while pending:
                x,y=pending.popleft()
                for p in ((x-1,y),(x+1,y),(x,y-1),(x,y+1)):
                    if p in walk and p not in reached: reached.add(p);pending.append(p)
            for x,y in [(7,4),(6,2),(16,14)]:
                if (x,y) not in walk or not any(p in reached for p in ((x-1,y),(x+1,y),(x,y-1),(x,y+1))):
                    errors.append(f'NPC ({x},{y}) 缺少可达的站位或调查位置')
    return list(dict.fromkeys(errors))


def png_url(im):
    buf=io.BytesIO();im.save(buf,format='PNG')
    return 'data:image/png;base64,'+base64.b64encode(buf.getvalue()).decode()


def render_metatiles(ts, blocks, over=False):
    result=Image.new('RGBA',(len(blocks[0])*16,len(blocks)*16))
    for y,row in enumerate(blocks):
        for x,mt in enumerate(row):
            mt &= 1023
            import struct
            entries=ts.extra[mt-640] if mt>=640 else struct.unpack_from('<8H',ts.primary,mt*16)
            attr=ts.attrs[mt-640] if mt>=640 else struct.unpack_from('<I',ts.attributes,mt*4)[0]
            if over and (attr>>29)&3==1:continue
            for q,e in enumerate(entries):
                if over and q<4:continue
                pixels=ts.tile_pixels(e);bank=e>>12
                for py in range(8):
                    for px in range(8):
                        ink=pixels[py*8+px]
                        if ink:
                            off=(bank*16+ink)*4
                            result.putpixel((x*16+q%2*8+px,y*16+(q%4)//2*8+py),tuple(ts.pal[off:off+4]))
    return result


def indexed_rgba(im,palette):
    im=im.copy();im.putpalette([int(c[i:i+2],16) for c in palette for i in (1,3,5)])
    im.info['transparency']=0
    return im.convert('RGBA')


def new_cave_document(map_id,width,height):
    if any(type(n) is not int or not 1<=n<=255 for n in (width,height)) or width*height>16384:
        raise ValueError('洞穴宽高需要 1–255，最多 16384 格')
    doc=dict(version=1,id=map_id,kind='cave',width=width,height=height,
             terrain=['.'*width for _ in range(height)],upper=['0'*(width*2) for _ in range(height*2)],
             props=['-'*width for _ in range(height)],corner_mode='native')
    return validate(doc)


def _compile_collision_cave(doc,ts=None):
    """Pure common source compiler; visual preview and game export use the same cells."""
    validate(doc)
    if doc['kind']!='cave':raise ValueError('需要洞穴源文档')
    from build_johto_maps import Tileset
    from johto_cave_art import cave_materials
    ts=Tileset() if ts is None else ts;cells=cave_cells(doc);props=doc.get('props',['-'*doc['width']]*doc['height'])
    try:art=cave_materials(ts,cells,doc['upper'],doc['corner_mode'],props)
    except AssertionError as e:raise ValueError(str(e)) from e
    blocks=[]
    for y,row in enumerate(cells):
        blocks.append([(art['ladder'] if c=='LADDER' else art['blocks'][y][x]) |
                       (0xC00 if c not in GROUND_NAMES|{'LADDER'} or props[y][x]!='-' else 0)
                       for x,c in enumerate(row)])
    if doc['id']=='slowpoke-well':
        blocks[15][17]=art['ladder'];blocks[11][7]=art['boulder']|0xC00
    return ts,art,blocks


def compile_cave_assets(doc):
    """Return a complete, deterministic tileset and collision grid without writing files."""
    problems=diagnostics(validate(doc))
    if problems:raise ValueError('；'.join(problems))
    ts,art,blocks=compile_cave(doc)
    return dict(width=doc['width'],height=doc['height'],border_fill=art['void']|0xC00,
                files={'map.bin':b''.join(struct.pack('<H',v) for row in blocks for v in row),
                       'tiles.bin':bytes(ts.tiles),'palettes.bin':bytes(ts.pal),
                       'metatiles_primary.bin':bytes(ts.primary),'attributes_primary.bin':bytes(ts.attributes),
                       'metatiles_secondary.bin':b''.join(struct.pack('<8H',*row) for row in ts.extra),
                       'attributes_secondary.bin':b''.join(struct.pack('<I',v) for v in ts.attrs)})
def _compile_source_cave(doc, *, fixed=True):
    """Compile semantic base art and border into a local tileset; no writes."""
    validate_cave(doc,fixed=fixed)
    from build_johto_maps import Tileset
    from johto_cave_art import cave_materials
    ts=Tileset()
    try: art=cave_materials(ts,cave_cells(doc),doc['upper'],doc['corner_mode'],doc.get('props'))
    except AssertionError as e: raise ValueError(str(e)) from e
    blocks=art['blocks']
    if fixed:
        blocks[15][17]=art['ladder'];blocks[11][7]=art['boulder']
    else:
        for y,row in enumerate(doc['terrain']):
            for x,c in enumerate(row):
                if c=='L':blocks[y][x]=art['ladder']
    from johto_cave_border import compile_pattern
    border=compile_pattern(ts,doc.get('border'))
    return ts,art,border


def cave_preview(doc, *, fixed=True):
    ts,art,border=compile_cave(doc,fixed=fixed)
    blocks=art['blocks'];issues=diagnostics(doc,fixed=fixed)
    import studio_map_palettes,studio_cave_mounts
    native_palettes=studio_map_palettes.catalog(studio_cave_mounts.ts_info(ts))
    ts.pal[:]=studio_map_palettes.raw(studio_map_palettes.info(studio_cave_mounts.ts_info(ts),{'palette_overrides':doc.get('palette_overrides',{})}))
    im=render_metatiles(ts,blocks)
    border_image=png_url(render_metatiles(ts,[[v&1023 for v in row] for row in border])) if border else None
    im,custom=__import__('studio_cave_mounts').render(ts,doc,im)
    visible=[list(row)for row in blocks]
    for c in (custom or {}).get('source_overlays',[]):visible[c['y']][c['x']]=c['block']&1023
    foreground_image=png_url(render_metatiles(ts,visible,over=True))
    _,removed=resolve_upper(cave_cells(doc),doc['upper']) if doc['corner_mode']=='native' else (None,[])
    return dict(image=png_url(im),native_palettes=native_palettes,foreground_image=foreground_image,custom=custom,border_image=border_image,width=im.width,height=im.height,errors=issues,
                warnings=[f'{len(removed)} 个上层网格未对齐完整 16px 岩壁组件，或缺少退台空间；预览/导出已略去，可点击修整确认。'] if removed else [],
                adjusted=removed,
                tiles=len(ts.tiles)//64,metatiles=len(ts.extra),
                anchors=[dict(x=17,y=15,label='出口'),dict(x=7,y=11,label='B2F'),
                         dict(x=7,y=4,label='呆呆兽'),dict(x=6,y=2,label='呆呆兽'),dict(x=16,y=14,label='NPC')] if fixed else [])


def preview(doc):
    validate(doc)
    issues=diagnostics(doc)
    if doc['kind']=='cave':
        return cave_preview(doc,fixed=doc.get('id')=='slowpoke-well')
    from johto_azalea_art import legacy_town_house
    im=Image.new('RGBA',(240,112),(105,192,164,255))
    draw=ImageDraw.Draw(im);draw.rectangle((0,76,239,111),fill=(222,230,211,255))
    for i,(height,door,kind) in enumerate([(3,1,'kiln'),(4,2,'kurt'),(3,1,'gate')]):
        if doc['style']=='components': part=indexed_rgba(house_image(doc,height,door,kind),doc['palette'])
        else:
            class Capture:
                def __init__(self): self.palette=['#000000']*16
                def color(self,bank,index,rgb): self.palette[index]='#'+''.join(f'{c:02x}' for c in rgb)
                def picture(self,im,bank,covered_from=None): self.im=im;return [[0]*4 for _ in range(im.height//16)]
                def door(self,im,bank,bottom): return bottom
            cap=Capture();legacy_town_house(cap,height,door,kind);part=indexed_rgba(cap.im,cap.palette)
        im.alpha_composite(part,(i*80+8,76-height*16))
    player=Image.frombytes('RGBA',(144,32),(ROOT/'assets/sprites/player.bin').read_bytes()).crop((0,0,16,32))
    for x in (32,112,192): im.alpha_composite(player,(x,77))
    return dict(image=png_url(im),width=im.width,height=im.height,errors=issues,
                components={name:png_url(indexed_rgba(__import__('johto_building_components').decode(rows),doc['palette'])) for name,rows in doc['parts'].items()})


def save_document(doc,revision):
    validate(doc)
    issues=diagnostics(doc)
    if issues: raise ValueError('；'.join(issues))
    preview(doc)  # Check material budgets before touching the editable source.
    path=project_path(doc['id']);_,current=read_document(doc['id'])
    if current!=revision: raise FileExistsError('项目已被其他窗口修改，请重新载入或先导出草稿')
    if doc['id']=='slowpoke-well':
        import firered_studio as studio
        import studio_layouts
        name='Johto_Azalea_SlowpokeWell_B1F'
        # The old source editor keeps its revision check, then joins the same
        # source/compiled-map transaction once the map has been migrated.
        if studio_layouts.entry(studio.ROOT,name) and studio_layouts.entry(studio.ROOT,name).get('cave_assets'):
            current=studio.read_map(name)
            studio.save_map(name,current['blocks'],current['revision'],doc['width'],doc['height'],source_document=doc)
            return read_document(doc['id'])[1]
    path.parent.mkdir(parents=True,exist_ok=True)
    raw=(json.dumps(doc,ensure_ascii=False,indent=2)+'\n').encode()
    temp=path.with_suffix('.json.tmp');temp.write_bytes(raw);temp.replace(path)
    return hashlib.sha256(raw).hexdigest()


LAB_SHAPES = ('elbow','tee','steps','diagonal','hole','edge','thin')


def lab_cells(shape):
    if shape not in LAB_SHAPES:raise ValueError('未知转角样板')
    points=set()
    for y in range(10):
        for x in range(10):
            if shape=='elbow':solid=1<=x<9 and 1<=y<9 and (x<5 or y<5)
            elif shape=='tee':solid=1<=x<9 and 1<=y<4 or 3<=x<7 and 3<=y<9
            elif shape=='steps':solid=1<=y<9 and 1<=x<min(9,3+y)
            elif shape=='diagonal':solid=1<=x<5 and 1<=y<5 or 5<=x<9 and 5<=y<9
            elif shape=='hole':solid=1<=x<9 and 1<=y<9 and not (4<=x<6 and 4<=y<6)
            elif shape=='edge':solid=x<7 and y<8 and (x<3 or y<4)
            else:solid=1<=x<9 and y==3 or x==5 and 1<=y<9
            if solid:points.add((x,y))
    return [['ROCK' if (x,y) in points else 'FLOOR' for x in range(10)] for y in range(10)]


def corner_lab(doc,shape='elbow'):
    """Compare both layers over rotations, pinches, holes and map boundaries."""
    validate(doc)
    if doc['kind']!='cave':raise ValueError('转角样板仅适用于洞穴')
    from build_johto_maps import Tileset
    from johto_cave_art import cave_materials
    board=Image.new('RGBA',(320,704),(20,27,31,255));draw=ImageDraw.Draw(board)
    cells=lab_cells(shape)
    for turn in range(4):
        if turn:cells=[list(row) for row in zip(*cells[::-1])]
        for col,mask in enumerate((['0'*20]*20,None)):
            ts=Tileset();art=cave_materials(ts,cells,mask,doc['corner_mode'])
            board.alpha_composite(render_metatiles(ts,art['blocks']),(col*160,turn*176+16))
            draw.text((col*160+4,turn*176+3),f"{turn*90} DEG | {'BASE' if col==0 else 'BASE + UPPER'}",fill='white')
    return dict(image=png_url(board),width=board.width,height=board.height,errors=diagnostics(doc))


def material_catalog(*,independent=False):
    from build_johto_maps import Tileset
    from johto_cave_art import cave_materials
    result=[]
    for key,(label,_) in FLOORS.items():
        ts=Tileset();art=cave_materials(ts,[[CELL_NAMES[key]]])
        result.append(dict(value=key,label=label,group='地面',image=png_url(render_metatiles(ts,art['blocks']))))
    for key,(label,_) in PROPS.items():
        ts=Tileset();art=cave_materials(ts,[['FLOOR']],props=[key])
        result.append(dict(value='prop:'+key,label=label,group='岩石道具',image=png_url(render_metatiles(ts,art['blocks']))))
    for key,label in [('#','基层岩台'),('upper','上层岩台')]:
        cells=[['ROCK' if 1<=x<8 and 1<=y<8 else 'FLOOR' for x in range(9)] for y in range(9)]
        ts=Tileset();mask=None if key=='upper' else ['0'*18]*18
        art=cave_materials(ts,cells,mask,'native')
        result.append(dict(value=key,label=label,group='岩层',image=png_url(render_metatiles(ts,art['blocks']))))
    if independent:
        ts=Tileset();art=cave_materials(ts,[['LADDER']])
        result.append(dict(value='L',label='洞穴梯子',group='出入口',image=png_url(render_metatiles(ts,[[art['ladder']]]))))
    return result


def compile_cave(doc, ts=None, *, fixed=None):
    if fixed is not None:
        if ts is not None:raise ValueError('Source cave export owns its tileset')
        return _compile_source_cave(doc,fixed=fixed)
    return _compile_collision_cave(doc,ts)
