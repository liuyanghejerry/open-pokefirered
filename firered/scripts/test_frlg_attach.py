"""Controller handoff must preserve an already-running game's state/process."""
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
import frlg

class Client:
    def __init__(self, port):self.port=port;self.requests=[];self.closed=False
    def cmd(self, **request):
        self.requests.append(request)
        return {'ok':True,'data':{'map':'Route4_PokemonCenter_1F','mode':'dialog'}}
    def close(self):self.closed=True

class Attach(unittest.TestCase):
    def test_attach_and_close_do_not_spawn_load_step_or_terminate_game(self):
        with patch.object(frlg,'DebugClient',Client),patch.object(frlg.subprocess,'Popen')as spawn:
            game=frlg.Game.attach(43495)
            self.assertEqual(game.d.requests,[])
            self.assertEqual(game.cmd(cmd='get_state')['mode'],'dialog')
            self.assertEqual(game.d.requests,[{'cmd':'get_state'}])
            game.close();self.assertTrue(game.d.closed);spawn.assert_not_called()
    def test_attached_trace_records_physical_inputs_and_omits_polling(self):
        with tempfile.TemporaryDirectory()as tmp,patch.object(frlg,'DebugClient',Client):
            trace=Path(tmp)/'trace.jsonl';game=frlg.Game.attach(43495,trace=trace)
            game.cmd(cmd='get_state');game.cmd(cmd='input_frame',buttons=['a']);game.close()
            rows=trace.read_text().splitlines();self.assertEqual(len(rows),1)
            self.assertIn('input_frame',rows[0]);self.assertNotIn('get_state',rows[0])

if __name__=='__main__':unittest.main()
