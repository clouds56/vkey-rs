// This file is auto-generated. Do not edit manually.
#![allow(unused_imports)]

mod generated_hut_to_winput {
  #[cfg(all(dep_hut_04, mirror_winput_vk))]
  mod dep_to_mirror_1_1 {
    use crate::deps::hut_04::{AsUsage, Button, Consumer, GenericDesktop, KeyboardKeypad, TelephonyDevice, Usage};
    use crate::mirror::winput::Vk;
    include!("generated.HUT_to_Winput.rs");
  }

  #[cfg(all(dep_hut_03, mirror_winput_vk))]
  mod dep_to_mirror_2_1 {
    use crate::deps::hut_03::{AsUsage, Button, Consumer, GenericDesktop, KeyboardKeypad, TelephonyDevice, Usage};
    use crate::mirror::winput::Vk;
    include!("generated.HUT_to_Winput.rs");
  }

  #[cfg(all(dep_hut_06, mirror_winput_vk))]
  mod dep_to_mirror_3_1 {
    use crate::deps::hut_06::{AsUsage, Button, Consumer, GenericDesktop, KeyboardKeypad, TelephonyDevice, Usage};
    use crate::mirror::winput::Vk;
    include!("generated.HUT_to_Winput.rs");
  }

  #[cfg(all(dep_hut_05, mirror_winput_vk))]
  mod dep_to_mirror_4_1 {
    use crate::deps::hut_05::{AsUsage, Button, Consumer, GenericDesktop, KeyboardKeypad, TelephonyDevice, Usage};
    use crate::mirror::winput::Vk;
    include!("generated.HUT_to_Winput.rs");
  }
}

mod generated_winput_to_hut {
  #[cfg(all(mirror_winput_vk, dep_hut_04))]
  mod mirror_to_dep_1_1 {
    use crate::mirror::winput::Vk;
    use crate::deps::hut_04::{AsUsage, Button, Consumer, GenericDesktop, KeyboardKeypad, TelephonyDevice, Usage};
    include!("generated.Winput_to_HUT.rs");
  }

  #[cfg(all(mirror_winput_vk, dep_hut_03))]
  mod mirror_to_dep_1_2 {
    use crate::mirror::winput::Vk;
    use crate::deps::hut_03::{AsUsage, Button, Consumer, GenericDesktop, KeyboardKeypad, TelephonyDevice, Usage};
    include!("generated.Winput_to_HUT.rs");
  }

  #[cfg(all(mirror_winput_vk, dep_hut_06))]
  mod mirror_to_dep_1_3 {
    use crate::mirror::winput::Vk;
    use crate::deps::hut_06::{AsUsage, Button, Consumer, GenericDesktop, KeyboardKeypad, TelephonyDevice, Usage};
    include!("generated.Winput_to_HUT.rs");
  }

  #[cfg(all(mirror_winput_vk, dep_hut_05))]
  mod mirror_to_dep_1_4 {
    use crate::mirror::winput::Vk;
    use crate::deps::hut_05::{AsUsage, Button, Consumer, GenericDesktop, KeyboardKeypad, TelephonyDevice, Usage};
    include!("generated.Winput_to_HUT.rs");
  }
}

mod generated_winput_to_enigomirror {
  #[cfg(all(mirror_winput_vk, mirror_enigo))]
  mod mirror_to_mirror_1_1 {
    use crate::mirror::winput::Vk;
    use crate::mirror::enigo::Key as Enigo;
    include!("generated.Winput_to_EnigoMirror.rs");
  }
}

mod generated_winput_to_enigodep {
  #[cfg(all(mirror_winput_vk, dep_enigo_03))]
  mod mirror_to_dep_1_1 {
    use crate::mirror::winput::Vk;
    use crate::deps::enigo_03::Key as Enigo;
    include!("generated.Winput_to_EnigoDep.enigo-0.3.0.rs");
  }

  #[cfg(all(mirror_winput_vk, dep_enigo_06))]
  mod mirror_to_dep_1_2 {
    use crate::mirror::winput::Vk;
    use crate::deps::enigo_06::Key as Enigo;
    include!("generated.Winput_to_EnigoDep.rs");
  }
}

