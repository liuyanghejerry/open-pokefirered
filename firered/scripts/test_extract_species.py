"""Original gender constants and selective species-resource regeneration."""

import importlib.util
import json
from pathlib import Path
import tempfile
import unittest


CONVERTER = Path(__file__).resolve().parents[1] / 'tools/firered-asset-converter/convert.py'
spec = importlib.util.spec_from_file_location('species_converter', CONVERTER)
converter = importlib.util.module_from_spec(spec)
spec.loader.exec_module(converter)


class SpeciesExtractionTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.ref = self.root / 'reference'
        self.out = self.root / 'output'
        self.out.mkdir()
        (self.ref / 'src/data/pokemon').mkdir(parents=True)
        (self.ref / 'include/constants').mkdir(parents=True)
        entries = [('JYNX', 'MON_FEMALE'), ('TAUROS', 'MON_MALE'),
                   ('ELECTRODE', 'MON_GENDERLESS'), ('CHARMANDER', 'PERCENT_FEMALE(12.5)'),
                   ('MR_MIME', 'PERCENT_FEMALE(50)'), ('NIDORAN_F', 'MON_FEMALE'),
                   ('NIDORAN_M', 'MON_MALE')]
        blocks = ['[SPECIES_NONE] = {0},']
        for name, gender in entries:
            blocks.append(f'''[SPECIES_{name}] = {{
        .genderRatio = {gender},
        .itemCommon = ITEM_NONE,
        .itemRare = ITEM_ORAN_BERRY,
    }},''')
        (self.ref / 'src/data/pokemon/species_info.h').write_text('\n'.join(blocks))
        (self.ref / 'src/data/battle_moves.h').write_text('')
        (self.ref / 'include/constants/pokemon.h').write_text('#define TYPE_NORMAL 0\n')

    def test_fixed_and_percentage_gender_entries_use_original_bytes(self):
        dex = converter.extract_pokedex_moves(self.ref, self.out)
        gender = {s['name']: s['gender_ratio'] for s in dex['species'] if s['name'] != 'NONE'}
        self.assertEqual(gender, {'JYNX': 254, 'TAUROS': 0, 'ELECTRODE': 255,
                                 'CHARMANDER': 31, 'MR_MIME': 127,
                                 'NIDORAN_F': 254, 'NIDORAN_M': 0})

    def test_selective_updates_preserve_unrelated_species_and_move_fields(self):
        for compact, newline in [(True, ''), (False, '\n')]:
            with self.subTest(compact=compact):
                data = {'species': [{'name': 'JYNX', 'gender_ratio': 255,
                                     'wild_held_items': ['CUSTOM_ITEM', None],
                                     'base_hp': 65, 'extra': {'preserve': True}}],
                        'moves': [{'name': 'CUSTOM_MOVE', 'pp': 7}], 'types': {'CUSTOM': 21}}
                path = self.out / 'pokedex.json'
                path.write_text(json.dumps(data, indent=None if compact else 1,
                                           separators=(',', ':') if compact else None) + newline)
                converter.update_gender_ratios(self.ref, self.out)
                data['species'][0]['gender_ratio'] = 254
                self.assertEqual(json.loads(path.read_text()), data)
                self.assertEqual(path.read_text().endswith('\n'), bool(newline))
                converter.update_wild_held_items(self.ref, self.out)
                data['species'][0]['wild_held_items'] = [None, 'ORAN_BERRY']
                self.assertEqual(json.loads(path.read_text()), data)


if __name__ == '__main__':
    unittest.main()
