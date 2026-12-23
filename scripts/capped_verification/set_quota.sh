#!/bin/sh
# The build worker's CPU quota by the clock: 16 threads 00:00-08:30, otherwise 8.
# Run with sudo. Undo: sudo sh scripts/capped_verification/set_quota.sh remove
set -eu
[ "$(id -u)" -eq 0 ] || { echo 'Run with sudo.' >&2; exit 1; }
main=cathedral-alibi-build.service
name=cathedral-alibi-build-quota
units=/etc/systemd/system
if [ "${1:-}" = remove ]; then
    systemctl disable --now "$name.timer" "$name.service"
    rm -f "$units/$name.timer" "$units/$name.service"
    systemctl set-property --runtime "$main" CPUQuota=40%
    systemctl daemon-reload
else
    cat > "$units/$name.service" <<'UNIT'
[Unit]
Description=Set the CPU quota of the Cathedral worker for the time of day
After=cathedral-alibi-build.service

[Service]
Type=oneshot
ExecStart=/bin/sh -c 'if [ "$$(date +%%H%%M)" -lt 0830 ]; then q=1600%%; else q=800%%; fi; exec /usr/bin/systemctl set-property --runtime cathedral-alibi-build.service CPUQuota=$$q'

[Install]
WantedBy=multi-user.target
UNIT
    cat > "$units/$name.timer" <<'UNIT'
[Unit]
Description=Give the Cathedral worker 16 threads from 00:00 and 8 from 08:30

[Timer]
OnCalendar=*-*-* 00:00:00
OnCalendar=*-*-* 08:30:00
AccuracySec=1s

[Install]
WantedBy=timers.target
UNIT
    chmod 644 "$units/$name.service" "$units/$name.timer"
    systemctl daemon-reload
    systemctl enable --now "$name.timer" "$name.service"
fi
read -r quota period < "/sys/fs/cgroup/system.slice/$main/cpu.max"
echo "Quota now: $((quota * 100 / period))% of one thread"
systemctl list-timers "$name.timer" --no-pager | head -2
