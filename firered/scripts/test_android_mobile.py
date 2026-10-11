#!/usr/bin/env python3
"""Smoke the actual native APK on a named emulator, preserving screenshots/logs."""
import argparse
import re
import subprocess
import time
from pathlib import Path
import xml.etree.ElementTree as ET
from PIL import Image, ImageChops

ROOT = Path(__file__).resolve().parents[1]
ap = argparse.ArgumentParser()
ap.add_argument('--serial', required=True)
ap.add_argument('--apk', type=Path, default=ROOT/'mobile/android/app/build/outputs/apk/debug/app-debug.apk')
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
def tap(label, hold=False):
    nodes=[n for n in dump().iter('node') if n.get('text','').upper()==label.upper()]
    assert len(nodes)==1, f'button not found: {label}'
    x1,y1,x2,y2=bounds(nodes[0]); x=str((x1+x2)//2); y=str((y1+y2)//2)
    if hold: shell('input','swipe',x,y,x,y,'400')
    else: shell('input','tap',x,y)
    time.sleep(0.5)
def capture(name):
    tree=dump(); (out/f'{name}.xml').write_bytes(ET.tostring(tree))
    statuses=[n.get('text') for n in tree.iter('node') if ' FPS' in n.get('text','')]
    assert statuses and int(re.search(r'(\d+) FPS',statuses[0]).group(1))>0, statuses
    canvas=next(n for n in tree.iter('node') if n.get('content-desc')=='Game framebuffer')
    path=out/f'{name}.png'; path.write_bytes(call('exec-out','screencap','-p'))
    im=Image.open(path).convert('RGB').crop(bounds(canvas))
    assert len(im.getcolors(im.width*im.height))>1, 'blank game framebuffer'
    print(name,statuses[0],flush=True)
    return im

call('install','-r',str(args.apk))
shell('am','force-stop',pkg)
shell('am','start','-W','-n',pkg+'/.MainActivity')
time.sleep(4)
pid=shell('pidof',pkg); assert pid, 'application died on startup'
capture('android-title')
tap('START'); time.sleep(1); capture('android-newgame')
tap('Johto'); time.sleep(2); world=capture('android-johto')
tap('START'); menu=capture('android-johto-menu')
assert ImageChops.difference(world,menu).getbbox(), 'START did not change framebuffer'
tap('B'); tap('→',hold=True); capture('android-movement')
shell('input','keyevent','KEYCODE_HOME'); time.sleep(2)
assert shell('pidof',pkg)==pid, 'process changed while backgrounded'
shell('am','start','-W','-n',pkg+'/.MainActivity'); time.sleep(2)
capture('android-resumed')
assert shell('pidof',pkg)==pid, 'process changed on resume'
logs=call('logcat','-d','--pid='+pid).decode(errors='replace')
(out/'android-logcat.txt').write_text(logs)
assert not re.search(r'FATAL EXCEPTION|UnsatisfiedLinkError|panicked at|Fatal signal',logs), 'runtime error in app log'
print('PASS: native load, title, input/menu, Johto, movement, pause/resume; PID',pid)
