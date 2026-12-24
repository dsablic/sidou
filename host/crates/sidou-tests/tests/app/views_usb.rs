// SPDX-FileCopyrightText: 2026 SIDOU contributors
// SPDX-License-Identifier: GPL-3.0-or-later

use std::ffi::{c_void, CStr};
use std::sync::MutexGuard;

use sidou_sys::*;

use crate::views::{ascii_or_hash, open_setting, row_text_alone, settings_settle, Ui};

const ROW: usize = VIEWS_SETTINGS_USB as usize;
const TITLE_ROW: usize = 1;

#[derive(Default)]
struct Port {
    mode: i32,
}

fn of<'a>(ctx: *mut c_void) -> &'a mut Port {
    unsafe { &mut *ctx.cast::<Port>() }
}

unsafe extern "C" fn mode(ctx: *mut c_void) -> i32 {
    of(ctx).mode
}

unsafe extern "C" fn set(ctx: *mut c_void, m: i32) {
    of(ctx).mode = m;
}

unsafe extern "C" fn radio_mode(_: *mut c_void) -> i32 {
    VIEWS_RADIO_OFF as i32
}

unsafe extern "C" fn radio_set(_: *mut c_void, _: i32) {}

struct Bound {
    ui: Ui,
    port: Box<Port>,
    _tables: (Box<views_usb>, Box<views_radio>),
    _row_text_is_one_buffer: MutexGuard<'static, ()>,
}

fn bound() -> Bound {
    let mut ui = Ui::new();
    let mut port = Box::<Port>::default();
    let usb = Box::new(views_usb {
        ctx: std::ptr::from_mut(&mut *port).cast(),
        mode: Some(mode),
        set: Some(set),
    });
    let radio = Box::new(views_radio {
        mode: Some(radio_mode),
        set: Some(radio_set),
        ..Default::default()
    });
    unsafe {
        views_radio_bind(&mut *ui.v, &*radio);
        views_usb_bind(&mut *ui.v, &*usb);
    }
    Bound {
        ui,
        port,
        _tables: (usb, radio),
        _row_text_is_one_buffer: row_text_alone(),
    }
}

fn row_text(b: &mut Bound) -> String {
    b.ui.frame();
    settings_settle(&mut b.ui);
    b.ui.menu_line(ROW)
}

fn popup(ui: &Ui) -> (String, String) {
    let text = |t: &[std::ffi::c_char]| {
        unsafe { CStr::from_ptr(t.as_ptr()) }
            .to_string_lossy()
            .into_owned()
    };
    (text(&ui.v.popup.want.name), text(&ui.v.popup.want.value))
}

fn tell(b: &mut Bound, event: u32, name: &CStr) -> Option<String> {
    b.ui.v.s.toast_on = 0;
    unsafe { views_usb_event(&mut *b.ui.v, event, name.as_ptr()) };
    b.ui.toast()
}

#[test]
fn usb_is_the_last_setting_after_bluetooth_and_algorithm_steps_computer_keyboard() {
    let mut b = bound();
    open_setting(&mut b.ui, VIEWS_SETTINGS_USB);
    let heading = ascii_or_hash(b.ui.big(TITLE_ROW, 1, 2, VIEWS_DEVICE_LINE as usize));
    let items = VIEWS_SETTINGS_USB + 1;
    assert!(
        heading.starts_with("SETTINGS") && heading.ends_with(&format!("{items}/{items}")),
        "{heading}"
    );
    assert_eq!(row_text(&mut b), format!("{:<6}{:>8}", "USB", "COMPUTER"));
    for (steps, want, word) in [
        (1, VIEWS_USB_KEYBOARD, "KEYBOARD"),
        (1, VIEWS_USB_KEYBOARD, "KEYBOARD"),
        (-1, VIEWS_USB_COMPUTER, "COMPUTER"),
        (-1, VIEWS_USB_COMPUTER, "COMPUTER"),
    ] {
        b.ui.turn(PANEL_ENC_ALGORITHM, steps);
        b.ui.frame();
        assert_eq!(b.port.mode, want as i32);
        assert_eq!(popup(&b.ui), ("USB".into(), word.into()), "the popup");
        assert_eq!(row_text(&mut b), format!("{:<6}{:>8}", "USB", word));
    }
}

#[test]
fn the_row_follows_the_port_when_it_changes_underneath() {
    let mut b = bound();
    open_setting(&mut b.ui, VIEWS_SETTINGS_USB);
    b.port.mode = VIEWS_USB_KEYBOARD as i32;
    assert_eq!(row_text(&mut b), format!("{:<6}{:>8}", "USB", "KEYBOARD"));
}

#[test]
fn without_a_port_there_is_no_usb_row() {
    let mut ui = Ui::new();
    open_setting(&mut ui, VIEWS_SETTINGS_RESET);
    assert_eq!(u32::from(ui.v.setup.count), VIEWS_SETTINGS_ITEMS);
}

#[test]
fn the_hosts_news_are_toasts_naming_the_device() {
    let mut b = bound();
    for (event, name, toast) in [
        (VIEWS_USB_MIDI, c"Keystation 49", Some("USB Keystation 49")),
        (VIEWS_USB_MIDI, c"", Some("USB MIDI DEVICE")),
        (VIEWS_USB_NO_MIDI, c"", Some("NO MIDI DEVICE")),
        (VIEWS_USB_LOW_SPEED, c"", Some("LOW SPEED USB")),
        (VIEWS_USB_LOST, c"", Some("USB LOST")),
        (VIEWS_USB_ON, c"", None),
        (VIEWS_USB_OFF, c"", None),
        (VIEWS_USB_NONE, c"", None),
    ] {
        assert_eq!(tell(&mut b, event, name).as_deref(), toast, "event {event}");
    }
}
