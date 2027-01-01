#!/usr/bin/env python3
"""Nattens jobb för bygge 58 på Rasmus dator, med 56 och 57 i samma natt. `KORPLAN.md` säger vad som körs när; det här är vad varje jobb gör.

    natt.py koll      är datorn ledig? ändrar inget
    natt.py bygg      58 och 55 i release, var och en i sin egen kopia med sin egen byggyta. Finns natten med 55 kvar tas dess bygge
    natt.py prova     scripts/provspel/prova.sh på 58
    natt.py natten    resten i ordning: mätningen varv 1–4, bilder 1, varv 5–8 på de ställen som är osäkra, vilket bygge det kommer
                      från om något ställe är sämre än 55, bilder 2, bilder 3 och de glesa väggarna
    natt.py fart      bara mätningen, `matning.tsv`, åtta varv
    natt.py bilder 1  bara bilderna i del 1, 2 eller 3 av `bilder.tsv`
    natt.py vila      hur länge sedan någon rörde mus eller tangentbord, enligt skärmen (inget jobb)

Alla utom `vila` körs i byggtjänsten. Varje jobb väntar tills ingen sitter vid datorn och den i övrigt är ledig, och vaktar det
hela tiden. Kommer någon stängs det som går genast. Svarar inte grafikkortet startar inget, och jobbet säger varför. Det som är färdigt görs aldrig om: skickas samma steg igen under ett nytt namn
fortsätter det där det slutade. En fil som heter STOPP bredvid det här skriptet stänger det som går och allt som väntar. Allt skrivs under `/home/ran/tmp/cathedralbevy/natt58`, inget i huvudmappen.

Samma vakt och samma körningar som i natten med bygge 56 (`claude/project-thread-1pt3pg`, `20500287`). Ordningen i `natten` är ny.
"""
import csv
import ctypes
import json
import os
import re
import shutil
import signal
import subprocess
import sys
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
# 58 är det bygge som provades i molnet, med 56 och 57 i sig. Slås något mer in är det bara den raden som byts. 56 byggs bara om 58 är sämre än 55.
SHA = {"58": "ae17abf12dc60c8240c923b4f171a95afd858481", "55": "3b9ddc7910e78fe47c2b79a66151dfe13a161233", "56": "07245f0a0ef1368ad4a5ccdedc726c8a86fef5c8"}
LIMIT_MS, WORST, LAPS = 0.2, 6, 6  # `vem`: från hur mycket sämre, som mest så många ställen, och så många varv
MAIN = Path(os.environ.get("NATT_HUVUD", "/home/ran/src/rust/cathedralbevy"))
AREA = Path(os.environ.get("NATT_YTA", "/home/ran/tmp/cathedralbevy"))
NIGHT = AREA / "natt58"
OUT = NIGHT / "ut"
UNIT = Path(os.environ.get("NATT_TJANST", "/sys/fs/cgroup/system.slice/cathedral-alibi-build.service"))
SERVICE = UNIT.name
FROM, UNTIL = (int(t[:2]) * 60 + int(t[2:]) for t in os.environ.get("NATT_TIDER", "0100-0825").split("-"))
RESUME_MIN = int(os.environ.get("NATT_FORTSATT", "0060"))  # ett brutet varv som började för högst så här många minuter sedan görs klart, inte om. 0000: görs om
STILL_MIN = float(os.environ.get("NATT_STILLA_MIN", "10"))  # så länge ska ingen ha rört datorn
WAIT_MIN = float(os.environ.get("NATT_VANTA_MIN", "240"))  # så länge väntar ett jobb på att datorn blir ledig
EVERY_S = float(os.environ.get("NATT_VAKT_S", "10"))
SCREEN = {"DISPLAY": os.environ.get("NATT_DISPLAY", ":0"), "XAUTHORITY": os.environ.get("XAUTHORITY", "/home/ran/.Xauthority")}
BUSY = 75
LEFT_OUT = {}


class Stop(Exception):
    """Natten är slut, eller datorn blev inte ledig."""


class Dark(Exception):
    """Skärmen är troligen släckt. Då går det inte att mäta, men att ta bilder."""


def say(*words):
    print(time.strftime("%H:%M:%S"), *words, flush=True)


def short(what, why):
    """Något som natten inte räcker till. `natten` räknar upp allt sådant sist."""
    LEFT_OUT[what] = why
    say(f"HINNER INTE {what}: {why}")


# ---- Är datorn ledig? ----------------------------------------------------------------------------------------------------

