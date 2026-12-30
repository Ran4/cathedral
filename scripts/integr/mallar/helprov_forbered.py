"""Fryser en hel revision, med eller utan patchar, för hela provsviten: cargo test --workspace och därefter slow::.
Läser git, mediearkivet och en låst byggyta. Skriver bara i den nya planmappen.
Kör: helprov_forbered.py JOBB KORT OWN REV BASPLAN BASMAL TREE [PATCH ...]   (patcharna läggs på i den ordningen)"""
import hashlib, os, re, shutil, subprocess, sys, time
from pathlib import Path
jobb, kort, own, rev, basplan, mal, tree = sys.argv[1:8]
own, basplan, mal, tree = map(Path, (own, basplan, mal, tree)); patchar = list(map(Path, sys.argv[8:]))
main = Path('/home/ran/src/rust/cathedralbevy'); har = Path(__file__).resolve().parent
def stop(v, t):
    if not v: sys.exit('STOPP: '+t)
def sha(p):
    x = hashlib.sha256()
    with Path(p).open('rb') as f:
        for b in iter(lambda: f.read(1 << 20), b''): x.update(b)
    return x.hexdigest()
def git(*a, data=None):
    return subprocess.run(['git', '--no-optional-locks', '-C', str(tree), *a], check=True, capture_output=True, input=data).stdout
stop(git('rev-parse', rev+'^{commit}').decode().strip() == rev, 'ange full SHA')
stop(re.fullmatch(r'[a-z0-9-]+', jobb) and re.fullmatch(r't[0-9]+[a-z]*', kort), 'namnen')
poster = []
for l in git('ls-tree', '-r', '-z', rev).decode().split('\0'):
    if l:
        meta, p = l.split('\t', 1); mode, typ, oid = meta.split()
        stop(typ == 'blob' and mode in ('100644', '100755'), f'{p} har läge {mode}'); poster.append((p, mode, oid))
stop(not own.exists(), f'{own} finns redan')
own.mkdir(mode=0o700); trad = own/'trad'; trad.mkdir(mode=0o700)
bas = {l[66:].removeprefix(str(tree)+'/'): l[:64] for l in (basplan/'kallor.sha256').read_text().splitlines()}
raw = git('cat-file', '--batch', data=''.join(o+'\n' for _, _, o in poster).encode()); at = 0
# Filer som är lika basens får en gammal tid, så att oförändrade lådor inte byggs om. Allt annat är nytt.
gammal = time.mktime((2026, 12, 20, 12, 0, 0, 0, 0, -1)); nu = time.time(); media = lika = 0; kallor = {}
for p, mode, oid in poster:
    end = raw.index(b'\n', at); size = int(raw[at:end].split()[2]); blob = raw[end+1:end+1+size]; at = end+2+size
    if blob.startswith(b'version https://git-lfs'):
        nyckel = re.search(rb'oid sha256:([0-9a-f]{64})', blob)[1].decode(); f = main/'.git/lfs/objects'/nyckel[:2]/nyckel[2:4]/nyckel
        stop(f.is_file(), f'{p} saknas i mediearkivet'); blob = f.read_bytes(); media += 1
        stop(hashlib.sha256(blob).hexdigest() == nyckel, p)
    d = trad/p; d.parent.mkdir(parents=True, exist_ok=True)
    # Lika basens frysta fil, med samma gamla tid och rättighet: en hård länk i stället för en ny skrivning.
    fryst = basplan/'trad'/p; summa = hashlib.sha256(blob).hexdigest()
    if bas.get(p) == summa and fryst.is_file() and fryst.stat().st_mtime == gammal and (fryst.stat().st_mode & 0o777) == (0o755 if mode == '100755' else 0o644) and fryst.stat().st_size == len(blob):
        os.link(fryst, d); kallor[p] = summa; lika += 1; continue
    d.write_bytes(blob); d.chmod(0o755 if mode == '100755' else 0o644)
    kallor[p] = hashlib.sha256(blob).hexdigest(); t = gammal if kallor[p] == bas.get(p) else nu; lika += t == gammal; os.utime(d, (t, t))
for i, patch in enumerate(patchar, 1):
    fore = {p: sha(trad/p) for p in re.findall(r'(?m)^\+\+\+ b/(\S+)', patch.read_text()) if (trad/p).exists()}
    ut = subprocess.run(['patch', '-p1', '--fuzz=0', '--no-backup-if-mismatch', '-i', str(patch.resolve())], cwd=trad, capture_output=True, text=True)
    print(patch.name, ut.stdout, ut.stderr); stop(ut.returncode == 0 and 'offset' not in ut.stdout and 'fuzz' not in ut.stdout, 'patchen låg inte rätt')
    shutil.copyfile(patch, own/f'patch-{i}-{patch.name}')
    for p in re.findall(r'(?m)^\+\+\+ b/(\S+)', patch.read_text()):
        stop((trad/p).is_file() and sha(trad/p) != fore.get(p), p); os.utime(trad/p, (nu, nu)); kallor[p] = sha(trad/p)
