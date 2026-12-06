use std::net::UdpSocket;

pub fn send_move(sock: &UdpSocket, v: i32) -> anyhow::Result<()> {
    let msg = rosc::OscPacket::Message(rosc::OscMessage {
        addr: "/input/MoveForward".into(),
        args: vec![rosc::OscType::Int(v)],
    });
    sock.send_to(&rosc::encoder::encode(&msg)?, "127.0.0.1:9000")?;
    Ok(())
}
