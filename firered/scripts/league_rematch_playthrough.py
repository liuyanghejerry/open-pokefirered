"""Read-only roster evidence for ordinary postgame League challenges.

Expected species/levels are the EliteFour*2 and ChampionRematch* parties in
pret/pokefirered src/data/trainer_parties.h. Opponent order may change with the
original replacement AI; observe every actual battler, not a presumed order.
"""

from frlg import require
from sapphire_playthrough import observe_field_text


ROSTERS = {
    'LORELEI': (('DEWGONG', 64), ('CLOYSTER', 63), ('PILOSWINE', 63), ('JYNX', 66), ('LAPRAS', 66)),
    'BRUNO': (('STEELIX', 65), ('HITMONCHAN', 65), ('HITMONLEE', 65), ('STEELIX', 66), ('MACHAMP', 68)),
    'AGATHA': (('GENGAR', 66), ('CROBAT', 66), ('MISDREAVUS', 65), ('ARBOK', 68), ('GENGAR', 70)),
    'LANCE': (('GYARADOS', 68), ('DRAGONITE', 66), ('KINGDRA', 66), ('AERODACTYL', 70), ('DRAGONITE', 72)),
    'CHAMPION_SQUIRTLE': (('HERACROSS', 72), ('ALAKAZAM', 73), ('TYRANITAR', 72),
                         ('ARCANINE', 73), ('EXEGGUTOR', 73), ('BLASTOISE', 75)),
    'CHAMPION_BULBASAUR': (('HERACROSS', 72), ('ALAKAZAM', 73), ('TYRANITAR', 72),
                          ('GYARADOS', 73), ('ARCANINE', 73), ('VENUSAUR', 75)),
    'CHAMPION_CHARMANDER': (('HERACROSS', 72), ('ALAKAZAM', 73), ('TYRANITAR', 72),
                           ('EXEGGUTOR', 73), ('GYARADOS', 73), ('CHARIZARD', 75)),
}


class RematchRoster:
    """An observer has no game handle and cannot send input or advance RNG."""
    def __init__(self, trainer):
        self.expected = set(ROSTERS[trainer])
        self.seen = set()
        self.texts = []

    def __call__(self, state):
        observe_field_text(state, self.texts)
        battle = state.get('battle')
        if battle:
            opponent = (battle['foe'], battle['foe_lv'])
            require(opponent in self.expected, f'not the original rematch roster: {opponent}')
            self.seen.add(opponent)

    def complete(self):
        require(self.seen == self.expected,
                f'rematch evidence is missing opponents: {sorted(self.expected - self.seen)}')
        return sorted(self.seen)
