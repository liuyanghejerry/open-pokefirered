"""Verify literal original task bodies and independent O0/O2 boundary traces."""
from pathlib import Path
import argparse, hashlib, json, subprocess, tempfile
root = Path(__file__).resolve().parent
p = argparse.ArgumentParser()
p.add_argument('--reference', type=Path, required=True)
p.add_argument('--output', type=Path, required=True)
a = p.parse_args()
assert not a.output.exists()
m = json.loads((root / 'manifest.json').read_text())
assert subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=a.reference, text=True).strip() == m['reference_commit']
for f in m['functions']:
    text = '\n'.join((a.reference / f['source']).read_text().splitlines()[f['start_line']-1:f['end_line']])
    assert text == f['text']
    assert hashlib.sha256(text.encode()).hexdigest() == f['sha256']
assert (root / 'original-functions.c').read_text() == '\n\n'.join(f['text'] for f in m['functions']) + '\n'
expected = (root / 'expected.jsonl').read_bytes()
with tempfile.TemporaryDirectory() as temp:
    for opt in ['0', '2']:
        exe = Path(temp) / ('oracle-O' + opt)
        subprocess.run(['cc', '-std=gnu11', '-O' + opt, str(root / 'driver.c'), '-o', str(exe)], check=True)
        assert subprocess.check_output([str(exe)]) == expected
report = {'status': 'pass', 'rows': len(expected.splitlines()), 'sha256': hashlib.sha256(expected).hexdigest(), 'scope': m['scope']}
a.output.write_text(json.dumps(report, indent=2) + '\n')
print(json.dumps(report))
