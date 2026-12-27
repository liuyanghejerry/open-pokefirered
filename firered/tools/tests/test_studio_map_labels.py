import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import unittest
import firered_studio as studio
import studio_map_settings as settings
import studio_authoring as authoring
import test_studio_authoring_transactions as fixtures


class MapLabelValidationTests(unittest.TestCase):
    def test_native_font_width_and_optional_reset(self):
        state={'registry':{'Map':{}},'tables':{'audio':{}}}
        for name in (None,'Spring Garden','SPRING PATH'):
            settings.validate(studio.ROOT,'Map',{'display_name':name},state)
        for name in ('', ' Spring', 'Spring ', '春泉花园', 'BAD\nNAME', 'W'*40, 'I'*41, 123):
            with self.subTest(name=name), self.assertRaises(ValueError):
                settings.validate(studio.ROOT,'Map',{'display_name':name},state)
        with self.assertRaisesRegex(ValueError,'104'):
            settings.validate(studio.ROOT,'Map',{'display_name':'W'*20},state)


class MapLabelTransactionTests(unittest.TestCase):
    setUp=fixtures.ContentTransactionTests.setUp
    tearDown=fixtures.ContentTransactionTests.tearDown

    def test_new_map_label_persists_and_null_restores_default(self):
        operations=[dict(action='create',table='maps',id='Studio_Label_Test',value=dict(template_map='PalletTown',width=8,height=8,fill=12289)),
                    dict(action='put',table='map_settings',id='Studio_Label_Test',value=dict(music='MUS_PALLET',display_name='Spring Garden'))]
        revision=authoring.read()['revision']
        authoring.plan(operations)
        self.assertFalse(settings.path(self.root).exists())
        authoring.save(dict(operations=operations),revision)
        self.assertEqual(settings.document(self.root)['maps']['Studio_Label_Test']['display_name'],'Spring Garden')
        self.assertIn('Studio_Label_Test',studio.map_registry())
        authoring.save(dict(operations=[dict(action='put',table='map_settings',id='Studio_Label_Test',value=dict(music='MUS_PALLET',display_name=None))]),authoring.read()['revision'])
        self.assertIsNone(settings.document(self.root)['maps']['Studio_Label_Test']['display_name'])
        self.assertIn('Studio_Label_Test',studio.map_registry())


if __name__=='__main__':unittest.main()
