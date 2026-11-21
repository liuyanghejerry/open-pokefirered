"""Ordinary questionnaire, title-menu receipt and deliveryman input drivers.

The production menu supplies the existing offline WC3 carrier. These helpers
never install a packet, ticket, flag or edited save through a debug command.
"""
import json
from pathlib import Path
import select
import subprocess

from frlg import require
import playthrough_frlg as p
from sapphire_playthrough import scene

PHRASE = (0x0209, 0x140B, 0x1030, 0x102A)  # LINK TOGETHER WITH ALL
ENABLED = 'FLAG_SYS_MYSTERY_GIFT_ENABLED'
CARDS = {
    'aurora': ('AURORA_TICKET', 'FLAG_RECEIVED_AURORA_TICKET', 'FLAG_ENABLE_SHIP_BIRTH_ISLAND'),
    'mystic': ('MYSTIC_TICKET', 'FLAG_RECEIVED_MYSTIC_TICKET', 'FLAG_ENABLE_SHIP_NAVEL_ROCK'),
}


def chat_ready(g):
    for _ in range(2000):
        chat = g.st().get('profile_chat_native')
        require(not chat or not chat.get('error'), 'the real questionnaire editor reported an error')
        if chat and chat['ready_for_input']:
            return chat
        g.step(1)
    raise AssertionError('the questionnaire editor did not release input')


def chat_key(g, button):
    chat_ready(g)
    g.tap(button, gap=1)


def chat_grid(g, cursor, x, y):
    for _ in range(200):
        current = chat_ready(g)[cursor]
        cx, cy = current[:2]
        cy += current[2] if len(current) == 3 else 0
        if (cx, cy) == (x, y):
            return
        chat_key(g, ('down' if cy < y else 'up') if cy != y else
                 ('right' if cx < x else 'left'))
    raise AssertionError(f'the questionnaire {cursor} cursor did not reach {(x, y)}')


