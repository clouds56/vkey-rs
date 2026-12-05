#![cfg(all(feature = "mirror_winput_vk", feature = "xkeysym"))]

use vkey::{ConvertExt, mirror::winput::Vk, numeric::AsCodeExt};
use xkeysym::Keysym;

#[test]
fn browser_launch_and_sleep_keys_convert_to_xkeysyms() {
  for (key, symbol) in [
    (Vk::BrowserBack, Keysym::XF86_Back),
    (Vk::BrowserForward, Keysym::XF86_Forward),
    (Vk::BrowserRefresh, Keysym::XF86_Refresh),
    (Vk::BrowserStop, Keysym::XF86_Stop),
    (Vk::BrowserSearch, Keysym::XF86_Search),
    (Vk::BrowserHome, Keysym::XF86_HomePage),
    (Vk::BrowserFavorites, Keysym::XF86_Favorites),
    (Vk::StartMail, Keysym::XF86_Mail),
    (Vk::SelectMedia, Keysym::XF86_AudioMedia),
    (Vk::StartApp1, Keysym::XF86_Launch1),
    (Vk::StartApp2, Keysym::XF86_Launch2),
    (Vk::Sleep, Keysym::XF86_Sleep),
  ] {
    assert_eq!(key.convert_key::<Keysym>(), Some(symbol), "{key:?}");
    assert_eq!(Keysym::from_code(symbol.raw()), Some(symbol));
    assert_eq!(symbol.as_code(), symbol.raw());
  }
}
