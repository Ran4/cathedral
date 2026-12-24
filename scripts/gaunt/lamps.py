"""The lights of the room, as in `src/city/gaunt.rs`: where, lumens, colour, reach."""
WARM = (1.0, 0.78, 0.54)
DAY = (0.74, 0.87, 1.0)
LAMPS = [
    ((-156.36, 1.98, -3.42), 380_000, WARM, 9.0),
    ((-160.70, 1.72, -6.86), 420_000, WARM, 7.0),
    ((-157.42, 2.62, 8.2), 1_600_000, WARM, 10.0),
    ((-157.62, 2.62, 25.2), 1_200_000, WARM, 8.0),
]
# Daylight that falls in through the arch, by day alone: from, to, lumens, colour, half angle, reach.
# It is low, so that the wet floor shines near the arch and not at the feet of who comes.
SPOTS = [((-160.05, 1.10, -15.2), (-158.9, 0.0, -9.5), 2_000_000, DAY, 0.85, 20.0)]
# What is baked into the corners besides what the walls throw back: where, lumens.
FILL = [((-158.9, 2.45, -7.6), 500_000), ((-158.9, 2.50, 0.6), 500_000),
        ((-158.4, 2.60, 13.5), 900_000), ((-158.1, 2.60, 21.5), 800_000), ((-162.4, 2.40, 26.3), 450_000)]
# The same day as the spot, as wide as the arch, baked too: where, lumens at noon.
DAYLIGHT = [((-160.05, 1.65, -15.25), 22_000_000)]
# And what an eye in there would make of the rest of the day, when it has got used to the dark.
DAY_FILL = [((-159.2, 2.0, -3.4), 700_000), ((-159.4, 2.3, -9.0), 500_000), ((-164.6, 2.0, 25.9), 500_000)]
