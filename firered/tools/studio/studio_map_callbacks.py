"""Explicit map lifecycle overrides; absent phases retain native behavior."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import re

IMMEDIATE=('on_transition','on_load','on_resume','on_return_to_field')
CONDITIONAL=('on_frame','on_warp_into_map')
MAX_ROWS=64


def script_roots(callbacks):
    return {script for value in callbacks.values() for script in
            ([value] if isinstance(value,str) else [r['script'] for r in value] if isinstance(value,list) else [])}


def validate(callbacks,scripts):
    if not isinstance(callbacks,dict) or set(callbacks)-set(IMMEDIATE+CONDITIONAL):
        raise ValueError('地图自动脚本包含未知阶段')
    def variable(value):
        return isinstance(value,str) and re.fullmatch(r'VAR_[A-Za-z0-9_]+',value)
    def script(value):
        if not isinstance(value,str) or not scripts.get(value,{}).get('runnable'):
            raise ValueError('地图自动脚本必须引用存在且可执行的脚本')
    for phase,value in callbacks.items():
        if value is None:continue
        if phase in IMMEDIATE:script(value);continue
        if not isinstance(value,list) or len(value)>MAX_ROWS:
            raise ValueError('地图自动脚本条件表最多64行')
        for row in value:
            if not isinstance(row,dict) or set(row)!={'var','value','script'}:
                raise ValueError('地图自动脚本条件行需要 var / value / script')
            if not variable(row['var']):raise ValueError('地图自动脚本条件需要 VAR_ 变量')
            operand=row['value']
            if not (type(operand) is int and 0<=operand<=65535 or variable(operand)):
                raise ValueError('地图自动脚本比较值需要0–65535整数或VAR_变量')
            script(row['script'])


def reference_kind(path):
    """Recognize only operands, never arbitrary prose or unrelated settings."""
    if len(path)==2 and path[0]=='callbacks' and path[1] in IMMEDIATE:return 'scripts'
    if len(path)==4 and path[0]=='callbacks' and path[1] in CONDITIONAL and type(path[2]) is int:
        if path[3]=='script':return 'scripts'
        if path[3] in ('var','value'):return 'states'
    return None
