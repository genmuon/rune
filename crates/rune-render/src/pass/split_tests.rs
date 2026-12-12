use super::backdrop_window;
use crate::{Instance, KIND_EFFECT};

#[test]
fn a_backdrop_reach_copies_only_the_window_the_slot_reads() {
    let mut slot = Instance {
        rect: [10.0, 20.0, 30.0, 40.0],
        params: [1.0, KIND_EFFECT, 0.0, 2.0],
        ..bytemuck::Zeroable::zeroed()
    };
    assert_eq!(backdrop_window(&slot, false), None, "no reach copies the whole target");
    slot.params[0] = 1.0 + 8.0;
    assert_eq!(backdrop_window(&slot, false), Some([2.0, 12.0, 48.0, 68.0]));
    assert_eq!(backdrop_window(&slot, true), None, "a slot in a layer copies all of the layer");
}
