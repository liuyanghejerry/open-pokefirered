"""ImageGen draft artifacts; originals never become final game sprites implicitly."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64
import io
import json
import os
import time
import uuid
import hashlib
from urllib.request import Request,urlopen
from urllib.error import HTTPError,URLError
from urllib.parse import quote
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

MAX_IMAGE_BYTES=8*1024*1024

def store_draft(root,request,raw,source_model,provider):
    request=validate_request(request)
    if not isinstance(raw,bytes) or not 0<len(raw)<=MAX_IMAGE_BYTES:raise ValueError('草稿 PNG 最大 8MB')
    try:
        image=Image.open(io.BytesIO(raw))
        if image.format!='PNG' or image.width*image.height>16_777_216:raise ValueError('草稿必须为 PNG，最多 1600 万像素')
        image.load()
    except (OSError,Image.DecompressionBombError) as e:raise ValueError('无法读取草稿 PNG') from e
    out=io.BytesIO();image.convert('RGBA').save(out,format='PNG');id=uuid.uuid4().hex
    meta=dict(id=id,**request,model=source_model,provider=provider,created=int(time.time()),status='draft',width=image.width,height=image.height)
    folder(root).mkdir(parents=True,exist_ok=True)
    png=folder(root)/(id+'.png');manifest=folder(root)/(id+'.json')
    try:
        png.write_bytes(out.getvalue());manifest.write_text(json.dumps(meta,ensure_ascii=False,indent=2)+'\n')
    except Exception:
        png.unlink(missing_ok=True);manifest.unlink(missing_ok=True);raise
    return read(root,id)

def _import_encoded_draft(root,request,image,provider='upload'):
    if provider not in ('upload','codex-imagegen'):raise ValueError('未知草稿来源')
    prefix='data:image/png;base64,'
    if not isinstance(image,str) or not image.startswith(prefix) or len(image)>MAX_IMAGE_BYTES*4//3+256:raise ValueError('需要不超过 8MB 的 PNG 数据')
    try:raw=base64.b64decode(image[len(prefix):],validate=True)
    except ValueError as e:raise ValueError('PNG 编码无效') from e
    return store_draft(root,request,raw,'Codex ImageGen' if provider=='codex-imagegen' else '导入 PNG',provider)
def _import_raw_draft(root,raw,request,provider='manual',model_name=None):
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
        with transport(req,timeout=240) as response:
            body=response.read(40*1024*1024+1)
    except HTTPError as e:
        reason={401:'服务端认证失败',403:'账号没有生成权限',404:'所选图像模型不可访问',429:'请求限流或配额不足'}.get(e.code,'图像服务暂时不可用' if e.code>=500 else '图像服务拒绝了请求')
        raise ValueError(f'ImageGen {reason}（HTTP {e.code}）；请检查服务端配置。未自动重试') from None
    except (URLError,TimeoutError,OSError):
        raise ValueError('ImageGen 连接中断或超时，无法确认服务端是否已完成生成；未自动重试，请先检查任务和账号记录') from None
    if len(body)>40*1024*1024:raise ValueError('ImageGen 返回内容超过大小限制；未保存草稿')
    try:
        data=json.loads(body)
        entries=data.get('data') if isinstance(data,dict) else None
        encoded=entries[0].get('b64_json') if isinstance(entries,list) and len(entries)==1 and isinstance(entries[0],dict) else None
        if not isinstance(encoded,str) or not encoded or len(encoded)>MAX_IMAGE_BYTES*4//3+4:raise ValueError()
        raw=base64.b64decode(encoded,validate=True)
    except (ValueError,UnicodeError):
        raise ValueError('ImageGen 返回的图片数据缺失、损坏或超过8MB；未保存草稿') from None
    return store_draft(root,request,raw,payload['model'],'openai-api')


def check_connection(transport=urlopen):
    """Read-only model access probe. Never sends a generation or returns credentials."""
    name=model()
    result=dict(model=name,generation_verified=False,checked=int(time.time()))
    key=os.environ.get('OPENAI_API_KEY')
    if not key:return dict(result,state='unconfigured',message='服务未配置 OPENAI_API_KEY。请在服务端配置并重启；也可以导入外部生成的 PNG 草稿。')
    req=Request('https://api.openai.com/v1/models/'+quote(name,safe=''),headers={'Authorization':'Bearer '+key},method='GET')
    try:
        with transport(req,timeout=15) as response:
            raw=response.read(1024*1024+1)
            if len(raw)>1024*1024:raise ValueError('oversized')
            data=json.loads(raw)
        if not isinstance(data,dict) or data.get('id')!=name:raise ValueError('unexpected model')
    except HTTPError as e:
        state,message={401:('authentication_failed','API认证失败，请检查服务端密钥。'),403:('access_denied','账号无法访问所选模型，请检查项目权限。'),404:('model_unavailable','所选模型不可访问，请检查 FIRERED_IMAGE_MODEL 和账号模型权限。'),429:('rate_limited','API限流或配额不足，请检查账号额度并稍后重试。')}.get(e.code,('service_error','API服务暂时不可用，请稍后重试。'))
        return dict(result,state=state,message=message,http_status=e.code)
    except (URLError,TimeoutError,OSError):
        return dict(result,state='network_error',message='无法连接API，请检查本地服务的网络和代理设置。')
    except (ValueError,UnicodeError):
        return dict(result,state='invalid_response',message='API返回了无法识别的模型信息。')
    return dict(result,state='model_accessible',message='服务端认证和模型访问检查通过；尚未生成图片，不能据此确认生成权限或额度。')
def import_upload(root, data):
    """Import a browser-selected result, retaining the proposal's frame metadata."""
    if not isinstance(data, dict):raise ValueError('无效图像导入请求')
    encoded=data.get('image')
    prefix='data:image/png;base64,'
    if not isinstance(encoded,str) or not encoded.startswith(prefix):raise ValueError('需要 PNG 图像')
    try:raw=base64.b64decode(encoded[len(prefix):],validate=True)
    except ValueError as e:raise ValueError('PNG 编码无效') from e
    return import_draft(root,raw,data.get('request'),provider='manual')


def import_draft(root, value, request_or_image, provider=None, model_name=None):
    if isinstance(value,bytes):
        return _import_raw_draft(root,value,request_or_image,provider=provider or 'manual',model_name=model_name)
    if model_name is not None:raise ValueError('Encoded imports do not specify an unverified model')
    return _import_encoded_draft(root,value,request_or_image,provider=provider or 'upload')
