"""ImageGen draft artifacts; originals never become final game sprites implicitly."""
import base64
import io
import json
import os
import time
import uuid
import hashlib
from urllib.request import Request,urlopen
from urllib.error import HTTPError
from PIL import Image


def configured():return bool(os.environ.get('OPENAI_API_KEY'))
def model():return os.environ.get('FIRERED_IMAGE_MODEL','gpt-image-2.5-flare')
def validate_request(value):
    if not isinstance(value,dict):raise ValueError('无效图像草稿请求')
    result={k:value.get(k,default) for k,default in [('name','图像草稿'),('prompt',''),('kind','ow'),('columns',3),('rows',3),('frame_width',16),('frame_height',32)]}
    if not isinstance(result['name'],str) or not 1<=len(result['name'])<=80:raise ValueError('草稿名称最长 80 字符')
    if not isinstance(result['prompt'],str) or not 1<=len(result['prompt'])<=12000:raise ValueError('需要 1–12000 字的图像描述')
    if result['kind'] not in ('ow','tile','reference'):raise ValueError('未知草稿类型')
    for key,lo,hi in [('columns',1,16),('rows',1,16),('frame_width',8,128),('frame_height',8,128)]:
        if type(result[key]) is not int or not lo<=result[key]<=hi:raise ValueError('帧网格或目标像素尺寸无效')
    if result['columns']*result['rows']>64:raise ValueError('草稿最多 64 帧')
    return result

def folder(root):return root/'assets/editor/image-drafts'
def drafts(root):
    result=[]
    for p in sorted(folder(root).glob('*.json'),reverse=True):
        d=json.loads(p.read_text());result.append(d)
    return result

def read(root,id):
    if not isinstance(id,str) or len(id)!=32 or any(c not in '0123456789abcdef' for c in id):raise ValueError('无效图像草稿标识')
    p=folder(root)/(id+'.json')
    if not p.exists():raise ValueError('未知图像草稿')
    d=json.loads(p.read_text());d['image']='data:image/png;base64,'+base64.b64encode((folder(root)/(id+'.png')).read_bytes()).decode();return d

def import_draft(root,raw,request,provider='manual',model_name=None):
    """Publish a validated PNG to the shared draft library without changing assets."""
    request=validate_request(request)
    if provider not in ('manual','codex-imagegen','openai-images'):raise ValueError('未知图像来源')
    if model_name is not None and (not isinstance(model_name,str) or not 1<=len(model_name)<=128):raise ValueError('无效模型名称')
    if not isinstance(raw,bytes) or len(raw)>40*1024*1024:raise ValueError('PNG 草稿最大 40 MiB')
    try:
        with Image.open(io.BytesIO(raw)) as image:
            if image.format!='PNG' or getattr(image,'n_frames',1)!=1:raise ValueError('需要静态 PNG 草稿')
            if image.width*image.height>16_777_216:raise ValueError('图像过大')
            width,height=image.size
            image.verify()
        with Image.open(io.BytesIO(raw)) as image:image.load()
    except (OSError,Image.DecompressionBombError) as e:raise ValueError('PNG 图像无效') from e
    id=uuid.uuid4().hex
    meta=dict(id=id,**request,provider=provider,model=model_name,created=int(time.time()),status='draft',width=width,height=height,sha256=hashlib.sha256(raw).hexdigest())
    directory=folder(root);directory.mkdir(parents=True,exist_ok=True)
    png_path=directory/(id+'.png');meta_path=directory/(id+'.json');pending=directory/(id+'.pending')
    try:
        png_path.write_bytes(raw)
        pending.write_text(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
        pending.replace(meta_path)
    except Exception:
        for path in (png_path,meta_path,pending):path.unlink(missing_ok=True)
        raise
    return read(root,id)

def generation_prompt(request):
    instruction='Create a pixel-art production DRAFT for a Gen-3 style top-down RPG. Hard pixel clusters, consistent scale and silhouette, limited coherent colors, no antialiasing, no labels. '
    if request['kind']=='reference':
        instruction+='Create a complete scene reference with its environment and background, following the description. '
    else:
        instruction+='Transparent background; isolate the requested assets, without an unrelated scene background. '
    instruction+=f"Arrange exactly {request['columns']} columns and {request['rows']} rows in equal cells, without gutters, labels or overlap. Each cell is intended for {request['frame_width']}x{request['frame_height']} logical game pixels. "
    if request['kind']=='ow':
        instruction+='Consistent character proportions and foot baseline across frames. Directions and poses follow the description. '
    return instruction+request['prompt']


def generate(root,request,transport=urlopen):
    request=validate_request(request)
    key=os.environ.get('OPENAI_API_KEY')
    if not key:raise ValueError('ImageGen 未配置：请在本地服务环境设置 OPENAI_API_KEY 后重启服务；无需把密钥填入网页')
    payload=dict(model=model(),prompt=generation_prompt(request),n=1,size='1024x1024',quality='medium',background='opaque' if request['kind']=='reference' else 'transparent',output_format='png')
    req=Request('https://api.openai.com/v1/images/generations',data=json.dumps(payload).encode(),headers={'Authorization':'Bearer '+key,'Content-Type':'application/json'},method='POST')
    try:
        with transport(req,timeout=240) as response:data=json.loads(response.read(40*1024*1024))
    except HTTPError as e:raise ValueError(f'ImageGen 请求失败（HTTP {e.code}）；请检查服务账号权限、模型及配额') from e
    raw=base64.b64decode(data['data'][0]['b64_json'],validate=True)
    return import_draft(root,raw,request,provider='openai-images',model_name=payload['model'])


def import_upload(root, data):
    """Import a browser-selected result, retaining the proposal's frame metadata."""
    if not isinstance(data, dict):raise ValueError('无效图像导入请求')
    encoded=data.get('image')
    prefix='data:image/png;base64,'
    if not isinstance(encoded,str) or not encoded.startswith(prefix):raise ValueError('需要 PNG 图像')
    try:raw=base64.b64decode(encoded[len(prefix):],validate=True)
    except ValueError as e:raise ValueError('PNG 编码无效') from e
    return import_draft(root,raw,data.get('request'),provider='manual')
