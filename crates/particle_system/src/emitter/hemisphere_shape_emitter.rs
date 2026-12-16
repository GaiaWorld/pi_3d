use pi_scene_math::{coordiante_system::CoordinateSytem3, vector::{TToolMatrix, TToolVector3}, Matrix, Vector3};
use pi_wy_rng::WyRng;
use rand::{SeedableRng, Rng};

use crate::tools::{normalize, Random};

use super::{
    ishape_emitter_type::*,
    SerializationObject,
};

/**
 * 半球体发射器
 */
pub struct HemisphereShapeEmitter {
    // _max_z: f32,
    // pub direction_mode: EShapeEmitterDirectionMode,

    // /**
    //  * 半径
    //  */
    // pub radius: f32,
    // /**
    //  * 半径域
    //  */
    // pub radius_range: f32,
    // /**
    //  * 弧形范围
    //  */
    // pub arc_value: f32,
    // /**
    //  * 弧形范围发射模式
    //  */
    // pub arc_mode: EShapeEmitterArcMode,
    // /**
    //  * 弧形周围可产生粒子的离散间隔 - 小于0.01 时, 不做间隔计算
    //  */
    // pub arc_spread: f32,
    // /**
    //  * 弧形范围发射速度
    //  */
    // pub arc_speed: f32,
    // /**
    //  * 弧形范围精度
    //  */
    // pub arc_spread_limit: f32,
    // pub(crate)  direction_randomizer: f32,

    // pub(crate)  base: ShapeEmitter
}

impl HemisphereShapeEmitter {
    const IDX_ARC_VALUE: usize = 0;
    const IDX_ARC_SPREAD: usize = 1;
    const IDX_ARC_SPEED: usize = 2;
    
    const IDX_RADIUS: usize = 3;
    const IDX_RADIUS_RANGE: usize = 4;

    pub fn create(shape: &crate::iparticle_system_config::IShapeHemisphere) -> TypeShapeEmitter {
        
        let mut _pos = Vector3::zeros();
        let mut _rotation = Vector3::new(0., 0., 0.);
        let mut _scale = Vector3::new(1., 1., 1.);
        let mut _randomize = None;
        let mut _align_dir = 0;
        // let mut box_mode = EBoxShapeMode::Volume;

        let mut result = TypeShapeEmitter::new();
        {
            if let Some(val) = &shape.position { _pos.copy_from_slice(val); };
            if let Some(val) = &shape.rotation { _rotation.copy_from_slice(val); };
            if let Some(val) = &shape.scale { _scale.copy_from_slice(val); };
            _randomize = shape.randomize.clone();
            _align_dir = shape.align_dir;
    
            result.base.align_direction = _align_dir != 0;
            if let Some(randomize) = &_randomize {
                result.base.randomize_direction = randomize[0];
                result.base.spherize_direction = randomize[1];
                result.base.randomize_position = randomize[2];
            }
        }
        {
            let (mode, value, spread, speed) = match &shape.arc {
                crate::iparticle_system_config::IShapeArc::IShapeArcRandom(v) => {
                    (v.mode, v.value, v.spread, v.speed)
                }
                crate::iparticle_system_config::IShapeArc::IShapeArcLoop(v) => {
                    (v.mode, v.value, v.spread, v.speed)
                }
                crate::iparticle_system_config::IShapeArc::IShapeArcPingPong(v) => {
                    (v.mode, v.value, v.spread, v.speed)
                }
                crate::iparticle_system_config::IShapeArc::IShapeArcBurstSpread(v) => {
                    (v.mode, v.value, v.spread, v.speed)
                }
            };
            result.arc_mode = mode;
            result.param.push(value * std::f32::consts::PI / 180.);
            result.param.push(spread);
            result.param.push(speed);
        }

        result.param.push(shape.radius);
        result.param.push(shape.radius_thickness);

        CoordinateSytem3::matrix4_compose_euler_angle(&_scale, &_rotation, &_pos, &mut result.base.local_matrix);

        result.fn_direction = Self::start_direction_function;
        result.fn_position = Self::start_position_function;
        result.fn_orbit_center = Self::orbit_center;
        result
    }

    // pub fn new(radius: f32, radius_range: f32) -> Self {
    //     Self {
    //         _max_z: 9999999999.,
    //         direction_mode: EShapeEmitterDirectionMode::Unity,
    //         radius,
    //         radius_range,
    //         arc_value: std::f32::consts::PI,
    //         arc_mode: EShapeEmitterArcMode::Random,
    //         arc_spread: 0.,
    //         arc_speed: 1.,
    //         arc_spread_limit: 0.001,
    //         direction_randomizer: 1.,
    //         base: ShapeEmitter::new()
    //     }
    // }
    
