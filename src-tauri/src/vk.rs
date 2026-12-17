//! Virtual-key codes, as Windows numbers them. The settings store every key this way (the
//! browser's `keyCode` is the same number), so they are the one key language of the app:
//! Windows uses them as they are, the Linux backend maps them to X11 keysyms.

pub const LBUTTON: u16 = 0x01;
pub const RBUTTON: u16 = 0x02;
pub const RETURN: u16 = 0x0D;
pub const SHIFT: u16 = 0x10;
pub const CONTROL: u16 = 0x11;
pub const MENU: u16 = 0x12;
pub const C: u16 = 0x43;
pub const V: u16 = 0x56;
