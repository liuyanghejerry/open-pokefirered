"""Original trade mail IDs must survive extraction without printed-word lookup."""
import unittest

from extract_ingame_trades import mail_word_ids


class TradeMailExtractionTests(unittest.TestCase):
    GROUPS = """#define EC_GROUP_SPEECH 0x7
#define EC_GROUP_POKEMON 0x15
#define EC_GROUP_POKEMON_2 0x0
#define EC_WORD_THAT_S (EC_GROUP_SPEECH << 9) | 0x1d
"""
    SPECIES = "#define SPECIES_JYNX 124\n#define SPECIES_TREECKO 277\n"

    def table(self, words):
        return "static const u16 sInGameTradeMailMessages[][10] = {\n    {" + ",".join(words) + "}\n};"

    def test_native_groups_and_internal_species_ids(self):
        words = ["EC_WORD_THAT_S"] * 6 + [
            "EC_POKEMON(JYNX)", "EC_POKEMON(TREECKO)", "EC_POKEMON2(TREECKO)"]
        self.assertEqual(mail_word_ids(self.table(words), self.GROUPS, self.SPECIES),
                         {"0": [0xe1d] * 6 + [0x2a7c, 0x2b15, 277]})

    def test_unknown_macro_or_missing_words_cannot_silently_change_identity(self):
        for words in (["EC_WORD_THAT_S"] * 8, ["EC_WORD_THAT_S"] * 8 + ["EC_WORD_UNKNOWN"]):
            with self.assertRaises(ValueError):
                mail_word_ids(self.table(words), self.GROUPS, self.SPECIES)
        with self.assertRaises(ValueError):
            mail_word_ids("", self.GROUPS, self.SPECIES)


if __name__ == "__main__":
    unittest.main()
