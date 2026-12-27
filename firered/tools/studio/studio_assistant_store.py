"""Private, atomic job snapshots; never part of authored game content."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json
import fcntl
from contextlib import contextmanager
import os
import re
import tempfile
from pathlib import Path
import firered_studio as studio

PRIVATE={'process','context','diagnostic_file','owner','request_hash'}
def directory():return studio.ROOT/'.studio-assistant'/'jobs'
def process_identity(pid=None):
    pid=pid or os.getpid()
    try:
        # Linux start ticks + boot ID protect against PID reuse.
        stat=Path(f'/proc/{pid}/stat').read_text().rsplit(')',1)[1].split()
        return dict(pid=pid,start=stat[19],boot=Path('/proc/sys/kernel/random/boot_id').read_text().strip())
    except (OSError,IndexError):return None

def owner_alive(owner):
    # Unknown / transient inspection failures never mean the worker is dead.
    if not isinstance(owner,dict) or type(owner.get('pid')) is not int:return None
    try:
        stat=Path(f"/proc/{owner['pid']}/stat").read_text().rsplit(')',1)[1].split()
        boot=Path('/proc/sys/kernel/random/boot_id').read_text().strip()
        return stat[0]!='Z' and dict(pid=owner['pid'],start=stat[19],boot=boot)==owner
    except FileNotFoundError:return False
    except (OSError,IndexError):return None

def public(job):return {k:v for k,v in job.items() if k not in PRIVATE}
def path(id):
    if not isinstance(id,str) or not re.fullmatch('[0-9a-f]{32}',id):raise ValueError('未知助手任务')
    return directory()/(id+'.json')
def write(job):
    target=path(job['id']);folder=target.parent;folder.mkdir(parents=True,exist_ok=True,mode=0o700)
    data=dict(version=1,owner=job.get('owner'),request_hash=job.get('request_hash'),job=public(job))
    fd,name=tempfile.mkstemp(prefix='.',suffix='.tmp',dir=folder)
    try:
        with os.fdopen(fd,'w') as f:
            json.dump(data,f,ensure_ascii=False);f.flush();os.fsync(f.fileno())
        os.replace(name,target)
        fd=os.open(folder,os.O_RDONLY)
        try:os.fsync(fd)
        finally:os.close(fd)
    finally:
        try:os.unlink(name)
        except FileNotFoundError:pass

def read(id):
    try:
        raw=json.loads(path(id).read_text());job=raw['job']
        if raw['version']!=1 or not isinstance(job,dict) or job.get('id')!=id or type(job.get('running')) is not bool:raise ValueError()
        return dict(job,owner=raw.get('owner'),request_hash=raw.get('request_hash'))
    except (FileNotFoundError,ValueError,KeyError,TypeError):raise ValueError('未知或损坏的助手任务') from None

def records():
    if not directory().is_dir():return []
    result=[]
    for file in directory().glob('*.json'):
        try:
            job=read(file.stem)
            if not job.get('expired'):result.append(job)
        except ValueError:continue
    return result

@contextmanager
def request_lock():
    # Serialize reservations across threads AND separate local server processes.
    folder=directory();folder.mkdir(parents=True,exist_ok=True,mode=0o700)
    fd=os.open(folder/'.requests.lock',os.O_CREAT|os.O_RDWR,0o600)
    try:
        fcntl.flock(fd,fcntl.LOCK_EX)
        yield
    finally:
        os.close(fd)
