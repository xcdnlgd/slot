use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;
use std::time::Duration;

use slot_power::{Battery, Charge, LedState, LidPolicy, Platform, Power};

struct Panel {
    step: Arc<AtomicU8>,
    clock: i64,
    lid_closed: bool,
}

impl Platform for Panel {
    fn set_backlight(&mut self, step: u8) {
        self.step.store(step, Ordering::Relaxed);
    }

    fn lid_closed(&self) -> bool {
        self.lid_closed
    }

    fn battery(&self) -> Option<Battery> {
        None
    }

    fn charge(&self) -> Charge {
        Charge::Unknown
    }

    fn set_led(&mut self, _state: LedState) {}

    fn restart(&mut self) -> ! {
        panic!("the panel never powers off")
    }

    fn poweroff(&mut self) -> ! {
        panic!("the panel never powers off")
    }

    fn root(&self) -> &Path {
        Path::new("sdcard")
    }

    fn now(&self) -> i64 {
        self.clock
    }

    fn set_clock(&mut self, secs: i64) {
        self.clock = secs;
    }

    fn set_rumble(&mut self, _strength: u16) {}
}

fn power() -> (Power, Arc<AtomicU8>) {
    panel_power(false)
}

fn panel_power(closed: bool) -> (Power, Arc<AtomicU8>) {
    let step = Arc::new(AtomicU8::new(0));
    let panel = Panel {
        step: step.clone(),
        clock: 0,
        lid_closed: closed,
    };
    (Power::new(Box::new(panel), Duration::from_secs(60)), step)
}

fn lit() -> (Power, Arc<AtomicU8>) {
    power()
}

#[test]
fn the_lid_restores_the_level_it_darkened() {
    let (mut p, step) = lit();
    p.set_backlight(7);
    p.on_close();
    assert_eq!(step.load(Ordering::Relaxed), 0, "the panel stayed lit");
    p.on_open();
    assert_eq!(step.load(Ordering::Relaxed), 7);
}

#[test]
fn closing_twice_does_not_swallow_the_level() {
    let (mut p, step) = lit();
    p.set_backlight(4);
    p.on_close();
    p.on_close();
    p.on_open();
    assert_eq!(step.load(Ordering::Relaxed), 4);
}

#[test]
fn a_level_set_while_shut_waits_for_the_open() {
    let (mut p, step) = lit();
    p.set_backlight(2);
    p.on_close();
    p.set_backlight(9);
    assert_eq!(step.load(Ordering::Relaxed), 0);
    p.on_open();
    assert_eq!(step.load(Ordering::Relaxed), 9);
}

#[test]
fn a_lid_closed_at_boot_starts_with_the_panel_dark() {
    let (mut p, step) = panel_power(true);
    assert!(p.lid_closed());
    p.set_backlight(7);
    assert_eq!(
        step.load(Ordering::Relaxed),
        0,
        "the panel lit with the lid shut"
    );
    p.on_close();
    assert_eq!(step.load(Ordering::Relaxed), 0);
    p.on_open();
    assert_eq!(step.load(Ordering::Relaxed), 7);
}

#[test]
fn closing_an_already_closed_lid_still_turns_the_panel_off() {
    let (mut p, step) = panel_power(true);
    step.store(9, Ordering::Relaxed);
    p.on_close();
    assert_eq!(step.load(Ordering::Relaxed), 0, "a lit panel stayed lit");
}
