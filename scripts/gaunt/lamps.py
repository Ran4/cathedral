"""The lights of the room, as in `src/city/gaunt.rs`: where, lumens, colour, reach."""
WARM = (1.0, 0.70, 0.40)
DAY = (0.88, 0.95, 1.0)
LAMPS = [
    ((-156.80, 2.05, -3.35), 1_600_000, WARM, 9.0),
    ((-160.30, 1.95, -4.95), 700_000, WARM, 6.0),
    ((-157.15, 2.60, 8.2), 1_200_000, WARM, 9.0),
    ((-157.35, 2.50, 25.2), 800_000, WARM, 7.0),
    # No lantern: what the walls would throw back at each other. The game has no bounces.
    ((-159.10, 2.55, -7.6), 1_500_000, (1.0, 0.83, 0.62), 11.0),
]
# Daylight that falls in through the arch, by day alone: from, to, lumens, colour, half angle, reach.
SPOTS = [((-160.05, 2.7, -15.6), (-158.9, 0.0, -7.5), 5_000_000, DAY, 0.75, 22.0)]
