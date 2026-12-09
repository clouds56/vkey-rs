#![cfg(all(feature = "mirror_winput_vk", any(feature = "hut_03", feature = "hut_04")))]

use vkey::{
  ConvertExt,
  deps::hut::{AsUsage, Consumer, KeyboardKeypad, Usage},
  mirror::winput::Vk,
};

#[test]
fn keypad_enter_preserves_the_main_enter_virtual_key_mapping() {
  let keypad_enter = KeyboardKeypad::KeypadENTER.usage();
  let main_enter = KeyboardKeypad::KeyboardReturnEnter.usage();

  assert_eq!(keypad_enter.convert_key::<Vk>(), Some(Vk::Enter));
  assert_eq!(Vk::Enter.convert_key::<Usage>(), Some(main_enter));
}

#[test]
fn media_select_uses_the_consumer_control_selector() {
  let selector = Consumer::ALConsumerControlConfiguration.usage();

  assert_eq!(Vk::SelectMedia.convert_key::<Usage>().as_ref(), Some(&selector));
  assert_eq!(selector.convert_key::<Vk>(), Some(Vk::SelectMedia));
  assert_eq!(Consumer::MediaSelection.usage().convert_key::<Vk>(), None);
}
