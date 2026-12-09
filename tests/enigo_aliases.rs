#![cfg(all(feature = "mirror_enigo", feature = "mirror_macos", feature = "xkeysym"))]

use vkey::{
  ConvertExt,
  deps::xkeysym::Keysym,
  mirror::{enigo::Key, macos::KeyCode, macos_ext::CGKeyCode},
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

#[test]
fn shared_keysyms_use_explicit_enigo_priorities() {
  #[cfg(any(feature = "target_windows", feature = "target_linux"))]
  assert_eq!(Keysym::Print.convert_key::<Key>(), Some(Key::PrintScr));
  #[cfg(feature = "target_linux")]
  assert_eq!(Keysym::Mode_switch.convert_key::<Key>(), Some(Key::ScriptSwitch));
  #[cfg(all(feature = "target_windows", not(feature = "target_linux")))]
  assert_eq!(Keysym::Mode_switch.convert_key::<Key>(), Some(Key::ModeChange));
}
