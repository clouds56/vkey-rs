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

#[cfg(all(target_os = "windows", feature = "windows_061", feature = "windows_0101"))]
#[test]
fn windows_versions_can_convert_in_the_same_build() {
  use vkey::deps::{VIRTUAL_KEY, windows, windows_061, windows_0101};

  let old = windows_061::VIRTUAL_KEY::from_code(windows_061::VK_RETURN.0).unwrap();
  let new: windows_0101::VIRTUAL_KEY = VIRTUAL_KEY::from_code(windows::VK_RETURN.0).unwrap();

  assert_eq!(old.convert_key::<Make1Code>(), Some(Make1Code::new(0x1C)));
  assert_eq!(new.convert_key::<Make1Code>(), Some(Make1Code::new(0x1C)));
}
