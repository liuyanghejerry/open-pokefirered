#!/usr/bin/env python3
"""Verify retail CPU action-recording buffers; never update fixtures."""
import argparse, csv, hashlib, json, os, shutil, subprocess, tempfile
from pathlib import Path
ROM_SHA1="41cb23d8dccc8ebd7c649cd8fbb58eeace6e2fdc"
STATE_SHA256="c70a871c8444527dd7c01e77937b7691b37a0196427d34f6e3768a67b14bd00b"
def digest(path,algorithm):return hashlib.new(algorithm,path.read_bytes()).hexdigest()
def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ["rom","state","output"]:p.add_argument("--"+name,type=Path,required=True)
    p.add_argument("--mgba-root",type=Path,default=Path("/tmp/pokefirered-rom-tools/unpack/usr"))
    a=p.parse_args();assert digest(a.rom,"sha1")==ROM_SHA1;assert digest(a.state,"sha256")==STATE_SHA256
    repo=Path(__file__).resolve().parents[2];out=a.output.resolve();out.mkdir(parents=True,exist_ok=True)
    fixtures=repo/"docs/regression-quest-log-actions-rom";lib=a.mgba_root/"lib/x86_64-linux-gnu"
    env=dict(os.environ,LD_LIBRARY_PATH=str(lib)+":"+os.environ.get("LD_LIBRARY_PATH",""))
    with tempfile.TemporaryDirectory(prefix="isolated-",dir=out) as temp:
        temp=Path(temp);rom=temp/"rom.gba";state=temp/"input.ss1"
        shutil.copyfile(a.rom,rom);shutil.copyfile(a.state,state);binary=temp/"probe"
        with (out/"build.log").open("w") as log:
            subprocess.run(["cc",str(repo/"tools/compare/quest_log_actions_cpu.c"),"-o",str(binary),
                "-I"+str(a.mgba_root/"include"),"-L"+str(lib),"-Wl,-rpath-link,"+str(lib),"-lmgba"],
                env=env,stdout=log,stderr=subprocess.STDOUT,check=True,timeout=30)
        with (out/"probe.log").open("w") as log:
            subprocess.run([str(binary),str(rom),str(state),str(out)],env=env,stdout=log,
                stderr=subprocess.STDOUT,check=True,timeout=30)
        assert digest(rom,"sha1")==ROM_SHA1;assert digest(state,"sha256")==STATE_SHA256
    assert (out/"phases.csv").read_bytes()==(fixtures/"phases.csv").read_bytes()
    rows=list(csv.DictReader((out/"phases.csv").read_text().splitlines()));assert len(rows)==15
    expected=[(2,0,2),(2,3,2),(2,3,2),(3,0,2),(3,0,2),(3,0,2),(3,0,2),
        (4,1,2),(5,7,2),(6,0,2),(6,1,2),(7,0,2),(9,0,2),(32,0,2),(32,1,0)]
    reports=[]
    for i,row in enumerate(rows):
        assert int(row["phase"])==i
        assert tuple(int(row[k]) for k in ["index","delay","state"])==expected[i]
        name=f"{i:02}-actions.bin";data=(out/name).read_bytes();assert len(data)==256
        assert data==(fixtures/name).read_bytes(),name
        reports.append(dict(phase=i,label=row["label"],sha256=hashlib.sha256(data).hexdigest()))
    # Raw native payload and duration, independent of the Rust representation.
    locked_input=(out/"07-actions.bin").read_bytes()[24:32]
    assert locked_input==bytes([0xf3,0,0xff,0,0,0,2,0])
    explicit=(out/"08-actions.bin").read_bytes()[32:40]
    assert explicit==bytes([0,0,0,0,1,0,0,0])
    assert digest(a.rom,"sha1")==ROM_SHA1;assert digest(a.state,"sha256")==STATE_SHA256
    (out/"verification.json").write_text(json.dumps(dict(phases=reports,rom_sha1=ROM_SHA1,
        state_sha256=STATE_SHA256,scope="Controlled original Thumb recording routines and all 256 buffer bytes; not natural field callback timing or Continue recap UI"),indent=2)+"\n")
    print("Quest Log action recording: 15 original CPU phases verified")
if __name__=="__main__":main()
