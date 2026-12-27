"""Versioned content change packages. Import only prepares a shared transaction."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import hashlib
import json
from pathlib import PurePosixPath
import studio_authoring as authoring

FORMAT='firered-studio-content'


def base_manifest():
    """Path-independent content fingerprint, excluding unaccepted image drafts.

    A package carries edits, not a copy of the base game. Requiring the same base
    prevents clone/template dependencies from silently changing between projects.
    """
    root=authoring.studio.ROOT/'assets'
    return {p.relative_to(root).as_posix():hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted(root.rglob('*')) if p.is_file() and p.relative_to(root).parts[:2]!=('editor','image-drafts')}


def export(operations,revision,name='游戏内容包'):
    if not isinstance(name,str) or not 1<=len(name.strip())<=120:raise ValueError('内容包名称需要 1–120 字符')
    planned=authoring.plan(operations)
    if revision!=planned['revision']:raise FileExistsError('项目来源已变化，请重新载入并校验后导出')
    return dict(format=FORMAT,version=1,name=name.strip(),base=base_manifest(),operations=copy.deepcopy(operations))


def targets(operations):
    result=set()
    for op in operations:
        if not isinstance(op,dict) or not isinstance(op.get('table'),str) or not isinstance(op.get('id'),str):raise ValueError('内容包操作需要 table 和 id')
        result.add((op['table'],op['id']))
        if op.get('action')=='rename':
            if not isinstance(op.get('new_id'),str):raise ValueError('重命名操作需要 new_id')
            result.add((op['table'],op['new_id']))
    return result


def preview(package,current=None,revision=None):
    if not isinstance(package,dict):raise ValueError('需要内容包 JSON 对象')
    saved=authoring.snapshot();current=[] if current is None else current
    if not isinstance(current,list):raise ValueError('当前草稿需要操作列表')
    if current and revision!=saved['revision']:raise FileExistsError('当前草稿来源已变化，请先处理现有草稿冲突')
    if package.get('format')==FORMAT:
        if package.get('version')!=1 or set(package)!={'format','version','name','base','operations'}:raise ValueError('不支持的内容包版本或字段')
        if not isinstance(package['name'],str) or not 1<=len(package['name'])<=120:raise ValueError('内容包名称无效')
        base=package['base']
        if not isinstance(base,dict) or not base:raise ValueError('内容包缺少基础内容指纹')
        for path,digest in base.items():
            if not isinstance(path,str) or str(PurePosixPath(path))!=path or PurePosixPath(path).is_absolute() or '..' in PurePosixPath(path).parts or not isinstance(digest,str) or len(digest)!=64 or any(c not in '0123456789abcdef' for c in digest):raise ValueError('内容包指纹无效')
        actual=base_manifest();different=sorted(k for k in set(base)|set(actual) if base.get(k)!=actual.get(k))
        if different:return dict(ok=False,conflicts=[dict(kind='base_changed',path=p,message='基础游戏内容与导出时不同') for p in different],changes=[],name=package['name'])
        incoming=package['operations'];name=package['name']
    elif set(package)=={'value','revision'} and isinstance(package['value'],dict) and set(package['value'])=={'operations'}:
        if package['revision']!=saved['revision']:return dict(ok=False,conflicts=[dict(kind='legacy_revision',message='旧草稿来源已变化；旧格式没有逐文件指纹，不能安全导入')],changes=[],name='旧版内容草稿')
        incoming=package['value']['operations'];name='旧版内容草稿'
    else:raise ValueError('文件不是受支持的内容包或旧版导出草稿')
    if not isinstance(incoming,list) or not 1<=len(incoming)<=authoring.MAX_OPERATIONS:raise ValueError(f'内容包需要 1–{authoring.MAX_OPERATIONS} 个操作')
    overlaps=sorted(targets(incoming)&targets(current))
    if overlaps:return dict(ok=False,conflicts=[dict(kind='draft_overlap',table=t,id=i,message='当前草稿也在修改此记录，保留现有草稿，请先处理冲突') for t,i in overlaps],changes=[],name=name)
    operations=copy.deepcopy(current+incoming)
    planned=authoring.plan(operations)
    return dict(ok=True,name=name,revision=planned['revision'],operations=operations,changes=[{k:v for k,v in op.items() if k in ('action','table','id','new_id')} for op in incoming],conflicts=[],added=len(incoming),files=[str(p.relative_to(authoring.studio.ROOT)) for p in planned['writes']])
