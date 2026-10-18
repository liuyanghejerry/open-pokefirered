#!/usr/bin/env python3
"""Reproduce original C packed glyph pixels without Cargo, network or saves."""
import argparse,hashlib,json,subprocess
from pathlib import Path
HERE=Path(__file__).resolve().parent
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--output',type=Path,required=True)
parser.add_argument('--assets',type=Path,default=HERE.parent.parent)
args=parser.parse_args();output=args.output.resolve()
if output==HERE or HERE in output.parents:raise ValueError('output must be outside preserved fixtures')
output.mkdir(parents=True,exist_ok=True)
provenance=json.loads((HERE/'provenance.json').read_text())
def sha(raw):return hashlib.sha256(raw).hexdigest()
assert sha((HERE/'glyph.original.c').read_bytes())==provenance['oracle_sha256']
for relative,expected in provenance['input_sha256'].items():
 path=args.assets/Path(relative).relative_to('firered/assets')
 assert sha(path.read_bytes())==expected,relative
binary=output/'glyph-original'
# Original (i <<31) in boolean context is retained literally; -fwrapv preserves
# the signed32-bit behavior used by the GBA compiler on this little-endian host.
subprocess.run(['cc','-std=c11','-O2','-fwrapv','-fno-strict-overflow','-Wall','-Wextra',str(HERE/'glyph.original.c'),'-o',str(binary)],check=True)
result=subprocess.run([str(binary),str(args.assets/'field_message_native/fonts'),str(args.assets/'mailbox_native')],capture_output=True,check=True).stdout
assert sha(result)==provenance['output_sha256']
assert result==(HERE/'glyphs.original.bin').read_bytes()
(output/'glyphs.original.bin').write_bytes(result)
print(json.dumps({'records':len(result)//137,'bytes':len(result),'sha256':sha(result),'matched':True},indent=2))
