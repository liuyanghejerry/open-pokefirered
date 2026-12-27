"""Run the full Studio Python suite in an already prepared owned checkout."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,hashlib,json,os,sys,time,unittest
from pathlib import Path

def asset_hash(root):
 digest=hashlib.sha256()
 for path in sorted((root/'assets').rglob('*')):
  if path.is_file():digest.update(str(path.relative_to(root)).encode());digest.update(path.read_bytes())
 return digest.hexdigest()

def flatten(suite):
 for item in suite:
  if isinstance(item,unittest.TestSuite):yield from flatten(item)
  else:yield item

class AuditResult(unittest.TextTestResult):
 def addError(self,test,error):
  super().addError(test,error);self.stream.write(self._exc_info_to_string(error,test));self.stream.flush()
 def addFailure(self,test,error):
  super().addFailure(test,error);self.stream.write(self._exc_info_to_string(error,test));self.stream.flush()

def main():
 p=argparse.ArgumentParser();p.add_argument('--owned-root',type=Path,required=True);p.add_argument('--source-root',type=Path,required=True);p.add_argument('--output',type=Path,required=True);p.add_argument('--failed-from',type=Path);p.add_argument('--include-module',action='append',default=[]);a=p.parse_args();owned=a.owned_root.resolve();source=a.source_root.resolve();out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
 if owned==source:raise ValueError('Full-suite writes must use an owned checkout')
 binary=Path(os.environ['STUDIO_PREVIEW_BINARY']);assert binary.is_file(),binary
 if a.failed_from:a.failed_from=a.failed_from.resolve()
 before=asset_hash(source);sys.path.insert(0,str(owned/'tools'));os.chdir(owned)
 import firered_studio as studio
 assert studio.ROOT==owned,(studio.ROOT,owned)
 discovered=list(flatten(unittest.defaultTestLoader.discover(str(owned/'tools'),pattern='test_studio_*.py')));tests={test.id():test for test in discovered}
 all_cases=len(tests)
 if a.failed_from:
  previous=json.loads(a.failed_from.resolve().read_text());failed=[row['id']for group in ('failures','errors')for row in previous.get(group,[])]
  def matches(key,failed_id):
   return key==failed_id or failed_id.startswith(key+' (') or failed_id.startswith('unittest.loader._FailedTest.') and key.startswith(failed_id.removeprefix('unittest.loader._FailedTest.')+'.')
  unresolved=[failed_id for failed_id in failed if not any(matches(key,failed_id) for key in tests)]
  if unresolved:raise ValueError('Failed cases missing from current test source: '+str(unresolved))
  selected={key:test for key,test in tests.items() if any(matches(key,failed_id) for failed_id in failed) or any(key.startswith(module+'.') for module in a.include_module)}
  if not selected:raise ValueError('No failed or explicitly included cases resolved against current test source')
  tests=selected
 inventory=dict(mode='failed-case recheck' if a.failed_from else 'full suite',all_unique_cases=all_cases,test_files=len(list((owned/'tools').glob('test_studio_*.py'))),discovered_cases=len(discovered),unique_cases=len(tests),cases=list(tests),owned_root=str(owned),preview_binary=str(binary));(out/'inventory.json').write_text(json.dumps(inventory,indent=2)+'\n');print(json.dumps({k:v for k,v in inventory.items()if k!='cases'}),flush=True)
 start=time.monotonic();result=unittest.TextTestRunner(verbosity=2,resultclass=AuditResult).run(unittest.TestSuite(tests.values()));unchanged=asset_hash(source)==before
 report=dict(mode=inventory['mode'],passed=result.wasSuccessful()and unchanged,whole_editor_complete=False,tests_run=result.testsRun,failures=[dict(id=t.id(),traceback=tb)for t,tb in result.failures],errors=[dict(id=t.id(),traceback=tb)for t,tb in result.errors],skipped=[dict(id=t.id(),reason=reason)for t,reason in result.skipped],elapsed_seconds=round(time.monotonic()-start,2),source_assets_unchanged=unchanged,scope=('Previously failed cases and explicitly included modules in an updated owned checkout.' if a.failed_from else 'All discovered unique test_studio_*.py cases in a frozen owned checkout, including native preview tests.')+' Does not replace all browser/visual/playthrough acceptance.')
 (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps({k:v for k,v in report.items()if k not in ('failures','errors','skipped')}),flush=True)
 if not report['passed']:raise SystemExit(1)
if __name__=='__main__':main()
