use std::net::UdpSocket;

fn send(sock: &UdpSocket, addr: &str, arg: rosc::OscType) -> anyhow::Result<()> {
    let msg = rosc::OscPacket::Message(rosc::OscMessage {
        addr: addr.into(),
        args: vec![arg],
    });
    sock.send_to(&rosc::encoder::encode(&msg)?, "127.0.0.1:9000")?;
    Ok(())
}

pub fn send_move(sock: &UdpSocket, v: i32) -> anyhow::Result<()> {
    send(sock, "/input/MoveForward", rosc::OscType::Int(v))
}

pub fn send_look_horizontal(sock: &UdpSocket, v: f32) -> anyhow::Result<()> {
    send(sock, "/input/LookHorizontal", rosc::OscType::Float(v))
}
