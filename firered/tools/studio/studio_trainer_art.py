"""Training portraits from saved or pending 64x64 pixel-editor sprites."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import studio_species_art


def sprites(root,overrides=()):
    return {key:value for key,value in studio_species_art.sprites(root,overrides).items() if value['size']==64}


def validate(root,key,overrides=()):
    if not isinstance(key,str):raise ValueError('训练师立绘标识需要文本')
    if key.startswith('studio_') and key not in sprites(root,overrides):
        raise ValueError('训练师立绘需要 64×64 单帧精灵')


def protect_bindings(root,old,new):
    if not old:return
    before=set(sprites(root,[old]));after=set(sprites(root,[new]));removed=before-after
    path=root/'assets/trainers.json'
    if removed and path.exists():
        rows=json.loads(path.read_text())
        if any(row.get('pic') in removed for row in rows):
            raise ValueError('此精灵正被训练师使用，请先解除绑定，再删除或改变尺寸与帧数')
