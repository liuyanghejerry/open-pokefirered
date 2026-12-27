import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,tempfile,unittest
from pathlib import Path
from PIL import Image
import studio_assistant_visuals as visuals


def bundle():
    return dict(version=1,id='visual',name='Visual',palette=['#000000','#ff0000','#0000ff']+['#000000']*13,
        tiles=[dict(id='tile',name='Tile',pixels=[1]+[0]*63)],
        metatiles=[dict(id='meta',name='Meta',tiles=[dict(tile='tile',flip_x=True),None,None,None,dict(tile='tile',flip_y=True),None,None,None])],
        prefabs=[dict(id='prefab',name='Prefab',width=2,height=1,cells=['meta',None])],
        sprites=[dict(id='sprite',name='Sprite',width=8,height=8,frames=[[1]*64,[2]*64],fps=6)])

class VisualTests(unittest.TestCase):
    def test_selected_unsaved_frame_and_no_context_mutation(self):
        context=dict(table='assets',id='visual',value=bundle(),editing=dict(table='assets',id='visual',kind='sprites',item_id='sprite',frame=1))
        before=copy.deepcopy(context)
        with tempfile.TemporaryDirectory() as d:
            paths,meta=visuals.prepare(context,Path(d));im=Image.open(paths[0]);self.assertEqual(im.size,(64,64));self.assertEqual(im.getpixel((0,0)),(0,0,255));self.assertEqual(meta[0]['frame'],1);self.assertEqual(meta[0]['scale'],8)
        self.assertEqual(context,before)
    def test_all_sprite_frames_are_exact_and_labeled_without_mutating_pixels(self):
        for count,width,height in [(9,16,32),(64,8,8),(16,128,128)]:
            b=bundle();sprite=b['sprites'][0];sprite.update(width=width,height=height,frames=[])
            for frame in range(count):
                pixels=[0]*(width*height);pixels[frame%(width*height)]=1 if frame%2 else 2;sprite['frames'].append(pixels)
            c=dict(table='assets',id='visual',value=b,editing=dict(table='assets',id='visual',kind='sprites',item_id='sprite',frame=count-1));before=copy.deepcopy(c)
            with tempfile.TemporaryDirectory() as d:
                paths,meta=visuals.prepare(c,Path(d));self.assertEqual(len(paths),2);sheet=Image.open(paths[1]);m=meta[1];scale=m['scale']
                self.assertEqual(m['frame_count'],count);self.assertEqual(m['selected_frame'],count-1);self.assertEqual(m['scope'],'whole_selected_sprite_all_frames');self.assertEqual(m['image_index'],2)
                self.assertEqual(sheet.size,(m['width']*scale,m['height']*scale))
                for rect in m['frame_rects']:
                    frame=rect['frame'];x=frame%width;y=frame//width
                    self.assertEqual(sheet.getpixel(((rect['x']+x)*scale,(rect['y']+y)*scale)),(255,0,0) if frame%2 else (0,0,255))
                    self.assertEqual(rect['width'],width);self.assertEqual(rect['height'],height)
                self.assertEqual(c,before)
        c['value']['sprites'][0]['frames']=c['value']['sprites'][0]['frames'][:1];c['editing']['frame']=0
        with tempfile.TemporaryDirectory() as d:self.assertEqual(len(visuals.prepare(c,Path(d))[0]),1)

    def test_bundle_overview_groups_first_frames_and_downsampled_prefabs(self):
        b=bundle();b['prefabs'][0].update(width=32,height=1,cells=['meta']*32)
        c=dict(table='assets',id='visual',value=b,kind='sprites',selected='sprite',asset_overview=True);before=copy.deepcopy(c)
        with tempfile.TemporaryDirectory() as d:
            paths,meta=visuals.prepare(c,Path(d));self.assertEqual([m['image_index'] for m in meta],list(range(1,7)))
            sheets=[(Image.open(p),m) for p,m in zip(paths,meta) if m['kind']=='asset_overview'];self.assertEqual([m['group'] for _,m in sheets],['tiles','metatiles','prefabs','sprites'])
            for im,m in sheets:
                self.assertEqual(m['item_count'],1);entry=m['items'][0];self.assertEqual(entry['item_id'],b[m['group']][0]['id']);self.assertLessEqual(entry['x']+entry['width'],im.width);self.assertLessEqual(entry['y']+entry['height'],im.height)
                if m['group']=='sprites':self.assertEqual(entry['frame'],0);self.assertEqual(im.getpixel((entry['x'],entry['y'])),(255,0,0))
                if m['group']=='metatiles':self.assertEqual(im.getpixel((entry['x']+14,entry['y'])),(255,0,0))
                if m['group']=='prefabs':self.assertTrue(entry['downsampled']);self.assertEqual((entry['width'],entry['height']),(64,2))
        self.assertEqual(c,before)
        c['table']='project'
        with tempfile.TemporaryDirectory() as d,self.assertRaises(ValueError):visuals.prepare(c,Path(d))
    def test_overview_covers_maximum_tile_count_in_one_bounded_image(self):
        b=bundle();b['tiles'] += [dict(id='tile'+str(i),name='Tile',pixels=[1]*64) for i in range(1023)]
        c=dict(table='assets',id='visual',value=b,asset_overview=True)
        with tempfile.TemporaryDirectory() as d:
            paths,meta=visuals.prepare(c,Path(d));m=meta[0];self.assertEqual(m['group'],'tiles');self.assertEqual(len(m['items']),1024);self.assertEqual(m['items'][-1]['item_id'],'tile1022');self.assertLessEqual(m['width']*m['height'],2_000_000)

    def test_metatile_layers_flips_and_prefab_empty_cell(self):
        b=bundle();im=visuals.raster(b,'prefabs',b['prefabs'][0])
        self.assertEqual(im.size,(32,16));self.assertEqual(im.getpixel((7,0)),(255,0,0,255));self.assertEqual(im.getpixel((0,7)),(255,0,0,255));self.assertEqual(im.getpixel((0,0))[3],0);self.assertEqual(im.getpixel((23,0))[3],0)
        context=dict(table='assets',id='visual',value=b,kind='prefabs',selected='prefab')
        with tempfile.TemporaryDirectory() as d:
            p,m=visuals.prepare(context,Path(d));self.assertEqual(m[0]['width'],32);self.assertEqual(Image.open(p[0]).getpixel((0,0)),(242,246,246))
    def test_missing_selection_invalid_pixels_and_frame_reject(self):
        with tempfile.TemporaryDirectory() as d:
            folder=Path(d);self.assertEqual(visuals.prepare({'table':'project'},folder),([],[]))
            c=dict(table='assets',id='visual',value=bundle(),kind='sprites',selected='missing')
            with self.assertRaises(ValueError):visuals.prepare(c,folder)
            c['selected']='sprite';c['editing']=dict(table='assets',id='visual',kind='sprites',item_id='sprite',frame=-1)
            with self.assertRaises(ValueError):visuals.prepare(c,folder)
            c['editing']['frame']=0;c['value']['sprites'][0]['frames'][0][0]=16
            with self.assertRaises(ValueError):visuals.prepare(c,folder)
            self.assertEqual(list(folder.iterdir()),[])


