import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import json
import unittest
from unittest.mock import patch

import firered_studio as studio
import studio_content_tools as content
import studio_cave_source as cave
import studio_regions as regions
import studio_custom_tile_animation_fixture as art
import test_studio_record_removal as fixtures
from check_studio_assistant_script_catalog import hashes

MAP = 'Custom_Independent_Cave'


class IndependentCaveTests(unittest.TestCase):
    setUp = fixtures.RecordRemovalTests.setUp
    tearDown = fixtures.RecordRemovalTests.tearDown
    op = fixtures.RecordRemovalTests.op

    def proposal(self):
        return content.preview(dict(operations=[*art.initial_plan()['operations'],
            self.op('map.create',MAP,kind='cave',width=20,height=18),
            self.op('cave.paint',MAP,material='~',points=[[17,15]]),
            self.op('cave.paint',MAP,material='L',points=[[3,3]]),
            self.op('map.mount',MAP,asset=art.BUNDLE),
            self.op('cave.stamp',MAP,prefab=art.BUNDLE+':three_lights',mode='points',points=[[7,4]]),
            self.op('npc.create',MAP,local_id='LOCALID_CAVE_GUIDE',graphics_id='OBJ_EVENT_GFX_BOY',x=6,y=6,script='Studio_Delete_Script'),
            self.op('cave.resize',MAP,width=22,height=20),
            self.op('cave.border',MAP,width=2,height=1,terrain=['H#'])]))

    def test_create_edit_group_save_reload_events_region_and_delete(self):
        before=hashes(self.root);proposal=self.proposal()
        self.assertEqual(before,hashes(self.root))
        value=next(d['value'] for d in proposal['drafts'] if d['table']=='maps')
        self.assertEqual(value['source_document']['terrain'][15][17],'~')
        self.assertEqual(len(value['source_document']['custom_cells']),3,'former Well NPC coordinate is ordinary new-map ground')
        content.save_batch(proposal['drafts'])
        fresh=content.read_target('maps',MAP)
        self.assertEqual(fresh['value']['source_document'],value['source_document'])
        self.assertEqual((fresh['value']['width'],fresh['value']['height']),(22,20))
        self.assertEqual(fresh['value']['blocks'],cave.compile(value['source_document'])['blocks'])
        self.assertEqual(studio.read_map(MAP)['events']['objects'][0]['local_id'],'LOCALID_CAVE_GUIDE')
        self.assertEqual(regions.draft_thumbnail(MAP,fresh['value'])['image'],regions.thumbnail(MAP))
        layer=studio.studio_layouts.entry(self.root,MAP)
        self.assertIn('source_tileset',layer)
        self.assertEqual(layer['template_map'],cave.TEMPLATE)
        self.assertEqual(layer['source_tileset'],cave.compile(value['source_document'])['source_tileset'])
        saved=copy.deepcopy(layer)
        events=content.preview(dict(operations=[self.op('npc.update',MAP,local_id='LOCALID_CAVE_GUIDE',changes={'x':6,'y':7})]))
        content.save_batch(events['drafts'])
        self.assertEqual(studio.studio_layouts.entry(self.root,MAP)['source_tileset'],saved['source_tileset'])
        self.assertEqual(studio.studio_layouts.entry(self.root,MAP)['source_document'],saved['source_document'])
        change=content.preview(dict(operations=[self.op('cave.paint',MAP,material=',',points=[[6,8]])]))
        content.save_batch(change['drafts'])
        self.assertEqual(studio.read_map(MAP)['authoring']['document']['terrain'][8][6],',')
        content.save_batch(content.preview(dict(operations=[self.op('record.remove','maps:'+MAP)]))['drafts'])
        self.assertNotIn(MAP,studio.map_registry())
        self.assertNotIn(MAP,studio.studio_layouts.document(self.root)['maps'])

    def test_late_failure_rolls_back_source_derived_tiles_and_related_records(self):
        proposal=self.proposal();before=hashes(self.root);put=studio.studio_layouts.put
        def fail(root,name,value):
            put(root,name,value)
            if name==MAP and value.get('source_document',{}).get('terrain',['']*4)[3][3:4]=='L':
                raise OSError('late independent source failure')
        with patch.object(studio.studio_layouts,'put',side_effect=fail),self.assertRaisesRegex(OSError,'late independent'):
            content.save_batch(proposal['drafts'])
        self.assertEqual(before,hashes(self.root));self.assertNotIn(MAP,studio.map_registry())
        content.save_batch(proposal['drafts'])
        self.assertEqual(studio.read_map(MAP)['authoring']['document']['terrain'][3][3],'L')

    def test_direct_create_and_stale_revision_and_identity_guards(self):
        pending=content.preview(dict(operations=[self.op('map.create','Custom_Empty_Cave',kind='cave',width=9,height=7),self.op('cave.resize','Custom_Empty_Cave',width=10,height=8)]))
        self.assertEqual(pending['drafts'][0]['value']['width'],10)
        studio.create_map(MAP,None,9,7,None,'cave')
        data=studio.read_map(MAP);self.assertEqual(data['authoring']['preview']['anchors'],[])
        value=content.read_target('maps',MAP)['value'];wrong=copy.deepcopy(value['source_document']);wrong['id']='cave:Custom_Other'
        with self.assertRaisesRegex(ValueError,'标识'):
            studio.save_map(MAP,value['blocks'],data['revision'],source_document=wrong)
        doc=cave.resize(value['source_document'],10,8)
        studio.save_map(MAP,value['blocks'],data['revision'],source_document=doc)
        with self.assertRaises(FileExistsError):
            studio.save_map(MAP,value['blocks'],data['revision'],source_document=value['source_document'])
        fresh=studio.read_map(MAP);doc['border']=dict(width=2,height=1,terrain=['H#'])
        studio.save_map(MAP,fresh['blocks'],fresh['revision'],source_document=doc)
        self.assertIsNotNone(studio.studio_layouts.entry(self.root,MAP)['border_pattern'])
        fresh=studio.read_map(MAP);doc.pop('border')
        studio.save_map(MAP,fresh['blocks'],fresh['revision'],source_document=doc)
        self.assertIsNone(studio.studio_layouts.entry(self.root,MAP)['border_pattern'])
        with self.assertRaisesRegex(ValueError,'Custom_'):
            studio.create_map('NativeLooking',None,9,7,None,'cave')


if __name__=='__main__':unittest.main()
