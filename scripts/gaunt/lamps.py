"""The lights of the room, as in `src/city/gaunt.rs`: where, lumens, colour, reach."""
WARM = (1.0, 0.70, 0.40)
DAY = (0.70, 0.85, 1.0)
LAMPS = [
    ((-156.52, 2.02, -3.05), 900_000, WARM, 9.0),
    ((-160.52, 1.84, -6.00), 550_000, WARM, 7.0),
    ((-157.42, 2.62, 8.2), 1_600_000, WARM, 10.0),
    ((-157.62, 2.62, 25.2), 1_200_000, WARM, 8.0),
]
# Daylight that falls in through the arch, by day alone: from, to, lumens, colour, half angle, reach.
SPOTS = [((-160.05, 2.7, -15.2), (-158.9, 0.0, -6.5), 5_500_000, DAY, 0.75, 24.0)]
# What is baked into the corners besides what the walls throw back: where, lumens.
FILL = [((-158.9, 2.45, -7.6), 750_000), ((-158.9, 2.50, 0.6), 600_000),
        ((-158.4, 2.60, 13.5), 900_000), ((-158.1, 2.60, 21.5), 800_000)]
# The same day as the spot, as wide as the arch, baked too: where, lumens at noon.
DAYLIGHT = [((-160.05, 1.65, -15.25), 6_000_000)]
