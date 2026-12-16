use pi_scene_math::{coordiante_system::CoordinateSytem3, vector::{TToolMatrix, TToolVector3}, Matrix, Vector3};

use crate::{tools::{normalize, Random}, PARTICLE_MIN_VALUE};

use super::{
    ishape_emitter_type::*,
    SerializationObject,
};

/**
 * 锥体发射器
 */
pub struct ConeShapeEmitter {
    // _base_height: f32,
    // _start_radius: f32,
    // /**
    //  * 半径域
    //  */
    // pub radius_range: f32,
    // _height: f32,
    // _angle: f32,
    // /**
    //  * Gets or sets a value indicating if all the particles should be emitted from the spawn point only (the base of the cone)
    //  */
    // pub emit_from_spawn_point_only: bool,
    // pub direction_randomizer: f32,
    // /**
    //  * 高度范围
    //  */
    // pub height_range: f32,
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
    // pub(crate) base: ShapeEmitter,
}

impl ConeShapeEmitter {
    const MAX_Z: f32 = 999999999.;
    const DIRECTION_MODE: EShapeEmitterDirectionMode = EShapeEmitterDirectionMode::Unity;
    const RANDOMIZE_DIRECTION: f32 = 0.;
    const SPHERIZE_DIRECTION: f32 = 0.;
    const RANDOMIZE_POSITION: f32 = 0.;

    const IDX_ARC_VALUE: usize = 0;
    const IDX_ARC_SPREAD: usize = 1;
    const IDX_ARC_SPEED: usize = 2;

    const IDX_START_RADIUS: usize = 3;
    const IDX_RADIUS_RANGE: usize = 4;
    const IDX_ANGLE: usize = 5;
    const IDX_HEIGHT: usize = 6;
    const IDX_BASE_HEIGHT: usize = 7;
    const IDX_HEIGHT_RANGE: usize = 8;

    pub fn create(shape: &crate::iparticle_system_config::IShapeCone) -> TypeShapeEmitter {
        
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
        let _start_radius = shape.radius.max(0.0001);
        let angle = shape.angle * std::f32::consts::PI / 180.;
        let height = shape.height;
        let height_range = if shape.emit_as_volume { 1.0 } else { 0.0 };
        let _base_height = if angle != 0. { _start_radius / (angle / 2.).tan() } else { ConeShapeEmitter::MAX_Z };

        result.param.push(_start_radius);
        result.param.push(shape.radius_thickness);
        result.param.push(angle);
        result.param.push(height.max(0.0));
        result.param.push(_base_height);
        result.param.push(height_range);

        // log::error!("Param: {:?}", result.param);

        CoordinateSytem3::matrix4_compose_euler_angle(&_scale, &_rotation, &_pos, &mut result.base.local_matrix);

        result.fn_direction = Self::start_direction_function;
        result.fn_position = Self::start_position_function;
        result.fn_orbit_center = Self::orbit_center;
        result
    }

    // pub fn new(radius: f32, angle: f32) -> Self {
    //     Self {
    //         _base_height: 0.,
    //         _start_radius: radius.max(0.0001),
    //         radius_range: 0.,
    //         _height: 1.,
    //         _angle: angle,
    //         emit_from_spawn_point_only: false,
    //         direction_randomizer: 0.,
    //         height_range: 0.,
    //         arc_value: std::f32::consts::PI * 2.,
    //         // 弧形范围发射模式
    //         arc_mode: EShapeEmitterArcMode::Random,
    //         // 弧形周围可产生粒子的离散间隔 - 小于0.01 时, 不做间隔计算
    //         arc_spread: 0.,
    //         // 弧形范围发射速度
    //         arc_speed: 1.,
    //         base: ShapeEmitter::new(),
    //     }
    // }

