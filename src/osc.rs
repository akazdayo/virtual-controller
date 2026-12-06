// OSC入力の一覧はドキュメント通りに揃えているため、未使用の定数を許可する
#![allow(dead_code)]

use std::net::UdpSocket;

// OSC入力の一覧と値の範囲は以下のドキュメントより
// https://docs.vrchat.com/docs/osc-as-input-controller
#[derive(Clone, Copy)]
pub enum Input {
    // -1.0 から 1.0
    Axis(&'static str),
    // 0 または 1
    Button(&'static str),
}

pub const VERTICAL: Input = Input::Axis("/input/Vertical");
pub const HORIZONTAL: Input = Input::Axis("/input/Horizontal");
pub const LOOK_HORIZONTAL: Input = Input::Axis("/input/LookHorizontal");
pub const USE_AXIS_RIGHT: Input = Input::Axis("/input/UseAxisRight");
pub const GRAB_AXIS_RIGHT: Input = Input::Axis("/input/GrabAxisRight");
pub const MOVE_HOLD_FB: Input = Input::Axis("/input/MoveHoldFB");
pub const SPIN_HOLD_CW_CCW: Input = Input::Axis("/input/SpinHoldCwCcw");
pub const SPIN_HOLD_UD: Input = Input::Axis("/input/SpinHoldUD");
pub const SPIN_HOLD_LR: Input = Input::Axis("/input/SpinHoldLR");

pub const MOVE_FORWARD: Input = Input::Button("/input/MoveForward");
pub const MOVE_BACKWARD: Input = Input::Button("/input/MoveBackward");
pub const MOVE_LEFT: Input = Input::Button("/input/MoveLeft");
pub const MOVE_RIGHT: Input = Input::Button("/input/MoveRight");
pub const LOOK_LEFT: Input = Input::Button("/input/LookLeft");
pub const LOOK_RIGHT: Input = Input::Button("/input/LookRight");
pub const JUMP: Input = Input::Button("/input/Jump");
pub const RUN: Input = Input::Button("/input/Run");
pub const COMFORT_LEFT: Input = Input::Button("/input/ComfortLeft");
pub const COMFORT_RIGHT: Input = Input::Button("/input/ComfortRight");
pub const DROP_RIGHT: Input = Input::Button("/input/DropRight");
pub const USE_RIGHT: Input = Input::Button("/input/UseRight");
pub const GRAB_RIGHT: Input = Input::Button("/input/GrabRight");
pub const DROP_LEFT: Input = Input::Button("/input/DropLeft");
pub const USE_LEFT: Input = Input::Button("/input/UseLeft");
pub const GRAB_LEFT: Input = Input::Button("/input/GrabLeft");
pub const PANIC_BUTTON: Input = Input::Button("/input/PanicButton");
pub const QUICK_MENU_TOGGLE_LEFT: Input = Input::Button("/input/QuickMenuToggleLeft");
pub const QUICK_MENU_TOGGLE_RIGHT: Input = Input::Button("/input/QuickMenuToggleRight");
pub const VOICE: Input = Input::Button("/input/Voice");

fn send(sock: &UdpSocket, addr: &str, arg: rosc::OscType) -> anyhow::Result<()> {
    let msg = rosc::OscPacket::Message(rosc::OscMessage {
        addr: addr.into(),
        args: vec![arg],
    });
    sock.send_to(&rosc::encoder::encode(&msg)?, "127.0.0.1:9000")?;
    Ok(())
}

pub fn send_input(sock: &UdpSocket, input: Input, v: f32) -> anyhow::Result<()> {
    match input {
        Input::Axis(addr) => send(sock, addr, rosc::OscType::Float(v)),
        Input::Button(addr) => send(sock, addr, rosc::OscType::Int(v.round() as i32)),
    }
}
