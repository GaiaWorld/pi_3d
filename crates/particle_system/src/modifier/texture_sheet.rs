use pi_scene_shell::prelude::*;

use crate::tools::TextureUV;

#[derive(Clone)]
pub enum RowMode {
    Custom = 0,
    Random = 1,
}

#[derive(Clone)]
pub enum TimeMode {
    Liftime = 0,
    Speed = 1,
}

#[derive(Clone)]
pub enum AnimationMode {
    WholeSheet = 0,
    SingleRow = 1,
}

pub const ATTRIBUTE_PS_UV_SHEET: &'static str = "uv_sheet";

#[derive(Clone)]
pub struct TextureSheet {
    pub row_mode: RowMode,
    pub custom_row: f32,
    pub time_mode: TimeMode,
    pub anim_mode: AnimationMode,
    pub _tiles_x: f32,
    pub _tiles_y: f32,
    //  _tilesXY: f32 = 1;
    u_scale: f32,
    v_scale: f32,
    pub cycles: f32,
    pub active: bool,
    pub frame_over_time: FloatInterpolation,
    pub start_frame: FloatInterpolation,
}

impl TextureSheet {
    pub fn set_tiles_x(&mut self, v: f32) {
        let v = if v.is_finite() && v > 0. { v } else { 1. };
        self._tiles_x = v;
        self.u_scale = 1. / v;
        // self._tilesXY = self._tilesX * self._tilesY;
    }
    pub fn get_tiles_x(&mut self) -> f32 {
        return self._tiles_x;
    }
    pub fn set_tiles_y(&mut self, v: f32) {
        let v = if v.is_finite() && v > 0. { v } else { 1. };
        self._tiles_y = v;
        self.v_scale = 1. / v;
        // self._tilesXY = self._tilesX * self._tilesY;
    }
    pub fn get_tiles_y(&mut self) -> f32 {
        return self._tiles_y;
    }

    pub fn new(frame_over_time: FloatInterpolation, start_frame: FloatInterpolation) -> Self {
        Self {
            row_mode: RowMode::Random,
            custom_row: 0.,
            time_mode: TimeMode::Liftime,
            anim_mode: AnimationMode::WholeSheet,
            _tiles_x: 1.,
            _tiles_y: 1.,
            u_scale: 1.,
            v_scale: 1.,
            cycles: 1.,
            active: true,
            frame_over_time,
            start_frame,
        }
    }

    pub fn modify_for_start(
        &self,
        particle: &mut TextureUV,
        randoms: &BaseRandom
    ) {
        let tiles_y = if self._tiles_y.is_finite() && self._tiles_y >= 1. { self._tiles_y } else { 1. };
        particle.start_frame = self.start_frame.interpolate(0., randoms.base);

        if let RowMode::Custom = self.row_mode {
            particle.row = self.custom_row.floor().clamp(0., tiles_y - 1.);
        } else {
            let random = randoms.w.clamp(0., 0.999999);
            particle.row = (random * tiles_y).floor().clamp(0., tiles_y - 1.);
        }
    }

    pub fn modify_for_over_lifetime(
        &self,
        particle: &mut TextureUV,
        amount: f32,
        randoms: &BaseRandom
    ) {
        let tiles_x = if self._tiles_x.is_finite() && self._tiles_x >= 1. { self._tiles_x } else { 1. };
        let tiles_y = if self._tiles_y.is_finite() && self._tiles_y >= 1. { self._tiles_y } else { 1. };
        if self.active {
            let cycles = if self.cycles.is_finite() && self.cycles > 0. { self.cycles } else { 1. };
            let progress = amount.clamp(0., 1.);
            let curve_amount = if progress >= 1. {
                1.
            } else {
                let t = progress * cycles;
                t - t.floor()
            };
            let interpolation = self.frame_over_time.interpolate(curve_amount, randoms.base);
            let start = particle.start_frame;
            let cell_x: f32;
            let cell_y: f32;

            if let AnimationMode::SingleRow = self.anim_mode {
                cell_y = particle.row.floor().clamp(0., tiles_y - 1.);
                cell_x = (((start + interpolation) * tiles_x).floor()).clamp(0., tiles_x - 1.);
            } else {
                let total = tiles_x * tiles_y;
                let cell_id = (((start + interpolation) * total).floor()).clamp(0., total - 1.);
                cell_x = cell_id % tiles_x;
                cell_y = (cell_id / tiles_x).floor().clamp(0., tiles_y - 1.);
            }

            particle.data[2] = cell_x / tiles_x;
            particle.data[3] = (tiles_y - cell_y - 1.) / tiles_y;
        } else {
            particle.data[2] = 0.;
            particle.data[3] = (tiles_y - 1.) / tiles_y;
        }

        particle.data[0] = 1. / tiles_x;
        particle.data[1] = 1. / tiles_y;
    }
}