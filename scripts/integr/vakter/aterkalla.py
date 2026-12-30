"""Återkallar mina egna väntande jobb: pending -> withdrawn, under köns lås. Inget startat jobb rörs."""
import fcntl, json, os, sys, datetime
from pathlib import Path
q = Path('/home/ran/src/rust/cathedralbevy/logs/capped_verification'); skal, namn = sys.argv[1], sys.argv[2:]
with open(q/'queue.lock', 'r+b') as l:
    fcntl.flock(l, fcntl.LOCK_EX)
    for n in namn:
        p, d = q/'pending'/n, q/'withdrawn'/n
        if not p.is_dir() or p.is_symlink() or (p/'claim.json').exists():
            print('inte väntande:', n); continue
        assert not d.exists() and json.loads((p/'job.json').read_text())['run_name'] == n, n
        with open(p/'withdrawal.json', 'x') as f:
            json.dump(dict(job_id=n, status='withdrawn_before_start', utc=datetime.datetime.now(datetime.timezone.utc).isoformat(), reason=skal, by='integr'), f, ensure_ascii=False); f.flush(); os.fsync(f.fileno())
        os.rename(p, d); print('återkallat', n)
    for k in ('pending', 'withdrawn'):
        fd = os.open(q/k, os.O_RDONLY); os.fsync(fd); os.close(fd)
