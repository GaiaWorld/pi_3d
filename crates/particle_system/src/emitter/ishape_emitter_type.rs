use crate::{iparticle_system_config::{
    TSHAPE_ARC_MODE_BURST_SPREAD, TSHAPE_ARC_MODE_LOOP, TSHAPE_ARC_MODE_PING_PONG,
    TSHAPE_ARC_MODE_RANDOM,
}, tools::Random};
use pi_scene_math::{Matrix, Vector3};

use crate::PARTICLE_MIN_VALUE;

use super::PointShapeEmitter;


pub trait IShapeEmitterTypeValue {
    const POSITION: Vector3;
    const ROTATION: Vector3;
    const SCALING: Vector3;
    const LOCAL_MATRIX: Matrix;
    const ALIGN_DIRECTION: bool;
    const RANDOMIZE_DIRECTION: f32;
    const SPHERIZE_DIRECTION: f32;
    const RANDOMIZE_POSITION: f32;
}

pub struct ShapeEmitter {
    pub(crate) position: Vector3,
    pub(crate) rotation: Vector3,
    pub(crate) scaling: Vector3,
    pub(crate) local_matrix: Matrix,
    pub(crate) align_direction: bool,
    pub(crate) randomize_direction: f32,
    pub(crate) spherize_direction: f32,
    pub(crate) randomize_position: f32,
}
impl ShapeEmitter {
    pub fn new() -> Self {
        Self { 
            position: Vector3::new(0., 0., 0.),
            rotation: Vector3::new(0., 0., 0.),
            scaling: Vector3::new(1., 1., 1.),
            local_matrix: Matrix::identity(),
            align_direction: false,
            randomize_direction: 0.,
            spherize_direction: 0.,
            randomize_position: 0.,
        }
    }
}
impl Default for ShapeEmitter {
    fn default() -> Self {
        Self::new()
    }
}

pub struct TypeShapeEmitter {
    pub(crate) box_mode: EBoxShapeMode,
    pub(crate) spawn_point_only: bool,
    pub(crate) arc_mode: EShapeEmitterArcMode,
    pub(crate) base: ShapeEmitter,
    pub(crate) param: Vec<f32>,
    pub(crate) fn_direction: fn(&TypeShapeEmitter, &mut Vector3, &Vector3, &mut Random, & mut Vector3),
    pub(crate) fn_position: fn(&TypeShapeEmitter, &mut Vector3, f32, f32, f32, f32, &mut Random, & mut Vector3),
    pub(crate) fn_orbit_center: fn(&Vector3, &Vector3, &mut Vector3),
}
impl TypeShapeEmitter {
    pub fn new() -> Self {
        Self {
            box_mode: EBoxShapeMode::Volume,
            spawn_point_only: false,
            arc_mode: EShapeEmitterArcMode::Random,
            base: ShapeEmitter::new(),
            param: vec![],
            fn_direction: PointShapeEmitter::start_direction_function,
            fn_position: PointShapeEmitter::start_position_function,
            fn_orbit_center: PointShapeEmitter::orbit_center,
        }
    }
    pub fn orbit_center<'a>(&'a self, local_position: &'a Vector3, offset: &'a Vector3, result: &'a mut Vector3) {
        (self.fn_orbit_center)(local_position, offset, result);
    }
    pub fn start_direction_function(
        &self,
        direction_to_update: & mut Vector3,
        local_position: & Vector3,
        random: & mut Random,
        temp: & mut Vector3,
    ) {
        (self.fn_direction)(&self, direction_to_update, local_position, random, temp);
    }
    pub fn start_position_function(
        &self,
        position_to_update: & mut Vector3,
        _emission_loop: f32,
        _emission_progress: f32,
        _emission_index: f32,
        _emission_total: f32,
        random: & mut Random,
        temp: & mut Vector3,
    ) {
        (self.fn_position)(&self, position_to_update, _emission_loop, _emission_progress, _emission_index, _emission_total, random, temp);
    }
}
impl Default for TypeShapeEmitter {
    fn default() -> Self {
        Self::new()
    }
}
/**
 * Shape emitter represents a volume emitting particles.
 * This is the responsibility of the implementation to define the volume shape like cone/sphere/box.
 */
