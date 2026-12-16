use pi_scene_math::Vector3;
use pi_scene_shell::prelude::*;

#[derive(Clone)]
pub struct RotationBySpeed {
    pub(crate) range_x: f32,
    pub(crate) range_y: f32,
    pub(crate) range_size: f32,
    pub rotation_interpolate: RotationInterpolate,
}
impl Default for RotationBySpeed {
    fn default() -> Self {
        Self {
            range_x: 0.,
            range_y: 1.,
            range_size: 1.,
            rotation_interpolate: RotationInterpolate::default(),
        }
    }
}

impl RotationBySpeed {
    pub fn modify(&self, particle: &mut Vector3, speed: f32, delta_seconds: f32, randoms: &BaseRandom) {
        let mut local_result = Vector3::zeros();
        let range = self.range_y - self.range_x;
        let amount = if range.abs() > f32::EPSILON {
            ((speed - self.range_x) / range).clamp(0., 1.)
        } else if speed >= self.range_x {
            1.
        } else {
            0.
        };
        self.rotation_interpolate.compute(amount, randoms, &mut local_result);

        local_result = local_result * delta_seconds;

        *particle = particle.clone() + local_result;
    }
}