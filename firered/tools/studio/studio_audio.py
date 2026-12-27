"""PCM audio assets shared by content transactions and WAV import."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64
import io
import json
import re
import struct
import wave


MAX_MUSIC_BYTES=24000000

def path(root):return root/'assets/editor/audio.json'

def attach(root,state,digest):
    p=path(root);raw=p.read_bytes() if p.exists() else b''
    doc=json.loads(raw) if raw else dict(version=1,audio={},sounds=[])
    doc.setdefault('audio',{});doc.setdefault('sounds',[])
    if doc.get('version')!=1 or not isinstance(doc.get('audio'),dict):raise ValueError('音频目录格式无效')
    state['docs'][p]=doc;state['tables']['audio']=doc['audio'];digest.update(str(p).encode()+raw)

def validate(id,value):
    if not isinstance(id,str) or not re.fullmatch(r'AUDIO_[A-Z0-9_]{1,64}',id):raise ValueError('音频标识需要 AUDIO_ 前缀及大写字母、数字、下划线')
    if not isinstance(value,dict):raise ValueError('音频需要对象')
    music=value.get('kind')=='bgm'
    fields={'name','kind','rate','samples'}|({'channels','loop_start','loop_end','volume'} if music else set())
    if set(value)!=fields:raise ValueError('音频字段无效；bgm 另需 channels、loop_start、loop_end、volume')
    if not isinstance(value['name'],str) or not 1<=len(value['name'])<=120:raise ValueError('音频名称需要 1–120 字符')
    if value['kind'] not in ('cry','sfx','bgm'):raise ValueError('音频类型需要 cry、sfx 或 bgm')
    rate=value['rate'];samples=value['samples']
    if type(rate) is not int or not 8000<=rate<=48000:raise ValueError('采样率需要 8000–48000 Hz')
    channels=value.get('channels',1)
    if type(channels) is not int or channels not in (1,2):raise ValueError('声道需要 1 或 2')
    if not isinstance(samples,list) or not 1<=len(samples)<=rate*channels*(120 if music else 10) or len(samples)%channels or any(type(v) is not int or not -32768<=v<=32767 for v in samples):raise ValueError('PCM 采样无效：叫声/音效最多 10 秒，音乐最多 120 秒')
    if music:
        start,end,volume=value['loop_start'],value['loop_end'],value['volume']
        if type(start) is not int or type(end) is not int or not 0<=start<end<=len(samples)//channels:raise ValueError('循环点需要采样帧整数，0 ≤ 起点 < 终点 ≤ 总帧数')
        if type(volume) is not int or not 0<=volume<=127:raise ValueError('音乐音量需要 0–127')

def import_wav(encoded,name,kind='cry'):
    if kind not in ('cry','sfx','bgm'):raise ValueError('音频类型无效')
    music=kind=='bgm';limit=MAX_MUSIC_BYTES if music else 1000000
    if not isinstance(encoded,str) or len(encoded)>((limit+2)//3)*4:raise ValueError('WAV 文件过大')
    try:
        raw=base64.b64decode(encoded,validate=True)
        if len(raw)>limit:raise ValueError('WAV 文件过大')
        with wave.open(io.BytesIO(raw),'rb') as wav:
            rate=wav.getframerate();channels=wav.getnchannels();width=wav.getsampwidth();frames=wav.getnframes()
            if channels not in (1,2) or width not in (1,2) or not 8000<=rate<=48000 or not 1<=frames<=rate*(120 if music else 10):raise ValueError('支持 8/16 位 PCM WAV，8000–48000 Hz，音乐最多 120 秒，其余最多 10 秒')
            data=wav.readframes(frames)
            if len(data)!=frames*channels*width:raise ValueError('WAV 采样数据不完整')
            samples=[(v-128)*256 for v in data] if width==1 else list(struct.unpack('<'+'h'*(len(data)//2),data))
            if channels==2 and not music:samples=[int((a+b)/2) for a,b in zip(samples[::2],samples[1::2])]
    except (wave.Error,EOFError,ValueError) as e:raise ValueError('无法导入 WAV：'+str(e)) from e
    value=dict(name=name,kind=kind,rate=rate,samples=samples)
    if music:value.update(channels=channels,loop_start=0,loop_end=frames,volume=127)
    validate('AUDIO_IMPORT',value);return value


def sfx_timing(root,state):
    """Script waitse metadata: song table holds, not WAV tails/track_frames."""
    source=root/'assets/sfx/songs.json'
    doc=json.loads(source.read_bytes()) if source.exists() else {'entries':[],'players':[]}
    players=doc['players']
    out={row['name']:dict(frames=row['frames'],player=row['player'],priority=row['priority'],gate=bool(players[row['player']]['gate'])) for row in doc['entries'] if row['name'].startswith('SE_')}
    for name,value in state['tables']['audio'].items():
        if value['kind']=='sfx':out[name]=dict(frames=max(1,(len(value['samples'])*60+value['rate']-1)//value['rate']),player=1,priority=5,gate=bool(players[1]['gate']) if len(players)>1 else True)
    return out


# Transaction authoring and record editors retain independent validated APIs.
def __getattr__(name):
    import studio_audio_records as records
    return getattr(records,name)
