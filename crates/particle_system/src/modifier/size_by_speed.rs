
use pi_scene_math::Vector3;
use pi_scene_shell::prelude::*;

#[derive(Clone)]
pub struct SizeBySpeed {
    pub(crate) range_x: f32,
    pub(crate) range_y: f32,
    pub(crate) range_size: f32,
    pub(crate) scaling_interpolate: ScalingInterpolate,
}

impl Default for SizeBySpeed {
    fn default() -> Self {
        Self {
            range_x: 0.,
            range_y: 1.,
            range_size: 1.,
            scaling_interpolate: ScalingInterpolate::default(),
        }
    }
}

impl SizeBySpeed {
    pub fn modify(&self, particle: &mut Vector3, speed: f32, randoms: &BaseRandom) {
        let mut local_result = Vector3::zeros();
        let range = self.range_y - self.range_x;
        let amount = if range.abs() > f32::EPSILON {
            ((speed - self.range_x) / range).clamp(0., 1.)
        } else if speed >= self.range_x {
            1.
        } else {
            0.
        };
        self.scaling_interpolate.compute(amount, randoms, &mut local_result);

        particle.copy_from_slice(particle.component_mul(&local_result).as_slice());
    }
}