def rest_ms():
    """Skärmens egna räknare, en per enhet, i en egen process: dör skärmen får inte jobbet dö med den.

    En tangent som ligger nedtryckt under något upprepas av skärmen omkring 70 gånger i sekunden och nollställer räknaren för evigt
    (2026-12-31). Ett tangentbord som bara upprepar räknas därför inte: ingen skriver så att det aldrig går 60 ms. Släpps tangenten,
    eller trycks en annan, syns det. Vilken tangent det är läses aldrig. Muspekarens läge är en kontroll till.
    Ber ett program skärmen att hålla sig vaken nollställs alla enheter på samma millisekund, också strömknapparna. En människa rör en
    i taget. Står pekaren då kvar gäller den senaste beröring som är känd sedan förut.
    """
    class Value(ctypes.Structure):
        _fields_ = [("high", ctypes.c_int), ("low", ctypes.c_uint)]

    class Counter(ctypes.Structure):
        _fields_ = [("name", ctypes.c_char_p), ("id", ctypes.c_ulong), ("step", Value)]
    x, sync = ctypes.CDLL("libX11.so.6"), ctypes.CDLL("libXext.so.6")
    x.XOpenDisplay.restype, x.XDefaultRootWindow.restype = ctypes.c_void_p, ctypes.c_ulong
    x.XDefaultRootWindow.argtypes = [ctypes.c_void_p]
    x.XQueryPointer.argtypes = [ctypes.c_void_p, ctypes.c_ulong] + [ctypes.c_void_p] * 7
    sync.XSyncInitialize.argtypes = [ctypes.c_void_p] * 3
    sync.XSyncListSystemCounters.argtypes, sync.XSyncListSystemCounters.restype = [ctypes.c_void_p] * 2, ctypes.POINTER(Counter)
    sync.XSyncQueryCounter.argtypes = [ctypes.c_void_p, ctypes.c_ulong, ctypes.c_void_p]
    screen, many, spare = x.XOpenDisplay(None), ctypes.c_int(), ctypes.c_int()
    if not screen or not sync.XSyncInitialize(screen, ctypes.byref(many), ctypes.byref(spare)):
        raise SystemExit("skärmen svarar inte")
    found = sync.XSyncListSystemCounters(screen, ctypes.byref(many))
    # 2 och 3 är summan av de andra. Utan räknare per enhet gäller den gemensamma.
    ids = {found[i].name.decode(): found[i].id for i in range(many.value) if b"IDLETIME" in found[i].name}
    each = {name: own for name, own in ids.items() if name.startswith("DEVICE") and name.split()[-1] not in ("2", "3")}

    def still(own):
        value = Value()
        if not sync.XSyncQueryCounter(screen, own, ctypes.byref(value)):
            raise SystemExit("skärmens räknare svarar inte")
        return (value.high << 32) + value.low

    def repeats(own):
        for _ in range(8):
            if still(own) >= 60:
                return False
            time.sleep(0.07)
        return True
    if not ids:
        raise SystemExit("skärmen har ingen räknare")
    quiet = [own for own in (each or ids).values() if not (each and repeats(own))]
    rest = [still(own) for own in quiet]
    by_program = len(rest) > 3 and max(rest) - min(rest) < 20
    where, spares = [ctypes.c_int() for _ in range(2)], [ctypes.c_ulong() for _ in range(5)]
    x.XQueryPointer(screen, x.XDefaultRootWindow(screen), *map(ctypes.byref, (spares[0], spares[1], where[0], where[1], spares[2], spares[3], spares[4])))
    place, note = f"{where[0].value} {where[1].value}", NIGHT / "muspekaren"
    NIGHT.mkdir(parents=True, exist_ok=True)
    new = not note.exists()
    if new or note.read_text() != place:
        note.write_text(place)
    if new:
        os.utime(note, (0, 0))  # det går inte att veta när den flyttades förut
    now, known = time.time(), NIGHT / "senast-rord"
    touched = max(now - min(rest, default=0) / 1000, note.stat().st_mtime)
    if by_program and known.exists():
        touched = max(known.stat().st_mtime, note.stat().st_mtime)
    known.touch()
    os.utime(known, (touched, touched))
    return round((now - touched) * 1000)


class Person:
    """Sitter någon vid datorn? Räknaren om den finns, annars muspekarens läge."""

    def __init__(self):
        self.pointer, self.moved = None, time.monotonic() if self.counter() is None else None
        self.touches = []

    @staticmethod
    def told(*command):
        try:
            done = subprocess.run(command, capture_output=True, text=True, timeout=20, env=os.environ | SCREEN)
        except (OSError, subprocess.TimeoutExpired):
            return None
        return done.stdout.strip() if done.returncode == 0 and done.stdout.strip() else None

    def counter(self):
        told = self.told(sys.executable, "-I", "-B", str(Path(__file__).resolve()), "vila")
        return int(told) / 1000 if told and told.isdigit() else None

    def rest_s(self):
        """Sekunder sedan någon rörde datorn, eller None om det inte går att se."""
        still = self.counter()
        if still is not None:
            return still
        place = self.told("xdotool", "getmouselocation")
        if place is None:
            return None
        if place != self.pointer:
            self.pointer, self.moved = place, time.monotonic()
        return time.monotonic() - (self.moved or time.monotonic())

    def is_back(self):
        """Två rörelser inom en och en halv minut. En enda kan vara ett bord som skakar."""
        still, now = self.rest_s(), time.monotonic()
        if still is None or still < EVERY_S + 1:
            self.touches.append(now)
        self.touches = [t for t in self.touches if now - t < 90]
        return len(self.touches) >= 2


