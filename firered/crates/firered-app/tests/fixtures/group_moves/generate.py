"""Run the unmodified FireRed battle commands. Arguments: reference checkout, output directory."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

reference, output = (Path(arg).resolve() for arg in sys.argv[1:])
revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=reference, text=True).strip()
commands = (reference / "src/battle_script_commands.c").read_text()
species_table = (reference / "src/data/pokemon/species_info.h").read_text()
names = ("Cmd_magnitudedamagecalculation", "Cmd_setmultihitcounter", "Cmd_selectfirstvalidtarget",
         "Cmd_jumpifnexttargetvalid", "Cmd_scaledamagebyhealthratio", "Cmd_trydobeatup")
species = ("CHARMANDER", "SQUIRTLE", "PIKACHU", "GEODUDE", "EEVEE", "SNORLAX")
output.mkdir(parents=True, exist_ok=True)
with TemporaryDirectory(dir=output) as work:
    build = Path(work)
    functions = []
    for name in names:
        start = commands.index(f"static void {name}(void)\n{{")
        functions.append(commands[start:commands.index("\n}", start) + 2])
    (build / "commands.inc").write_text("\n".join(functions))
    stats = ["{0,0}"]
    for name in species:
        block = species_table.split(f"[SPECIES_{name}] =", 1)[1].split("},", 1)[0]
        attack, defense = (re.search(r"\." + key + r"\s*=\s*(\d+)", block)[1]
                           for key in ("baseAttack", "baseDefense"))
        stats.append(f"{{{attack},{defense}}}")
    (build / "species.inc").write_text(
        "static const struct { unsigned baseAttack,baseDefense; } gSpeciesInfo[] = {" + ",".join(stats) + "};\n")
    binary = build / "oracle"
    env = dict(os.environ, TMPDIR=str(build), TMP=str(build), TEMP=str(build))
    subprocess.run(["cc", "-std=c11", "-O2", "-I", str(build), str(Path(__file__).with_name("oracle.c")),
                    "-o", str(binary)], check=True, env=env)
    report = json.loads(subprocess.check_output([str(binary)]))
report["source"] = revision
(output / "original.json").write_text(json.dumps(report, indent=2) + "\n")
print(json.dumps(report, indent=2))
