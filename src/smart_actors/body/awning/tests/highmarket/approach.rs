//! Choose the camera from the people who arrived. No fixed names, yaw
//! overrides or invented company. Use the same approach in the drive.
use super::*;

#[derive(Clone, Copy, Debug)]
pub(super) struct View {
    pub start: Vec3,
    pub yaw: f32,
    pub frames: usize,
    pub host: Entity,
}

impl View {
    pub(super) fn drive(self, seconds: u32) -> String {
        format!(
            "{:.3} {:.3} {:.1} {:.2} {seconds}\n",
            self.start.x,
            self.start.z,
            self.yaw,
            self.frames as f32 * 0.025
        )
    }

    pub(super) fn choose(app: &mut App, roof: Roof) -> Option<Self> {
        let w = app.world_mut();
        let mut roots =
            w.query_filtered::<(Entity, &ActorId, &Transform, &BodyPoseState), With<ActorView>>();
        let engine = w.non_send::<LocalEngine>();
        let nav = engine.navigation().unwrap();
        let town = engine.world().unwrap();
        let round = engine.round().unwrap();
        let map = w.resource::<PrecipitationOcclusionMap>();
        let solids = w.resource::<CollisionWorld>();
        let now = w.resource::<Time>().elapsed_secs_f64();
        let party: Vec<_> = roots
            .iter(w)
            .filter_map(|(e, id, root, pose)| {
                (roof.under(root.translation, map, &Ground::default())
                    && roof.waiting(town, round, &id.0))
                .then(|| Guest::from_pose(e, id, root, pose, now))
            })
            .collect();
        let mut best = None;
        let mut score = f32::NEG_INFINITY;
        // Approach from the four hems, or through Bellfoot's open mouth.
        let mut consider = |x, z, yaw: f32, frames: usize| {
            let start = vec3(x, sim::WALK_Y as f32, z);
            let dir = Quat::from_rotation_y(yaw.to_radians()) * Vec3::NEG_Z;
            // Allow half a metre for acceleration and coasting. The
            // fixed-step controller below decides where the player stops.
            let stop = start + dir * (frames as f32 * 0.2 + 0.5);
            let eyes = start + Vec3::Y * EYE_OFFSET;
            if map.is_sheltered(eyes)
                || town.is_sheltered(start.as_dvec3())
                || !roof.under(stop + Vec3::Y * EYE_OFFSET, map, &Ground::default())
                || !nav.segment_walkable_exact(start.as_dvec3(), (stop + dir * 0.35).as_dvec3())
            {
                return;
            }
            // Leave room for the player's shoulders even on a long frame.
            let clear = |p: Vec2, gap: f32| {
                let t = (p - start.xz())
                    .dot(dir.xz())
                    .clamp(0., start.distance(stop) + 0.4);
                (start + dir * t).xz().distance(p) > gap
            };
            if !clear(vec2(-14.475, 251.575), 1.22)
                || roots
                    .iter(w)
                    .any(|(_, _, t, _)| !clear(t.translation.xz(), 0.74))
            {
                return;
            }
            let Some(host) = party
                .iter()
                .filter(|g| g.can_invite(eyes, solids))
                .min_by(|a, b| {
                    a.distance_sq(eyes)
                        .total_cmp(&b.distance_sq(eyes))
                        .then(a.name.cmp(b.name))
                })
            else {
                return;
            };
            let sight = (host.eye - eyes).xz().normalize();
            let alignment = sight.dot(dir.xz());
            if alignment < 0.78 {
                return;
            }
            let mut looks = 0;
            let mut turns = 0.;
            for g in &party {
                let to = (stop - g.eye).xz();
                let angle = g.forward.dot(to.normalize_or_zero());
                if g.attentive
                    && to.length() < 6.7
                    && angle > -0.65
                    && -to.normalize_or_zero().dot(dir.xz()) > 0.64
                {
                    looks += 1;
                    turns += (1. - angle).min(1.);
                }
            }
            if looks < 2 {
                return;
            }
            let blocked = roots.iter(w).any(|(e, _, t, _)| {
                let delta = (t.translation - start).xz();
                e != host.entity
                    && delta.dot(sight) > 0.
                    && delta.length_squared() < host.distance_sq(eyes)
                    && delta.perp_dot(sight).abs() < 0.32
            });
            let value = looks as f32 * 3. + turns + alignment + 0.6 * host.forward.dot(-sight)
                - 0.15 * host.distance_sq(eyes).sqrt()
                - if blocked { 12. } else { 0. };
            if value > score {
                score = value;
                best = Some(Self {
                    start,
                    yaw,
                    frames,
                    host: host.entity,
                });
            }
        };
        match roof {
            Roof::Bread => {
                for i in -3..=3 {
                    let d = i as f32 * 0.5;
                    consider(-8.2, 250. + d, 90., 14);
                    consider(-19.8, 250. + d, -90., 14);
                    consider(-14. + 1.4 * d, 245., 180., 14);
                    consider(-14. + 1.4 * d, 255., 0., 14);
                }
            }
            Roof::Bellfoot => {
                for i in 0..=10 {
                    consider(35.6 + i as f32 * 0.4, -156.6, 0., 36);
                }
            }
        }
        if best.is_none() {
            for g in &party {
                println!(
                    "#100 {roof:?} {} {:?} facing {:?}, attentive {}, free {}",
                    g.name, g.eye, g.forward, g.attentive, g.hands_free
                );
            }
        }
        best
    }
}
