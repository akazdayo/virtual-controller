use crate::gesture::Cond::{Any, Is};
use crate::gesture::Gesture::{Little, Peace, Point};
use crate::gesture::{Cond, Gesture};
use crate::osc;
use crate::osc::Input;

// 左手の条件, 右手の条件, OSC入力, 値
pub const BINDINGS: &[(Cond, Cond, Input, f32)] = &[
    (Is(Point), Any, osc::MOVE_FORWARD, 1.0),
    (Is(Peace), Any, osc::MOVE_BACKWARD, 1.0),
    (Any, Is(Point), osc::LOOK_RIGHT, 1.0),
    (Any, Is(Peace), osc::LOOK_LEFT, 1.0),
    (Any, Is(Little), osc::JUMP, 1.0),
];

#[allow(dead_code)]
pub enum ToggleMethod {
    Clap,
    Gesture(Gesture),
}

pub const TOGGLE_METHOD: ToggleMethod = ToggleMethod::Gesture(Gesture::RockNRoll);

// 拍手の検出距離と、次の拍手を受け付けるために手を離す距離（メートル）
pub const CLAP_DISTANCE: f32 = 0.08;
pub const CLAP_RESET_DISTANCE: f32 = 0.15;
pub const TOGGLE_HOLD_SECONDS: f32 = 1.5;

// 指が伸びていると判定する距離の比率
pub const EXTENDED_RATIO: f32 = 1.8;
