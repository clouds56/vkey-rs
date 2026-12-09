#![cfg(all(feature = "mirror_winput_vk", any(feature = "hut_03", feature = "hut_04")))]

use vkey::{
  ConvertExt,
  deps::hut::{AsUsage, Consumer, GenericDesktop, KeyboardKeypad, Usage},
  mirror::winput::Vk,
  numeric::AsCodeExt,
};

#[test]
fn keypad_enter_preserves_the_main_enter_virtual_key_mapping() {
  let keypad_enter = KeyboardKeypad::KeypadENTER.usage();
  let main_enter = KeyboardKeypad::KeyboardReturnEnter.usage();

  assert_eq!(keypad_enter.convert_key::<Vk>(), Some(Vk::Enter));
  assert_eq!(Vk::Enter.convert_key::<Usage>(), Some(main_enter));
}

#[test]
fn keypad_backspace_falls_back_to_the_windows_backspace_key() {
  let keypad = KeyboardKeypad::KeypadBackspace.usage();
  let main = KeyboardKeypad::KeyboardDelete.usage();
  assert_eq!(keypad.convert_key::<Vk>(), Some(Vk::Backspace));
  assert_eq!(Vk::Backspace.convert_key::<Usage>(), Some(main));
}

#[test]
fn keypad_clear_falls_back_to_the_windows_clear_key() {
  assert_eq!(KeyboardKeypad::KeypadClear.usage().convert_key::<Vk>(), Some(Vk::Clear));
  assert_eq!(Vk::Clear.convert_key::<Usage>(), Some(KeyboardKeypad::KeyboardClear.usage()));
}

#[test]
fn keyboard_editing_and_attention_usages_map_to_windows_keys() {
  for (usage, key) in [
    (KeyboardKeypad::KeyboardCrSelProps, Vk::CrSel),
    (KeyboardKeypad::KeyboardExSel, Vk::ExSel),
    (KeyboardKeypad::KeyboardSysReqAttention, Vk::Attn),
  ] {
    assert_eq!(usage.usage().convert_key::<Vk>(), Some(key));
    assert_eq!(key.convert_key::<Usage>(), Some(usage.usage()));
  }
}

#[test]
fn generic_desktop_controls_round_trip_from_their_default_codes() {
  for (usage, code) in [
    (GenericDesktop::DpadUp, 0x10090),
    (GenericDesktop::DpadDown, 0x10091),
    (GenericDesktop::DpadRight, 0x10092),
    (GenericDesktop::DpadLeft, 0x10093),
    (GenericDesktop::SystemMicrophoneMute, 0x100A9),
  ] {
    assert_eq!(Usage::from_code(code), Some(usage.usage()));
    assert_eq!(usage.usage().as_code(), code);
  }
}

#[test]
fn control_and_shift_use_left_for_unsided_codes() {
  for (generic, left, right, left_usage, right_usage) in [
    (
      Vk::Control, Vk::LeftControl, Vk::RightControl,
      KeyboardKeypad::KeyboardLeftControl, KeyboardKeypad::KeyboardRightControl,
    ),
    (
      Vk::Shift, Vk::LeftShift, Vk::RightShift,
      KeyboardKeypad::KeyboardLeftShift, KeyboardKeypad::KeyboardRightShift,
    ),
  ] {
    assert_eq!(generic.convert_key::<Usage>(), Some(left_usage.usage()));
    assert_eq!(left.convert_key::<Usage>(), Some(left_usage.usage()));
    assert_eq!(right.convert_key::<Usage>(), Some(right_usage.usage()));
    assert_eq!(right_usage.usage().convert_key::<Vk>(), Some(right));
  }
}

#[test]
fn media_select_uses_the_consumer_control_selector() {
  let selector = Consumer::ALConsumerControlConfiguration.usage();

  assert_eq!(Vk::SelectMedia.convert_key::<Usage>().as_ref(), Some(&selector));
  assert_eq!(selector.convert_key::<Vk>(), Some(Vk::SelectMedia));
  assert_eq!(Consumer::MediaSelection.usage().convert_key::<Vk>(), None);
}
