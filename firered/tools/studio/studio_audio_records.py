"""Read-only audio catalog and browser PCM previews of the runtime assets."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import functools,importlib.util,io,json,re,struct,wave
from pathlib import Path
from urllib.parse import urlencode


def catalog(root,kind='bgm',original=False):
    keys={'bgm':'songs','sfx':'ses'}
    if kind not in keys:raise ValueError('音频分类应为 bgm 或 sfx')
    rows=json.loads((root/'assets'/kind/'index.json').read_text())[keys[kind]]
    result=[]
    for row in rows:
        filename=row.get('file',row['label']+'.wav')
        if not re.fullmatch(r'[A-Za-z0-9_]+\.wav',filename):raise ValueError('音频资源文件名无效')
        result.append(dict(id=row['name'],label=row['name'],kind=kind,source='assets/'+kind+'/'+filename,
            seconds=row['seconds'],rate=row['rate'],loop_seconds=row.get('loop_seconds',0),
            audio='/api/studio/audio?'+urlencode(dict(kind=kind,id=row['name']))))
    import studio_audio_import
    for row in studio_audio_import.library(root)['sounds']:
        if row['kind']==kind:result.append(dict(id=row['name'],label=row['name'],kind=kind,frames=row['frames'],loop_start_frame=row['loop_start_frame'],channels=row['channels'],bits=row['bits'],numeric_id=row['id'],source='assets/editor/audio/'+row['name']+'.wav',seconds=row['seconds'],rate=row['rate'],loop_seconds=row['loop_frames']/row['rate'],audio='/api/studio/audio?'+urlencode(dict(kind=kind,id=row['name'],v=studio_audio_import.wav_path(root,row['name']).stat().st_mtime_ns))))
    if not original:
        import studio_audio_bindings
        bindings=studio_audio_bindings.read(root);sources={r['name']:r for r in studio_audio_import.library(root)['sounds']}
        for row in result:
            target=bindings['value']['bindings'].get(row['id'])
            if target and target in sources:
                source=sources[target];row.update(replacement=target,effective_source='assets/editor/audio/'+target+'.wav',seconds=source['seconds'],rate=source['rate'],loop_seconds=source['loop_frames']/source['rate'],original_audio='/api/studio/audio?'+urlencode(dict(kind=kind,id=row['id'],original=1)),audio='/api/studio/audio?'+urlencode(dict(kind=kind,id=row['id'],v=bindings['revision']+str(studio_audio_import.wav_path(root,target).stat().st_mtime_ns))))
    return result


def resources(root,name):
    if name=='MUS_NONE':return dict(cards=[],sounds=[],note='此配置未指定背景音乐。')
    entry=next((r for r in catalog(root) if r['id']==name),None)
    return dict(cards=[],sounds=[entry] if entry else [],note='' if entry else '未找到音乐资源：'+str(name))


@functools.lru_cache(maxsize=1)
def decoder():
    path=Path(__file__).resolve().parents[1]/'firered-asset-converter/bfp.py'
    spec=importlib.util.spec_from_file_location('studio_bfp',path);module=importlib.util.module_from_spec(spec);spec.loader.exec_module(module)
    return module


@functools.lru_cache(maxsize=8)
def decoded(path,mtime,size):
    raw=Path(path).read_bytes()
    if raw[:4]!=b'RIFF' or raw[8:12]!=b'WAVE':raise ValueError('无效 WAV 资源')
    pos=12;fmt=None;payload=None
    while pos+8<=len(raw):
        tag=raw[pos:pos+4];length=struct.unpack_from('<I',raw,pos+4)[0];body=raw[pos+8:pos+8+length]
        if len(body)!=length:raise ValueError('WAV 数据不完整')
        if tag==b'fmt ' and length>=16:fmt=struct.unpack_from('<HHIIHH',body)
        elif tag==b'data':payload=body
        pos+=8+length+(length&1)
    if fmt is None or payload is None:raise ValueError('WAV 缺少格式或采样数据')
    codec,channels,rate,_,_,bits=fmt
    if codec!=1 or channels not in (1,2) or rate<=0:raise ValueError('不支持的 WAV 格式')
    if bits in (8,16):return raw
    if bits!=6:raise ValueError('不支持的音频压缩格式')
    if len(payload)%(13*channels):raise ValueError('压缩音频块不完整')
    frames=len(payload)//(13*channels)*16
    samples=decoder().decode(payload,channels,frames)
    out=io.BytesIO()
    with wave.open(out,'wb') as writer:
        writer.setnchannels(channels);writer.setsampwidth(2);writer.setframerate(rate)
        writer.writeframes(struct.pack('<'+'h'*len(samples),*samples))
    return out.getvalue()


def wav(root,kind,name,original=False):
    entry=next((r for r in catalog(root,kind,original=original) if r['id']==name),None)
    if entry is None:raise ValueError('未知音频资源')
    path=root/entry.get('effective_source',entry['source']);stat=path.stat()
    return decoded(str(path.resolve()),stat.st_mtime_ns,stat.st_size)


def byte_range(value,total):
    if value is None:return 0,total-1,False
    match=re.fullmatch(r'bytes=(\d*)-(\d*)',value)
    if not match or not any(match.groups()):raise ValueError('无效音频范围')
    left,right=match.groups()
    if not left:
        if int(right)<=0:raise ValueError('无效音频范围')
        start=max(0,total-int(right));end=total-1
    else:start=int(left);end=min(total-1,int(right)) if right else total-1
    if start>=total or start>end:raise ValueError('音频范围超出资源')
    return start,end,True
