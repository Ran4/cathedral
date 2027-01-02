#!/usr/bin/env python3
"""Gör `bilder.tsv`: det som är rättat efter bilderna av bygge 60, i samma kolumner som natten-60. `LAS.md` säger vad som ska synas.

    python3 scripts/bild/efter-60/rader.py
"""
import importlib.util
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("natten60", HERE.parent / "natten-60/rader.py")
night = importlib.util.module_from_spec(spec)
spec.loader.exec_module(night)
old = night.old
old.HERE = HERE  # dit `old.write` skriver

LATE = f"wait-online; weather clear; key KeyT; key KeyT; sleep-sim 2.5; key KeyT; tp {night.MARKET}; lantern lit; sleep 4"  # klockan 22:12
# Den som arbetar där, och var bilden tas ifrån: meter och grader från ansiktet. `round/ox_staff.rs` har platserna.
STAFF = [("p001m", "elden", 50), ("p001l", "degen", 60), ("p001k", "kniven", 50), ("p001d", "disken", 60), ("p001w", "masken", 50), ("p001v", "kylkaret", 60)]


def board():
    """Kvarnspelet på dagen som i natten för 60, och efter mörkret med lyktan i handen och på marken."""
    day = night.play().removesuffix("; quit")
    return (f"{day}; stone middle; sleep 1; shot bradet-efterat; {old.forward(1950)}; tp {night.STONE}; lantern lit; sleep 4; shot bradet-lykta-hand; "
            "stone middle; sleep 1; shot bradet-lykta-over; lantern down; sleep 2; shot bradet-lykta-nere; quit")


def near(styles):
    """Någon i lyktans sken, tre bilder i rad på varje håll, för folk går medan man ser på dem. Den som lyktan lyser på sist är 1,2 m bort.
    Semicolon byter stil."""
    def one(name):
        return "; ".join(f"frame Ilse {metres} {turn}; shot ansikte-{name}-{str(metres).replace('.', '')}-{k}" for metres in (2.6, 1.6, 1.2) for k, turn in enumerate((0, 20, -20), 1))

    drive = f"{LATE}; {one('original')}"
    if styles:
        page = f"tp {night.MARKET}; key KeyM; sleep 1.5; shot karta-{{}}; key KeyM; sleep 1.5; lantern lit; sleep 2"
        drive += "".join(f"; key Semicolon; sleep 2; {one(name)}; {page.format(name)}" for name in ("kalk", "glas"))
    return drive + "; quit"


def house(town):
    """De fyra som spelar, och de sex som har något i händerna i köket och brygghuset."""
    players = (("p009j", "fiolen"), ("p009o", "flojten"), ("p009h", "gittern"), ("p009i", "tamburinen"))
    shots = "; ".join(f"frame {who} {far} {side}; sleep 0.5; shot {name}" for who, name, side, far in [(who, name, 20, 1.9) for who, name in players] + [(*one, 1.6) for one in STAFF])
    return f"wait-online; weather clear; sleep-sim {night.BAND[town]}; tp {night.OX}; sleep 1.5; shot oxen; {shots}; quit"


def main():
    rows, seconds = [], 0
    for name, town, office, drive in [
        ("efter60-bradet", "terraces", "dayspring", board()), ("efter60-ansikten", "terraces", "snuffing", near(True)), ("efter60-oxen", "terraces", "lamplight", house("terraces")),
        ("efter60-bradet-platt", "level", "dayspring", board()), ("efter60-ansikten-platt", "level", "snuffing", near(False)), ("efter60-oxen-platt", "level", "lamplight", house("level")),
    ]:
        names = [step[1] for step in old.steps(drive) if step[0] == "shot"]
        assert len(names) == len(set(names)), name
        seconds += old.lasts(drive)
        rows.append((len(rows) + 1, 1, name, town, office, "3", night.TALL, len(names), round(old.lasts(drive)), drive))
        print(f"{name:26} {len(names):3} bilder  {old.lasts(drive) / 60:4.1f} min   summa {seconds / 60:4.1f} min")
    old.write("bilder.tsv", ("nr", "del", "namn", "stad", "kontor", "dag", "miljo", "bilder", "sekunder", "CATHEDRAL_DRIVE"), rows)


if __name__ == "__main__":
    main()
