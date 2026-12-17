//! Temporary Android input backend. Native gamepad and USB HID input are
//! intentionally unavailable until Android input events are integrated.
//! Touch controls will be handled separately.

use super::Snapshot;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Use {
    Off = 0,
    List = 1,
    On = 2,
    Gamepad = 3,
}

#[derive(Default)]
pub struct Backend;

impl Backend {
    pub fn poll(&self, _mode: Use, latest: &mut Snapshot) {
        *latest = Snapshot::default();
    }
}
