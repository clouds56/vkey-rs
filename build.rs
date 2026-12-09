use cfg_aliases::cfg_aliases;

#[cfg(feature = "generating_convert")]
#[path = "src/convert/_build.rs"]
pub mod generate_rs;

fn main() {
  println!("cargo:rerun-if-changed=build.rs");
  println!("cargo:rerun-if-env-changed=CARGO_FEATURE_GENERATING_CONVERT");

  #[cfg(feature = "generating_convert")]
  generate_rs::main();

  cfg_aliases! {
    mirror_enigo: { feature = "mirror_enigo" },
    mirror_enigo_windows: { all(feature = "target_windows", feature = "mirror_enigo") },
    mirror_enigo_macos: { all(feature = "target_macos", feature = "mirror_enigo") },
    mirror_enigo_linux: { all(feature = "target_linux", feature = "mirror_enigo") },
    mirror_windows_vk: { feature = "mirror_windows_vk" },
    mirror_winput_vk: { feature = "mirror_winput_vk" },
    mirror_macos: { feature = "mirror_macos" },
    mirror_winit: { feature = "mirror_winit" },

    dep_enigo_03: { feature = "enigo_03" },
    dep_enigo_06: { feature = "enigo_06" },
    dep_bevy: { feature = "bevy" },
    dep_windows_061: { all(target_os = "windows", feature = "windows_061") },
    dep_windows_0101: { all(target_os = "windows", feature = "windows_0101") },
    dep_make1: { feature = "make1" },
    dep_macos_024: { all(target_os = "macos", feature = "macos_024") },
    dep_macos_025: { all(target_os = "macos", feature = "macos_025") },
    dep_macos: { any(dep_macos_024, dep_macos_025) },
    dep_linux: { all(target_os = "linux", feature = "linux") },
    dep_hut_03: { feature = "hut_03" },
    dep_hut_04: { feature = "hut_04" },
    dep_hut_05: { feature = "hut_05" },
    dep_hut_06: { feature = "hut_06" },
    dep_xkeysym: { feature = "xkeysym" },

    build_target_windows: { all(target_os = "windows") },
    build_target_macos: { all(target_os = "macos") },
    build_target_linux: { all(target_os = "linux") },

    for_windows: { all(feature = "target_windows") },
    for_macos: { all(feature = "target_macos") },
    for_linux: { all(feature = "target_linux") },
  }
}
