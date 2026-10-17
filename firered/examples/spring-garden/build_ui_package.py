"""Compose the chapter quest menu through Studio's shared content transaction."""
import copy
import json
from pathlib import Path
import sys
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
sys.path.insert(0,str(ROOT/'tools'))
import studio_authoring as authoring
import studio_content_tools as content
import studio_packages as packages
import studio_interfaces


def main():
    plan=json.loads((HERE/'proposal.json').read_text())
    ops=[op for batch in plan['operations'] for op in json.loads(batch['args_json'])['operations']]
    menu=studio_interfaces.default()
    menu.update(navigation='list',list_layout=dict(x=20,y=36,width=200,row_height=24,rows=3),details=dict(x=20,y=120,width=200,height=32,color='#FFFFFF'))
    menu['layout']['layers']=[dict(kind='text',x=20,y=8,text='SPRING GARDEN',color='#FFFFFF',scale=1,blink=0)]
    menu['buttons']=[]
    for id,label,result,description,condition in [
        ('CHALLENGE','CHALLENGE',1,'Battle the garden keeper.\nReward: two Spring Tonics.',dict(kind='flag',id='FLAG_STUDIO_SPRING_DONE',value=False)),
        ('COMPLETE','TASK COMPLETE',2,'The garden is safe.\nYour reward was collected.',dict(kind='flag',id='FLAG_STUDIO_SPRING_DONE',value=True)),
        ('LEAVE','LEAVE',0,'Return to the garden.',None),
    ]:
        button=dict(id=id,label=label,x=20,y=36,width=200,height=24,result=result,description=description)
        if condition is not None:button['condition']=condition
        menu['buttons'].append(button)
    ops.append(dict(action='create',table='ui_scenes',id='STUDIO_UI_SPRING_QUEST',value=menu))
    quest=next(o['value'] for o in ops if o['table']=='scripts' and o['id']=='Studio_AI_SpringQuest')
    old=copy.deepcopy(quest['stmts']['Studio_AI_SpringQuest'])
    quest['stmts']['Spring_Start']=old[2:]
    quest['stmts']['Studio_AI_SpringQuest']=[['lock',[]],['faceplayer',[]],['showinterface',['STUDIO_UI_SPRING_QUEST']],['goto_if_eq',['VAR_RESULT','1','Spring_Start']],['goto_if_eq',['VAR_RESULT','2','Spring_Done']],['release',[]],['end',[]]]
    plan['summary']='Spring Garden chapter with an editable state-aware quest menu'
    plan['operations']=[dict(tool='content.batch',target='project',args_json=json.dumps(dict(operations=ops),ensure_ascii=False))]
    plan['notes'].append('Menu integration is a human-authored example using shared Studio tools, not a new model output. Import instead of the base chapter; art remains draft.')
    content.preview(plan)
    package=packages.export(ops,authoring.read()['revision'],'Spring Garden / quest menu chapter')
    scenario=json.loads((HERE/'playthrough-items.json').read_text())
    steps=scenario['steps'];at=next(i for i,s in enumerate(steps) if s.get('must_see_trainer')=='STUDIO_SPRING_KEEPER')
    steps[at:at]=[dict(kind='tap',button='A'),dict(kind='wait',frames=5),dict(kind='assert',expect=dict(interface_open=True,battle=False,flags={'FLAG_STUDIO_SPRING_DONE':False})),dict(kind='screenshot'),dict(kind='tap',button='B'),dict(kind='wait',frames=5),dict(kind='assert',expect=dict(interface_open=False,battle=False,idle=True,items={'STUDIO_SPRING_TONIC':0}))]
    # Revisit after the reward: inspect the completed menu before entering its dialogue.
    revisit=next(i for i,s in enumerate(steps) if s.get('forbid_battle') and s.get('expect',{}).get('dialogue_open'))
    steps[revisit:revisit]=[dict(kind='tap',button='A'),dict(kind='wait',frames=5),dict(kind='assert',expect=dict(interface_open=True,battle=False,flags={'FLAG_STUDIO_SPRING_DONE':True},items={'STUDIO_SPRING_TONIC':2})),dict(kind='screenshot')]
    for name,value in [('proposal-ui.json',plan),('chapter-ui.firered.json',package),('playthrough-ui.json',scenario)]:
        (HERE/name).write_text(json.dumps(value,ensure_ascii=False,indent=2)+'\n')
    print(json.dumps(dict(operations=len(ops),validated=True)))

if __name__=='__main__':main()
