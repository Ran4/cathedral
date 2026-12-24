"""The lights of the room, as in `src/city/gaunt.rs`: where, lumens, colour, reach."""
WARM = (1.0, 0.70, 0.40)
DAY = (0.88, 0.95, 1.0)
LAMPS = [
    ((-156.60, 2.02, -3.05), 1_300_000, WARM, 9.0),
    ((-160.48, 1.84, -6.00), 700_000, WARM, 7.0),
    ((-157.42, 2.62, 8.2), 1_600_000, WARM, 10.0),
    ((-157.62, 2.62, 25.2), 1_200_000, WARM, 8.0),
]
# What is baked into the corners besides what the walls throw back: where, lumens.
FILL = [((-159.2, 2.45, -8.4), 1_700_000), ((-158.9, 2.50, 0.6), 700_000),
        ((-158.4, 2.60, 13.5), 900_000), ((-158.1, 2.60, 21.5), 800_000)]
# Daylight that falls in through the arch, by day alone: from, to, lumens, colour, half angle, reach.
SPOTS = [((-160.05, 2.7, -15.2), (-158.9, 0.0, -7.5), 2_800_000, DAY, 0.75, 22.0)]
