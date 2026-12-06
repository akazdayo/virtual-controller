use crate::gesture::Cond::{Any, Is};
use crate::gesture::Gesture::{Little, Open, Peace, Point};
use crate::gesture::{Cond, Gesture};
use crate::osc;
use crate::osc::Input;

// 左手の条件, 右手の条件, OSC入力, 値
pub const BINDINGS: &[(Cond, Cond, Input, f32)] = &[
    (Is(Point), Any, osc::MOVE_FORWARD, 0.5),
    (Is(Peace), Any, osc::MOVE_BACKWARD, 0.5),
    (Any, Is(Point), osc::COMFORT_RIGHT, 1.0),
    (Any, Is(Peace), osc::COMFORT_LEFT, 1.0),
    (Any, Is(Little), osc::JUMP, 1.0),
    (Is(Point), Is(Open), osc::RUN, 1.0),
];

// on/offを切り替える手の形
pub const TOGGLE: Gesture = Gesture::RockNRoll;

// 指が伸びていると判定する距離の比率
pub const EXTENDED_RATIO: f32 = 1.5;

// on/offを切り替えるまで手の形を保つ秒数
pub const TOGGLE_HOLD_SECONDS: f32 = 1.5;
