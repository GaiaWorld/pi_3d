use pi_scene_math::Number;

use super::base::*;



/**
 * 插值工具模块描述
 */
pub trait IInterpolation<T> {
    /**
     * 插值接口
     * @param progress 插值因子
     */
    fn interpolate(&self, progress: f32, random: f32) -> T;
    /**
     * 销毁
     */
    fn dispose(&mut self);
}

//#region 随机处理
/**
 * 一维数据间的随机
 * @param min
 * @param max
 * @param random 随机因子
 * @returns
 */
pub fn random_range(
    min: InterpolationData1,
    max: InterpolationData1,
    random: f32,
) -> InterpolationData1 {
    if min == max {
        return min;
    }
    return (random * (max - min)) + min;
}

/**
 * 二维数据间的随机
 * @param min
 * @param max
 * @param result
 * @param random0 第一随机因子
 * @param random1 第二随机因子
 */
pub fn random_range2(
    min: InterpolationData2,
    max: InterpolationData2,
    result: &mut InterpolationData2,
    random0: f32,
    random1: f32,
) {
    result[0] = random_range(min[0], max[0], random0);
    result[1] = random_range(min[1], max[1], random1);
}
/**
 * 三维数据间的随机
 * @param min
 * @param max
 * @param result
 * @param random0 第一随机因子
 * @param random1 第二随机因子
 * @param random2 第三随机因子
 */
pub fn random_range3(
    min: InterpolationData3,
    max: InterpolationData3,
    result: &mut InterpolationData3,
    random0: f32,
    random1: f32,
    random2: f32,
) {
    result[0] = random_range(min[0], max[0], random0);
    result[1] = random_range(min[1], max[1], random1);
    result[2] = random_range(min[2], max[2], random2);
}
/**
 * 四维数据间的随机
 * @param min
 * @param max
 * @param result
 * @param random0 第一随机因子
 * @param random1 第二随机因子
 * @param random2 第三随机因子
 * @param random3 第四随机因子
 */
pub fn random_range4(
    min: InterpolationData4,
    max: InterpolationData4,
    result: &mut InterpolationData4,
    random0: f32,
    random1: f32,
    random2: f32,
    random3: f32,
) {
    result[0] = random_range(min[0], max[0], random0);
    result[1] = random_range(min[1], max[1], random1);
    result[2] = random_range(min[2], max[2], random2);
    result[3] = random_range(min[3], max[3], random3);
}

/**
 * 更新数据缓存
 */
pub fn update_random() {
    // random() = Math.random();
    // random() = Math.random();
    // random() = Math.random();
    // random() = Math.random();
}
// pub fn random() {
//     return Math.random();
// }
//#endregion

//#region 插值方法
/**
 * Hermite 插值
 * @param value1 第一控制点值
 * @param tangent1 第一控制点 切线斜率
 * @param value2 第二控制点值
 * @param tangent2 第二控制点 切线斜率
 * @param amount 插值因子
 * @returns
 */
pub fn hermite(value1: f32, tangent1: f32, value2: f32, tangent2: f32, amount: f32) -> f32 {
    let squared = amount * amount;
    let cubed = amount * squared;
    let part1 = ((2.0 * cubed) - (3.0 * squared)) + 1.0;
    let part2 = (-2.0 * cubed) + (3.0 * squared);
    let part3 = (cubed - (2.0 * squared)) + amount;
    let part4 = cubed - squared;

    return (((value1 * part1) + (value2 * part2)) + (tangent1 * part3)) + (tangent2 * part4);
}
/**
 * 曲线插值
 * @param amount 插值因子
 * @param curve 曲线描述
 * @returns
 */
