"""Real CLI preview uses unsaved context; never writes project assets."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import json, os, subprocess, sys, tempfile, unittest
from pathlib import Path

ROOT=Path(__file__).resolve().parents[3]
CLI=ROOT/'firered/tools/studio_content_tools.py'
class CliContextTests(unittest.TestCase):
    def test_unsaved_asset_explicit_and_job_environment(self):
        from test_studio_content import bundle
        import studio_content_tools as content
        value=bundle();context=dict(table='assets',id=value['id'],value=value,revision='new')
        plan=dict(operations=[dict(tool='assets.replace',target=value['id'],args_json=json.dumps(dict(value={**value,'name':'Edited'})))])
        expected=content.preview(plan,context)
        with tempfile.TemporaryDirectory() as folder:
            path=Path(folder)/'context.json';path.write_text(json.dumps(context));before=path.read_bytes()
            for explicit in (True,False):
                env={**os.environ,'STUDIO_PREVIEW_CONTEXT_FILE':str(path)}
                args=[sys.executable,str(CLI),'preview']+(['--context',str(path)] if explicit else [])
                if explicit:env['STUDIO_PREVIEW_CONTEXT_FILE']=str(path.parent/'missing.json')
                r=subprocess.run(args,input=json.dumps(plan),text=True,capture_output=True,cwd=ROOT,env=env)
                self.assertEqual(r.returncode,0,r.stderr);self.assertEqual(json.loads(r.stdout),expected)
            missing={**os.environ,'STUDIO_PREVIEW_CONTEXT_FILE':str(path.parent/'missing.json')}
            r=subprocess.run([sys.executable,str(CLI),'preview'],input=json.dumps(plan),text=True,capture_output=True,cwd=ROOT,env=missing)
            self.assertNotEqual(r.returncode,0,'missing snapshot must not silently fall back to saved data')
            self.assertEqual(path.read_bytes(),before)
            for invalid in ('[]','null','42'):
                path.write_text(invalid)
                r=subprocess.run([sys.executable,str(CLI),'preview','--context',str(path)],input=json.dumps(plan),text=True,capture_output=True,cwd=ROOT)
                self.assertNotEqual(r.returncode,0);self.assertIn('JSON object',r.stderr)

if __name__=='__main__':unittest.main()
