use super::*;

// A blue slate hone with worn arrises and an iron-lined eye. The
// hanging loop comes through the opening and lies over the lower plank.
pub(super) fn whetstone() -> Mesh {
    let mut parts = vec![
        (
            [65, 106, 137],
            solid(&[
                Ring::new(-0.318, 0.035, 0.012).boxy(5.5),
                Ring::new(-0.302, 0.052, 0.023).boxy(5.5),
                Ring::new(0.030, 0.049, 0.023).boxy(5.5),
                Ring::new(0.045, 0.034, 0.014).boxy(5.5),
            ]),
        ),
        (
            [135, 161, 169],
            rod(
                vec3(0.032, -0.293, -0.021),
                vec3(0.030, 0.020, -0.021),
                0.004,
            ),
        ),
        (
            IRON,
            rod(vec3(0.0, 0.0, -0.025), vec3(0.0, 0.0, 0.024), 0.015),
        ),
        (
            STEEL,
            hoop(0.017, 0.004)
                .rotated_by(Quat::from_rotation_x(FRAC_PI_2))
                .translated_by(vec3(0.0, 0.0, -0.026)),
        ),
    ];
    for side in [-1.0, 1.0] {
        let path = [
            vec3(0.0, 0.0, -0.034),
            vec3(side * 0.020, 0.049, -0.032),
            vec3(side * 0.101, 0.243, 0.014),
            vec3(side * 0.102, 0.331, 0.015),
            vec3(side * 0.094, 0.363, 0.115),
            vec3(0.0, 0.388, 0.170),
        ];
        for pair in path.windows(2) {
            parts.push(([105, 71, 41], rod(pair[0], pair[1], 0.008)));
        }
    }
    parts.push((
        HEMP,
        oval(vec3(0.011, 0.014, 0.009), vec3(0.0, 0.0, -0.035)),
    ));
    painted(parts)
}

// The grip is the origin. A pear-wood stem, brass ferrules, a turned
// bowl and a meniscus just below its lip. It never contains ale.
pub(super) fn water_ladle() -> Mesh {
    let bowl = vec3(0.0, 0.038, -0.541);
    let at = |t: f32| vec3(0.0, t * 0.042, -t);
    painted([
        (OAK, rod(at(-0.123), at(0.467), 0.014)),
        (BARK, oval(vec3(0.022, 0.023, 0.035), at(-0.117))),
        (BRASS, rod(at(-0.081), at(-0.063), 0.017)),
        (BRASS, rod(at(0.383), at(0.425), 0.019)),
        (
            [193, 149, 90],
            solid(&[
                Ring::new(-0.079, 0.038, 0.038),
                Ring::new(-0.063, 0.068, 0.068),
                Ring::new(-0.023, 0.095, 0.095),
                Ring::new(0.018, 0.102, 0.102),
                Ring::new(0.018, 0.089, 0.089),
                Ring::new(-0.016, 0.084, 0.084),
            ])
            .translated_by(bowl),
        ),
        (
            BARK,
            hoop(0.097, 0.006).translated_by(bowl + Vec3::Y * 0.017),
        ),
        (
            [90, 153, 170],
            rod(bowl - Vec3::Y * 0.013, bowl + Vec3::Y * 0.008, 0.089),
        ),
        (
            [201, 230, 225],
            hoop(0.082, 0.002).translated_by(bowl + Vec3::Y * 0.009),
        ),
        (
            [215, 237, 232],
            oval(
                vec3(0.023, 0.0015, 0.006),
                bowl + vec3(0.023, 0.009, -0.043),
            ),
        ),
    ])
}