stop({str(p.relative_to(trad)) for p in trad.rglob('*') if p.is_file()} == set(kallor), 'andra filer än väntat')
stop(not any((trad/n).exists() for n in ('saves', 'logs', 'config.ron', 'target', '.git', '.cargo')), 'trädet ska vara rent')
(own/'kallor.sha256').write_text(''.join(f'{kallor[p]}  {p}\n' for p in sorted(kallor)))
# Paketen ska vara desamma, med version och kontrollsumma: jobbet har inget nät. En egen låda får börja använda ett paket som redan finns (roster 1190).
def paket(text): return sorted(re.findall(r'(?m)^\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"(?:\nsource = "([^"]+)")?(?:\nchecksum = "([^"]+)")?', text))
nyalas, gamlalas = (trad/'Cargo.lock').read_text(), (basplan/'trad/Cargo.lock').read_text()
stop(sha(basplan/'trad/Cargo.lock') == bas['Cargo.lock'] and len(paket(nyalas)) == nyalas.count('[[package]]') and paket(nyalas) == paket(gamlalas), 'paketen skiljer från basen')
toml = [p for p in ('Cargo.toml', 'crates/cathedral-sim/Cargo.toml', 'crates/cathedral-backends/Cargo.toml') if sha(trad/p) != bas[p]]
if toml or nyalas != gamlalas: print('BEROENDEN: samma paket, men ändrat i', ', '.join(toml + ['Cargo.lock'] * (nyalas != gamlalas)))
# Hela sviten lämnar själv spelets program i sin yta, så det får finnas när ytan flyttas vidare.
stop(not any(p.is_symlink() for p in mal.rglob('*')) and (os.environ.get('FLYTTA') == 'ja' or not (mal/'debug/cathedralbevy').exists()), 'byggytan')
for a in ('cathedral-sim-4fcfd9133fedbe95', 'cathedral-backends-67e64445720d855a', 'cathedralbevy-7b019c5c231b4d3a'):
    stop(gammal < (mal/'debug/.fingerprint'/a/'invoked.timestamp').stat().st_mtime < nu, 'tidsordningen håller inte')
# Orkestratorn 2026-12-23 21:35: hela sviten har en egen bestående byggyta som flyttas med mv från förra jobbet. FLYTTA=nej kopierar.
flytta = os.environ.get('FLYTTA') == 'ja'
if flytta:
    stop(not (mal/'debug/incremental').exists() or not any((mal/'debug/incremental').iterdir()), 'svitens yta ska inte ha stegvisa mellanfiler')
    ut = subprocess.run(['find', '.', '-type', 'f', '-printf', r'%P\t%s\t%T@\n'], cwd=mal, check=True, capture_output=True, text=True).stdout
    (own/'mal-bas.tsv').write_text(''.join(sorted(ut.splitlines(True), key=lambda s: s.encode())))
# De stegvisa mellanfilerna (8 GB) följer inte med. Arbetsytans lådor byggs om från början ändå.
built = [] if flytta else sorted((p for p in mal.rglob('*') if p.is_file() and p.relative_to(mal).parts[:2] != ('debug', 'incremental')), key=lambda p: str(p.relative_to(mal)).encode())
(own/'mal-bas.sha256').write_text(''.join(f'{sha(p)}  {p.relative_to(mal)}\n' for p in built))
ron = (trad/'default_config.ron').read_text()
for a, b in (('tts_backend: "local"', 'tts_backend: "off"'), ('fake_backend: false', 'fake_backend: true')):
    stop(ron.count(a) == 1, a); ron = ron.replace(a, b)
(own/'config.ron').write_text(ron); (own/'revision.txt').write_text(rev+'\n')
for n in ('helprov_jobb.sh', 'helprov_lada.sh', 'helprov_warm.sh', 'las_prov.py', 'kor_prov.py', 'matare.py'):
    s = (har/n).read_text()
    for a, b in (('@JOBB@', jobb), ('@KORT@', kort), ('@OWN@', str(own)), ('@REV@', rev), ('@MAL@', str(mal)), ('@TREE@', str(tree)), ('@FLYTTA@', 'ja' if flytta else 'nej'), ('@PATCHAR@', ', '.join(p.name for p in patchar) or 'inga')): s = s.replace(a, b)
    stop('@' not in re.sub(r'"[^"\n]*\$@"|\$@|\[@\]|%T@', '', s) or n.endswith('.py'), n+' har en ofylld plats')
    d = own/n.removeprefix('helprov_'); d.write_text(s); d.chmod(0o700 if n.endswith('.sh') else 0o600)
(own/'indata.sha256').write_text(''.join(f'{sha(p)}  {p}\n' for p in sorted(own.iterdir()) if p.is_file() and p.name not in ('jobb.sh', 'indata.sha256')))
print('klart, filer', len(kallor), 'mediefiler', media, 'lika basen', lika, 'patchar', len(patchar), 'byggytans filer', len(built))