mod generated_winput_to_cg {
  #[cfg(all(mirror_winput_vk, any(dep_macos, mirror_macos)))]
  mod mirror_to_mirror_1_1 {
    use crate::mirror::winput::Vk;
    #[cfg(dep_macos)]
    use crate::deps::macos::KeyCode;
    #[cfg(not(dep_macos))]
    #[cfg(mirror_macos)]
    use crate::mirror::macos::KeyCode;
    use crate::mirror::macos_ext::{CGKeyCode, KeyCodeExt};
    include!("generated.Winput_to_CG.rs");
  }
}

mod generated_winput_to_keysym {
  #[cfg(all(mirror_winput_vk, dep_xkeysym))]
  mod mirror_to_dep_1_1 {
    use crate::mirror::winput::Vk;
    use crate::deps::xkeysym::Keysym;
    include!("generated.Winput_to_Keysym.rs");
  }
}

mod generated_winput_to_winscan {
  #[cfg(all(mirror_winput_vk, dep_make1))]
  mod mirror_to_dep_1_1 {
    use crate::mirror::winput::Vk;
    use crate::mirror::make1::Make1Code;
    include!("generated.Winput_to_WinScan.rs");
  }
}

mod generated_winvk_to_winscan {
  #[cfg(all(mirror_windows_vk, dep_make1))]
  mod mirror_to_dep_1_1 {
    use crate::mirror::windows::{self as keys, VIRTUAL_KEY};
    use crate::mirror::make1::Make1Code;
    include!("generated.WinVk_to_WinScan.rs");
  }
  #[cfg(all(dep_windows_061, dep_make1))]
  mod dep_to_dep_1_1 {
    use crate::deps::windows_061::{self as keys, VIRTUAL_KEY};
    use crate::mirror::make1::Make1Code;
    include!("generated.WinVk_to_WinScan.rs");
  }

  #[cfg(all(dep_windows_0101, dep_make1))]
  mod dep_to_dep_2_1 {
    use crate::deps::windows_0101::{self as keys, VIRTUAL_KEY};
    use crate::mirror::make1::Make1Code;
    include!("generated.WinVk_to_WinScan.rs");
  }
}

mod generated_enigomirror_to_winput {
  #[cfg(all(mirror_enigo, mirror_winput_vk))]
  mod mirror_to_mirror_1_1 {
    use crate::mirror::enigo::Key as Enigo;
    use crate::mirror::winput::Vk;
    include!("generated.EnigoMirror_to_Winput.rs");
  }
}

mod generated_enigodep_to_winput {
  #[cfg(all(dep_enigo_03, mirror_winput_vk))]
  mod dep_to_mirror_1_1 {
    use crate::deps::enigo_03::Key as Enigo;
    use crate::mirror::winput::Vk;
    include!("generated.EnigoDep_to_Winput.enigo-0.3.0.rs");
  }

  #[cfg(all(dep_enigo_06, mirror_winput_vk))]
  mod dep_to_mirror_2_1 {
    use crate::deps::enigo_06::Key as Enigo;
    use crate::mirror::winput::Vk;
    include!("generated.EnigoDep_to_Winput.rs");
  }
}

mod generated_enigomirror_to_winvk {
  #[cfg(all(mirror_enigo, mirror_windows_vk))]
  mod mirror_to_mirror_1_1 {
    use crate::mirror::enigo::Key as Enigo;
    use crate::mirror::windows::{self as keys, VIRTUAL_KEY};
    include!("generated.EnigoMirror_to_WinVk.rs");
  }
  #[cfg(all(mirror_enigo, dep_windows_061))]
  mod mirror_to_dep_1_1 {
    use crate::mirror::enigo::Key as Enigo;
    use crate::deps::windows_061::{self as keys, VIRTUAL_KEY};
    include!("generated.EnigoMirror_to_WinVk.rs");
  }

  #[cfg(all(mirror_enigo, dep_windows_0101))]
  mod mirror_to_dep_1_2 {
    use crate::mirror::enigo::Key as Enigo;
    use crate::deps::windows_0101::{self as keys, VIRTUAL_KEY};
    include!("generated.EnigoMirror_to_WinVk.rs");
  }
}