class SceneVisualTests(unittest.TestCase):
    def context(self):
        import base64,io
        f=io.BytesIO();Image.new('RGB',(240,160),(21,43,65)).save(f,format='PNG')
        return dict(scene_preview=dict(scope='runtime_observation_only',frame=12,state={'frame':12},error=None,project_matches=True,form_matches=False,rendered_image=dict(frame=12,width=240,height=160,data_url='data:image/png;base64,'+base64.b64encode(f.getvalue()).decode())))
    def test_scene_attachment_matches_state_and_preserves_staleness(self):
        from studio_assistant import model_context
        c=self.context();before=copy.deepcopy(c)
        with tempfile.TemporaryDirectory() as d:
            paths,meta=visuals.prepare(c,Path(d));self.assertEqual(len(paths),1)
            im=Image.open(paths[0]);self.assertEqual(im.size,(720,480));self.assertEqual(im.getpixel((100,100)),(21,43,65));self.assertTrue(meta[0]['stale']);self.assertEqual(meta[0]['frame'],12)
        compact=model_context(c);self.assertNotIn('data:image',json.dumps(compact));self.assertTrue(compact['scene_preview']['rendered_image_omitted']);self.assertEqual(c,before)
    def test_invalid_scene_packets_reject(self):
        for key,value in [('frame',13),('width',241),('data_url','file:///tmp/private'),('data_url','data:image/png;base64,%%%')]:
            c=self.context();c['scene_preview']['rendered_image'][key]=value
            with tempfile.TemporaryDirectory() as d,self.assertRaises(ValueError):visuals.prepare(c,Path(d))
        c=self.context();c['scene_preview']['state']['frame']=11
        with tempfile.TemporaryDirectory() as d,self.assertRaises(ValueError):visuals.prepare(c,Path(d))
        c=self.context();c['scene_preview']['error']='render failed'
        with tempfile.TemporaryDirectory() as d,self.assertRaises(ValueError):visuals.prepare(c,Path(d))
    def test_combined_attachments_have_distinct_indices(self):
        c=self.context();c.update(table='assets',id='visual',value=bundle(),kind='tiles',selected='tile')
        with tempfile.TemporaryDirectory() as d:
            paths,meta=visuals.prepare(c,Path(d));self.assertEqual([m['image_index'] for m in meta],[1,2]);self.assertNotEqual(paths[0],paths[1])


