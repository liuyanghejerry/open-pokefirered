"""Effective record/art lookup for read-only previews, including pending new resources."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import studio_assets,studio_ow
class ResourceView:
    def __init__(self,root,overrides=None,check=None):
        self.root=root;self.overrides=overrides or {};self.check=check;self._rows={};self._art={};self._bundles=None;self.targets={}
    def rows(self,kind):
        if kind not in self._rows:
            import studio_resources as resources
            source=resources.read(self.root,'pokedex.json').get('species',[]) if kind=='species' else resources.read(self.root,'items.json')
            source=source if isinstance(source,list) else [];values={r['name']:copy.deepcopy(r) for r in source};aliases={str(i):r['name'] for i,r in enumerate(source)}
            for (table,key),row in self.overrides.items():
                if table!=kind:continue
                name=aliases.get(str(key),str(key))
                if isinstance(row,dict) and (row.get('_studio_delete') or row.get('studio_retired')):values.pop(name,None)
                elif isinstance(row,dict):values[name]=copy.deepcopy(row)
            self._rows[kind]=values
        return self._rows[kind]
    def row(self,kind,name):
        if self.check:self.check(kind,name)
        return self.rows(kind).get(name)
    def bundles(self):
        if self._bundles is None:
            bundles={b['id']:b for b in studio_assets.library(self.root)['tilesets']}
            for (kind,key),value in self.overrides.items():
                if kind!='assets':continue
                if value.get('_studio_delete'):bundles.pop(key,None)
                else:bundles[key]=value
            self._bundles=list(bundles.values())
            for bundle in self._bundles:
                for sprite in bundle.get('sprites',[]):self.targets[studio_ow.name(bundle['id'],sprite['id'])]=dict(table='assets',id=bundle['id'],sprite=sprite['id'],frame=0)
        return self._bundles
    def art(self,kind,key):
        if kind not in self._art:
            import studio_species_art,studio_trainer_art,studio_item_art
            bundles=self.bundles();module={'species':studio_species_art,'trainers':studio_trainer_art,'items':studio_item_art}[kind]
            self._art[kind]={k:v for k,v in module.sprites(self.root,bundles).items() if k in self.targets}
        target=self.targets.get(key)
        if target and self.check:self.check('assets',target['id'])
        return self._art[kind].get(key)
    def decorate(self,card,table,key,binding=None):
        card['record_target']=dict(table=table,id=key)
        if binding and binding in self.targets:card['edit_target']=self.targets[binding]
        return card
