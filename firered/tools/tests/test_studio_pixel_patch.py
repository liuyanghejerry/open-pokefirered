import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
from pathlib import Path
from studio_pixel_patch import apply,copy_frame
import studio_content_tools as tools
class PixelPatchTests(unittest.TestCase):
    def setUp(self):
        self.bundle=json.loads((Path(__file__).resolve().parents[2]/'examples/spring-garden/art-drafts/gardener-indexed.json').read_text())
        self.args=dict(kind='sprites',item=self.bundle['sprites'][0]['id'],frame=8,pixels=[[2,3,15],[3,3,0]])
    def test_exact_frame_pixels_and_input_preserved(self):
        before=copy.deepcopy(self.bundle);expected=copy.deepcopy(before)
        expected['sprites'][0]['frames'][8][3*16+2]=15;expected['sprites'][0]['frames'][8][3*16+3]=0
        self.assertEqual(apply(self.bundle,self.args),expected);self.assertEqual(self.bundle,before)
    def test_frame_copy_mirrors_without_changing_other_content(self):
        b=copy.deepcopy(self.bundle);sprite=b['sprites'][0];w,h=sprite['width'],sprite['height'];sprite['frames'][0]=[i%16 for i in range(w*h)];before=copy.deepcopy(b)
        for flip_x,flip_y,target in [(False,False,8),(True,False,8),(False,True,8),(True,True,0)]:
            args=dict(item=sprite['id'],source_frame=0,target_frame=target,flip_x=flip_x,flip_y=flip_y)
            expected=copy.deepcopy(b);expected['sprites'][0]['frames'][target]=[sprite['frames'][0][(h-1-y if flip_y else y)*w+(w-1-x if flip_x else x)] for y in range(h) for x in range(w)]
            out=copy_frame(b,args);self.assertEqual(out,expected);self.assertEqual(b,before)
            out['sprites'][0]['frames'][target][0]=15;self.assertEqual(b,before)
        for change in [dict(source_frame=True),dict(target_frame=-1),dict(source_frame=9),dict(item='missing'),dict(flip_x=1),dict(extra=0)]:
            with self.assertRaises(ValueError):copy_frame(b,dict(item=sprite['id'],source_frame=0,target_frame=8,**{})|change)
    def test_shared_preview_copies_then_refines_only_target_frame(self):
        b=copy.deepcopy(self.bundle);b['id']='studio-frame-copy-test';args=dict(item=b['sprites'][0]['id'],source_frame=0,target_frame=8)
        ops=[dict(tool='assets.frame.copy',target=b['id'],args_json=json.dumps(args)),dict(tool='assets.paint',target=b['id'],args_json=json.dumps(self.args))]
        result=tools.preview(dict(operations=ops),dict(table='assets',id=b['id'],value=b,revision='new'))
        self.assertEqual(result['drafts'][0]['before'],b);self.assertEqual(result['drafts'][0]['value'],apply(copy_frame(b,args),self.args))

    def test_tile_source_keeps_other_pixels_and_sprites(self):
        b=copy.deepcopy(self.bundle);b['tiles']=[dict(id='tile',name='Tile',pixels=[0]*64)]
        expected=copy.deepcopy(b);expected['tiles'][0]['pixels'][63]=7
        self.assertEqual(apply(b,dict(kind='tiles',item='tile',pixels=[[7,7,7]])),expected)
        with self.assertRaises(ValueError):apply(b,dict(kind='tiles',item='tile',frame=1,pixels=[[0,0,1]]))

    def test_bad_ranges_types_duplicates_and_composites_reject(self):
        for changes in [dict(frame=9),dict(frame=True),dict(kind='prefabs'),dict(item='missing'),dict(pixels=[]),dict(pixels=[[16,0,1]]),dict(pixels=[[0,-1,1]]),dict(pixels=[[0,0,16]]),dict(pixels=[[True,0,1]]),dict(pixels=[[0,0,1],[0,0,2]]),dict(extra=1)]:
            with self.subTest(changes=changes),self.assertRaises(ValueError):apply(self.bundle,{**self.args,**changes})
    def test_shared_preview_composes_sparse_operations_with_unsaved_asset(self):
        b=copy.deepcopy(self.bundle);b['id']='studio-pixel-patch-test'
        context=dict(table='assets',id=b['id'],value=b,revision='new')
        args={**self.args,'pixels':[[1,1,3]]};ops=[dict(tool='assets.paint',target=b['id'],args_json=json.dumps(a)) for a in [self.args,args]]
        proposal=tools.preview(dict(operations=ops),context)
        self.assertEqual(len(proposal['drafts']),1);draft=proposal['drafts'][0]
        self.assertEqual(draft['before'],b);self.assertEqual(draft['value'],apply(apply(b,self.args),args));self.assertEqual(context['value'],b)
if __name__=='__main__':unittest.main()
