#[cfg(dep_bevy)]
pub use bevy_input::keyboard as bevy;

#[cfg(dep_hut_03)]
pub use ::hut_03;
#[cfg(dep_hut_04)]
pub use ::hut_04;
#[cfg(dep_hut_05)]
pub use ::hut_05;
#[cfg(dep_hut_06)]
pub use ::hut_06;

#[cfg(dep_hut_06)]
pub use hut_06 as hut;
#[cfg(all(not(dep_hut_06), dep_hut_05))]
pub use hut_05 as hut;
#[cfg(all(not(any(dep_hut_06, dep_hut_05)), dep_hut_04))]
pub use hut_04 as hut;
#[cfg(all(not(any(dep_hut_06, dep_hut_05, dep_hut_04)), dep_hut_03))]
pub use hut_03 as hut;

#[cfg(dep_windows_061)]
pub use ::windows_061::Win32::UI::Input::KeyboardAndMouse as windows_061;
#[cfg(dep_windows_0101)]
pub use ::windows_0101::Win32::UI::Input::KeyboardAndMouse as windows_0101;
#[cfg(dep_windows_0101)]
pub use windows_0101 as windows;
#[cfg(all(not(dep_windows_0101), dep_windows_061))]
pub use windows_061 as windows;
#[cfg(any(dep_windows_061, dep_windows_0101))]
pub use windows::VIRTUAL_KEY;

#[cfg(dep_enigo_03)]
pub use ::enigo_03;
#[cfg(dep_enigo_06)]
pub use ::enigo_06;
#[cfg(dep_enigo_06)]
pub use enigo_06 as enigo;
#[cfg(all(not(dep_enigo_06), dep_enigo_03))]
pub use enigo_03 as enigo;
#[cfg(any(dep_enigo_03, dep_enigo_06))]
pub use enigo::Key as EnigoKey;

#[cfg(dep_macos_024)]
pub use core_graphics_024::event as macos_024;
#[cfg(dep_macos_025)]
pub use core_graphics_025::event as macos_025;
#[cfg(dep_macos_025)]
pub use macos_025 as macos;
#[cfg(all(not(dep_macos_025), dep_macos_024))]
pub use macos_024 as macos;

#[cfg(dep_xkeysym)]
pub use xkeysym;