    pub fn start_direction_function<'a>(
        shape: &'a TypeShapeEmitter,
        direction_to_update: &'a mut Vector3,
        local_position: &'a Vector3,
        random: &'a mut Random,
        temp: &'a mut Vector3,
    ) {
        let base_height = shape.param[Self::IDX_BASE_HEIGHT];
        direction_to_update.copy_from(local_position);
        direction_to_update.z += base_height;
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
        // let angle = shape.param[Self::IDX_ANGLE];
        let radius_thickness = if shape.param[Self::IDX_RADIUS_RANGE].is_finite() {
            shape.param[Self::IDX_RADIUS_RANGE].clamp(0., 1.)
        } else {
            0.
        };
        let emit_as_volume = shape.param[Self::IDX_HEIGHT_RANGE] > 0.5;
        let arc_value = shape.param[Self::IDX_ARC_VALUE];
        let arc_mode = shape.arc_mode;
        let arc_spread = shape.param[Self::IDX_ARC_SPREAD];
        let arc_speed = shape.param[Self::IDX_ARC_SPEED];
        let base_height = shape.param[Self::IDX_BASE_HEIGHT].max(0.);
        let start_radius = shape.param[Self::IDX_START_RADIUS].max(0.);
        let height = shape.param[Self::IDX_HEIGHT].max(0.);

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
            random,
        );

        // 圆锥体积均匀采样：截面半径随高度线性增大，按截面积的累计分布反解高度
        let h = if emit_as_volume && !shape.spawn_point_only && height > PARTICLE_MIN_VALUE {
            let u = random.random().clamp(0., 1.);
            if base_height > PARTICLE_MIN_VALUE {
                let b3 = base_height * base_height * base_height;
                let top = base_height + height;
                let t3 = b3 + u * (top * top * top - b3);
                ((t3.max(0.).cbrt() - base_height) / height).clamp(0., 1.)
            } else {
                u
            }
        } else {
            0.
        };
        let z = h * height;

        // 半径厚度：0 为圆周表面，1 为圆盘内部均匀面积分布
        let radius_factor = if radius_thickness <= 0. {
            1.
        } else {
            let u = random.random().clamp(0., 1.);
            1. - (1. - u.sqrt()) * radius_thickness
        };
        let max_radius = if base_height > PARTICLE_MIN_VALUE {
            start_radius * (base_height + z) / base_height
        } else {
            start_radius
        };
        let radius = max_radius * radius_factor;

        let mut _rand_x = radius * s.cos();
        let mut _rand_y = radius * s.sin();
        let mut _rand_z = z;

        _rand_x += (random.random() * 2.0 - 1.0) * shape.base.randomize_position;
        _rand_z += (random.random() * 2.0 - 1.0) * shape.base.randomize_position;
        _rand_y += (random.random() * 2.0 - 1.0) * shape.base.randomize_position;
        
        // log::warn!("Position: {:?}", (_rand_x, _rand_y, _rand_z));

        temp.x = _rand_x; temp.y = _rand_y; temp.z = _rand_z;
        CoordinateSytem3::transform_coordinates_floats(_rand_x, _rand_y, _rand_z, &shape.base.local_matrix, position_to_update);
    }
    pub fn orbit_center<'a>(local_position: &'a Vector3, offset: &'a Vector3, result: &'a mut Vector3) {
        result.copy_from(offset);
        result.z += local_position.z;
    }

    // /**
    //  * 半径
    //  */
    // pub fn get_radius(&self) -> f32 {
    //     return self._start_radius;
    // }
    // /**
    //  * 半径
    //  */
    // pub fn set_radius(&mut self, value: f32) {
    //     self._start_radius = value.max(0.0001);
    //     self._build_shape();
    // }

    // /**
    //  * 锥体顶角弧度
    //  */
    // pub fn get_angle(&self) -> f32 {
    //     return self._angle;
    // }

    // /**
    //  * 锥体顶角弧度
    //  */
    // pub fn set_angle(&mut self, value: f32) {
    //     self._angle = value;
    //     self._build_shape();
    // }

    // /**
    //  * 锥体高度 - 当 heightRange > 0
    //  */
    // pub fn get_height(&self) -> f32 {
    //     return self._height;
    // }

    // /**
    //  * 锥体高度 - 当 heightRange > 0
    //  */
    // pub fn set_height(&mut self, value: f32) {
    //     self._height = value.max(0.0);
    //     self._build_shape();
    // }

    // fn _build_shape(&mut self) {
    //     if self._angle != 0. {
    //         self._base_height = self._start_radius / (self._angle / 2.).tan();
    //     } else {
    //         self._base_height = ConeShapeEmitter::MAX_Z;
    //     }
    // }

    // /**
    //  * Serializes the particle system to a JSON object.
    //  * @returns the JSON object
    //  */
    // pub fn serialize(&self) -> SerializationObject {
    //     SerializationObject {
    //         _type: Some(String::from("ConeShapeEmitter")),
    //         radius: Some(self._start_radius),
    //         angle: Some(self._angle),
    //         direction_randomizer: Some(self.direction_randomizer),
    //         radius_range: Some(self.radius_range),
    //         height_range: Some(self.height_range),
    //         emit_from_spawn_point_only: Some(self.emit_from_spawn_point_only),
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
    //     self._start_radius = arg.radius.unwrap();
    //     self._angle = arg.angle.unwrap();
    //     self.direction_randomizer = arg.direction_randomizer.unwrap();

    //     self.radius_range = arg.radius_range.unwrap();
    //     self.height_range = arg.height_range.unwrap();
    //     self.emit_from_spawn_point_only = arg.emit_from_spawn_point_only.unwrap();
    // }

    // const ROTATION: Vector3 = Vector3::new(0., 0., 0.);
    // const position: Vector3 = Vector3::new(0., 0., 0.);
    // const scaling: Vector3 = Vector3::new(1., 1., 1.);
    // const localMatrix: Matrix = Matrix::new(
    //     1.0, 0., 0., 0., 
    //     0., 1., 0., 0., 
    //     1., 0., 1., 0., 
    //     0., 0., 0., 1.,
    // );

    // const alignDirection: bool = false;

}

// impl IShapeEmitterTypeValue for ConeShapeEmitter{
//     const POSITION: Vector3 = Vector3::new(0., 0., 0.);

//     const ROTATION: Vector3 = Vector3::new(0., 0., 0.);

//     const SCALING: Vector3 = Vector3::new(1., 1., 1.);

//     const LOCAL_MATRIX: Matrix = Matrix::new(
//         1.0, 0., 0., 0., 0., 1., 0., 0., 1., 0., 1., 0., 0., 0., 0., 1.,
//     );

//     const ALIGN_DIRECTION: bool = false;

//     const RANDOMIZE_DIRECTION: f32 = 0.;

//     const SPHERIZE_DIRECTION: f32 = 0.;

//     const RANDOMIZE_POSITION: f32 = 0.;
// }
