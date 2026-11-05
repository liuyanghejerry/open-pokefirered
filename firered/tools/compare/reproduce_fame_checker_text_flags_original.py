#!/usr/bin/env python3
"""Inherited Fame text flags using the qualified original printer harness."""
import argparse
import hashlib
import json
import subprocess
from pathlib import Path

from reproduce_fame_checker_printer_original import ASSETS, PIN, function


def sha(data):
    return hashlib.sha256(data).hexdigest()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--reference', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    assert not args.output.exists()
    args.output.mkdir(parents=True)
    assert subprocess.check_output(['git', '-C', str(args.reference), 'rev-parse', 'HEAD'], text=True).strip() == PIN
    base = ASSETS / 'fame_checker_native/printer'
    provenance = json.loads((base / 'printer-manifest.json').read_text())
    source = (base / 'printer-host-oracle.c').read_text()
    assert sha(source.encode()) == provenance['host_sha256']
    for name, digest in provenance['host_input_sha256'].items():
        assert sha((base / name).read_bytes()) == digest
    prefix, main = source.split('int main(int argc,char **argv)', 1)
    records = []
    for path, name in [('src/field_message_box.c', 'InitFieldMessageBox'),
                       ('src/new_menu_helpers.c', 'AddTextPrinterForMessage')]:
        body = function((args.reference / path).read_text(), name)
        records.append({'source': path, 'name': name, 'sha256': sha(body.encode())})
        if name == 'InitFieldMessageBox':
            prefix += '\n#define FIELD_MESSAGE_BOX_HIDDEN 0\nstatic u8 sMessageBoxType;\n'
        else:
            prefix += '\nu8 gStringVar4[]={EOS};\nu8 GetTextSpeedSetting(void){static const u8 speed[3]={8,4,1};return speed[save2.optionsTextSpeed];}\n'
        prefix += body + '\n'
    main = 'int main(int argc,char **argv)' + main

    def replace(old, new):
        nonlocal main
        assert main.count(old) == 1, old
        main = main.replace(old, new)

    replace('for(unsigned speed=0;speed<3;speed++)for(unsigned mode=0;mode<2;mode++){',
            'if(text!=0&&text!=16&&text!=32&&text!=48)continue;\n'
            '  for(unsigned speed=0;speed<3;speed++)for(unsigned mode=0;mode<2;mode++)'
            'for(unsigned can=0;can<2;can++)for(unsigned automatic=0;automatic<2;automatic++){')
    replace('memset(&gTextFlags,0,sizeof(gTextFlags));gTextFlags.canABSpeedUpPrint=TRUE;save2.optionsTextSpeed=speed;',
            'memset(&gTextFlags,0xff,sizeof(gTextFlags));InitFieldMessageBox();'
            'if(sMessageBoxType||gTextFlags.canABSpeedUpPrint||gTextFlags.autoScroll||gTextFlags.useAlternateDownArrow)abort();'
            'save2.optionsTextSpeed=speed;'
            'if(can){AddTextPrinterForMessage(TRUE);sTextPrinters[0].active=FALSE;}'
            'gTextFlags.autoScroll=automatic;')
    replace('u8 header[8]={text,speed,mode,0};', 'u8 header[8]={text,speed,mode,can|(automatic<<1)};')
    replace(r'\"mode\":%u,\"frames\":%u', r'\"mode\":%u,\"can_ab\":%u,\"auto_scroll\":%u,\"frames\":%u')
    replace('text,speed,mode,count,(unsigned long long)digest', 'text,speed,mode,can,automatic,count,(unsigned long long)digest')
    replace('cases!=768', 'cases!=96')
    driver = prefix + main
    (args.output / 'text-flags-host-oracle.c').write_text(driver)
    outputs = []
    for opt in ['O0', 'O2']:
        exe = args.output / opt
        build = subprocess.run(['cc', '-std=gnu11', '-' + opt, '-fwrapv', '-fno-strict-aliasing', '-w',
                                '-I', str(base), str(args.output / 'text-flags-host-oracle.c'), '-o', str(exe)], capture_output=True, text=True)
        assert build.returncode == 0, build.stderr
        command = [str(exe), str(ASSETS / 'field_message_native/fonts'), str(ASSETS / 'mailbox_native'),
                   str(base), str(base / 'inputs.bin'), str(args.output / (opt + '-trace.bin'))]
        result = subprocess.run(command, capture_output=True)
        assert result.returncode == 0, (result.returncode, result.stderr)
        outputs.append(result.stdout)
    assert outputs[0] == outputs[1]
    assert (args.output / 'O0-trace.bin').read_bytes() == (args.output / 'O2-trace.bin').read_bytes()
    cases = json.loads(outputs[0])
    names = json.loads((base / 'printer-cases.json').read_text())['names']
    fixture = {'names': names, 'cases': cases}
    (args.output / 'text-flags-cases.json').write_text(json.dumps(fixture, separators=(',', ':')) + '\n')
    report = {'pin': PIN, 'cases': len(cases), 'frames': sum(c['frames'] for c in cases),
              'O0_O2_identical': True, 'base_printer_provenance': provenance, 'additional_literal_functions': records,
              'host_sha256': sha(driver.encode()), 'fixture_sha256': sha((args.output / 'text-flags-cases.json').read_bytes()),
              'trace_sha256': sha((args.output / 'O0-trace.bin').read_bytes()),
              'scope': 'Four representative original Fame streams, three speeds, two input/DMA schedules and all four canAB/autoScroll combinations. Literal InitFieldMessageBox clears retained flags; the canAB=true branch invokes literal AddTextPrinterForMessage(TRUE) with an empty, retired field printer before the Fame registration. autoScroll is a controlled input, not a claim of all combinations being reachable through ordinary Fame controls. The qualified printer oracle window/DMA/font and fixture-name boundaries still apply.'}
    (args.output / 'text-flags-manifest.json').write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps({k: report[k] for k in ['cases', 'frames', 'O0_O2_identical', 'trace_sha256']}))


if __name__ == '__main__':
    main()
