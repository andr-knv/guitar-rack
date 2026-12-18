//! Parameter ids are a public contract: DAWs store automation and project state by them.
//! This test pins the full list; changing it on purpose means updating this test.

use guitar_rack::GuitarRack;
use nih_plug::prelude::Plugin;

#[test]
fn parameter_ids_are_unique_and_stable() {
    let plugin = GuitarRack::default();
    let ids: Vec<String> = plugin.params().param_map().into_iter().map(|(id, _, _)| id).collect();

    let mut sorted = ids.clone();
    sorted.sort();
    sorted.dedup();
    assert_eq!(sorted.len(), ids.len(), "duplicate parameter ids: {ids:?}");

    assert_eq!(
        ids,
        [
            "gain_bypass", "gain_gain",
            "od_bypass", "od_drive", "od_tone", "od_bias", "od_level",
            "dly_bypass", "dly_time", "dly_feedback", "dly_level",
        ]
    );
}
