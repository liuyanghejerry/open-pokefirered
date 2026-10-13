#!/usr/bin/env python3
"""Smoke the actual native APK on a named emulator, preserving screenshots/logs."""
import argparse
import re
import subprocess
import time
from pathlib import Path
import xml.etree.ElementTree as ET
from PIL import Image

ROOT = Path(__file__).resolve().parents[1]
ap = argparse.ArgumentParser()
ap.add_argument('--serial', required=True)
ap.add_argument('--apk', type=Path, default=ROOT/'mobile/android/app/build/outputs/apk/debug/app-debug.apk')
ap.add_argument('--test-apk', type=Path, default=ROOT/'mobile/android/app/build/outputs/apk/androidTest/debug/app-debug-androidTest.apk')
args = ap.parse_args()
if not args.serial.startswith('emulator-'):
    ap.error('This automated test only operates on an explicitly named emulator.')
out = ROOT/'target/mobile-tests'
out.mkdir(parents=True, exist_ok=True)
pkg = 'dev.firered.mobile'
adb = ['adb', '-s', args.serial]
def call(*cmd):
    return subprocess.check_output(adb+list(cmd), timeout=120)
def shell(*cmd):
    return call('shell', *cmd).decode().strip()
def dump():
    shell('uiautomator','dump','/sdcard/firered-ui.xml')
    return ET.fromstring(shell('cat','/sdcard/firered-ui.xml'))
def bounds(node):
    return tuple(map(int,re.findall(r'\d+',node.get('bounds'))))
def capture(name):
    tree=dump(); (out/f'{name}.xml').write_bytes(ET.tostring(tree))
    statuses=[n.get('text') for n in tree.iter('node') if ' FPS' in n.get('text','')]
    assert statuses and int(re.search(r'(\d+) FPS',statuses[0]).group(1))>0, statuses
    canvas=next(n for n in tree.iter('node') if n.get('content-desc')=='Game framebuffer')
    path=out/f'{name}.png'; path.write_bytes(call('exec-out','screencap','-p'))
    im=Image.open(path).convert('RGB').crop(bounds(canvas))
    # In portrait, the upper letterbox contains only the touch controller. Check
    # pixels as well as native mask routing: an invisible overlay can still take taps.
    game_height = im.width * 160 / 240
    gutter = int((im.height - game_height) / 2)
    if gutter > im.height * 0.2:
        top = im.crop((0, int(im.height * 0.05), im.width, gutter))
        bright = sum(count for count, color in top.getcolors(top.width * top.height)
                     if max(color) > 40)
        assert bright > 1000, 'touch overlay missing from cold/resumed screenshot'
    assert len(im.getcolors(im.width*im.height))>1, 'blank game framebuffer'
    print(name,statuses[0],flush=True)
    return im

call('install','-r',str(args.apk))
call('install','-r',str(args.test_apk))
result = shell('am','instrument','-w',pkg+'.test/'+pkg+'.TouchInstrumentation')
(out/'android-controller-instrumentation.txt').write_text(result+'\n')
assert 'PASS:' in result and 'FAIL:' not in result, result
print(result, flush=True)
call('pull', '/sdcard/Android/data/'+pkg+'/files/controller-tests', str(out))
shell('am','force-stop',pkg)
shell('am','start','-W','-n',pkg+'/.MainActivity')
time.sleep(4)
pid=shell('pidof',pkg); assert pid, 'application died on startup'
capture('android-title')
shell('input','keyevent','KEYCODE_HOME'); time.sleep(2)
assert shell('pidof',pkg)==pid, 'process changed while backgrounded'
shell('am','start','-W','-n',pkg+'/.MainActivity'); time.sleep(2)
capture('android-resumed')
assert shell('pidof',pkg)==pid, 'process changed on resume'
logs=call('logcat','-d','--pid='+pid).decode(errors='replace')
(out/'android-logcat.txt').write_text(logs)
assert not re.search(r'FATAL EXCEPTION|UnsatisfiedLinkError|panicked at|Fatal signal',logs), 'runtime error in app log'
print('PASS: controller instrumentation, native load, title and background/resume; PID',pid)