pub trait IShapeEmitterType {
    /**
     * Called by the particle System when the direction is computed for the created particle.
     */
    fn start_direction_function(
        &self,
        direction_to_update: &mut Vector3,
        local_position: &Vector3,
        random: &mut Random,
        temp: & mut Vector3,
    );

    /**
     * Called by the particle System when the position is computed for the created particle.
     * @param worldMatrix
     * @param positionToUpdate
     * @param localPosition
     * @param emissionLoop 当前发射事件所属的发射循环数
     * @param emissionProgress 当前发射事件的时间进度
     * @param emissionIndex 目标在此次发射中的序号
     * @param esmissionTotal 此次发射的总量
     */
    fn start_position_function(
        &self,
        position_to_update: &mut Vector3,
        emission_loop: f32,
        emission_progress: f32,
        emission_index: f32,
        emission_total: f32,
        random: &mut Random,
        temp: & mut Vector3,
    );

    /**
     * Returns a string representing the class name
     * @returns a string containing the class name
     */
    fn get_class_name() -> String
    where
        Self: Sized;

    fn dispose()
    where
        Self: Sized;

    fn set_position(&mut self, position: Vector3);
    fn set_rotation(&mut self, rotation: Vector3);
    fn set_scaling(&mut self, scaling: Vector3);
    fn set_local_matrix(&mut self, local_matrix: Matrix);
    fn set_align_direction(&mut self, align_direction: bool);
    fn set_randomize_direction(&mut self, randomize_direction: f32);
    fn set_spherize_direction(&mut self, spherize_direction: f32);
    fn set_randomize_position(&mut self, randomize_position: f32);

    fn get_postion(&self) -> Vector3;
    fn get_rotation(&self) -> Vector3;
    fn get_scaling(&self) -> Vector3;
    fn get_local_matrix(&self) -> Matrix;
    fn get_align_direction(&self) -> bool;
    fn get_randomize_direction(&self) -> f32;
    fn get_spherize_direction(&self) -> f32;
    fn get_randomize_position(&self) -> f32;
}

#[derive(Clone, Copy)]
pub enum EShapeEmitterArcMode {
    /**
     * 弧形周围随机生成粒子
     */
    Random = TSHAPE_ARC_MODE_RANDOM,
    /**
     * 形状的弧形周围依序生成粒子，并在每个周期结束时循环回到起点
     */
    Loop = TSHAPE_ARC_MODE_LOOP,
    /**
     * 每个连续循环的发生方向与上一个循环相反
     */
    PingPong = TSHAPE_ARC_MODE_PING_PONG,
    /**
     * 在形状周围均匀分布粒子生成位置
     */
    BurstsSpread = TSHAPE_ARC_MODE_BURST_SPREAD,
}

impl Default for EShapeEmitterArcMode {
    fn default() -> Self {
        Self::Random
    }
}
/**
 * 形状发射器创建模式
 */
#[derive(PartialEq, Eq, Default)]
pub enum EShapeEmitterDirectionMode {
    #[default]
    Unity = 0,
}

#[derive(Clone, Copy)]
pub enum EBoxShapeMode {
    Volume = 0,
    Shell = 1,
    Edge = 2,
}

pub(crate) fn normalize_direction(direction: &mut Vector3, fallback: Vector3) {
    let len = (direction.x * direction.x + direction.y * direction.y + direction.z * direction.z).sqrt();
    if len > PARTICLE_MIN_VALUE && len.is_finite() {
        direction.x /= len;
        direction.y /= len;
        direction.z /= len;
    } else {
        direction.copy_from(&fallback);
    }
}

pub(crate) fn apply_spherize_direction(
    direction: &mut Vector3,
    local_position: &Vector3,
    spherize: f32,
    temp: &mut Vector3,
) {
    let amount = if spherize.is_finite() { spherize.clamp(0., 1.) } else { 0. };
    if amount <= 0. {
        return;
    }
    let len = (local_position.x * local_position.x
        + local_position.y * local_position.y
        + local_position.z * local_position.z)
        .sqrt();
    if len <= PARTICLE_MIN_VALUE || !len.is_finite() {
        return;
    }
    let inv = 1. - amount;
    temp.x = direction.x * inv + (local_position.x / len) * amount;
    temp.y = direction.y * inv + (local_position.y / len) * amount;
    temp.z = direction.z * inv + (local_position.z / len) * amount;
    normalize_direction(temp, Vector3::new(0., 0., 1.));
    direction.copy_from(temp);
}

