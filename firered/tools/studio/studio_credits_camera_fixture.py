import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json
import studio_credits_timeline as timeline

def value():
 def stage(kind,**kwargs):return dict(copy.deepcopy(timeline.TEMPLATES[kind]),**kwargs)
 return dict(enabled=True,commands=[
  stage('map',duration=20,pan_frames=40,avatar='player',camera=[dict(frame=0,cx=104,cy=136,zoom=100),dict(frame=10,cx=136,cy=120,zoom=200),dict(frame=30,cx=72,cy=168,zoom=50)]),
  stage('staff',duration=12,fade_in=2,fade_out=2),stage('wait',duration=12,clear_text=True),
  stage('map',map='CeruleanCity',x=20,y=20,duration=18,pan_frames=17,avatar='none',ground='none',camera=[dict(frame=0,cx=0,cy=0,zoom=25),dict(frame=7,cx=-24,cy=-16,zoom=75),dict(frame=17,cx=64,cy=48,zoom=150)]),
  stage('map',duration=12,pan_frames=10,dx=-2,dy=1,avatar='player_female',ground='grass'),
  stage('closing',duration=3,wait=True),stage('wait',duration=0,button=True),
 ])
def plan(v=None):return dict(operations=[dict(tool='credits.timeline',target='overview',args_json=json.dumps(v or value()))])
