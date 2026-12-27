import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import unittest
import firered_studio as studio

class SpeciesPlaceholderTests(unittest.TestCase):
    def test_placeholder_has_no_fabricated_growth(self):
        record=studio.read_record('species','0')
        self.assertEqual(record['value']['name'],'NONE');self.assertNotIn('growth',record)
        studio.validate_record_value('species',record['value'],record['value'])
        ordinary=studio.read_record('species','1')
        self.assertEqual(ordinary['value']['name'],'BULBASAUR')
        self.assertIn('growth',ordinary)

if __name__=='__main__':unittest.main()
