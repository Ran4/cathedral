"""Prövar provspelets skript med ett låtsasspel. Startar varken spelet, bwrap eller ett bygge."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

HAR = Path(__file__).resolve().parent

# Följer CATHEDRAL_DRIVE på plan mark. FALL säger vad som ska gå fel.
SPEL = r'''#!/usr/bin/python3 -IB
# byggt i {plats}
import gzip, json, math, os
from pathlib import Path
fall, nya = os.environ.get("FALL", ""), os.environ["CATHEDRAL_CITY"] == "terraces"
dolt = [os.environ.get(namn) for namn in ("CATHEDRAL_HEADLESS", "CATHEDRAL_FAKE_BACKEND", "UTAN_NAT")]
if "shot rok-" in os.environ["CATHEDRAL_DRIVE"] and dolt != ["1", "1", "1"]:
    raise SystemExit("röktestet är inte dolt")
bilder = Path("logs/session_1_" + ("nya" if nya else "platt"), "screenshots")
bilder.mkdir(parents=True)
sparat = Path("saves/terraces" if nya else "saves")
sparat.mkdir(exist_ok=True)
x, y, z, yaw, flyger = 0.0, 0.905, 95.0, 180.0, False
for steg in os.environ["CATHEDRAL_DRIVE"].split(";"):
    ord_ = steg.split()
    if ord_[0] == "tp":
        x, y, z, yaw, flyger = float(ord_[1]), float(ord_[2]), float(ord_[3]), float(ord_[4]), True
    elif ord_[:2] == ["key", "Quote"]:
        flyger, y = not flyger, 0.905
    elif ord_[0] == "hold":
        for _ in range(round(float(ord_[2]) * 100)):
            fart = 1.2 if fall == "fastnar" and yaw < 90 and 156 < z < 168 else 8.3
            if fall == "gar inte":
                fart = 0
            if fall == "fastnar pa vag ner" and yaw > 90 and 178 < z < 180:
                fart = 0
            x -= math.sin(math.radians(yaw)) * fart / 100
            z -= math.cos(math.radians(yaw)) * fart / 100
    elif ord_[0] == "shot" and (fall, ord_[1]) != ("utan bild", "svep-2-toppen"):
        (bilder / (ord_[1] + ".png")).write_text("" if fall == "tom bild" else "bild")
    elif ord_[0] == "save" and (fall, ord_[1]) not in (("utan sparfil", "upp-2-toppen"), ("utan laddad", "laddadnya")):
        hojd = {"for hogt": 1.2, "for lagt": 0.5}.get(fall, y)
        spelare = {"state": {"position_m": [x + 7 * (fall == "bredvid"), hojd, z]}}
        host = {"flying": flyger or fall == "flyger"}
        allt = {"checkpoint": {"state": {"world": {"characters": {"player": spelare}}}}, "host": host}
        (sparat / (ord_[1] + ".save")).write_bytes(b"{}\n" + gzip.compress(json.dumps(allt).encode()))
    elif ord_[0] == "load" and fall != "laddar inte":
        allt = json.loads(gzip.decompress((sparat / (ord_[1] + ".save")).read_bytes()[3:]))
        x, y, z = allt["checkpoint"]["state"]["world"]["characters"]["player"]["state"]["position_m"]
        flyger = allt["host"]["flying"]
if fall == "nekat steg":
    print("WARN [walk] Held at 1 2 3")
if fall == "panik":
    print("thread 'main' panicked at src/main.rs:1")
if fall == "shader":
    print("\x1b[2m2026-12-24T00:00:00Z\x1b[0m \x1b[31mERROR\x1b[0m bevy_render: failed to process shader error:")
if fall == "textur":
    print("2026-12-24T00:00:00Z ERROR bevy_asset::server: Path not found: textures/limestone.png")
if fall == "":
    print("2026-12-24T00:00:00Z ERROR bevy_winit::winit_windows: Unable to grab cursor: not viewable")
if fall == "annan installning":
    with open("config.ron", "a") as fil:
        fil.write("// ny rad\n")
if fall == "ror anvandarens":
    Path(os.environ["PROVSPEL_EGNA"], "saves", "quick.save").write_text("nytt")
if fall == "skriver over":
    Path(os.environ["PROVSPEL_EGNA"], "saves", "min.save").write_text("GAMMAL")
if fall == "andrar anvandarens val":
    Path(os.environ["PROVSPEL_EGNA"], "cathedral_meta.json").write_text("{}")
raise SystemExit(fall == "slutkod")
'''

# Kör programmet i --chdir och utan låda.
BWRAP = """#!/usr/bin/python3 -IB
import os, sys
os.chdir(sys.argv[sys.argv.index("--chdir") + 1])
os.environ["UTAN_NAT"] = str(sys.argv.count("--unshare-net"))
os.execv(sys.argv[-1], sys.argv[-1:])
"""


class Provspel(unittest.TestCase):
    def setUp(self):
        self.yta = Path(tempfile.mkdtemp()).resolve()
        self.addCleanup(shutil.rmtree, self.yta)
        self.hem = self.yta / "provspel"
        self.egna = self.yta / "egna"
        self.trad = self.yta / "trad"
        for mapp in ("saves", "logs", "prompt_playgound"):
            (self.egna / mapp).mkdir(parents=True)
        # Användarens fil kan sakna radbrytning sist.
        (self.egna / "config.ron").write_text("(\n    fullscreen: true,\n)")
        (self.egna / "saves/min.save").write_text("gammal")
        self.bygg(self.trad, self.trad / "target/debug/cathedralbevy", self.trad)
        for mapp in ("bin", "run", "hemma"):
            (self.yta / mapp).mkdir()
        self.skript(self.yta / "bin/bwrap", BWRAP)

    def skript(self, fil, text):
        fil.parent.mkdir(parents=True, exist_ok=True)
        fil.write_text(text)
        fil.chmod(0o755)

    def bygg(self, trad, program, plats):
        for mapp in ("assets", "lore"):
            (trad / mapp).mkdir(parents=True)
            (trad / mapp / "fil").write_text(mapp)
        (trad / "default_config.ron").write_text("(\n)\n")
        self.skript(program, SPEL.replace("{plats}", str(plats)))

    def kor(self, skript, *ord_, **miljo):
        miljo = {
            "PATH": f"{self.yta}/bin:/usr/bin:/bin", "HOME": str(self.yta / "hemma"), "LANG": "C.UTF-8",
            "DISPLAY": ":0", "XDG_RUNTIME_DIR": str(self.yta / "run"),
            "PROVSPEL_YTA": str(self.yta), "PROVSPEL_EGNA": str(self.egna), **miljo,
        }
        svar = subprocess.run(["bash", str(skript), *map(str, ord_)], env=miljo, text=True,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        return svar.returncode, svar.stdout

    def prova(self, fall=""):
        return self.kor(HAR / "prova.sh", "--trad", self.trad, FALL=fall)

    def test_ett_helt_spel_ar_gront_och_provspelet_ror_ingen(self):
        kod, ut = self.prova()
        self.assertEqual(kod, 0, ut)
        self.assertIn("ROKPROV=grönt", ut)
        self.assertEqual(ut.count("rätt plats"), 14, ut)
        self.assertEqual([fil.name for fil in self.hem.iterdir()], ["kandidat"])

    def test_staden_som_anvandaren_har_valt_spelar_ingen_roll(self):
        (self.egna / "config.ron").write_text('(\n    fullscreen: true,\n    city: "level",\n)\n')
        kod, ut = self.prova()
        self.assertEqual(kod, 0, ut)

    def test_varje_fel_ar_rott_och_sager_vad(self):
        for fall, rader in {
            "fastnar": ["upp-2-toppen", "svep-2-toppen"],
            "fastnar pa vag ner": ["ner-2-foten"],
            "gar inte": ["upp-1-mitten", "ner-1-mitten"],
            "for hogt": [], "for lagt": [], "bredvid": [], "flyger": [],
            "utan bild": ["svep-2-toppen: bilden saknas"],
            "tom bild": ["svep-2-toppen: bilden saknas", "platt kod=0 bild=saknas"],
            "utan sparfil": ["upp-2-toppen: ingen sparfil"],
            "utan laddad": ["nya laddning: ingen sparfil"],
            "laddar inte": ["nya laddning: x=0.0", "platt laddning: x=0.0"],
            "shader": ["nya har fel i", "platt har fel i", "failed to process shader"],
            "textur": ["nya har fel i", "platt har fel i", "Path not found"],
            "nekat steg": ["nya nekade steg: 1", "platt nekade steg: 1"],
            "panik": ["nya har fel i", "platt har fel i"],
            "slutkod": ["nya kod=1", "platt kod=1"],
            "annan installning": ["inställningarna skiljer", "> // ny rad"],
            "ror anvandarens": ["något ändrades under tiden"],
            "skriver over": ["något ändrades under tiden"],
            "andrar anvandarens val": ["något ändrades under tiden"],
        }.items():
            with self.subTest(fall):
                shutil.rmtree(self.hem, ignore_errors=True)
                kod, ut = self.prova(fall)
                self.assertEqual(kod, 1, ut)
                self.assertIn("ROKPROV=rött", ut)
                for rad in rader:
                    self.assertIn(rad, ut)
                fel = {"fastnar": 2, "fastnar pa vag ner": 1, "gar inte": 10, "laddar inte": 2,
                       "for hogt": 12, "for lagt": 12, "bredvid": 14, "flyger": 14}
                self.assertEqual(ut.count("FEL PLATS"), fel.get(fall, 0), ut)

    def test_ett_spel_som_inte_startar_sager_varfor(self):
        kod, ut = self.kor(HAR / "prova.sh", "--trad", self.trad, DISPLAY="")
        self.assertEqual(kod, 1, ut)
        self.assertIn("nya slutade med: Provspelet startade inte: DISPLAY är inte satt", ut)
        self.assertIn("ROKPROV=rött", ut)

    def test_ett_jobb_laggs_in_med_startaren_och_anvisningen(self):
        integr = self.yta / "underlag/evidence/integr"
        plan, spel = integr / "plan/30-allt", integr / "bevis/vertikalitet-30-allt/spel"
        byggd = self.yta / "vertikalitet/t0"
        self.bygg(plan / "trad", spel / "cathedralbevy", byggd)
        (plan / "revision.txt").write_text("a" * 40 + "\n")
        (plan / "jobb.sh").write_text(f"set -e\ntree={byggd}\n")
        summa = subprocess.check_output(["sha256sum", spel / "cathedralbevy"], text=True)
        (spel / "program.sha256").write_text(summa)
        kod, ut = self.kor(HAR / "byt_program.sh", "30-allt")
        self.assertEqual(kod, 0, ut)
        self.assertIn(f"plats={byggd}", (self.hem / "program/INFO").read_text())
        self.assertEqual(sorted(fil.name for fil in self.hem.iterdir()),
                         ["SA_PROVAR_DU_NYA_STADEN.md", "program", "spela.sh"])
        kod, ut = self.kor(self.hem / "spela.sh", CATHEDRAL_DRIVE="save har")
        self.assertEqual(kod, 0, ut)
        self.assertIn("den nya staden, jobb 30-allt, inlagt 20", ut)
        self.assertTrue((self.hem / "arbete/saves/terraces/har.save").exists())
        # Ett program som är ändrat efter bygget läggs inte in.
        with open(spel / "cathedralbevy", "a") as fil:
            fil.write("# ändrat\n")
        kod, ut = self.kor(HAR / "byt_program.sh", "30-allt")
        self.assertNotEqual(kod, 0, ut)

    def test_programmet_byts_inte_medan_nagon_spelar(self):
        kod, ut = self.kor(HAR / "byt_program.sh", "--trad", self.trad)
        self.assertEqual(kod, 0, ut)
        fore = (self.hem / "program/INFO").stat().st_ino
        spelar = subprocess.Popen(["bash", "-c", f"exec -a {self.hem}/program/cathedralbevy sleep 60"])
        self.addCleanup(spelar.wait)
        self.addCleanup(spelar.kill)
        kod, ut = self.kor(HAR / "byt_program.sh", "--trad", self.trad)
        self.assertEqual(kod, 3, ut)
        self.assertEqual((self.hem / "program/INFO").stat().st_ino, fore)

    def test_ett_program_byggt_nagon_annanstans_laggs_inte_in(self):
        annat = self.yta / "annat"
        self.bygg(annat, annat / "target/debug/cathedralbevy", self.trad)
        kod, ut = self.kor(HAR / "byt_program.sh", "--trad", annat)
        self.assertEqual(kod, 1, ut)
        self.assertIn("inte byggt i", ut)
        self.assertFalse((self.hem / "program").exists())
        # En mapp vars namn börjar likadant.
        granne = self.yta / "trad-annat"
        self.bygg(granne, granne / "target/debug/cathedralbevy", granne)
        kod, ut = self.kor(HAR / "byt_program.sh", "--trad", self.trad, granne / "target/debug/cathedralbevy")
        self.assertEqual(kod, 1, ut)
        self.assertIn(f"byggt i {granne}, inte i", ut)
        self.assertFalse((self.hem / "program").exists())


if __name__ == "__main__":
    unittest.main()