pub fn interpolation_curve(amount: f32, curve: &ICurve) -> InterpolationData1 {
    let keys = &curve.0;
    let key_count = keys.len();
    let scale = curve.1;

    if key_count == 0 {
        return scale;
    }
    if keys[0].len() <= KEY_INDEX_VALUE {
        return scale;
    }
    if key_count == 1 {
        return keys[0][KEY_INDEX_VALUE] * scale;
    }

    let first = &keys[0];
    if amount <= first[KEY_INDEX_FRAME] {
        return first[KEY_INDEX_VALUE] * scale;
    }

    let last = &keys[key_count - 1];
    if last.len() <= KEY_INDEX_VALUE {
        return scale;
    }
    if amount >= last[KEY_INDEX_FRAME] {
        return last[KEY_INDEX_VALUE] * scale;
    }

    for i in 0..key_count - 1 {
        let pre = &keys[i];
        let next = &keys[i + 1];
        if pre.len() <= KEY_INDEX_OUT_TANGENT || next.len() <= KEY_INDEX_IN_TANGENT {
            continue;
        }
        if pre[KEY_INDEX_FRAME] <= amount && amount <= next[KEY_INDEX_FRAME] {
            let delta_t = next[KEY_INDEX_FRAME] - pre[KEY_INDEX_FRAME];
            if delta_t.abs() <= f32::EPSILON {
                return next[KEY_INDEX_VALUE] * scale;
            }
            let t = (amount - pre[KEY_INDEX_FRAME]) / delta_t;
            return hermite(
                pre[KEY_INDEX_VALUE],
                pre[KEY_INDEX_OUT_TANGENT] * delta_t,
                next[KEY_INDEX_VALUE],
                next[KEY_INDEX_IN_TANGENT] * delta_t,
                t,
            ) * scale;
        }
    }

    last[KEY_INDEX_VALUE] * scale
}
/**
 * 渐变插值
 * @param amount 插值因子
 * @param gradient 渐变控制点数组
 * @returns
 */
pub fn interpolation_gradient(amount: f32, gradient: &Vec<IGradient>) -> f32 {
    let key_count = gradient.len();

    if key_count == 0 {
        return 1.0;
    }
    if key_count == 1 {
        return gradient[0][GRADIENT_INDEX_VALUE];
    }

    let first = gradient[0];
    if amount <= first[GRADIENT_INDEX_FRAME] {
        return first[GRADIENT_INDEX_VALUE];
    }
    let last = gradient[key_count - 1];
    if amount >= last[GRADIENT_INDEX_FRAME] {
        return last[GRADIENT_INDEX_VALUE];
    }

    for i in 0..key_count - 1 {
        let pre = gradient[i];
        let next = gradient[i + 1];
        if pre[GRADIENT_INDEX_FRAME] <= amount && amount <= next[GRADIENT_INDEX_FRAME] {
            let delta = next[GRADIENT_INDEX_FRAME] - pre[GRADIENT_INDEX_FRAME];
            if delta.abs() <= f32::EPSILON {
                return next[GRADIENT_INDEX_VALUE];
            }
            let t = (amount - pre[GRADIENT_INDEX_FRAME]) / delta;
            return pre[GRADIENT_INDEX_VALUE]
                + (next[GRADIENT_INDEX_VALUE] - pre[GRADIENT_INDEX_VALUE]) * t;
        }
    }

    last[GRADIENT_INDEX_VALUE]
}
//#endregion

//#region 曲线插值实现 - 一维 - 三维 - 四维
/**
 * 一维曲线插值
 */
#[derive(Default, Clone, Debug)]
pub struct FloatInterpolation {
    pub constant0: Option<InterpolationData1>,
    pub constant1: Option<InterpolationData1>,
    pub min_curve: Option<ICurve>,
    pub max_curve: Option<ICurve>,
    pub mode: EInterpolationCurveMode,
}

impl FloatInterpolation {
    pub fn new(val: Number) -> Self {
        Self {
            constant0: Some(val),
            constant1: Some(val),
            min_curve: None,
            max_curve: None,
            mode: EInterpolationCurveMode::Constant,
        }
    }
}