mod generated_enigodep_to_winvk {
  #[cfg(all(dep_enigo_03, mirror_windows_vk))]
  mod dep_to_mirror_1_1 {
    use crate::deps::enigo_03::Key as Enigo;
    use crate::mirror::windows::{self as keys, VIRTUAL_KEY};
    include!("generated.EnigoDep_to_WinVk.enigo-0.3.0.rs");
  }

  #[cfg(all(dep_enigo_06, mirror_windows_vk))]
  mod dep_to_mirror_2_1 {
    use crate::deps::enigo_06::Key as Enigo;
    use crate::mirror::windows::{self as keys, VIRTUAL_KEY};
    include!("generated.EnigoDep_to_WinVk.rs");
  }
  #[cfg(all(dep_enigo_03, dep_windows_061))]
  mod dep_to_dep_1_1 {
    use crate::deps::enigo_03::Key as Enigo;
    use crate::deps::windows_061::{self as keys, VIRTUAL_KEY};
    include!("generated.EnigoDep_to_WinVk.enigo-0.3.0.rs");
  }

  #[cfg(all(dep_enigo_03, dep_windows_0101))]
  mod dep_to_dep_1_2 {
    use crate::deps::enigo_03::Key as Enigo;
    use crate::deps::windows_0101::{self as keys, VIRTUAL_KEY};
    include!("generated.EnigoDep_to_WinVk.enigo-0.3.0.rs");
  }

  #[cfg(all(dep_enigo_06, dep_windows_061))]
  mod dep_to_dep_2_1 {
    use crate::deps::enigo_06::Key as Enigo;
    use crate::deps::windows_061::{self as keys, VIRTUAL_KEY};
    include!("generated.EnigoDep_to_WinVk.rs");
  }

  #[cfg(all(dep_enigo_06, dep_windows_0101))]
  mod dep_to_dep_2_2 {
    use crate::deps::enigo_06::Key as Enigo;
    use crate::deps::windows_0101::{self as keys, VIRTUAL_KEY};
    include!("generated.EnigoDep_to_WinVk.rs");
  }
}

mod generated_enigomirror_to_keysym {
  #[cfg(all(mirror_enigo, dep_xkeysym))]
  mod mirror_to_dep_1_1 {
    use crate::mirror::enigo::Key as Enigo;
    use crate::deps::xkeysym::Keysym;
    include!("generated.EnigoMirror_to_Keysym.rs");
  }
}

mod generated_enigodep_to_keysym {
  #[cfg(all(dep_enigo_03, dep_xkeysym))]
  mod dep_to_dep_1_1 {
    use crate::deps::enigo_03::Key as Enigo;
    use crate::deps::xkeysym::Keysym;
    include!("generated.EnigoDep_to_Keysym.enigo-0.3.0.rs");
  }

  #[cfg(all(dep_enigo_06, dep_xkeysym))]
  mod dep_to_dep_2_1 {
    use crate::deps::enigo_06::Key as Enigo;
    use crate::deps::xkeysym::Keysym;
    include!("generated.EnigoDep_to_Keysym.rs");
  }
}

mod generated_enigomirror_to_cg {
  #[cfg(all(mirror_enigo, any(dep_macos, mirror_macos)))]
  mod mirror_to_mirror_1_1 {
    use crate::mirror::enigo::Key as Enigo;
    #[cfg(dep_macos)]
    use crate::deps::macos::KeyCode;
    #[cfg(not(dep_macos))]
    #[cfg(mirror_macos)]
    use crate::mirror::macos::KeyCode;
    use crate::mirror::macos_ext::{CGKeyCode, KeyCodeExt};
    include!("generated.EnigoMirror_to_CG.rs");
  }
}

mod generated_enigodep_to_cg {
  #[cfg(all(dep_enigo_03, any(dep_macos, mirror_macos)))]
  mod dep_to_mirror_1_1 {
    use crate::deps::enigo_03::Key as Enigo;
    #[cfg(dep_macos)]
    use crate::deps::macos::KeyCode;
    #[cfg(not(dep_macos))]
    #[cfg(mirror_macos)]
    use crate::mirror::macos::KeyCode;
    use crate::mirror::macos_ext::{CGKeyCode, KeyCodeExt};
    include!("generated.EnigoDep_to_CG.enigo-0.3.0.rs");
  }