def processes():
    """pid: (namn, förälder, processortid i sekunder)."""
    hz, found = os.sysconf("SC_CLK_TCK"), {}
    for path in Path("/proc").glob("[0-9]*/stat"):
        try:
            text = path.read_text()
        except OSError:
            continue
        rest = text[text.rindex(")") + 2:].split()
        found[int(path.parent.name)] = (text[text.index("(") + 1:text.rindex(")")], int(rest[1]), (int(rest[11]) + int(rest[12])) / hz)
    return found


def ours(pid):
    try:
        return SERVICE in Path(f"/proc/{pid}/cgroup").read_text()
    except OSError:
        return True


def playing():
    """Ett spel som inte är vårt."""
    return any(name == "cathedralbevy" and not ours(pid) for pid, (name, *_) in processes().items())


def other_jobs(own):
    claimed = MAIN / "logs/capped_verification/claimed"
    if not claimed.is_dir():
        return []
    return [d.name for d in claimed.iterdir() if d.is_dir() and d.name != own and (d / "launched.json").exists()
            and not (d / "result.json").exists() and not (d / "abort.json").exists()]


class Others(threading.Thread):
    """Hur många kärnor andra program tar, var tionde sekund, och vilka de är."""

    def __init__(self):
        super().__init__(daemon=True)
        self.cores, self.top = [], ""

    @staticmethod
    def times():
        hz = os.sysconf("SC_CLK_TCK")
        busy = [int(n) for n in Path("/proc/stat").read_text().split("\n", 1)[0].split()[1:9]]
        own = next(int(line.split()[1]) for line in (UNIT / "cpu.stat").read_text().splitlines() if line.startswith("usage_usec"))
        return time.monotonic(), (sum(busy) - busy[3] - busy[4]) / hz, own / 1e6, processes()

    def run(self):
        OUT.mkdir(parents=True, exist_ok=True)
        then = self.times()
        with (OUT / "andra.tsv").open("a") as log:
            while True:
                time.sleep(EVERY_S)
                now = self.times()
                took = now[0] - then[0]
                self.cores.append(max(0.0, (now[1] - then[1] - now[2] + then[2]) / took))
                spent = [((cpu - then[3].get(pid, ("", 0, 0))[2]) / took, name, pid) for pid, (name, _, cpu) in now[3].items() if pid in then[3]]
                self.top = ", ".join(f"{name}({pid}) {part:.1f}" for part, name, pid in sorted(spent, reverse=True)[:5] if part > 0.1 and not ours(pid))
                print(time.strftime("%F %T"), f"{self.cores[-1]:.2f}", self.top, sep="\t", file=log, flush=True)
                then = now

    def last(self):
        """Medelvärdet av den senaste halva minuten."""
        while len(self.cores) < 3:
            time.sleep(EVERY_S / 4)
        return sum(self.cores[-3:]) / 3


def card():
    """Procent av vad kortet orkar på full klocka. I vila går det på 210 av 3105 MHz, och då är skrivbordets 30 procent bara två.
    Går det inte att fråga kortet: inget, och vad nvidia-smi säger i stället."""
    try:
        done = subprocess.run(["nvidia-smi", "--query-gpu=utilization.gpu,clocks.gr,clocks.max.gr", "--format=csv,noheader,nounits"], capture_output=True, text=True, timeout=20)
    except (OSError, subprocess.TimeoutExpired) as why:
        return None, str(why)
    told = " ".join((done.stdout + " " + done.stderr).split()) or "ingenting"
    try:
        used, now, full = (int(word) for word in done.stdout.split("\n")[0].split(","))
        return (round(used * now / full), "") if done.returncode == 0 else (None, told)
    except (ValueError, ZeroDivisionError):
        return None, told


def no_card():
    """Varför grafikkortet inte går att använda, eller inget. Spelet startar ändå, men ritar då på processorn (llvmpipe), och varken bilder
    eller mätning är något värda. Det hände 2027-01-01, när Ubuntu hade bytt drivrutin utan att datorn startades om. Frågar tre gånger."""
    for again in range(3):
        used, told = card()
        if used is not None:
            return None
        if again < 2:
            time.sleep(min(5, EVERY_S))
    return (f"grafikkortet svarar inte, och då ritar spelet på processorn. nvidia-smi säger: {told[:300]}."
            + (" Drivrutinen har bytts sedan datorn startades, så den måste startas om" if "mismatch" in told else ""))