    pub fn start_direction_function<'a>(
        shape: &'a TypeShapeEmitter,
        direction_to_update: &'a mut Vector3,
        local_position: &'a Vector3,
        random: &'a mut Random,
        temp: &'a mut Vector3,
    ) {
        direction_to_update.copy_from(local_position);
        direction_to_update.z = direction_to_update.z.abs();
        normalize_direction(direction_to_update, Vector3::new(0., 0., 1.));
        apply_shape_direction_modifiers(direction_to_update, local_position, &shape.base, random, temp);
    }

    pub fn start_position_function<'a>(
        shape: &'a TypeShapeEmitter,
        position_to_update: &'a mut Vector3,
        emission_loop: f32,
        emission_progress: f32,
        emission_index: f32,
        emission_total: f32,
        random: &'a mut Random,
        temp: &'a mut Vector3,
    ) {
        let arc_value =  shape.param[Self::IDX_ARC_VALUE];
        let arc_mode =  shape.arc_mode;
        let arc_spread  = shape.param[Self::IDX_ARC_SPREAD];
        let arc_speed = shape.param[Self::IDX_ARC_SPEED];
        
        let radius = shape.param[Self::IDX_RADIUS].max(0.);
        let radius_range = shape.param[Self::IDX_RADIUS_RANGE];

        let s = compute_radians(
            emission_loop,
            emission_progress,
            emission_index,
            emission_total,
            std::f32::consts::PI * 2.,
            arc_value,
            arc_spread,
            arc_speed,
            arc_mode,
            random
        );

        let thickness = if radius_range.is_finite() { radius_range.clamp(0., 1.) } else { 0. };
        let u = random.random();
        let radius_factor = if thickness <= 0. {
            1.
        } else {
            1. - (1. - u.cbrt()) * thickness
        };
        let rand_radius = radius * radius_factor;
        let v = random.random().clamp(0., 1.);
        let sin_theta = (1. - v * v).max(0.).sqrt();
        let phi = s;
        let mut rand_x = rand_radius * phi.cos() * sin_theta;
        let mut rand_z = rand_radius * v;
        let mut rand_y = rand_radius * phi.sin() * sin_theta;

        rand_x += (random.random() * 2. - 1.) * shape.base.randomize_position;
        rand_z += (random.random() * 2. - 1.) * shape.base.randomize_position;
        rand_y += (random.random() * 2. - 1.) * shape.base.randomize_position;

        // temp.x = rand_x; temp.y = rand_y; temp.z = rand_z;
        CoordinateSytem3::transform_coordinates_floats(rand_x, rand_y, rand_z, &shape.base.local_matrix, position_to_update);
    }
    pub fn orbit_center<'a>(_local_position: &'a Vector3, offset: &'a Vector3, result: &'a mut Vector3) {
        result.copy_from(offset);
    }

    // /**
    //  *
    //  * Serializes the particle system to a JSON object.
    //  * @returns the JSON object
    //  */
    // pub fn serialize(&self) -> SerializationObject {
    //     SerializationObject {
    //         _type: Some(String::from("HemisphereShapeEmitter")),
    //         radius: Some(self.radius),
    //         angle: None,
    //         direction_randomizer: Some(self.direction_randomizer),
    //         radius_range: Some(self.radius_range),
    //         height_range: None,
    //         emit_from_spawn_point_only: None,
    //         size: None,
    //         direction1: None,
    //         direction2: None,
    //     }
    // }

    // /**
    //  * Parse properties from a JSON object
    //  * @param serializationObject defines the JSON object
    //  */
    // pub fn parse(&mut self, arg: SerializationObject) {
    //     self.radius = arg.radius.unwrap();
    //     self.radius_range = arg.radius_range.unwrap();
    //     self.direction_randomizer = arg.direction_randomizer.unwrap();
    // }

    /**
     * Clones the current emitter and returns a copy of it
     * @returns the new emitter
     */
    pub fn clone() {
        // let newOne = new HemisphereShapeEmitter(self.radius, self.radiusRange, self.directionRandomizer);

        // DeepCopier.DeepCopy(self, newOne);

        // return newOne;
    }
}

impl IShapeEmitterTypeValue for HemisphereShapeEmitter {
    const POSITION: Vector3 = Vector3::new(0., 0., 0.);

    const ROTATION: Vector3 = Vector3::new(0., 0., 0.);

    const SCALING: Vector3 = Vector3::new(1., 1., 1.);

    const LOCAL_MATRIX: Matrix = Matrix::new(
        1.0, 0., 0., 0., 0., 1., 0., 0., 1., 0., 1., 0., 0., 0., 0., 1.,
    );

    const ALIGN_DIRECTION: bool = false;

    const RANDOMIZE_DIRECTION: f32 = 0.;

    const SPHERIZE_DIRECTION: f32 = 0.;

    const RANDOMIZE_POSITION: f32 = 0.;
}
