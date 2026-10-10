"""Run with python3 -m unittest discover -s firered/tools -p test_johto_editor.py."""
import copy
import json
import tempfile
import threading
import unittest
from pathlib import Path
from unittest.mock import patch
from urllib.request import Request, build_opener, ProxyHandler
from urllib.error import HTTPError
from http.server import ThreadingHTTPServer
import johto_editor_model as model
from johto_map_editor import Handler


class AuthoringTests(unittest.TestCase):
    def test_painting_water_cannot_silently_create_unsupported_bank(self):
        doc=model.default_cave_document()
        rows=[list(r) for r in doc['terrain']]
        rows[4][14]='~';rows[5][14]='.'
        doc['terrain']=[''.join(r) for r in rows]
        self.assertTrue(any('南侧' in e for e in model.diagnostics(doc)))

    def test_sealed_exit_or_floating_rock_cannot_be_saved(self):
        doc=model.default_cave_document()
        doc['terrain'][15]=doc['terrain'][15][:17]+'#'+doc['terrain'][15][18:]
        with self.assertRaisesRegex(ValueError,'出口'):
            model.save_document(doc,'new')
        doc=model.default_cave_document()
        doc['upper'][30]=doc['upper'][30][:34]+'1'+doc['upper'][30][35:]
        self.assertTrue(any('下方不是岩层' in e for e in model.diagnostics(doc)))

    def test_roundtrip_and_conflict_preserve_other_editors_work(self):
        with tempfile.TemporaryDirectory() as temp:
            path=Path(temp)/'azalea-houses.json'
            with patch.object(model,'project_path',return_value=path):
                doc=model.default_house_document()
                revision=model.save_document(doc,'new')
                loaded,etag=model.read_document(doc['id'])
                self.assertEqual((loaded,etag),(doc,revision))
                edited=copy.deepcopy(doc);edited['style']='components'
                current=model.save_document(edited,etag)
                with self.assertRaises(FileExistsError):model.save_document(doc,etag)
                self.assertEqual(model.read_document(doc['id']),(edited,current))

    def test_preview_does_not_write_game_or_editable_assets(self):
        paths=[p for p in (model.ROOT/'assets/johto').rglob('*') if p.is_file()]
        before={p:p.read_bytes() for p in paths}
        for project in model.PROJECTS:
            doc,_=model.read_document(project)
            first=model.preview(doc)
            self.assertEqual(first,model.preview(doc))
            self.assertTrue(first['image'].startswith('data:image/png;base64,'))
        self.assertEqual(before,{p:p.read_bytes() for p in paths})

    def test_http_editor_and_invalid_import(self):
        class QuietHandler(Handler):
            def log_message(self,*args):pass
        server=ThreadingHTTPServer(('127.0.0.1',0),QuietHandler)
        thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
        opener=build_opener(ProxyHandler({}));base=f'http://127.0.0.1:{server.server_port}'
        def post(path,doc,origin=None):
            headers={'Content-Type':'application/json'}
            if origin:headers['Origin']=origin
            return opener.open(Request(base+path,data=json.dumps(doc).encode(),headers=headers),timeout=10)
        try:
            for path,needle in [('/editor/','地图工坊'),('/editor/editor.js','finishStroke'),('/api/editor/projects','slowpoke-well')]:
                with opener.open(base+path) as response:self.assertIn(needle,response.read().decode())
            doc=model.default_cave_document();doc['corner_mode']='native'
            for endpoint in ('preview','lab','terraces'):
                with post('/api/editor/'+endpoint,{'document':doc}) as response:self.assertEqual(response.status,200)
            doc['terrain']=['invalid']
            with self.assertRaises(HTTPError) as error:post('/api/editor/save',{'document':doc,'revision':'new'})
            self.assertEqual(error.exception.code,400);error.exception.close()
            with self.assertRaises(HTTPError) as error:post('/api/editor/build',{},'http://unrelated.example')
            self.assertEqual(error.exception.code,403);error.exception.close()
        finally:
            server.shutdown();server.server_close();thread.join()


if __name__=='__main__':unittest.main()
