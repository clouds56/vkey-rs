use super::{Convert, Converter};
use crate::{
  deps::bevy::{KeyCode as BevyKeyCode, NativeKeyCode as BevyNativeKeyCode},
  mirror::winit::{KeyCode, NativeKeyCode, PhysicalKey},
};

impl Convert<BevyKeyCode, PhysicalKey> for Converter {
  fn convert(from: BevyKeyCode) -> Option<PhysicalKey> {
    Some(from_bevy(from))
  }
}

impl Convert<PhysicalKey, BevyKeyCode> for Converter {
  fn convert(from: PhysicalKey) -> Option<BevyKeyCode> {
    to_bevy(from)
  }
}

impl Convert<BevyKeyCode, KeyCode> for Converter {
  fn convert(from: BevyKeyCode) -> Option<KeyCode> {
    match from_bevy(from) {
      PhysicalKey::Code(code) => Some(code),
      PhysicalKey::Unidentified(_) => None,
    }
  }
}

impl Convert<KeyCode, BevyKeyCode> for Converter {
  fn convert(from: KeyCode) -> Option<BevyKeyCode> {
    to_bevy(PhysicalKey::Code(from))
  }
}

macro_rules! map_keys {
  ($($same:ident,)+ ; $($vkey:ident => $bevy:ident),+ $(,)?) => {
    /// Translate a Bevy physical key, retaining any platform scan code.
    #[allow(deprecated, reason = "The legacy Super and Hyper keys are still representable")]
    const fn from_bevy(key: BevyKeyCode) -> PhysicalKey {
      match key {
        $(BevyKeyCode::$same => PhysicalKey::Code(KeyCode::$same),)+
        $(BevyKeyCode::$bevy => PhysicalKey::Code(KeyCode::$vkey),)+
        BevyKeyCode::Unidentified(native) => PhysicalKey::Unidentified(match native {
          BevyNativeKeyCode::Unidentified => NativeKeyCode::Unidentified,
          BevyNativeKeyCode::Android(code) => NativeKeyCode::Android(code),
          BevyNativeKeyCode::MacOS(code) => NativeKeyCode::MacOS(code),
          BevyNativeKeyCode::Windows(code) => NativeKeyCode::Windows(code),
          BevyNativeKeyCode::Xkb(code) => NativeKeyCode::Xkb(code),
        }),
      }
    }

    /// Translate a vkey physical key if the Bevy version supports it.
    #[allow(deprecated, reason = "The legacy Super and Hyper keys are still representable")]
    const fn to_bevy(key: PhysicalKey) -> Option<BevyKeyCode> {
      Some(match key {
        $(PhysicalKey::Code(KeyCode::$same) => BevyKeyCode::$same,)+
        $(PhysicalKey::Code(KeyCode::$vkey) => BevyKeyCode::$bevy,)+
        PhysicalKey::Unidentified(native) => BevyKeyCode::Unidentified(match native {
          NativeKeyCode::Unidentified => BevyNativeKeyCode::Unidentified,
          NativeKeyCode::Android(code) => BevyNativeKeyCode::Android(code),
          NativeKeyCode::MacOS(code) => BevyNativeKeyCode::MacOS(code),
          NativeKeyCode::Windows(code) => BevyNativeKeyCode::Windows(code),
          NativeKeyCode::Xkb(code) => BevyNativeKeyCode::Xkb(code),
        }),
        _ => return None,
      })
    }

    #[cfg(test)]
    #[test]
    fn physical_keys_round_trip() {
      use crate::ConvertExt;
      let named = [$(BevyKeyCode::$same,)+ $(BevyKeyCode::$bevy,)+];
      let native = [
        BevyNativeKeyCode::Unidentified,
        BevyNativeKeyCode::Android(42),
        BevyNativeKeyCode::MacOS(42),
        BevyNativeKeyCode::Windows(42),
        BevyNativeKeyCode::Xkb(42),
      ];
      for key in named.into_iter().chain(native.map(BevyKeyCode::Unidentified)) {
        let physical = key.convert_key::<PhysicalKey>().unwrap();
        assert_eq!(physical.convert_key::<BevyKeyCode>(), Some(key));
      }
      assert_eq!(from_bevy(BevyKeyCode::SuperLeft), PhysicalKey::Code(KeyCode::MetaLeft));
      assert_eq!(from_bevy(BevyKeyCode::SuperRight), PhysicalKey::Code(KeyCode::MetaRight));
      assert_eq!(BevyKeyCode::KeyW.convert_key::<KeyCode>(), Some(KeyCode::KeyW));
      assert_eq!(KeyCode::KeyW.convert_key::<BevyKeyCode>(), Some(BevyKeyCode::KeyW));
      assert_eq!(BevyKeyCode::Unidentified(BevyNativeKeyCode::Xkb(42)).convert_key::<KeyCode>(), None);
    }
  };
}

map_keys! {
  Backquote, Backslash, BracketLeft, BracketRight, Comma,
  Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
  Equal, IntlBackslash, IntlRo, IntlYen,
  KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM,
  KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
  Minus, Period, Quote, Semicolon, Slash,
  AltLeft, AltRight, Backspace, CapsLock, ContextMenu, ControlLeft, ControlRight, Enter,
  ShiftLeft, ShiftRight, Space, Tab, Convert, KanaMode, Lang1, Lang2, Lang3, Lang4, Lang5,
  NonConvert, Delete, End, Help, Home, Insert, PageDown, PageUp,
  ArrowDown, ArrowLeft, ArrowRight, ArrowUp, NumLock,
  Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8, Numpad9,
  NumpadAdd, NumpadBackspace, NumpadClear, NumpadClearEntry, NumpadComma, NumpadDecimal,
  NumpadDivide, NumpadEnter, NumpadEqual, NumpadHash, NumpadMemoryAdd, NumpadMemoryClear,
  NumpadMemoryRecall, NumpadMemoryStore, NumpadMemorySubtract, NumpadMultiply,
  NumpadParenLeft, NumpadParenRight, NumpadStar, NumpadSubtract,
  Escape, Fn, FnLock, PrintScreen, ScrollLock, Pause,
  BrowserBack, BrowserFavorites, BrowserForward, BrowserHome, BrowserRefresh, BrowserSearch,
  BrowserStop, Eject, LaunchApp1, LaunchApp2, LaunchMail, MediaPlayPause, MediaSelect, MediaStop,
  MediaTrackNext, MediaTrackPrevious, Power, Sleep, AudioVolumeDown, AudioVolumeMute,
  AudioVolumeUp, WakeUp, Hyper, Turbo, Abort, Resume, Suspend, Again, Copy, Cut, Find, Open,
  Paste, Props, Select, Undo, Hiragana, Katakana,
  F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18,
  F19, F20, F21, F22, F23, F24, F25, F26, F27, F28, F29, F30, F31, F32, F33, F34, F35,
  ; MetaLeft => SuperLeft, MetaRight => SuperRight, Super => Meta,
}
