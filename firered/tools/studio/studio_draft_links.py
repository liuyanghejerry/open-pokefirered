"""Read-only overlay for map relationships, retaining native revisions and identities."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json
class DraftLinks:
    def __init__(self,studio,context=None):
        self.studio=studio;self.local={};self._tables={};self._resource_view=None;self._checked_resources=set()
        context=context or {}
        for draft in context.get('drafts',[]):self.add(draft)
        if all(k in context for k in ('table','id','value','revision')):self.add(context,active=True)
    def source(self,table):
        if table not in self._tables:self._tables[table]=self.studio.table_root(table)[3]
        return self._tables[table]
    def key(self,table,key):
        if table in ('trainers','items','species','moves') and str(key).isdigit():
            rows=self.source(table)
            if 0<=int(key)<len(rows):key=rows[int(key)]['id' if table=='trainers' else 'name']
        return table,str(key)
    def add(self,draft,active=False):
        if not isinstance(draft,dict) or not all(k in draft for k in ('table','id','value','revision')):return
        key=self.key(draft['table'],draft['id']);old=self.local.get(key)
        if old and (old['value']!=draft['value'] or old['revision']!=draft['revision']) and not(active and old['id']==draft['id']):raise ValueError('关联上下文存在冲突的记录别名')
        self.local[key]=copy.deepcopy(draft)
    def pending(self,table,key):return self.local.get(self.key(table,key))
    def removed(self,value):return isinstance(value,dict) and (value.get('_studio_delete') or value.get('studio_retired'))
    def rows(self,table):
        rows=self.source(table);result=copy.deepcopy(dict(enumerate(rows)) if isinstance(rows,list) else rows);result={str(k):v for k,v in result.items()}
        for (kind,key),draft in self.local.items():
            if kind!=table:continue
            at=next((k for k in result if self.key(table,k)==(kind,key)),key)
            if self.removed(draft['value']):result.pop(at,None)
            else:result[at]=copy.deepcopy(draft['value'])
        return result
    def check_resource(self,table,key):
        identity=self.key(table,key)
        if identity in self._checked_resources:return
        pending=self.pending(table,key)
        if pending:
            if table=='assets':
                import studio_assets
                try:expected=studio_assets.read(self.studio.ROOT,key)['revision']
                except ValueError:expected='new'
            else:expected=self.studio.read_record(table,key)['revision']
            if expected!=pending['revision']:raise FileExistsError('关联资源源版本已变化：'+table+':'+str(key))
        self._checked_resources.add(identity)
    def resources(self,table,key,value):
        if self._resource_view is None:
            from studio_resource_view import ResourceView
            self._resource_view=ResourceView(self.studio.ROOT,{k:d['value'] for k,d in self.local.items()},self.check_resource)
        return self.studio.studio_resources.record_resources(self.studio.ROOT,table,key,value,_view=self._resource_view)
    def read(self,table,key):
        draft=self.pending(table,key);parent=self.pending('maps',key)
        creating=parent and parent['revision']=='new' and isinstance(parent['value'],dict) and parent['value'].get('template_map')
        if creating and table=='events':
            record=copy.deepcopy(self.studio.read_record(table,parent['value']['template_map']));record.update(value=json.loads(parent['value']['events_json']),revision='new',resources=dict(cards=[]))
        else:
            record=copy.deepcopy(self.studio.read_record(table,key))
            if creating and table=='map-settings' and record['value'] is None:record=copy.deepcopy(self.studio.read_record(table,parent['value']['template_map']))
        if draft:
            if draft['revision']!=record['revision']:raise FileExistsError('关联内容源版本已变化：'+table+':'+str(key))
            if self.removed(draft['value']):raise ValueError('关联内容已在草稿中删除：'+str(key))
            record.update(value=copy.deepcopy(draft['value']),draft=True)
        elif creating:record['draft']=True
        if table=='map-bindings':
            record['choices']['script']=list({key:row for kind in ('map-scripts','scripts') for key,row in self.rows(kind).items() if self.studio.studio_map_bindings.executable(row)})
        if isinstance(record.get('value'),dict) and table in ('species','dex','items','trainers','events','trades','encounters','prizes'):record['resources']=self.resources(table,key,record['value'])
        if table=='events':
            bundles=[d['value']for (t,_),d in self.local.items()if t=='assets'and d.get('value')and not self.removed(d['value'])]
            record['choices']['graphics_id']=self.studio.studio_npcs.graphics(self.studio.ROOT,bundles)
            record['choices']['graphics_labels']={'OBJ_EVENT_GFX_'+n.upper():s['label']for n,s in self.studio.studio_npcs.studio_ow.sheets(self.studio.ROOT,bundles).items()}
        return record