impl IInterpolation<InterpolationData1> for FloatInterpolation {
    fn interpolate(&self, amount: f32, random: f32) -> InterpolationData1 {
        match self.mode {
            EInterpolationCurveMode::TwoConstants => {
                let constant0 = self.constant0.or(self.constant1).unwrap_or(0.0);
                let constant1 = self.constant1.or(self.constant0).unwrap_or(0.0);
                return random_range(constant0, constant1, random);
            }
            EInterpolationCurveMode::Curve => {
                if let Some(curve) = self.min_curve.as_ref().or(self.max_curve.as_ref()) {
                    return interpolation_curve(amount, curve);
                }
                return self.constant0.or(self.constant1).unwrap_or(0.0);
            }
            EInterpolationCurveMode::TwoCurves => {
                return match (&self.min_curve, &self.max_curve) {
                    (Some(min_curve), Some(max_curve)) => {
                        let min = interpolation_curve(amount, min_curve);
                        let max = interpolation_curve(amount, max_curve);
                        random_range(min, max, random)
                    }
                    (Some(curve), None) | (None, Some(curve)) => interpolation_curve(amount, curve),
                    (None, None) => self.constant0.or(self.constant1).unwrap_or(0.0),
                };
            }
            _ => {
                return self.constant0.or(self.constant1).unwrap_or(0.0);
            }
        }
    }

    fn dispose(&mut self) {
        self.constant0 = None;
        self.constant1 = None;

        self.min_curve = None;
        self.max_curve = None;
    }
}

/**
 * 一维 - 从 json 描述创建曲线插值模块
 * @param interpolation 目标插值模块 - 如果外部传入则逻辑为应用json配置到该模块
 * @param config json 描述
 * @param ptype 数据应用场景描述
 * @param scale 数据值域缩放 - 如角度转弧度，秒转毫秒，重力因子转重力值
 * @returns
 */
pub fn float_interpolation(
    interpolation: &mut FloatInterpolation,
    config: &OneParamInfo,
    scale: f32,
) {
    match config {
        OneParamInfo::TInterpolateConstant(param) => {
            interpolation.mode = EInterpolationCurveMode::Constant;
            interpolation.constant0 = Some(param * scale);
            interpolation.constant1 = Some(param * scale);
            interpolation.min_curve = None;
            interpolation.max_curve = None;
        }
        OneParamInfo::TInterpolateTwoConstants(param1, param2) => {
            interpolation.mode = EInterpolationCurveMode::TwoConstants;
            interpolation.constant0 = Some(param1 * scale);
            interpolation.constant1 = Some(param2 * scale);
            interpolation.min_curve = None;
            interpolation.max_curve = None;
        }
        OneParamInfo::TInterpolateCurve(curve) => {
            interpolation.mode = EInterpolationCurveMode::Curve;
            interpolation.min_curve = Some(scale_curve(curve.clone(), scale));
            interpolation.max_curve = None;
        }
        OneParamInfo::TInterpolateTwoCurves(curve1, curve2) => {
            interpolation.mode = EInterpolationCurveMode::TwoCurves;
            interpolation.min_curve = Some(scale_curve(curve1.clone(), scale));
            interpolation.max_curve = Some(scale_curve(curve2.clone(), scale));
        }
    }
}

pub fn scale_curve(mut curve: ICurve, scale: f32) -> ICurve {
    curve.1 *= scale;
    return curve;
}
//#endregion


//#region 渐变插值
#[derive(Clone)]
pub struct Color4Gradient {
    pub mode: EInterpolationGradienMode,
    pub constant0: Option<[f32; 4]>,
    pub constant1: Option<[f32; 4]>,
    pub min_gradients: Option<IGradient4>,
    pub max_gradients: Option<IGradient4>,
}

impl Default for Color4Gradient {
    fn default() -> Self {
        Self {
            mode: EInterpolationGradienMode::Color,
            constant0: Some([1., 1., 1., 1.]),
            constant1: Some([1., 1., 1., 1.]),
            min_gradients: None,
            max_gradients: None,
        }
    }
}
fn interpolate_gradient4(amount: f32, gradients: &IGradient4, result: &mut [f32; 4]) {
    for i in 0..4 {
        result[i] = interpolation_gradient(amount, &gradients[i]);
    }
}

