import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import copy
import unittest
import studio_authoring as a
import test_studio_authoring_transactions as transactions


class MusicPreview(unittest.TestCase):
    setUp=transactions.ContentTransactionTests.setUp
    tearDown=transactions.ContentTransactionTests.tearDown

    def track(self):
        return dict(name='Theme',kind='bgm',rate=8000,channels=2,volume=63,loop_start=1,loop_end=3,samples=[100,-100,200,-200,300,-300,400,-400])

    def test_final_clone_binding_and_script_dependencies_without_writes(self):
        ops=[dict(action='create',table='audio',id='AUDIO_PROJECTION_THEME',value=self.track()),dict(action='clone',table='audio',id='AUDIO_PROJECTION_COPY',template='AUDIO_PROJECTION_THEME'),dict(action='put',table='map_settings',id='PalletTown',value=dict(music='AUDIO_PROJECTION_COPY'))]
        before=a.read()['revision'];original=copy.deepcopy(ops)
        result=a.projected_music_preview(ops,['MAP_PALLET_TOWN'],['AUDIO_PROJECTION_THEME'])
        self.assertEqual(result['map_music'],{'PalletTown':'AUDIO_PROJECTION_COPY'})
        self.assertEqual(set(result['music']),{'AUDIO_PROJECTION_THEME','AUDIO_PROJECTION_COPY'})
        self.assertEqual(result['music']['AUDIO_PROJECTION_COPY']['loop_start'],1)
        self.assertEqual(result['music']['AUDIO_PROJECTION_COPY']['channels'],2)
        result['music']['AUDIO_PROJECTION_THEME']['samples'][0]=0
        self.assertEqual(ops,original);self.assertEqual(a.read()['revision'],before)
        self.assertFalse((self.root/'assets/editor/audio.json').exists())

    def test_clear_binding_is_authoritative_and_native_silence_is_valid(self):
        a.save(dict(operations=[dict(action='create',table='audio',id='AUDIO_PROJECTION_SAVED',value=self.track()),dict(action='put',table='map_settings',id='PalletTown',value=dict(music='AUDIO_PROJECTION_SAVED'))]),a.read()['revision'])
        self.assertIn('AUDIO_PROJECTION_SAVED',a.projected_music_preview([],['PalletTown'],[])['music'])
        ops=[dict(action='put',table='map_settings',id='PalletTown',value=dict(music=None)),dict(action='put',table='map_settings',id='LavenderTown_VolunteerPokemonHouse',value=dict(music='MUS_NONE'))]
        before=a.read()['revision'];result=a.projected_music_preview(ops,['PalletTown','MAP_LAVENDER_TOWN_VOLUNTEER_POKEMON_HOUSE'],['MUS_SURF'])
        self.assertEqual(result['map_music'],{'PalletTown':None,'LavenderTown_VolunteerPokemonHouse':'MUS_NONE'})
        self.assertEqual(result['music'],{});self.assertEqual(a.read()['revision'],before)

    def test_unknown_and_wrong_kind_reject(self):
        ops=[dict(action='create',table='audio',id='AUDIO_PROJECTION_EFFECT',value=dict(name='Effect',kind='sfx',rate=8000,samples=[0]*80))]
        for maps,music in [(['MISSING'],[]),(['PalletTown'],['AUDIO_MISSING']),(['PalletTown'],['AUDIO_PROJECTION_EFFECT']),(['PalletTown'],['SE_SELECT'])]:
            with self.assertRaises(ValueError):a.projected_music_preview(ops,maps,music)
        for maps,music in [(None,[]),([],None),(['PalletTown']*1025,[]),([],[1])]:
            with self.assertRaises(ValueError):a.projected_music_preview([],maps,music)

if __name__=='__main__':unittest.main()
