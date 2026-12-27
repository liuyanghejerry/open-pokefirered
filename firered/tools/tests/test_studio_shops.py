import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy,json,unittest
import test_studio_dialogue as fixture
import firered_studio as studio
import studio_content_tools as content
class ShopTests(unittest.TestCase):
    setUp=fixture.DialogueTests.setUp
    tearDown=fixture.DialogueTests.tearDown
    def op(self,tool,target,**args):return dict(tool=tool,target=target,args_json=json.dumps(args))
    def test_stock_script_npc_batch(self):
        op=self.op;script='Studio_Test_Shop';before=self.info['events'].read_bytes()
        plan=dict(operations=[op('shop.stock','PalletTown',label='Test_Items',items=['POTION','POKE_BALL']),op('script.program',script,stmts={script:[['lock',[]],['faceplayer',[]],['pokemart',['Test_Items']],['release',[]],['end',[]]]}),op('npc.bind-script','PalletTown',local_id=self.npc,script=script)])
        proposal=content.preview(plan);self.assertEqual(self.info['events'].read_bytes(),before);content.save_batch(proposal['drafts']);saved=studio.read_record('events','PalletTown')['value'];self.assertEqual(saved['marts']['Test_Items'],['POTION','POKE_BALL']);self.assertEqual(saved['objects'][0]['script'],script)
        proposal=content.preview(dict(operations=[op('shop.stock','PalletTown',label='Test_Items',items=['POKE_BALL'])]));content.save_batch(proposal['drafts']);self.assertEqual(studio.read_record('events','PalletTown')['value']['marts']['Test_Items'],['POKE_BALL'])
    def test_remove_unused_and_stale_guard(self):
        op=self.op
        content.save_batch(content.preview(dict(operations=[op('shop.stock','PalletTown',label='Unused_Items',items=['POTION'])]))['drafts'])
        before=self.info['events'].read_bytes()
        proposal=content.preview(dict(operations=[op('shop.remove','PalletTown',label='Unused_Items')]))
        self.assertEqual(before,self.info['events'].read_bytes());content.save_batch(proposal['drafts'])
        self.assertNotIn('Unused_Items',studio.read_record('events','PalletTown')['value']['marts'])
        with self.assertRaises(FileExistsError):content.save_batch(proposal['drafts'])

    def test_remove_referenced_and_pending_script(self):
        op=self.op;script='Removal_Shop'
        content.save_batch(content.preview(dict(operations=[op('shop.stock','PalletTown',label='Used_Items',items=['POTION'])]))['drafts'])
        program=op('script.program',script,stmts={script:[['pokemart',['Used_Items']],['end',[]]]})
        before=self.info['events'].read_bytes()
        with self.assertRaisesRegex(ValueError,'库存仍被引用'):
            content.preview(dict(operations=[op('shop.remove','PalletTown',label='Used_Items'),program]))
        content.save_batch(content.preview(dict(operations=[program]))['drafts'])
        with self.assertRaisesRegex(ValueError,'库存仍被引用'):
            content.preview(dict(operations=[op('shop.remove','PalletTown',label='Used_Items')]))
        record=studio.read_record('events','PalletTown');del record['value']['marts']['Used_Items']
        with self.assertRaisesRegex(ValueError,'库存仍被引用'):
            studio.save_record('events','PalletTown',record['value'],record['revision'])
        self.assertEqual(before,self.info['events'].read_bytes())

    def test_remove_default_and_npc_reference(self):
        import studio_shops
        for events in (dict(marts={'Test':['POTION']},mart=['POTION']),dict(marts={'Test':['POTION']},objects=[dict(mart_label='Test')])):
            with self.assertRaises(ValueError):studio_shops.remove(self.root,events,'Test')

    def seed_used_stock(self):
        op=self.op;script='Migration_Shop'
        content.save_batch(content.preview(dict(operations=[op('shop.stock','PalletTown',label='Old_Items',items=['POTION']),op('script.program',script,stmts={script:[['pokemart',['Old_Items']],['end',[]]]})]))['drafts'])
        return script

    def migration_plan(self,script):
        op=self.op
        return dict(operations=[op('shop.remove','PalletTown',label='Old_Items'),op('shop.stock','PalletTown',label='New_Items',items=['ANTIDOTE']),op('script.program',script,replace=True,stmts={script:[['pokemart',['New_Items']],['end',[]]]})])

    def test_same_batch_migration_and_rollback(self):
        from unittest.mock import patch
        script=self.seed_used_stock();event=self.info['events'];program=studio.ROOT/'assets/scripts/objects.json';before={p:p.read_bytes() for p in (event,program)}
        proposal=content.preview(self.migration_plan(script))
        self.assertEqual(before,{p:p.read_bytes() for p in before})
        original=studio.save_record
        def fail_events(table,*args,**kwargs):
            if table=='events':raise OSError('injected event write failure')
            return original(table,*args,**kwargs)
        with patch.object(studio,'save_record',side_effect=fail_events),self.assertRaises(OSError):content.save_batch(proposal['drafts'])
        self.assertEqual(before,{p:p.read_bytes() for p in before})
        content.save_batch(proposal['drafts'])
        saved=studio.read_record('events','PalletTown')['value']['marts'];self.assertNotIn('Old_Items',saved);self.assertEqual(saved['New_Items'],['ANTIDOTE'])
        self.assertEqual(studio.read_record('scripts',script)['value']['stmts'][script][0],['pokemart',['New_Items']])

    def test_same_batch_script_and_stock_removal(self):
        script=self.seed_used_stock();op=self.op
        proposal=content.preview(dict(operations=[op('shop.remove','PalletTown',label='Old_Items'),op('record.remove','scripts:'+script)]))
        content.save_batch(proposal['drafts'])
        self.assertNotIn('Old_Items',studio.read_record('events','PalletTown')['value']['marts'])
        self.assertNotIn(script,studio.table_root('scripts')[3])

    def test_forged_before_cannot_bypass_pending_reference(self):
        script=self.seed_used_stock();proposal=content.preview(self.migration_plan(script))
        for draft in proposal['drafts']:
            if draft['table']=='scripts':draft['value']['stmts'][script][0]=['pokemart',['Old_Items']]
            if draft['table']=='events':draft['before']={}
        before=self.info['events'].read_bytes()
        with self.assertRaisesRegex(ValueError,'库存仍被引用'):content.save_batch(proposal['drafts'])
        self.assertEqual(before,self.info['events'].read_bytes())

    def test_bad_stock(self):
        for items in ([],['POTION','POTION'],['NONE'],['UNKNOWN']):
            with self.assertRaises(ValueError):content.preview(dict(operations=[self.op('shop.stock','PalletTown',label='Test_Items',items=items)]))
    def test_default_stock_alias(self):
        before=studio.read_record('events','PalletTown')['value'];before.update(mart=['POTION'],marts={'Test_Items':['POTION'],'Other':['ANTIDOTE']});self.info['events'].write_text(json.dumps(before))
        proposal=content.preview(dict(operations=[self.op('shop.stock','PalletTown',label='Test_Items',items=['POKE_BALL'])]));content.save_batch(proposal['drafts']);saved=studio.read_record('events','PalletTown')['value'];self.assertEqual(saved['mart'],['POKE_BALL']);self.assertEqual(saved['marts']['Other'],['ANTIDOTE'])
if __name__=='__main__':unittest.main()
