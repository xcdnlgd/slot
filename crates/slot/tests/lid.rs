mod common;

use std::sync::atomic::Ordering;

use common::{clocked, lid_panel, tmp_root_with_carts};
use slot::app::{App, Phase};
use slot_input::Action;

fn boot_with(
    d: &tempfile::TempDir,
    shut: bool,
) -> (App, std::sync::Arc<std::sync::atomic::AtomicU8>) {
    clocked(d.path());
    let mut a = App::boot(d.path());
    let (power, backlight, _lid) = lid_panel(d.path(), shut);
    a.set_power(power);
    (a, backlight)
}

#[test]
fn a_shut_lid_at_boot_keeps_the_panel_dark_until_the_lid_opens() {
    let d = tmp_root_with_carts(&["Emerald"]);
    let (mut a, backlight) = boot_with(&d, true);
    assert_eq!(
        backlight.load(Ordering::Relaxed),
        0,
        "the panel lit with the lid shut"
    );
    a.apply(Action::LidClose);
    assert!(matches!(a.phase(), Phase::Doze { .. }));
    a.apply(Action::PowerTap);
    assert!(
        matches!(a.phase(), Phase::Doze { .. }),
        "a power tap woke a shut lid"
    );
    a.apply(Action::PowerPress);
    assert!(
        matches!(a.phase(), Phase::Doze { .. }),
        "a power press woke a shut lid"
    );
    assert_eq!(
        backlight.load(Ordering::Relaxed),
        0,
        "the power button lit a shut lid"
    );
    a.apply(Action::LidOpen);
    assert!(
        backlight.load(Ordering::Relaxed) > 0,
        "opening the lid left the panel dark"
    );
}

#[test]
fn an_open_lid_at_boot_lights_the_panel_and_power_still_toggles() {
    let d = tmp_root_with_carts(&["Emerald"]);
    let (mut a, backlight) = boot_with(&d, false);
    assert!(backlight.load(Ordering::Relaxed) > 0);
    a.apply(Action::LidClose);
    assert_eq!(backlight.load(Ordering::Relaxed), 0);
    a.apply(Action::LidOpen);
    assert!(backlight.load(Ordering::Relaxed) > 0);
    a.apply(Action::PowerTap);
    assert!(matches!(a.phase(), Phase::Doze { .. }));
    a.apply(Action::PowerTap);
    assert!(!matches!(a.phase(), Phase::Doze { .. }));
}

#[test]
fn a_doze_during_the_boot_insert_resumes_on_open() {
    let d = tmp_root_with_carts(&["Emerald"]);
    let (mut a, backlight) = boot_with(&d, true);
    assert!(
        matches!(a.phase(), Phase::Inserting { .. }),
        "the boot did not start inserting the seated cart: {:?}",
        a.phase()
    );
    a.apply(Action::LidClose);
    assert!(matches!(a.phase(), Phase::Doze { .. }));
    a.apply(Action::LidOpen);
    match a.phase() {
        Phase::Inserting { cart, resumed, .. } => {
            assert_eq!(cart, "Emerald", "the pending cart was lost");
            assert!(*resumed, "the pending resume flag was lost");
        }
        other => panic!("opening the lid did not resume the insert: {other:?}"),
    }
    assert!(backlight.load(Ordering::Relaxed) > 0);
}

#[test]
fn a_power_hold_still_powers_off_with_the_lid_shut() {
    let d = tmp_root_with_carts(&["Emerald"]);
    let (mut a, _backlight) = boot_with(&d, true);
    a.apply(Action::LidClose);
    a.apply(Action::PowerHold);
    assert!(a.powering_off(), "a shut lid blocked the power-off hold");
}
