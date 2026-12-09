#![cfg(all(feature = "mirror_winput_vk", feature = "make1"))]

use vkey::{ConvertExt, mirror::{make1::Make1Code, winput::Vk}, numeric::AsCodeExt};

#[test]
fn navigation_scan_codes_are_distinct_from_their_keypad_counterparts() {
  for (navigation, keypad, code) in [
    (Vk::Home, Vk::Numpad7, 0x47),
    (Vk::UpArrow, Vk::Numpad8, 0x48),
    (Vk::PageUp, Vk::Numpad9, 0x49),
    (Vk::LeftArrow, Vk::Numpad4, 0x4B),
    (Vk::RightArrow, Vk::Numpad6, 0x4D),
    (Vk::End, Vk::Numpad1, 0x4F),
    (Vk::DownArrow, Vk::Numpad2, 0x50),
    (Vk::PageDown, Vk::Numpad3, 0x51),
    (Vk::Insert, Vk::Numpad0, 0x52),
    (Vk::Delete, Vk::Decimal, 0x53),
  ] {
    let extended = 0xE000 | code;
    assert_eq!(navigation.convert_key::<Make1Code>(), Some(Make1Code::new(extended)), "{navigation:?}");
    assert_eq!(keypad.convert_key::<Make1Code>(), Some(Make1Code::new(code)), "{keypad:?}");
    assert_eq!(Make1Code::from_code(extended), Some(Make1Code::new(extended)));
  }
}
