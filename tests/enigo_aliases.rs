#![cfg(all(feature = "mirror_enigo", feature = "mirror_macos", feature = "xkeysym"))]

use vkey::{
  ConvertExt,
  deps::xkeysym::Keysym,
  mirror::{enigo::Key, macos::KeyCode, macos_ext::{CGKeyCode, KeyCodeExt}},
};

#[test]
fn right_alt_prefers_the_alias_from_the_source_backend() {
  #[cfg(feature = "target_macos")]
  let from_cg = Key::ROption;
  #[cfg(all(not(feature = "target_macos"), feature = "target_windows"))]
  let from_cg = Key::RMenu;
  #[cfg(feature = "target_windows")]
  let from_keysym = Key::RMenu;
  #[cfg(all(not(feature = "target_windows"), feature = "target_macos"))]
  let from_keysym = Key::ROption;
  #[cfg(not(any(feature = "target_macos", feature = "target_windows")))]
  let (from_cg, from_keysym) = (Key::Alt, Key::Alt);

  assert_eq!(CGKeyCode::new(KeyCode::RIGHT_OPTION).convert_key::<Key>(), Some(from_cg));
  assert_eq!(Keysym::Alt_R.convert_key::<Key>(), Some(from_keysym));
}

#[test]
fn left_alt_aliases_preserve_the_explicit_menu_keysym() {
  assert_eq!(CGKeyCode::new(KeyCode::OPTION).convert_key::<Key>(), Some(Key::Option));
  assert_eq!(Keysym::Alt_L.convert_key::<Key>(), Some(Key::Alt));
  assert_eq!(Key::Option.convert_key::<Keysym>(), Some(Keysym::Alt_L));

  #[cfg(any(feature = "target_windows", feature = "target_linux"))]
  assert_eq!(Keysym::Menu.convert_key::<Key>(), Some(Key::LMenu));
  #[cfg(not(any(feature = "target_windows", feature = "target_linux")))]
  assert_eq!(Keysym::Menu.convert_key::<Key>(), None);
}

#[cfg(feature = "mirror_winput_vk")]
#[test]
fn context_menu_maps_to_the_x11_menu_keysym() {
  use vkey::mirror::winput::Vk;

  assert_eq!(Vk::Apps.convert_key::<Keysym>(), Some(Keysym::Menu));
}

#[cfg(all(feature = "mirror_winput_vk", any(feature = "target_linux", feature = "target_windows")))]
#[test]
fn system_request_prefers_the_source_backends_alias() {
  use vkey::mirror::winput::Vk;

  assert_eq!(Vk::Attn.convert_key::<Keysym>(), Some(Keysym::Sys_Req));
  #[cfg(feature = "target_linux")]
  assert_eq!(Keysym::Sys_Req.convert_key::<Key>(), Some(Key::SysReq));
  #[cfg(feature = "target_windows")]
  assert_eq!(Vk::Attn.convert_key::<Key>(), Some(Key::Attn));
  #[cfg(all(feature = "target_windows", not(feature = "target_linux")))]
  assert_eq!(Keysym::Sys_Req.convert_key::<Key>(), Some(Key::Attn));
  #[cfg(all(feature = "target_linux", not(feature = "target_windows")))]
  assert_eq!(Vk::Attn.convert_key::<Key>(), Some(Key::SysReq));
}

#[test]
fn shared_keysyms_use_explicit_enigo_priorities() {
  #[cfg(any(feature = "target_windows", feature = "target_linux"))]
  assert_eq!(Keysym::Print.convert_key::<Key>(), Some(Key::PrintScr));
  #[cfg(feature = "target_linux")]
  assert_eq!(Keysym::Mode_switch.convert_key::<Key>(), Some(Key::ScriptSwitch));
  #[cfg(all(feature = "target_windows", not(feature = "target_linux")))]
  assert_eq!(Keysym::Mode_switch.convert_key::<Key>(), Some(Key::ModeChange));
}

#[test]
fn keypad_enter_uses_the_unsided_enigo_return() {
  assert_eq!(Keysym::KP_Enter.convert_key::<Key>(), Some(Key::Return));
  assert_eq!(CGKeyCode::from(KeyCodeExt::kVK_ANSI_KeypadEnter).convert_key::<Key>(), Some(Key::Return));
  assert_eq!(Key::Return.convert_key::<Keysym>(), Some(Keysym::Return));
  assert_eq!(Key::Return.convert_key::<CGKeyCode>(), Some(CGKeyCode::new(KeyCode::RETURN)));
}

#[test]
fn enigo_mirror_exposes_cross_platform_keypad_keys() {
  assert_eq!(Keysym::KP_0.convert_key::<Key>(), Some(Key::Numpad0));
  assert_eq!(Key::Divide.convert_key::<Keysym>(), Some(Keysym::KP_Divide));
}

#[cfg(feature = "target_windows")]
#[test]
#[allow(deprecated)]
fn windows_aliases_inherit_the_group_keysym() {
  assert_eq!(Key::Hangeul.convert_key::<Keysym>(), Some(Keysym::Hangul));
  assert_eq!(Keysym::Hangul.convert_key::<Key>(), Some(Key::Hangul));
  assert_eq!(Key::Snapshot.convert_key::<Keysym>(), Some(Keysym::Print));
  assert_eq!(Keysym::Print.convert_key::<Key>(), Some(Key::PrintScr));
}

#[cfg(all(feature = "target_linux", feature = "mirror_winput_vk"))]
#[test]
fn script_switch_inherits_the_group_virtual_key() {
  use vkey::mirror::winput::Vk;

  assert_eq!(Key::ScriptSwitch.convert_key::<Vk>(), Some(Vk::ModeChange));
  assert_eq!(Vk::ModeChange.convert_key::<Key>(), Some(Key::ModeChange));
}

#[cfg(all(feature = "enigo_03", feature = "enigo_06"))]
#[test]
fn enigo_versions_can_convert_in_the_same_build() {
  use vkey::deps::{EnigoKey, enigo_03, enigo_06};

  let old = Keysym::Return.convert_key::<enigo_03::Key>().unwrap();
  let new: enigo_06::Key = Keysym::Return.convert_key::<EnigoKey>().unwrap();

  assert_eq!(old.convert_key::<Keysym>(), Some(Keysym::Return));
  assert_eq!(new.convert_key::<Keysym>(), Some(Keysym::Return));

  assert_eq!(Keysym::KP_0.convert_key::<enigo_06::Key>(), Some(enigo_06::Key::Numpad0));
  assert_eq!(enigo_06::Key::Divide.convert_key::<Keysym>(), Some(Keysym::KP_Divide));
  #[cfg(target_os = "windows")]
  assert_eq!(Keysym::KP_0.convert_key::<enigo_03::Key>(), Some(enigo_03::Key::Numpad0));
  #[cfg(not(target_os = "windows"))]
  assert_eq!(Keysym::KP_0.convert_key::<enigo_03::Key>(), None);
}

#[cfg(all(target_os = "macos", feature = "macos_024", feature = "macos_025"))]
#[test]
fn core_graphics_versions_share_the_keycode_wrapper() {
  use vkey::deps::{macos, macos_024, macos_025};

  let _: macos_025::KeyCode = macos::KeyCode;
  let old = CGKeyCode::new(macos_024::KeyCode::RETURN);
  let new = CGKeyCode::new(macos::KeyCode::RETURN);

  assert_eq!(old.convert_key::<Key>(), Some(Key::Return));
  assert_eq!(new.convert_key::<Key>(), Some(Key::Return));
}
