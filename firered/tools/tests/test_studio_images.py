import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import base64,io,json,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
from PIL import Image
import studio_images as images

class ImageDraftTests(unittest.TestCase):
    def png(self):
        b=io.BytesIO();im=Image.new('RGBA',(16,32),(0,0,0,0));im.putpixel((8,8),(40,90,60,255));im.save(b,format='PNG');return b.getvalue()
    def test_external_draft_preserves_alpha_metadata_and_separation(self):
        with tempfile.TemporaryDirectory() as t:
            root=Path(t);request=dict(name='Gardener',prompt='A front view',columns=1,rows=1)
            d=images.import_draft(root,request,'data:image/png;base64,'+base64.b64encode(self.png()).decode(),'codex-imagegen')
            self.assertEqual(d['provider'],'codex-imagegen');self.assertEqual(d['status'],'draft');self.assertEqual(d['frame_height'],32)
            im=Image.open(images.folder(root)/(d['id']+'.png'));self.assertEqual(im.getpixel((0,0)),(0,0,0,0));self.assertEqual(im.getpixel((8,8)),(40,90,60,255))
            self.assertEqual(len(images.drafts(root)),1);self.assertFalse((root/'assets/editor/tilesets.json').exists())
            self.assertEqual(images.read(root,d['id'])['image'],d['image'])
    def test_invalid_import_does_not_write_and_failed_write_rolls_back(self):
        with tempfile.TemporaryDirectory() as t:
            root=Path(t)
            for image in ['file:///etc/passwd','data:image/png;base64,???','data:image/png;base64,'+base64.b64encode(b'not png').decode()]:
                with self.assertRaises(ValueError):images.import_draft(root,dict(prompt='draft'),image)
            self.assertEqual(images.drafts(root),[])
            with patch.object(Path,'write_text',side_effect=OSError('disk full')):
                with self.assertRaises(OSError):images.store_draft(root,dict(prompt='draft'),self.png(),'test','upload')
            self.assertEqual(list(images.folder(root).iterdir()),[])

class ImageGenerationTests(unittest.TestCase):
    def test_success_creates_only_a_draft_with_requested_grid(self):
        raw=ImageDraftTests().png();calls=[]
        def transport(req,timeout):
            calls.append(req);payload=json.loads(req.data)
            self.assertEqual(req.full_url,'https://api.openai.com/v1/images/generations');self.assertEqual(req.method,'POST')
            self.assertEqual(payload['n'],1);self.assertEqual(payload['output_format'],'png');self.assertEqual(payload['background'],'transparent')
            self.assertEqual(timeout,240)
            return io.BytesIO(json.dumps({'data':[{'b64_json':base64.b64encode(raw).decode()}]}).encode())
        with tempfile.TemporaryDirectory() as t,patch.dict('os.environ',{'OPENAI_API_KEY':'test-secret','FIRERED_IMAGE_MODEL':'test-model'}):
            root=Path(t);d=images.generate(root,dict(prompt='walking gardener',columns=2,rows=2),transport)
            self.assertEqual((d['columns'],d['rows']),(2,2));self.assertEqual(d['status'],'draft');self.assertEqual(d['model'],'test-model')
            self.assertEqual(len(calls),1);self.assertEqual(len(images.drafts(root)),1)
            self.assertNotIn('test-secret',json.dumps(d));self.assertFalse((root/'assets/editor/tilesets.json').exists())
    def test_invalid_responses_do_not_create_artifacts(self):
        responses=[b'not json',b'null',b'{}',b'{"data":[]}',b'{"data":[{}]}',b'{"data":[{"b64_json":"???"}]}',b'{"data":[{"url":"https://example.invalid/image.png"}]}',b'\xff']
        with tempfile.TemporaryDirectory() as t,patch.dict('os.environ',{'OPENAI_API_KEY':'test-secret'}):
            for body in responses:
                with self.subTest(body=body),self.assertRaisesRegex(ValueError,'图片数据'):
                    images.generate(Path(t),dict(prompt='draft'),lambda *a,**k:io.BytesIO(body))
                self.assertEqual(images.drafts(Path(t)),[])
    def test_size_bounds_and_missing_key_never_store_or_retry(self):
        with tempfile.TemporaryDirectory() as t:
            root=Path(t)
            with patch.dict('os.environ',{},clear=True),self.assertRaisesRegex(ValueError,'未配置'):
                images.generate(root,dict(prompt='draft'),lambda *a,**k:self.fail('must not connect'))
            with patch.dict('os.environ',{'OPENAI_API_KEY':'test-secret'}):
                with patch.object(images,'MAX_IMAGE_BYTES',8),self.assertRaisesRegex(ValueError,'图片数据'):
                    images.generate(root,dict(prompt='draft'),lambda *a,**k:io.BytesIO(json.dumps({'data':[{'b64_json':'A'*32}]}).encode()))
                with self.assertRaisesRegex(ValueError,'大小限制'):
                    images.generate(root,dict(prompt='draft'),lambda *a,**k:io.BytesIO(b' '*(40*1024*1024+1)))
            self.assertEqual(images.drafts(root),[])

    def test_transport_errors_are_actionable_and_not_retried(self):
        from urllib.error import HTTPError,URLError
        cases=[(HTTPError('url',401,'test-secret',{},None),'认证'),(HTTPError('url',403,'test-secret',{},None),'权限'),(HTTPError('url',429,'test-secret',{},None),'配额'),(URLError('test-secret'),'无法确认'),(TimeoutError('test-secret'),'无法确认')]
        with tempfile.TemporaryDirectory() as t,patch.dict('os.environ',{'OPENAI_API_KEY':'test-secret'}):
            for error,phrase in cases:
                calls=[]
                def fail(*a,**k):calls.append(1);raise error
                with self.assertRaises(ValueError) as raised:images.generate(Path(t),dict(prompt='draft'),fail)
                self.assertIn(phrase,str(raised.exception));self.assertNotIn('test-secret',str(raised.exception))
                self.assertEqual(len(calls),1);self.assertEqual(images.drafts(Path(t)),[])