def chat_word(g, field, native_id):
    require(chat_ready(g)['stage'] == 'Field', 'select a questionnaire field first')
    chat_grid(g, 'main', field % 2, field // 2)
    chat_key(g, 'a')
    chat = chat_ready(g)
    require(chat['stage'] == 'Group' and native_id >> 9 in chat['groups'], 'the word group must actually be available')
    position = chat['groups'].index(native_id >> 9)
    chat_grid(g, 'group', position % 2, position // 2)
    chat_key(g, 'a')
    chat = chat_ready(g)
    require(chat['stage'] == 'Word' and native_id in chat['word_ids'], 'the native word must actually be available')
    position = chat['word_ids'].index(native_id)
    chat_grid(g, 'word', position % 2, position // 2)
    chat_key(g, 'a')
    require(chat_ready(g)['fields'][field] == native_id, 'the selected word must fill the actual field')


def questionnaire(g, words=PHRASE, *, decline=False, cancel=False):
    grid = g.cmd(cmd='get_map')
    paper = [(x, y) for y, row in enumerate(grid['behaviors']) for x, behavior in enumerate(row) if behavior == 0x8F]
    require(len(paper) == 1, 'use the original mart questionnaire paper')
    x, y = paper[0]
    p.walk(g, x, y + 1)
    scene(g, [], [])
    g.face('up')
    g.tap('a')
    texts = []
    def yes_no(state):
        interaction = state.get('field_interaction') or {}
        choice = interaction.get('yes_no') or (interaction.get('dialogue') or {}).get('yes_no')
        return choice and choice.get('input_ready')
    scene(g, texts, [], stop_when=yes_no)
    require(yes_no(g.st()), 'wait for the native questionnaire YES/NO owner')
    if decline:
        g.tap('down')
    g.tap('a')
    if not decline:
        require(chat_ready(g)['template'] == 14, 'the paper must open the questionnaire, not the trainer profile')
        for field, word in enumerate(words):
            chat_word(g, field, word)
        chat_key(g, 'b' if cancel else 'start')
        if cancel:
            chat_key(g, 'up')  # original cancellation question defaults to NO
        chat_key(g, 'a')
    scene(g, texts, [])
    return texts


class Startup:
    """Own one silent production Root process, allowing input and observation."""
    def __init__(self, binary, directory):
        self.directory = Path(directory).resolve()
        require((self.directory / 'save.json').is_file(), 'an ordinary private SAVE must already exist')
        self.log = open(self.directory / 'startup.log', 'a')
        self.proc = subprocess.Popen([str(Path(binary).resolve()), str(self.directory)],
                                     cwd=self.directory, stdin=subprocess.PIPE,
                                     stdout=subprocess.PIPE, stderr=self.log, text=True, bufsize=1)

    def cmd(self, **command):
        self.proc.stdin.write(json.dumps(command) + '\n')
        self.proc.stdin.flush()
        ready, _, _ = select.select([self.proc.stdout], [], [], 30)
        require(ready, 'startup process did not answer its live command')
        line = self.proc.stdout.readline()
        require(line, f'startup process exited: {self.proc.poll()}')
        result = json.loads(line)
        require(result['ok'], f'startup command failed: {result}')
        return result['data']

    def state(self):
        return self.cmd(cmd='state')

    def step(self, frames=1, buttons=()):
        return self.cmd(cmd='step', frames=frames, buttons=list(buttons))

    def tap(self, button):
        self.step(1, [button])
        return self.step(8)

    def until(self, predicate, budget=4000):
        for _ in range(budget // 4):
            state = self.state()
            if predicate(state):
                return state
            self.step(4)
        raise AssertionError(f'startup condition not reached: {self.state()}')

    def gift(self, phase):
        return self.until(lambda s: (s.get('mystery_gift') or {}).get('phase') == phase
                          and s['mystery_gift']['ready'])

    def main_menu(self):
        for _ in range(100):
            if self.state().get('main_menu'):
                self.step(120)
                return
            self.tap('a')
            self.step(30)
        raise AssertionError('the original title did not reach its main menu')

    def enter_gift(self):
        save = json.loads((self.directory / 'save.json').read_text())
        require(ENABLED in save['flags'] + save['story_flags'], 'Mystery Gift must be enabled by the saved questionnaire')
        self.main_menu()
        self.tap('down')
        self.tap('down')
        self.tap('a')
        self.gift('Top')

    def choose_carrier(self, card, *, replace=False):
        """Choose a real carrier, leaving any replacement questions pending."""
        require(card in CARDS, 'choose an available offline event carrier')
        self.gift('Top')
        self.tap('a')  # WONDER CARDS
        if replace:
            self.gift('Card')
            self.tap('a')
            self.gift('CardOptions')
            self.tap('a')  # RECEIVE
        else:
            self.gift('NoGift')
            self.tap('a')
        self.gift('Source')
        self.tap('a')
        self.gift('Carrier')
        if card == 'mystic':
            self.tap('down')
        self.tap('a')

    def receive(self, card, *, replace=False, unreceived=False):
        require(not unreceived or replace, 'an unreceived-gift warning only belongs to replacement')
        self.choose_carrier(card, replace=replace)
        if replace:
            self.gift('ReplaceConfirm')
            self.tap('a')
            if unreceived:
                self.gift('UnreceivedReplaceConfirm')
                self.tap('a')
        self.gift('SaveResult')

    def continue_game(self, *, expected_position=None):
        """Use actual Title Continue and wait past any quest recap.

        Normal saves resume where saved. A forced Hall of Fame save still
        names that room, but its original Continue warp leads to Pallet Town;
        its caller supplies that expected destination without editing the save.
        Oak's first postgame conversation can take input as soon as the recap
        ends. Leave the conversation open for its caller.
        """
        if self.state().get('mystery_gift'):
            if self.state()['mystery_gift']['phase'] == 'SaveResult':
                self.tap('a')
            self.gift('Top')
            self.tap('b')
            self.until(lambda s: s.get('scene') == 'title' and not s.get('mystery_gift'))
        self.main_menu()
        self.tap('a')
        saved = json.loads((self.directory / 'save.json').read_text())
        destination = ((saved['map'], saved['x'], saved['y'])
                       if expected_position is None else expected_position)
        for _ in range(600):
            state = self.state()
            game = state.get('game') or {}
            recap = game.get('quest_log_playback') or {}
            require(not recap.get('error'), 'the original quest recap reported an error')
            field_ready = game.get('mode') == 'overworld' and not game.get('locked')
            oak_dialogue = (saved['map'] == 'PokemonLeague_HallOfFame'
                            and game.get('map') == 'PalletTown' and game.get('mode') == 'dialog'
                            and game.get('script') == 'PalletTown_OnFrame')
            if state.get('started') and (recap.get('controller') or recap.get('pending')):
                self.tap('b')  # the player's normal skip for Previously...
            elif state.get('started') and not game.get('warp') and (field_ready or oak_dialogue):
                require((game['map'], game['x'], game['y']) == destination,
                        'Continue must finish at the expected position, after the quest recap')
                return state
            self.step(8)
        raise AssertionError(f'Continue did not finish the quest recap: {game.get("map")}, {recap}')

    def close(self):
        self.proc.stdin.close()
        try:
            require(self.proc.wait(timeout=15) == 0, 'startup process failed')
        finally:
            if self.proc.poll() is None:
                self.proc.terminate()
                self.proc.wait(timeout=15)
            self.proc.stdout.close()
            self.log.close()


def deliveryman(g, card):
    ticket, receipt, ship = CARDS[card]
    require(g.pos()[0] == 'VermilionCity_Mart', 'continue at the actually saved mart')
    p.enter_warp(g, (4, 7), 'down', expect_map='VermilionCity')
    p.enter_warp(g, (15, 6), 'up', expect_map='VermilionCity_PokemonCenter_1F')
    p.enter_warp(g, (1, 6), 'up', expect_map='VermilionCity_PokemonCenter_2F')
    p.walk(g, 2, 6)
    p.walk(g, 2, 4)
    p.walk(g, 1, 4)
    g.face('up')
    before = g.bag_count(ticket)
    g.tap('a')
    texts = []
    scene(g, texts, [])
    require(g.bag_count(ticket) == before + 1, 'the original deliveryman must award exactly one ticket')
    require({receipt, ship}.issubset(g.st()['flags']), 'the actual RAM script must set receipt and ship permissions')
    g.tap('a')
    scene(g, texts, [])
    require(g.bag_count(ticket) == before + 1, 'talking again must not duplicate the ticket')
    return texts