def wrong_card(out):
    """Om spelets egen logg säger att det inte ritar på grafikkortet: vad det ritar på. Inget om det är rätt, och en tom text om loggen inte säger det än."""
    for path in out.glob("logs/session_*/logs.jsonl"):
        for line in path.open(errors="replace"):
            if "AdapterInfo {" in line and line.endswith("\n"):
                name, kind = (re.search(what, line) for what in (r'name: \\?"(.*?)\\?"', r"device_type: (\w+)"))
                return None if kind and kind[1] == "DiscreteGpu" else f"spelet ritar på {name[1] if name else 'något okänt'} och inte på grafikkortet"
    return ""


def free_gb():
    return shutil.disk_usage(AREA).free / 1e9


def memory_gb():
    return next(int(line.split()[1]) for line in open("/proc/meminfo") if line.startswith("MemAvailable")) / 2**20


def minute():
    now = time.localtime()
    return now.tm_hour * 60 + now.tm_min


def stopped():
    return (HERE / "STOPP").exists()


def left_s():
    """Sekunder kvar av natten. Kvällen före räknas som noll gången tid, dagen som ingen tid alls."""
    return 0 if UNTIL <= minute() < max(UNTIL, 20 * 60) else (UNTIL - minute()) % (24 * 60) * 60


def trouble(person, others, disk):
    """Varför datorn inte är ledig, eller inget."""
    still, found = person.rest_s(), []
    if still is None:
        found.append("det går inte att se om någon sitter vid datorn (varken skärmens räknare eller xdotool svarar)")
    elif still < STILL_MIN * 60:
        found.append(f"någon rörde datorn för {still:.0f} s sedan")
    if playing():
        found.append("någon spelar")
    if (cores := others.last()) >= 4:
        found.append(f"andra program tar {cores:.1f} kärnor: {others.top}")
    if why := no_card():
        found.append(why)
    elif (card()[0] or 0) >= 30:
        time.sleep(5)  # strax efter en egen körning räknas den fortfarande
        if (used := card()[0] or 0) >= 30:
            found.append(f"grafikkortet används till {used} procent")
    if waiting := other_jobs(os.environ.get("NATT_JOBB", "")):
        # Ett eget jobb får gå bredvid: prova.sh väntar på bygget.
        if foreign := [name for name in waiting if "-n58-" not in f"-{name}"]:
            found.append(f"ett annat jobb går i tjänsten: {', '.join(foreign)}")
    if free_gb() < disk:
        found.append(f"bara {free_gb():.0f} GB ledigt på disken, {disk} behövs")
    if memory_gb() < 8:
        found.append(f"bara {memory_gb():.0f} GB ledigt minne")
    return found


class Watch:
    others = None  # en enda räknar åt hela jobbet

    def __init__(self, disk=35):
        self.person, self.disk = Person(), disk
        if Watch.others is None:
            Watch.others = Others()
            Watch.others.start()

    def wait(self):
        """Tills natten har börjat och datorn är ledig. Ett grafikkort som inte svarar blir inte bättre av att vänta."""
        until = None
        while True:
            if stopped():
                raise Stop("det ligger en fil som heter STOPP i skriptets mapp")
            if why := no_card():
                raise Stop(why)
            if not left_s():
                raise Stop("natten är slut")
            if minute() < FROM or minute() >= 20 * 60:
                time.sleep(20)
                continue
            until = until or time.monotonic() + WAIT_MIN * 60
            found = trouble(self.person, self.others, self.disk)
            if not found:
                self.person.touches.clear()
                return
            say("VÄNTAR:", "; ".join(found))
            if time.monotonic() > until:
                raise Stop(f"datorn blev inte ledig på {WAIT_MIN:.0f} minuter")
            time.sleep(min(60, WAIT_MIN * 10))

    def calm(self):
        """Före en mätning: under två kärnor hos andra i en halv minut, högst en kvart."""
        until = time.monotonic() + 900
        while self.others.last() >= 2 and time.monotonic() < until:
            say(f"väntar på lugn: andra tar {self.others.cores[-1]:.1f} kärnor: {self.others.top}")
            time.sleep(30)

    def run(self, command, env, log, cwd=None, wrong=lambda: None):
        """Kör, och stänger det om någon kommer, natten tar slut, minnet eller disken gör det, eller `wrong` säger något. Ger koden och skälet."""
        full = {"HOME": "/home/ran", "PATH": "/usr/bin:/bin", "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TMPDIR": str(AREA)} | env
        with open(log, "ab") as out:
            child = subprocess.Popen(command, env=full, stdin=subprocess.DEVNULL, stdout=out, stderr=subprocess.STDOUT, cwd=cwd)
        low, checked = 0, time.monotonic()
        while child.poll() is None:
            time.sleep(0.5)
            if time.monotonic() - checked < EVERY_S:
                continue
            checked = time.monotonic()
            low = low + 1 if memory_gb() < 2 else 0
            why = ("någon kom till datorn" if self.person.is_back() else "någon började spela" if playing() else "STOPP" if stopped() else "natten är slut" if not left_s()
                   else "minnet är slut" if low >= 3 else "disken är nästan full" if free_gb() < 29 else wrong())
            if why:
                close(child)
                say("AVBRUTET:", why)
                return None, why
        return child.returncode, None