impl Color4Gradient {
    pub fn interpolate(&self, amount: f32, result: &mut [f32; 4], randoms: &BaseRandom) {
        match self.mode {
            EInterpolationGradienMode::Color => {
                let temp = self.constant0.or(self.constant1).unwrap_or([1., 1., 1., 1.]);
                result.copy_from_slice(&temp);
                return;
            }
            EInterpolationGradienMode::TwoColors => {
                let temp_min = self.constant0.or(self.constant1).unwrap_or([1., 1., 1., 1.]);
                let temp_max = self.constant1.or(self.constant0).unwrap_or([1., 1., 1., 1.]);
                let t = randoms.base.clamp(0., 1.);
                for i in 0..4 {
                    result[i] = temp_min[i] + (temp_max[i] - temp_min[i]) * t;
                }
                return;
            }
            EInterpolationGradienMode::Gradient => {
                if let Some(gradients) = self.min_gradients.as_ref().or(self.max_gradients.as_ref()) {
                    interpolate_gradient4(amount, gradients, result);
                } else {
                    let temp = self.constant0.or(self.constant1).unwrap_or([1., 1., 1., 1.]);
                    result.copy_from_slice(&temp);
                }
                return;
            }
            EInterpolationGradienMode::TwoGradients => {
                let t = randoms.base.clamp(0., 1.);
                match (&self.min_gradients, &self.max_gradients) {
                    (Some(min_gradients), Some(max_gradients)) => {
                        let mut min_result = [0.; 4];
                        let mut max_result = [0.; 4];
                        interpolate_gradient4(amount, min_gradients, &mut min_result);
                        interpolate_gradient4(amount, max_gradients, &mut max_result);
                        for i in 0..4 {
                            result[i] = min_result[i] + (max_result[i] - min_result[i]) * t;
                        }
                    }
                    (Some(gradients), None) | (None, Some(gradients)) => {
                        interpolate_gradient4(amount, gradients, result);
                    }
                    (None, None) => {
                        let temp = self.constant0.or(self.constant1).unwrap_or([1., 1., 1., 1.]);
                        result.copy_from_slice(&temp);
                    }
                }
                return;
            }
            _ => {
                result[0] = randoms.x.clamp(0., 1.);
                result[1] = randoms.y.clamp(0., 1.);
                result[2] = randoms.z.clamp(0., 1.);
                result[3] = randoms.w.clamp(0., 1.);
                return;
            }
        }
    }

    pub fn dispose(&mut self) {
        self.constant0 = None;
        self.constant1 = None;
    }
}

/**
 * 根据json表达创建渐变插值模块
 * @param interpolation
 * @param config
 * @param ptype
 * @returns
 */
pub fn color4_gradient(
    interpolation: &mut Color4Gradient,
    config: Option<&FourGradientInfo>,
) {
    if let Some(config) = config {
        match config {
            FourGradientInfo::TInterpolateRandom => {
                interpolation.mode = EInterpolationGradienMode::Random;
            }
            FourGradientInfo::TInterpolateColor(param) => {
                interpolation.mode = EInterpolationGradienMode::Color;
                interpolation.constant0 = Some(*param);
                interpolation.constant1 = Some(*param);
            }
            FourGradientInfo::TInterpolateTwoColors(param1, param2) => {
                interpolation.mode = EInterpolationGradienMode::TwoColors;
                interpolation.constant0 = Some(*param1);
                interpolation.constant1 = Some(*param2);
            }
            FourGradientInfo::TInterpolateGradient(graient) => {
                interpolation.mode = EInterpolationGradienMode::Gradient;
                interpolation.min_gradients = Some(graient.clone());
                interpolation.max_gradients = Some(graient.clone());
            }
            FourGradientInfo::TInterpolateTwoGradients(graient1, graient2) => {
                interpolation.mode = EInterpolationGradienMode::TwoGradients;
                interpolation.min_gradients = Some(graient1.clone());
                interpolation.max_gradients = Some(graient2.clone());
            }
        }
    }
}
//#endregion
