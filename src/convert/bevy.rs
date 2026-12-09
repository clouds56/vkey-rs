use super::{Convert, Converter};
use crate::{
  ConvertExt,
  deps::bevy::{KeyCode as BevyKeyCode, NativeKeyCode as BevyNativeKeyCode},
  mirror::winit::{KeyCode, NativeKeyCode, PhysicalKey},
};

impl Convert<BevyKeyCode, PhysicalKey> for Converter {
  fn convert(from: BevyKeyCode) -> Option<PhysicalKey> {
    if let BevyKeyCode::Unidentified(native) = from {
      return Some(PhysicalKey::Unidentified(match native {
        BevyNativeKeyCode::Unidentified => NativeKeyCode::Unidentified,
        BevyNativeKeyCode::Android(code) => NativeKeyCode::Android(code),
        BevyNativeKeyCode::MacOS(code) => NativeKeyCode::MacOS(code),
        BevyNativeKeyCode::Windows(code) => NativeKeyCode::Windows(code),
        BevyNativeKeyCode::Xkb(code) => NativeKeyCode::Xkb(code),
      }));
    }
    from.convert_key::<KeyCode>().map(PhysicalKey::Code)
  }
}

impl Convert<PhysicalKey, BevyKeyCode> for Converter {
  fn convert(from: PhysicalKey) -> Option<BevyKeyCode> {
    match from {
      PhysicalKey::Code(code) => code.convert_key(),
      PhysicalKey::Unidentified(native) => Some(BevyKeyCode::Unidentified(match native {
        NativeKeyCode::Unidentified => BevyNativeKeyCode::Unidentified,
        NativeKeyCode::Android(code) => BevyNativeKeyCode::Android(code),
        NativeKeyCode::MacOS(code) => BevyNativeKeyCode::MacOS(code),
        NativeKeyCode::Windows(code) => BevyNativeKeyCode::Windows(code),
        NativeKeyCode::Xkb(code) => BevyNativeKeyCode::Xkb(code),
      })),
    }
  }
}

#[test]
fn native_scan_codes_round_trip() {
  let scan_codes = [
    BevyNativeKeyCode::Unidentified,
    BevyNativeKeyCode::Android(42),
    BevyNativeKeyCode::MacOS(42),
    BevyNativeKeyCode::Windows(42),
    BevyNativeKeyCode::Xkb(42),
  ];
  for scan_code in scan_codes {
    let key = BevyKeyCode::Unidentified(scan_code);
    assert_eq!(key.convert_key::<KeyCode>(), None);
    let physical = key.convert_key::<PhysicalKey>().unwrap();
    assert!(matches!(physical, PhysicalKey::Unidentified(_)));
    assert_eq!(physical.convert_key::<BevyKeyCode>(), Some(key));
  }
}

#[test]
#[allow(deprecated)]
fn winit_modifier_names_preserve_bevy_key_identity() {
  assert_eq!(BevyKeyCode::SuperLeft.convert_key::<KeyCode>(), Some(KeyCode::MetaLeft));
  assert_eq!(BevyKeyCode::SuperRight.convert_key::<KeyCode>(), Some(KeyCode::MetaRight));
  assert_eq!(BevyKeyCode::Meta.convert_key::<KeyCode>(), Some(KeyCode::Super));
}
