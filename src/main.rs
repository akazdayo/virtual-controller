use openxr as xr;
use std::net::UdpSocket;
use std::time::Duration;
mod config;
mod gesture;
mod osc;

use gesture::{Gesture, Hand};

fn apply(
    sock: &UdpSocket,
    hand: Hand,
    gesture: Option<Gesture>,
    was: Option<Gesture>,
) -> anyhow::Result<()> {
    for (h, g, input, v) in config::BINDINGS {
        if *h != hand {
            continue;
        }
        if gesture == Some(*g) {
            osc::send_input(sock, *input, *v)?;
        } else if was == Some(*g) {
            osc::send_input(sock, *input, 0.0)?;
        }
    }
    Ok(())
}

fn now(instance: &xr::Instance) -> anyhow::Result<xr::Time> {
    let ext = instance
        .exts()
        .khr_convert_timespec_time
        .as_ref()
        .ok_or_else(|| anyhow::anyhow!("XR_KHR_convert_timespec_time unsupported"))?;

    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };

    let mut t = xr::Time::from_nanos(0);
    let r = unsafe {
        (ext.convert_timespec_time_to_time)(instance.as_raw(), &ts as *const _ as *const _, &mut t)
    };
    if r != xr::sys::Result::SUCCESS {
        return Err(r.into());
    }
    Ok(t)
}

fn main() -> anyhow::Result<()> {
    let entry = unsafe { xr::Entry::load(&())? };

    let mut exts = xr::ExtensionSet::default();
    exts.ext_hand_tracking = true;
    exts.mnd_headless = true;
    exts.khr_convert_timespec_time = true;

    let instance = entry.create_instance(
        &xr::ApplicationInfo {
            application_name: "virtual-contoller",
            application_version: 1,
            engine_name: "",
            engine_version: 0,
            ..Default::default()
        },
        &exts,
        &[],
        &(),
    )?;

    let system = instance.system(xr::FormFactor::HEAD_MOUNTED_DISPLAY)?;

    let (session, _waiter, _stream) = unsafe {
        instance.create_session::<xr::Headless>(system, &xr::headless::SessionCreateInfo {})?
    };

    let space =
        session.create_reference_space(xr::ReferenceSpaceType::LOCAL, xr::Posef::IDENTITY)?;

    let right = session.create_hand_tracker(xr::Hand::RIGHT)?;
    let left = session.create_hand_tracker(xr::Hand::LEFT)?;

    let mut buf = xr::EventDataBuffer::new();
    let mut running = false;

    let sock = UdpSocket::bind("127.0.0.1:0")?;
    let mut was_right = None;
    let mut was_left = None;

    loop {
        while let Some(ev) = instance.poll_event(&mut buf)? {
            if let xr::Event::SessionStateChanged(e) = ev {
                match e.state() {
                    xr::SessionState::READY => {
                        session.begin(xr::ViewConfigurationType::PRIMARY_STEREO)?;
                        running = true;
                    }
                    xr::SessionState::STOPPING => {
                        session.end()?;
                        running = false;
                    }
                    xr::SessionState::EXITING | xr::SessionState::LOSS_PENDING => {
                        return Ok(());
                    }
                    _ => {}
                }
            }
        }

        if !running {
            std::thread::sleep(Duration::from_millis(100));
            continue;
        }

        let t = now(&instance)?;

        let right_gesture = space
            .locate_hand_joints(&right, t)?
            .and_then(|j| gesture::detect(&j));
        apply(&sock, Hand::Right, right_gesture, was_right)?;
        was_right = right_gesture;

        let left_gesture = space
            .locate_hand_joints(&left, t)?
            .and_then(|j| gesture::detect(&j));
        apply(&sock, Hand::Left, left_gesture, was_left)?;
        was_left = left_gesture;

        std::thread::sleep(Duration::from_millis(11));
    }
}