def close(child):
    """Stänger jobbet och allt under det, och inget annat."""
    parents, found, todo = {}, [], [child.pid]
    for pid, (_, parent, _) in processes().items():
        parents.setdefault(parent, []).append(pid)
    while todo:
        for pid in parents.get(todo.pop(), []):
            found.append(pid)
            todo.append(pid)
    for number in (signal.SIGTERM, signal.SIGKILL):
        for pid in [child.pid, *reversed(found)]:
            try:
                os.kill(pid, number)
            except OSError:
                pass
        time.sleep(3)
    child.wait()


# ---- Jobben --------------------------------------------------------------------------------------------------------------

def look():
    watch = Watch()
    found = trouble(watch.person, watch.others, 45)
    still = watch.person.rest_s()
    say("skärmens räknare:", "svarar inte" if watch.person.counter() is None else "svarar", "· stilla i", "okänt" if still is None else f"{still / 60:.0f} min")
    say(f"andra program tar {watch.others.last():.1f} kärnor. {watch.others.top}")
    used, told = card()
    say("grafikkortet:", f"SVARAR INTE: {told[:300]}" if used is None else f"{used} procent", f"· minne {memory_gb():.0f} GB · disk {free_gb():.0f} GB ledigt")
    say("tjänstens tak:", (UNIT / "cpu.max").read_text().strip(), "(1600000 100000 är nattens 16 trådar)")
    say("LEDIG" if not found else "INTE LEDIG: " + "; ".join(found))
    return BUSY if found else 0


def build():
    done = NIGHT / "bygget-slut"
    NIGHT.mkdir(parents=True, exist_ok=True)
    done.unlink(missing_ok=True)
    try:
        watch = Watch(disk=45)
        borrow("55")
        for number in ("58", "55"):
            finish(watch, number)
    finally:
        done.touch()
    return 0


def finish(watch, number):
    told = NIGHT / f"program-{number}.json"
    while not told.exists():
        watch.wait()
        build_one(watch, number, SHA[number], told)


def borrow(number):
    """Bygget från den egna natten, om det är samma, helt och orört. Annars byggs det här."""
    found, told = AREA / f"natt{number}/program-{number}.json", NIGHT / f"program-{number}.json"
    if told.exists() or not found.exists():
        return
    made = json.loads(found.read_text())
    program, tree = Path(made["program"]), Path(made["trad"])
    git = lambda *words: subprocess.run(["git", "-C", str(tree), *words], capture_output=True, text=True).stdout.strip()
    if made["revision"] != SHA[number] or not program.exists() or git("rev-parse", "HEAD") != SHA[number] or git("status", "--porcelain", "--untracked-files=no"):
        return say(f"bygget av {number} från dess egen natt går inte att använda, det byggs om")
    if subprocess.run(["sha256sum", str(program)], capture_output=True, text=True).stdout.split()[:1] != [made["sha256"]]:
        return say(f"programmet {program} har ändrats, {number} byggs om")
    told.write_text(json.dumps(made))
    say(f"KLART {number}: samma bygge som i natten med {number}, {program}")


