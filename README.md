# VKey
[![Crates.io Version](https://img.shields.io/crates/v/vkey)](https://crates.io/crates/vkey)
[![docsrs](https://img.shields.io/docsrs/vkey)](https://docs.rs/vkey/latest/vkey/)
[![Actions](https://github.com/clouds56/vkey-rs/actions/workflows/rust.yml/badge.svg)](https://github.com/clouds56/vkey-rs/actions/workflows/rust.yml)

This crates only contains various types of virtual keycodes, and conversions between them.

This crate is under heavy development, and subject to breaking changes.

- [x] [`winput::Vk`](https://docs.rs/winput/latest/winput/enum.Vk.html) from [`winput`](https://github.com/gymore-io/winput)
- [x] [`VIRTUAL_KEY`](https://microsoft.github.io/windows-docs-rs/doc/windows/Win32/UI/Input/KeyboardAndMouse/struct.VIRTUAL_KEY.html) from [`windows`](https://github.com/microsoft/windows-rs) (or [mirrored](https://docs.rs/vkey/latest/vkey/mirror/winput/enum.Vk.html))
- [x] Wrapped [`Make1Scan`](https://docs.rs/vkey/latest/vkey/mirror/make1/struct.Make1Code.html) for [`MapVirtualKeyW`](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-mapvirtualkeyw)
- [x] [`enigo::Key`](https://docs.rs/enigo/latest/enigo/enum.Key.html) from [`enigo`](https://github.com/enigo-rs/enigo)
- [x] [`core_graphics::event::KeyCode`](https://docs.rs/core-graphics/0.24.0/core_graphics/event/struct.KeyCode.html) from [macos](https://github.com/servo/core-foundation-rs) (or [wrapped](https://docs.rs/vkey/latest/vkey/mirror/macos_ext/struct.CGKeyCode.html))
- [x] [`Usage`](https://docs.rs/hut/latest/hut/enum.Usage.html) from [`hut`](https://github.com/hidutils/hut) (both hut_03 and hut_04 supported)
- [ ] [`winit::KeyCode`](https://docs.rs/winit/latest/winit/keyboard/enum.KeyCode.html) from [`winit`](https://github.com/rust-windowing/winit) (only definitions)
    * TODO: support for `winit::NamedKey`, `winit::NativeKey`, `winit::NativeKeyCode` and `winit::PhysicalKey`
- [x] [`bevy_input::keyboard::KeyCode`](https://docs.rs/bevy_input/0.20/bevy_input/keyboard/enum.KeyCode.html) from Bevy 0.20 with the optional `bevy` feature.
- [x] [`xkeysym::Keysym`](https://docs.rs/xkeysym/0.2.1/xkeysym/struct.Keysym.html) from [`xkeysym`](https://github.com/rust-windowing/xkeysym)
    * TODO: support for `xkeysym::KeyCode`

Following conditions are considered as BUG:
* If any type cannot be accessed from any platform.
* if any type could not be converted to another type.
* if any "mirror" type is not synced with "dep" type.

## Bevy

Enable the `bevy` feature to convert physical keyboard codes between Bevy 0.20 and the Winit types in `vkey::mirror::winit`. Named keys use the mappings generated from `src/convert/convert.csv`. Use `PhysicalKey` to retain native scan codes for unidentified keys.

```rust
use vkey::{ConvertExt, deps::bevy::KeyCode as BevyKeyCode, mirror::winit::PhysicalKey};

let physical: PhysicalKey = BevyKeyCode::KeyW.convert_key().unwrap();
assert_eq!(physical.convert_key::<BevyKeyCode>(), Some(BevyKeyCode::KeyW));
```

### Maintaining the conversion table

Reuse an existing row when its platform codes identify the same key. Match by HID usage or a verified platform scan code where possible. Enigo variants can describe a logical key, so compare their platform mappings before using a matching name. A cell ending in `*` can be a conversion destination and is skipped as a source.

Regenerate the Rust files with `cargo check --no-default-features --features generating_convert`. The numeric caches used by `scripts/rust_gen_convert.py` are reference snapshots. Windows scan codes in that cache come from virtual-key lookups, which can collapse physical distinctions.

| Keys | Row choice |
| --- | --- |
| `AltLeft` and `ContextMenu` | Left Alt uses the row with `Alt_L`. Enigo's Linux `LMenu` sends `Menu`, the context-menu keysym. |
| `Enter` and `NumpadEnter` | Windows shares `VK_RETURN`. The keypad uses scan `E01C`, HID `07:58`, and `KP_Enter`. The shared virtual key keeps main Enter as its canonical mapping. |
| `NumpadClear`, `NumLock`, and `NumpadMultiply` | Keypad `C`/`AC` uses `07:D8`, and keyboard keypad multiply uses `07:55`. The Apple keypad key labelled Clear uses `NumLock`. The phone `NumpadStar` and `NumpadHash` use Telephony usages `0B:BA` and `0B:BB`. |
| `Lang1`–`Lang5` | The Korean layout matches Enigo `Hangul` and `Hanja` for `Lang1` and `Lang2`. The Japanese `Lang3`–`Lang5` have their own HID usages. The Windows `0076` scan already denotes `F24`. |
| `MediaSelect` | The button uses `0C:0183` and scan `E06D`. `0C:0087` identifies the Media Selection collection. |
| `Copy`, `Cut`, `Paste`, and `Props` | These are dedicated editing keys. Enigo's OEM Copy command and Windows `VK_CRSEL` are separate table entries. |
| `F25`–`F35` | XKB defines keysyms and the Winit and Bevy enums have these names. USB Keyboard/Keypad assigns function-key usages through `F24`, so these rows use `na!(HUT)`. |

The legacy `Super`, `Hyper`, `Turbo`, `Resume`, and `Suspend` cases, and the separately named `Hiragana` and `Katakana` cases, have Winit/Bevy entries. Give them other platform codes only when an implementation identifies those variants separately. [W3C physical key definitions](https://www.w3.org/TR/uievents-code/) · [USB HID usages](https://usb.org/hid) · [Windows scan codes](https://learn.microsoft.com/en-us/windows/win32/inputdev/about-keyboard-input)

# Limitations
we would also like to add conversion between "mirror" types and "dep" types.
