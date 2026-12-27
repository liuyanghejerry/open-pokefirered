import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json,shutil,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
import firered_studio as studio
import studio_content_tools as content

class ItemTests(unittest.TestCase):
    def setUp(self):
        original=studio.ROOT;self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name)
        (self.root/'assets').mkdir();(self.root/'crates').symlink_to(original/'crates')
        for src in (original/'assets').iterdir():
            dst=self.root/'assets'/src.name
            if src.name in ('items.json','item_icons.json'):shutil.copy2(src,dst)
            else:dst.symlink_to(src)
        self.patch=patch.object(studio,'ROOT',self.root);self.patch.start()
        self.before={n:(self.root/'assets'/n).read_bytes() for n in ('items.json','item_icons.json')}
    def tearDown(self):self.patch.stop();self.temp.cleanup()
    def test_create_batch_preserves_existing_ids_and_icon(self):
        plan=content.preview(dict(operations=[dict(tool='item.create',target='CUSTOM_POTION',args_json=json.dumps(dict(template='POTION',changes=dict(heal=35,display='Custom Potion'))))]))
        self.assertEqual((self.root/'assets/items.json').read_bytes(),self.before['items.json'])
        content.save_batch(plan['drafts'])
        old=json.loads(self.before['items.json']);new=json.loads((self.root/'assets/items.json').read_bytes())
        self.assertEqual(new[:-1],old)
        record=studio.read_record('items','CUSTOM_POTION')
        self.assertEqual(record['value']['heal'],35)
        self.assertEqual(record['value']['behavior'],'POTION')
        icons=json.loads((self.root/'assets/item_icons.json').read_bytes())
        self.assertEqual(icons['items']['CUSTOM_POTION'],icons['items']['POTION'])
        record['value']['name']='WRONG'
        with self.assertRaises(ValueError):studio.save_record('items','CUSTOM_POTION',record['value'],record['revision'])
    def test_description_roundtrip_and_visible_line_limit(self):
        description='Custom medicine.\nRestores 35 HP.\nUse on one Pokemon.'
        item=studio.studio_items.create(studio,'CUSTOM_TEXT','POTION',dict(heal=35,description=description))
        studio.save_record('items','CUSTOM_TEXT',item,'new')
        record=studio.read_record('items','CUSTOM_TEXT')
        self.assertEqual(record['value']['description'],description)
        for identity in ('CUSTOM_TEXT','POTION'):
            record=studio.read_record('items',identity)
            record['value']['description']='One\nTwo\nThree\nInvisible fourth'
            before=(self.root/'assets/items.json').read_bytes()
            with self.assertRaisesRegex(ValueError,'3 行'):
                studio.save_record('items',identity,record['value'],record['revision'])
            self.assertEqual((self.root/'assets/items.json').read_bytes(),before)

    def test_invalid_routes_and_values(self):
        for changes in (dict(heal=0),dict(heal=65536),dict(icon='missing'),dict(pocket='KEY_ITEMS')):
            with self.assertRaises(ValueError):studio.studio_items.create(studio,'CUSTOM_POTION','POTION',changes)
    def test_icon_failure_rolls_back_item(self):
        item=studio.studio_items.create(studio,'CUSTOM_POTION','POTION');write=studio.write_checked
        def fail(path,*args):
            if path.name=='item_icons.json':raise OSError('icon write failed')
            return write(path,*args)
        with patch.object(studio,'write_checked',side_effect=fail):
            with self.assertRaises(OSError):studio.save_record('items','CUSTOM_POTION',item,'new')
        for name,raw in self.before.items():self.assertEqual((self.root/'assets'/name).read_bytes(),raw)

if __name__=='__main__':unittest.main()
