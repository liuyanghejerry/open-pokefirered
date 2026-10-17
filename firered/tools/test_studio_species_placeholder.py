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