  #[cfg(all(dep_enigo_06, any(dep_macos, mirror_macos)))]
  mod dep_to_mirror_2_1 {
    use crate::deps::enigo_06::Key as Enigo;
    #[cfg(dep_macos)]
    use crate::deps::macos::KeyCode;
    #[cfg(not(dep_macos))]
    #[cfg(mirror_macos)]
    use crate::mirror::macos::KeyCode;
    use crate::mirror::macos_ext::{CGKeyCode, KeyCodeExt};
    include!("generated.EnigoDep_to_CG.rs");
  }
}

mod generated_keysym_to_enigomirror {
  #[cfg(all(dep_xkeysym, mirror_enigo))]
  mod dep_to_mirror_1_1 {
    use crate::deps::xkeysym::Keysym;
    use crate::mirror::enigo::Key as Enigo;
    include!("generated.Keysym_to_EnigoMirror.rs");
  }
}

mod generated_keysym_to_enigodep {
  #[cfg(all(dep_xkeysym, dep_enigo_03))]
  mod dep_to_dep_1_1 {
    use crate::deps::xkeysym::Keysym;
    use crate::deps::enigo_03::Key as Enigo;
    include!("generated.Keysym_to_EnigoDep.enigo-0.3.0.rs");
  }

  #[cfg(all(dep_xkeysym, dep_enigo_06))]
  mod dep_to_dep_1_2 {
    use crate::deps::xkeysym::Keysym;
    use crate::deps::enigo_06::Key as Enigo;
    include!("generated.Keysym_to_EnigoDep.rs");
  }
}

mod generated_cg_to_enigomirror {
  #[cfg(all(any(dep_macos, mirror_macos), mirror_enigo))]
  mod mirror_to_mirror_1_1 {
    #[cfg(dep_macos)]
    use crate::deps::macos::KeyCode;
    #[cfg(not(dep_macos))]
    #[cfg(mirror_macos)]
    use crate::mirror::macos::KeyCode;
    use crate::mirror::macos_ext::{CGKeyCode, KeyCodeExt};
    use crate::mirror::enigo::Key as Enigo;
    include!("generated.CG_to_EnigoMirror.rs");
  }
}

mod generated_cg_to_enigodep {
  #[cfg(all(any(dep_macos, mirror_macos), dep_enigo_03))]
  mod mirror_to_dep_1_1 {
    #[cfg(dep_macos)]
    use crate::deps::macos::KeyCode;
    #[cfg(not(dep_macos))]
    #[cfg(mirror_macos)]
    use crate::mirror::macos::KeyCode;
    use crate::mirror::macos_ext::{CGKeyCode, KeyCodeExt};
    use crate::deps::enigo_03::Key as Enigo;
    include!("generated.CG_to_EnigoDep.enigo-0.3.0.rs");
  }

  #[cfg(all(any(dep_macos, mirror_macos), dep_enigo_06))]
  mod mirror_to_dep_1_2 {
    #[cfg(dep_macos)]
    use crate::deps::macos::KeyCode;
    #[cfg(not(dep_macos))]
    #[cfg(mirror_macos)]
    use crate::mirror::macos::KeyCode;
    use crate::mirror::macos_ext::{CGKeyCode, KeyCodeExt};
    use crate::deps::enigo_06::Key as Enigo;
    include!("generated.CG_to_EnigoDep.rs");
  }
}

mod generated_bevy_to_winit {
  #[cfg(all(dep_bevy, mirror_winit))]
  mod dep_to_mirror_1_1 {
    use crate::deps::bevy::KeyCode as BevyKeyCode;
    use crate::mirror::winit::KeyCode as WinitKeyCode;
    include!("generated.Bevy_to_Winit.rs");
  }
}

mod generated_winit_to_bevy {
  #[cfg(all(mirror_winit, dep_bevy))]
  mod mirror_to_dep_1_1 {
    use crate::mirror::winit::KeyCode as WinitKeyCode;
    use crate::deps::bevy::KeyCode as BevyKeyCode;
    include!("generated.Winit_to_Bevy.rs");
  }
}