pub(crate) fn apply_randomize_direction(
    direction: &mut Vector3,
    randomize: f32,
    random: &mut Random,
    temp: &mut Vector3,
) {
    let amount = if randomize.is_finite() { randomize.clamp(0., 1.) } else { 0. };
    if amount <= 0. {
        return;
    }
    let rx = random.random_range(-1., 1.);
    let ry = random.random_range(-1., 1.);
    let rz = random.random_range(-1., 1.);
    let rlen = (rx * rx + ry * ry + rz * rz).sqrt();
    if rlen > PARTICLE_MIN_VALUE && rlen.is_finite() {
        temp.x = rx / rlen;
        temp.y = ry / rlen;
        temp.z = rz / rlen;
    } else {
        temp.x = 0.;
        temp.y = 0.;
        temp.z = 1.;
    }
    let inv = 1. - amount;
    direction.x = direction.x * inv + temp.x * amount;
    direction.y = direction.y * inv + temp.y * amount;
    direction.z = direction.z * inv + temp.z * amount;
    normalize_direction(direction, Vector3::new(0., 0., 1.));
}

pub(crate) fn apply_shape_direction_modifiers(
    direction: &mut Vector3,
    local_position: &Vector3,
    base: &ShapeEmitter,
    random: &mut Random,
    temp: &mut Vector3,
) {
    normalize_direction(direction, Vector3::new(0., 0., 1.));
    apply_spherize_direction(direction, local_position, base.spherize_direction, temp);
    apply_randomize_direction(direction, base.randomize_direction, random, temp);
}

pub fn compute_radians(
    emission_loop: f32,
    emission_progress: f32,
    emission_index: f32,
    emission_total: f32,
    arc_total_value: f32,
    arc_value: f32,
    arc_spread: f32,
    arc_speed: f32,
    arc_mode: EShapeEmitterArcMode,
    random: &mut Random,
) -> f32 {
    let arc_spread_limit = 0.001;
    let arc_value = if arc_value.is_finite() && arc_value.abs() > PARTICLE_MIN_VALUE {
        arc_value
    } else {
        arc_total_value
    };
    let spread = if arc_spread.is_finite() { arc_spread.clamp(0., 1.) } else { 0. };
    let speed = if arc_speed.is_finite() { arc_speed } else { 1. };
    let quantize = |value: f32, arc_value: f32| -> f32 {
        if spread > arc_spread_limit {
            let step = spread * arc_value;
            if step > PARTICLE_MIN_VALUE {
                let mut result = (value / step).round() * step;
                if result >= arc_value - PARTICLE_MIN_VALUE {
                    result = 0.;
                }
                return result;
            }
        }
        value
    };

    match arc_mode {
        EShapeEmitterArcMode::Loop => {
            let radians = (emission_loop + emission_progress) * speed * arc_total_value;
            quantize(radians.rem_euclid(arc_value), arc_value)
        }
        EShapeEmitterArcMode::PingPong => {
            let radians = (emission_loop + emission_progress) * speed * arc_total_value;
            let loop_count = (radians / arc_value).floor();
            let mut result = quantize(radians.rem_euclid(arc_value), arc_value);
            if (loop_count as i64) % 2 != 0 {
                result = (arc_value - result).clamp(0., arc_value);
            }
            result
        }
        EShapeEmitterArcMode::BurstsSpread => {
            let fraction = if emission_total > 0. && emission_index.is_finite() && emission_total.is_finite() {
                (emission_index / emission_total).clamp(0., 1.)
            } else {
                0.
            };
            let fraction = if spread > arc_spread_limit {
                let step = spread;
                (fraction / step).round() * step
            } else {
                fraction
            };
            arc_value * fraction.clamp(0., 1.)
        }
        _ => {
            let _ = (emission_loop, emission_progress, emission_index, emission_total, speed);
            let random_value = random.random();
            random_value * arc_value
        }
    }
}
