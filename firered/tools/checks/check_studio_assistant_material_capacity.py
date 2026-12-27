"""Live editor assistant verifies the read-only capacity CLI without authoring."""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse,json,time
from pathlib import Path
import studio_assistant as assistant
import firered_studio as studio
import studio_material_capacity as capacity
from check_studio_assistant_script_catalog import hashes


def main():
    parser=argparse.ArgumentParser();parser.add_argument('--output',type=Path,required=True);args=parser.parse_args()
    out=args.output.resolve();out.mkdir(parents=True,exist_ok=False)
    before=hashes(studio.ROOT)
    prompt=('这是只读容量诊断测试。运行 python3 firered/tools/studio_content_tools.py map-capacity --id PalletTown '
            '和同一命令 --id CeladonCity_DepartmentStore_Elevator。不要写文件，不提出编辑操作。返回 operations:[]，'
            '在 notes 中分别原样写入单行 CLI JSON 结果，然后用另一项 notes 解释为何可见图块少不表示素材容量充足。'
            'summary 写只读容量诊断。不要把原生定义删除当作已经支持的操作。')
    (out/'prompt.txt').write_text(prompt)
    job=assistant.start(prompt,{})
    phase=None
    while job['running']:
        if phase!=job['phase']:phase=job['phase'];print(phase,flush=True)
        time.sleep(1);job=assistant.get(job['id'])
    (out/'result.json').write_text(json.dumps(job,ensure_ascii=False,indent=2))
    assert not job.get('error'),job.get('error')
    assert job['plan']['operations']==[]
    expected=[capacity.read(studio,n) for n in ['PalletTown','CeladonCity_DepartmentStore_Elevator']]
    results=[]
    for note in job['plan'].get('notes',[]):
        try:results.append(json.loads(note))
        except (ValueError,TypeError):pass
    assert all(e in results for e in expected),job['plan']
    assert hashes(studio.ROOT)==before
    report=dict(passed=True,live_editor_assistant=True,exact_cli_reports=True,no_operations=True,source_unchanged=True)
    (out/'report.json').write_text(json.dumps(report,indent=2)+'\n');print(json.dumps(report))


if __name__=='__main__':main()