class MapVisualTests(unittest.TestCase):
    def context(self):
        import base64,io
        f=io.BytesIO();im=Image.new('RGB',(32,48),(13,57,89));im.putpixel((17,23),(255,0,1));im.save(f,format='PNG')
        return dict(table='maps',id='Map',value={'width':2,'height':3},editing=dict(table='maps',id='Map',editor='map_canvas',width=2,height=3),map_preview=dict(scope='map_editor_observation_only',map_id='Map',width=2,height=3,tile_size=16,overlays=dict(grid=True,collision=False,upper=False,events=True,cursor=False,selection=False),rendered_image=dict(width=32,height=48,data_url='data:image/png;base64,'+base64.b64encode(f.getvalue()).decode())))
    def test_map_exact_pixels_and_non_mutating_prompt_compaction(self):
        from studio_assistant import model_context
        c=self.context();before=copy.deepcopy(c)
        with tempfile.TemporaryDirectory() as d:
            paths,meta=visuals.prepare(c,Path(d));im=Image.open(paths[0]);self.assertEqual(im.size,(32,48));self.assertEqual(im.getpixel((17,23)),(255,0,1));self.assertEqual(meta[0]['overlays'],c['map_preview']['overlays']);self.assertEqual(meta[0]['scope'],'whole_map_editor_canvas')
        self.assertNotIn('data:image',json.dumps(model_context(c)));self.assertEqual(c,before)
        c['table']='project';c['id']='content';c['value']={'operations':[]}
        with tempfile.TemporaryDirectory() as d:self.assertEqual(len(visuals.prepare(c,Path(d))[0]),1)
    def test_map_mismatches_and_malformed_packets_reject(self):
        for section,key,value in [('map_preview','map_id','Other'),('map_preview','width',1),('map_preview','width',True),('map_preview','width',257),('map_preview','scope','runtime_observation_only'),('map_preview','omitted_reason','pending'),('editing','id','Other'),('value','height',2)]:
            c=self.context();c[section][key]=value
            with tempfile.TemporaryDirectory() as d,self.assertRaises(ValueError):visuals.prepare(c,Path(d))
        for key,value in [('width',16),('data_url','file:///tmp/no'),('data_url','data:image/png;base64,%%%')]:
            c=self.context();c['map_preview']['rendered_image'][key]=value
            with tempfile.TemporaryDirectory() as d,self.assertRaises(ValueError):visuals.prepare(c,Path(d))
        c=self.context();c['map_preview']['overlays']['grid']='yes'
        with tempfile.TemporaryDirectory() as d,self.assertRaises(ValueError):visuals.prepare(c,Path(d))
    def test_pending_map_does_not_attach_old_image(self):
        c=self.context();del c['map_preview']['rendered_image'];c['map_preview']['omitted_reason']='pending'
        with tempfile.TemporaryDirectory() as d:self.assertEqual(visuals.prepare(c,Path(d)),([],[]))

if __name__=='__main__':unittest.main()
