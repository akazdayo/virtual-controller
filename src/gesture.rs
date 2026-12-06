use openxr as xr;

// 2点間の距離
fn dist(a: xr::Vector3f, b: xr::Vector3f) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
}

fn extended(j: &xr::HandJointLocations, prox: xr::HandJoint, tip: xr::HandJoint) -> bool {
    let p = |h: xr::HandJoint| j[h.into_raw() as usize].pose.position;
    let w = p(xr::HandJoint::WRIST);
    dist(w, p(tip)) / dist(w, p(prox)) > 1.81
}

pub fn is_pointing(j: &xr::HandJointLocations) -> bool {
    use xr::HandJoint as H;
    extended(j, H::INDEX_PROXIMAL, H::INDEX_TIP)
        && !extended(j, H::MIDDLE_PROXIMAL, H::MIDDLE_TIP)
        && !extended(j, H::RING_PROXIMAL, H::RING_TIP)
        && !extended(j, H::LITTLE_PROXIMAL, H::LITTLE_TIP)
}
