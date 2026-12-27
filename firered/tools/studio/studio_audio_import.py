"""Authored PCM audio with stable identities and atomic catalog/sample edits."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,copy,hashlib,io,json,re,sys,wave
from array import array

MAX_BYTES=2*1024*1024

def path(root):return root/'assets/editor/audio.json'
def library(root):
    p=path(root)
    doc=json.loads(p.read_text()) if p.exists() else dict(version=1,audio={},sounds=[])
    doc.setdefault('audio',{});doc.setdefault('sounds',[])
    return doc
def identity(name):
    if not isinstance(name,str) or not re.fullmatch(r'(MUS|SE)_STUDIO_[A-Z0-9_]{1,48}',name):raise ValueError('音频标识应为 MUS_STUDIO_ 或 SE_STUDIO_ 加大写字母、数字、下划线')
def wav_path(root,name):
    identity(name);return root/'assets/editor/audio'/(name+'.wav')
def read(root,name):
    identity(name);row=next((r for r in library(root)['sounds'] if r['name']==name),None)
    if row is None:return dict(table='audio',id=name,value=None,revision='new')
    raw=wav_path(root,name).read_bytes()
    return dict(table='audio',id=name,value={**row,'wav_base64':base64.b64encode(raw).decode()},revision=hashlib.sha256(json.dumps(row,sort_keys=True).encode()+raw).hexdigest())
def validate(root,name,value):
    identity(name)
    if any(r['name']==name for r in library(root).get('retired',[])):raise ValueError('音频标识已删除并保留，不能复用')
    if not isinstance(value,dict) or set(value)-{'kind','wav_base64','loop_start_frame'}:raise ValueError('音频参数需要 kind、wav_base64 和可选 loop_start_frame')
    kind=value.get('kind')
    if kind not in ('bgm','sfx') or not name.startswith('MUS_' if kind=='bgm' else 'SE_'):raise ValueError('音频分类与标识不一致')
    encoded=value.get('wav_base64')
    if not isinstance(encoded,str) or len(encoded)>((MAX_BYTES+2)//3)*4:raise ValueError('WAV 文件最大 2 MiB')
    try:raw=base64.b64decode(encoded,validate=True)
    except Exception:raise ValueError('无效的 WAV base64 数据') from None
    if len(raw)>MAX_BYTES:raise ValueError('WAV 文件最大 2 MiB')
    try:
        with wave.open(io.BytesIO(raw),'rb') as w:
            channels,depth,rate,frames=w.getnchannels(),w.getsampwidth(),w.getframerate(),w.getnframes()
            if w.getcomptype()!='NONE' or channels not in (1,2) or depth not in (1,2) or not 4000<=rate<=48000 or frames<1:raise ValueError('需要 4–48 kHz、8/16 位、单声道或立体声 PCM WAV')
            pcm=w.readframes(frames)
            if len(pcm)!=frames*channels*depth:raise ValueError('WAV 采样数据不完整')
    except (wave.Error,EOFError):raise ValueError('需要未压缩 PCM WAV') from None
    start=value.get('loop_start_frame',0)
    if type(start) is not int or not 0<=start<frames or kind=='sfx' and start!=0:raise ValueError('循环起点须位于音乐采样范围内；音效起点为 0')
    # Normalize ancillary chunks away; the exact samples and channel layout survive.
    out=io.BytesIO()
    with wave.open(out,'wb') as w:
        w.setnchannels(channels);w.setsampwidth(depth);w.setframerate(rate);w.writeframes(pcm)
    normalized=out.getvalue()
    row=dict(name=name,label=name.lower(),kind=kind,rate=rate,channels=channels,bits=depth*8,frames=frames,seconds=frames/rate,loop_start_frame=start,loop_frames=frames-start if kind=='bgm' else 0,bytes=len(normalized))
    return row,normalized

def payload(value):
    if not isinstance(value,dict):raise ValueError('请先导入音频')
    return dict(kind=value['kind'],wav_base64=value['wav_base64'],loop_start_frame=value.get('loop_start_frame',0))

def replace(root,name,current,args):
    if not isinstance(args,dict) or not args or set(args)-{'kind','wav_base64','loop_start_frame'}:raise ValueError('替换音频需要 WAV 或循环起点')
    value=payload(current)
    if 'kind' in args and args['kind']!=value['kind']:raise ValueError('已有音频分类不能改变')
    value.update(copy.deepcopy(args));_,raw=validate(root,name,value);value['wav_base64']=base64.b64encode(raw).decode();return value

def edit(root,name,current,args):
    if not isinstance(args,dict) or not args or set(args)-{'start_frame','end_frame','loop_start_frame','gain_percent','fade_in_frames','fade_out_frames'}:raise ValueError('音频编辑支持裁切、循环点、增益和淡入淡出')
    value=payload(current);row,raw=validate(root,name,value)
    start=args.get('start_frame',0);end=args.get('end_frame',row['frames'])
    if type(start) is not int or type(end) is not int or not 0<=start<end<=row['frames']:raise ValueError('裁切范围需要 0≤起点<终点≤采样帧数，终点不包含在内')
    loop=args.get('loop_start_frame',value['loop_start_frame']-start if value['kind']=='bgm' else 0)
    if type(loop) is not int or not 0<=loop<end-start or value['kind']=='sfx' and loop!=0:raise ValueError('裁切后的循环点超出范围，请明确设置相对于裁切后音频的循环起点')
    with wave.open(io.BytesIO(raw),'rb') as reader:
        params=reader.getparams();reader.setpos(start);pcm=reader.readframes(end-start)
    gain=args.get('gain_percent',100);fade_in=args.get('fade_in_frames',0);fade_out=args.get('fade_out_frames',0)
    if type(gain) is not int or not 0<=gain<=400:raise ValueError('增益需要 0–400 的整数百分比')
    if any(type(n) is not int or not 0<=n<=end-start for n in (fade_in,fade_out)):raise ValueError('淡入淡出帧数需要位于裁切后音频范围内')
    if gain!=100 or fade_in or fade_out:pcm=process_pcm(pcm,params.nchannels,params.sampwidth,gain,fade_in,fade_out)
    out=io.BytesIO()
    with wave.open(out,'wb') as writer:writer.setparams(params);writer.writeframes(pcm)
    value.update(wav_base64=base64.b64encode(out.getvalue()).decode(),loop_start_frame=loop);validate(root,name,value);return value

def samples(pcm,depth):
    if depth==1:return array('h',(v-128 for v in pcm))
    result=array('h');result.frombytes(pcm)
    if sys.byteorder!='little':result.byteswap()
    return result

def process_pcm(pcm,channels,depth,gain,fade_in,fade_out):
    """Linear envelopes on complete frames; signed math truncates toward zero."""
    values=samples(pcm,depth);frames=len(values)//channels;low,high=(-128,127) if depth==1 else (-32768,32767)
    for frame in range(frames):
        numerator,denominator=gain,100
        if fade_in and frame<fade_in:
            numerator*=frame;denominator*=max(1,fade_in-1)
        if fade_out and frame>=frames-fade_out:
            numerator*=frames-1-frame;denominator*=max(1,fade_out-1)
        for channel in range(channels):
            index=frame*channels+channel;v=values[index]
            v=(abs(v)*numerator//denominator)*(-1 if v<0 else 1)
            values[index]=max(low,min(high,v))
    if depth==1:return bytes(v+128 for v in values)
    if sys.byteorder!='little':values.byteswap()
    return values.tobytes()

def waveform(raw):
    """Bounded min/max envelope; stereo channels remain independently visible."""
    with wave.open(io.BytesIO(raw),'rb') as reader:
        channels,depth,frames=reader.getnchannels(),reader.getsampwidth(),reader.getnframes()
        values=samples(reader.readframes(frames),depth)
    count=min(256,frames);bins=[[[32768,-32768] for _ in range(channels)] for _ in range(count)]
    peak=0;scale=256 if depth==1 else 1
    for frame in range(frames):
        bucket=bins[frame*count//frames]
        for channel in range(channels):
            value=values[frame*channels+channel]*scale;peak=max(peak,abs(value))
            bucket[channel][0]=min(bucket[channel][0],value);bucket[channel][1]=max(bucket[channel][1],value)
    return dict(frames=frames,channels=channels,bins=bins,peak_percent=round(peak*100/32768,2))

def save(root,name,value,expected):
    current=read(root,name)
    if expected!=current['revision']:raise FileExistsError('音频资源已变化，请重新载入')
    row,raw=validate(root,name,value);doc=copy.deepcopy(library(root));old=current['value']
    if old and old['kind']!=row['kind']:raise ValueError('已有音频分类不能改变')
    row['id']=old['id'] if old else max([32767]+[r['id'] for r in doc['sounds']+doc.get('retired',[])])+1
    if row['id']>=65535 or sum(r['bytes'] for r in doc['sounds'])-(old['bytes'] if old else 0)+len(raw)>32*1024*1024:raise ValueError('自制音频库超过 32 MiB 或编号已用尽')
    if old:doc['sounds'][next(i for i,r in enumerate(doc['sounds']) if r['name']==name)]=row
    else:doc['sounds'].append(row)
    p=path(root);wav=wav_path(root,name);before=p.read_bytes() if p.exists() else None;old_wav=wav.read_bytes() if wav.exists() else None
    if old is None and old_wav is not None:raise FileExistsError('音频文件已存在，未覆盖')
    wav.parent.mkdir(parents=True,exist_ok=True);wav_tmp=wav.with_suffix('.wav.tmp');catalog_tmp=p.with_suffix('.tmp')
    try:
        wav_tmp.write_bytes(raw);catalog_tmp.write_text(json.dumps(doc,ensure_ascii=False,indent=2)+'\n');wav_tmp.replace(wav);catalog_tmp.replace(p)
    except Exception:
        if old_wav is None:wav.unlink(missing_ok=True)
        else:wav.write_bytes(old_wav)
        if before is None:p.unlink(missing_ok=True)
        else:p.write_bytes(before)
        raise
    finally:wav_tmp.unlink(missing_ok=True);catalog_tmp.unlink(missing_ok=True)
    return read(root,name)['revision']