class ImageConnectionTests(unittest.TestCase):
    def test_missing_key_does_not_connect(self):
        with patch.dict('os.environ',{},clear=True):
            result=images.check_connection(lambda *a,**k:self.fail('no network without key'))
        self.assertEqual(result['state'],'unconfigured')
        self.assertFalse(result['generation_verified'])
    def test_model_probe_only_and_secret_not_returned(self):
        def transport(req,timeout):
            self.assertEqual(req.method,'GET');self.assertIsNone(req.data)
            self.assertEqual(req.full_url,'https://api.openai.com/v1/models/test%2Fmodel')
            self.assertEqual(timeout,15)
            return io.BytesIO(b'{"id":"test/model"}')
        with patch.dict('os.environ',{'OPENAI_API_KEY':'secret-test-value','FIRERED_IMAGE_MODEL':'test/model'}):
            result=images.check_connection(transport)
        self.assertEqual(result['state'],'model_accessible');self.assertFalse(result['generation_verified'])
        self.assertNotIn('secret-test-value',json.dumps(result))
    def test_failures_are_classified_without_upstream_details(self):
        from urllib.error import HTTPError,URLError
        cases=[(HTTPError('url',401,'secret-test-value',{},None),'authentication_failed'),
               (HTTPError('url',403,'private',{},None),'access_denied'),
               (HTTPError('url',404,'private',{},None),'model_unavailable'),
               (HTTPError('url',429,'private',{},None),'rate_limited'),
               (HTTPError('url',500,'private',{},None),'service_error'),
               (URLError('secret-test-value'),'network_error')]
        with patch.dict('os.environ',{'OPENAI_API_KEY':'secret-test-value'}):
            for error,state in cases:
                def fail(*a,**k):raise error
                result=images.check_connection(fail)
                self.assertEqual(result['state'],state);self.assertNotIn('secret-test-value',json.dumps(result))
            self.assertEqual(images.check_connection(lambda *a,**k:io.BytesIO(b'not json'))['state'],'invalid_response')

if __name__=='__main__':unittest.main()
