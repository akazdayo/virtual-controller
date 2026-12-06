use crate::gesture::{Gesture, Hand};
use crate::osc;
use crate::osc::Input;

// どちらの手, 手の形, OSC入力, 値
pub const BINDINGS: &[(Hand, Gesture, Input, f32)] = &[
    (Hand::Left, Gesture::Point, osc::MOVE_FORWARD, 1.0),
    (Hand::Left, Gesture::Peace, osc::MOVE_BACKWARD, 1.0),
    (Hand::Right, Gesture::Point, osc::LOOK_RIGHT, 1.0),
    (Hand::Right, Gesture::Peace, osc::LOOK_LEFT, 1.0),
    (Hand::Right, Gesture::Little, osc::JUMP, 1.0),
];
