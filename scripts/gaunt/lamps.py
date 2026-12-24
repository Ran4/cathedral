"""The lights of the room, as in `src/city/gaunt.rs`: where, lumens, colour, reach."""
WARM = (1.0, 0.70, 0.40)
SOFT = (1.0, 0.86, 0.68)
DAY = (0.88, 0.95, 1.0)
LAMPS = [
    ((-156.55, 2.02, -3.05), 1_100_000, WARM, 9.0),
    ((-160.60, 1.84, -5.90), 450_000, WARM, 6.0),
    ((-157.15, 2.60, 8.2), 1_900_000, WARM, 10.0),
    ((-157.35, 2.50, 25.2), 1_500_000, WARM, 8.0),
    # No lanterns: what the walls would throw back at each other. The game has no bounces.
    ((-159.20, 2.45, -8.2), 1_900_000, SOFT, 12.0),
    ((-158.40, 2.60, 16.6), 1_100_000, SOFT, 10.0),
]
# Daylight that falls in through the arch, by day alone: from, to, lumens, colour, half angle, reach.
SPOTS = [((-160.05, 2.7, -15.6), (-158.9, 0.0, -7.5), 2_800_000, DAY, 0.75, 22.0)]