def build_one(watch, number, sha, told):
    tree, target, log = NIGHT / f"bygge{number}", NIGHT / f"byggyta-{number}", NIGHT / f"bygg-{number}.log"
    git = lambda where, *words: subprocess.run(["git", "-C", str(where), *words], check=True, capture_output=True, text=True).stdout.strip()
    whole = git(MAIN, "rev-parse", f"{sha}^{{commit}}")
    if not tree.exists():
        say(f"lägger ut {number} ({whole[:8]}) i {tree}")
        git(MAIN, "worktree", "add", "--detach", str(tree), whole)
    if git(tree, "rev-parse", "HEAD") != whole or git(tree, "status", "--porcelain", "--untracked-files=no"):
        raise SystemExit(f"{tree} är inte {whole}, eller är ändrad")
    empty = [p for p in (tree / "assets").rglob("*") if p.is_file() and p.stat().st_size < 200 and p.read_bytes().startswith(b"version https://git-lfs")]
    if empty:
        raise SystemExit(f"{len(empty)} filer är bara pekare till LFS, till exempel {empty[0]}. Kör steg 0:s `git lfs fetch` igen.")
    quota, period = map(int, (UNIT / "cpu.max").read_text().split())
    threads = min(quota // period, 16 if memory_gb() >= 10 else 4)
    rust = Path("/home/ran/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin")
    env = {"CARGO_HOME": "/home/ran/.cargo", "PATH": f"{rust}:/home/ran/.cargo/bin:/usr/bin:/bin", "CARGO_NET_OFFLINE": "true", "CARGO_TERM_COLOR": "never",
           "CARGO_BUILD_JOBS": str(threads), "CARGO_TARGET_DIR": str(target)}
    say(f"bygger {number} i release på {threads} trådar, utskriften i {log}")
    began = time.monotonic()
    code, why = watch.run(os.environ.get("NATT_CARGO", "cargo").split() + ["build", "--release", "--offline", "--locked"], env, log, cwd=tree)
    if why:
        return
    if code:
        print(*log.read_text(errors="replace").splitlines()[-40:], sep="\n")
        raise SystemExit(f"bygget av {number} föll med kod {code}")
    program = NIGHT / f"program-{number}" / "cathedralbevy"
    program.parent.mkdir(exist_ok=True)
    program.unlink(missing_ok=True)
    os.link(target / "release/cathedralbevy", program)
    summed = subprocess.run(["sha256sum", str(program)], check=True, capture_output=True, text=True).stdout.split()[0]
    told.write_text(json.dumps({"program": str(program), "sha256": summed, "trad": str(tree), "revision": whole, "sekunder": round(time.monotonic() - began)}))
    say(f"KLART {number}: {time.monotonic() - began:.0f} s, sha256 {summed[:12]}, {free_gb():.0f} GB ledigt")


def program(number):
    """Väntar tills byggjobbet är slut. Ett märke från ett tidigare försök får en minut på sig att försvinna."""
    told, done, without = NIGHT / f"program-{number}.json", NIGHT / "bygget-slut", 0
    while not (done.exists() and told.exists()):
        without = without + 1 if done.exists() else 0
        if without > 30 or stopped() or not left_s():
            raise Stop(f"det finns inget bygge av {number}")
        time.sleep(2)
    return json.loads(told.read_text())


def smoke():
    made, log = program("58"), OUT / "prova.log"
    if (OUT / "prova-klar").exists():
        return say("prova.sh är redan grön") or 0
    watch, why = Watch(), True
    while why:
        watch.wait()
        script = Path(made["trad"]) / "scripts/provspel/prova.sh"
        log.unlink(missing_ok=True)
        code, why = watch.run(["bash", str(script), "--trad", made["trad"], made["program"]],
                              {**SCREEN, "WINIT_UNIX_BACKEND": "x11", "XDG_RUNTIME_DIR": "/run/user/1000", "TMPDIR": "/tmp"}, log)
    print(log.read_text(errors="replace"))
    if code == 0 and "ROKPROV=grönt" in log.read_text(errors="replace"):
        (OUT / "prova-klar").touch()
        return 0
    return code or 1


def game(watch, made, out, city, office, day, env, drive, seconds):
    """En körning i `spel.sh`: dolt, ljudlöst, utan nät och med egna tomma mappar. Ger dess kod, eller inget om den bröts."""
    if why := no_card():
        raise Stop(why)
    shut = NIGHT / "avbrutet"
    shut.mkdir(exist_ok=True)
    if out.exists():
        out.rename(shut / f"{out.name}-{time.strftime('%d%H%M%S')}")
    out.parent.mkdir(parents=True, exist_ok=True)
    values = ",".join(f"{name}={value.replace(',', '~')}" for name, value in (word.split("=", 1) for word in env.split()))
    script = os.environ.get("NATT_SPEL") or str(NIGHT / "bygge58/scripts/integr/mallar/spel.sh")
    log = out.parent / f"{out.name}.log"
    log.unlink(missing_ok=True)
    code, why = watch.run(["bash", script, made["program"], made["sha256"], made["trad"], made["trad"], str(out), city, drive, values],
                          {"SPEL_GRANS": str(int(seconds * 1.5) + 400), "SPEL_KONTOR": office, "SPEL_DAG": day, "SPEL_CACHE_I_MINNET": "1",
                           "XAUTHORITY": SCREEN["XAUTHORITY"]}, log, wrong=lambda: wrong_card(out))
    wrong = wrong_card(out)
    if why or wrong:
        if out.exists():
            out.rename(shut / f"{out.name}-{time.strftime('%d%H%M%S')}")
        if wrong:
            raise Stop(f"{wrong}. {no_card() or 'nvidia-smi svarar ändå'}")
        return None
    if wrong == "":
        say(f"OBS {out.name}: loggen säger inte vilket grafikkort spelet ritade på")
    out.mkdir(exist_ok=True)
    (out / "KLAR").write_text(str(code))
    if code:
        print(*[line for line in log.read_text(errors="replace").splitlines() if not line.startswith("[drive]")][-12:], sep="\n")
    return code


def frame_ms(out):
    """Medianen av bildrutans tid i en mätning, bara för att se direkt om något är galet."""
    found = [sum(json.loads(line).get("stages", {}).values()) for path in out.glob("logs/session_*/perf_stages.jsonl") for line in path.open()]
    return sorted(found)[len(found) // 2] if found else 0.0


def finished(out):
    return (out / "KLAR").exists() and (out / "KLAR").read_text() == "0"


def table(name):
    with open(HERE / name, encoding="utf8", newline="") as file:
        return list(csv.DictReader(file, delimiter="\t"))


def left_in(part):
    """Så lång tid tar bilderna som är kvar i en del, med en tiondel till."""
    return 1.1 * sum(int(row["sekunder"]) for row in table("bilder.tsv") if int(row["del"]) == part and not finished(OUT / "bilder" / row["namn"]))


def pictures(part):
    made, watch, fell = program("58"), Watch(), 0
    for row in table("bilder.tsv"):
        out, seconds = OUT / "bilder" / row["namn"], int(row["sekunder"])
        if int(row["del"]) != part or finished(out):
            continue
        code = None
        while code is None:
            watch.wait()
            if left_s() < seconds + 60:
                short(row["namn"], f"{seconds / 60:.0f} min")
                break
            began = time.monotonic()
            code = game(watch, made, out, row["stad"], row["kontor"], row["dag"], row["miljo"], row["CATHEDRAL_DRIVE"], seconds)
        if code is not None:
            shots = len(list(out.glob("logs/session_*/screenshots/*.png")))
            say(f"{'KLAR' if not code else f'FÖLL ({code})'} {row['nr']:>2} {row['namn']}: {shots} av {row['bilder']} bilder, {time.monotonic() - began:.0f} s")
            fell += bool(code)
    return 1 if fell else 0


def timing(name, laps, where, leave=0.0):
    """Alla körningar i ett varv, och vartannat varv baklänges, klockan 12 på dag 3. Ett varv som bryts görs klart om det började för mindre än
    RESUME_MIN minuter sedan, annars om. `leave` är så många sekunder av natten som inget varv får ta."""
    runs, watch, fell = table(name), Watch(), 0
    for old in [what for what in LEFT_OUT if what.startswith(f"{where}, ")]:
        del LEFT_OUT[old]
    made = {number: program(number) for number in dict.fromkeys(run["bygge"] for run in runs)}
    for lap in range(1, laps + 1):
        outs = {run["namn"]: OUT / where / f"spel-{run['namn']}-{lap}" for run in runs}
        if (OUT / where / f"varv-{lap}").exists():
            continue
        whole = False
        while not whole:
            watch.wait()
            seconds = sum(int(run["sekunder"]) for run in runs)
            if left_s() < seconds + 60 + leave:
                short(f"{where}, varv {lap} och framåt", f"{seconds / 60:.0f} min per varv" + (f", och {leave / 60:.0f} min är för bilderna" if leave else ""))
                return 1 if fell else 0
            whole = True
            ready = [out for out in outs.values() if finished(out) and frame_ms(out) <= 100]  # inte den som gick med släckt skärm
            if not ready or time.time() - min((out / "KLAR").stat().st_mtime for out in ready) > RESUME_MIN * 60:
                ready = []
            for run in runs[::1 if lap % 2 else -1]:
                if outs[run["namn"]] in ready:
                    say(f"KLAR SEDAN FÖRUT varv {lap} {run['namn']}")
                    continue
                watch.calm()
                env = f"CATHEDRAL_PERF=1 CATHEDRAL_EXTRA_NPCS=1000 CATHEDRAL_DRIVE_RES=1920x1080 {run['spak']}"
                began = time.monotonic()
                code = game(watch, made[run["bygge"]], outs[run["namn"]], "terraces", "high_wick", "3", env, run["CATHEDRAL_DRIVE"], int(run["sekunder"]))
                if code is None:
                    whole = False
                    break
                say(f"{'KLAR' if not code else f'FÖLL ({code})'} varv {lap} {run['namn']}: {time.monotonic() - began:.0f} s, bildruta {frame_ms(outs[run['namn']]):.1f} ms, andra {watch.others.cores[-1]:.1f} kärnor")
                fell += bool(code)
                if frame_ms(outs[run["namn"]]) > 100:
                    raise Dark("bildrutan tar över 100 ms. Är skärmen släckt går den på en i sekunden, och då är mätningen värdelös")
        (OUT / where / f"varv-{lap}").touch()
        read(where, lap == laps)
    return 1 if fell else 0


def verdict():
    told = OUT / "dom-fart.json"
    return json.loads(told.read_text()) if told.exists() else []


def tour(plan, runs, places):
    """Skriver en mätning till `plan`: samma början som i `matning.tsv`, men bara de här ställena."""
    whole = table("matning.tsv")[0]["CATHEDRAL_DRIVE"]
    drive = whole[:whole.index("tp ")] + "; ".join(f"tp {place['tp']}; sleep 14" for place in places) + "; quit"
    lines = [("namn", "bygge", "spak", "sekunder", "CATHEDRAL_DRIVE")]
    lines += [(run["namn"], run["bygge"], run["spak"], str(round(27 + 14.5 * len(places))), drive) for run in table(runs)]
    plan.write_text("".join("\t".join(line) + "\n" for line in lines), encoding="utf8")


def more():
    """Varv 5–8, bara på de ställen där fyra varv inte räckte. Släcktes skärmen i de första varven görs de om här först."""
    fell, plan = timing("matning.tsv", 4, "fart", left_in(2)), OUT / "mer.tsv"
    left = [place for place in verdict() if place["dom"] in ("osäkert", "saknas")]
    if not plan.exists():
        if not left or not (OUT / "fart/varv-4").exists():
            return say("VARV 5–8: BEHÖVS INTE. Varje ställe är tydligt under eller över gränsen" if verdict() and not left else "VARV 5–8: de fyra första varven är inte klara") or fell
        say(f"VARV 5–8: osäkert på {len(left)} ställen: {', '.join(place['kamera'] for place in left)}")
        tour(plan, "matning.tsv", left)
    return timing(str(plan), 8, "fart", left_in(2)) or fell


def blame():
    """Bara om något ställe är sämre än 55: 56 byggs, och de sämsta ställena mäts i fem körningar som säger vilket bygge det kommer från."""
    worse = sorted((place for place in verdict() if place["skillnad"] is not None and (place["dom"] == "över" or place["skillnad"] > LIMIT_MS)), key=lambda place: -place["skillnad"])
    plan = OUT / "vem.tsv"
    if not plan.exists():
        if not worse:
            return say("VEM: BEHÖVS INTE. Inget ställe är sämre än 55" if verdict() else "VEM: det finns ingen mätning") or 0
        say(f"VEM: {len(worse)} ställen är sämre än 55: {', '.join(place['kamera'] for place in worse)}{f'. De {WORST} värsta mäts' if len(worse) > WORST else ''}")
        tour(plan, "vem-spakar.tsv", worse[:WORST])
    if not (NIGHT / "program-56.json").exists() and (free_gb() < 47 or left_s() < 1800):
        short("vilket bygge", f"{free_gb():.0f} GB ledigt på disken (47 behövs) och {left_s() / 60:.0f} min kvar av natten (30 behövs)")
        return 1
    finish(Watch(disk=45), "56")
    return timing(str(plan), LAPS, "vem")


def night():
    """Resten av natten, med det viktigaste för develop först. Skickas det igen hoppas allt över som är klart."""
    fell = []

    def part(what, job):
        say(f"---- {what}")
        try:
            if job():
                fell.append(what)
        except Dark as why:
            say("MÄTNINGEN AVBRÖTS:", why)
            fell.append(what)

    part("mätningen, varv 1–4", lambda: timing("matning.tsv", 4, "fart", left_in(1)))
    part("bilder, del 1", lambda: pictures(1))
    part("mätningen, varv 5–8", more)
    part("vilket bygge", blame)
    part("bilder, del 2", lambda: pictures(2))
    part("bilder, del 3", lambda: pictures(3))
    part("de glesa väggarna", lambda: timing("glesa.tsv", 4, "glesa"))
    if fell:
        say("FÖLL I:", ", ".join(fell))
    say("HANN INTE: " + "; ".join(LEFT_OUT) + ". Skicka `natten` igen under ett nytt namn, så tas bara det" if LEFT_OUT else "ALLT ÄR KLART" if not fell else "RESTEN ÄR KLART")
    return 1 if fell else BUSY if LEFT_OUT else 0


def read(where, last):
    done = subprocess.run([sys.executable, "-I", "-B", str(HERE / "las.py"), where, str(OUT)], capture_output=True, text=True)
    if done.returncode:
        return say("LAS.PY FÖLL, mätningen går vidare:", done.stderr[-600:])
    few = done.stdout.count("för få lugna fönster")
    say(f"SKREV {OUT}/siffror-{where}.md. {few} rader med för få lugna fönster")
    keep = lambda line: any(word in line for word in ("| över |", "| osäkert |", "Median av")) if where == "fart" else last
    if told := [line for line in done.stdout.splitlines() if keep(line)]:
        print(*told, sep="\n", flush=True)


def main():
    what = sys.argv[1:] or ["-h"]
    if what == ["vila"]:
        print(rest_ms())
        return 0
    jobs = {"koll": look, "bygg": build, "prova": smoke, "natten": night, "fart": lambda: timing("matning.tsv", 8, "fart"), "bilder": lambda: pictures(int(what[1]))}
    if what[0] not in jobs:
        print(__doc__)
        return 2
    if SERVICE not in Path("/proc/self/cgroup").read_text() and "NATT_PROV" not in os.environ:
        raise SystemExit(f"det här körs bara i {SERVICE}")
    OUT.mkdir(parents=True, exist_ok=True)
    try:
        # Bygget frågar själv, för de andra jobben väntar på att det säger att det är slut.
        if what[0] not in ("koll", "bygg") and (why := no_card()):
            raise Stop(why)
        code = jobs[what[0]]()
    except (Stop, Dark) as why:
        say("SLUTAR:", why)
        code = BUSY
    say(f"NATT58 {' '.join(what)} kod={code}")
    return code


if __name__ == "__main__":
    sys.exit(main())
