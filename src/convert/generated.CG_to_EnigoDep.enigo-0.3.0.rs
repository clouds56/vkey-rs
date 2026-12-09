// This file is auto-generated. Do not edit manually.


pub fn cgkeycode_to_enigo(value: CGKeyCode) -> Option<Enigo> {
  let result = match value {
    k if k == CGKeyCode( KeyCode::OPTION                     ) => Enigo::Option        ,
    #[cfg(target_os = "macos")]
    k if k == CGKeyCode( KeyCode::RIGHT_OPTION               ) => Enigo::ROption       ,
    k if k == CGKeyCode( KeyCode::CAPS_LOCK                  ) => Enigo::CapsLock      ,
    k if k == CGKeyCode( KeyCode::CONTROL                    ) => Enigo::Control       ,
    k if k == CGKeyCode( KeyCode::RIGHT_CONTROL              ) => Enigo::RControl      ,
    k if k == CGKeyCode( KeyCode::COMMAND                    ) => Enigo::Meta          ,
    #[cfg(target_os = "macos")]
    k if k == CGKeyCode( KeyCode::RIGHT_COMMAND              ) => Enigo::RCommand      ,
    k if k == CGKeyCode( KeyCode::SHIFT                      ) => Enigo::Shift         ,
    k if k == CGKeyCode( KeyCode::RIGHT_SHIFT                ) => Enigo::RShift        ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Grave          ) => Enigo::OEM3          ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Backslash      ) => Enigo::OEM5          ,
    k if k == CGKeyCode( KeyCode::DELETE                     ) => Enigo::Backspace     ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_LeftBracket    ) => Enigo::OEM4          ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_RightBracket   ) => Enigo::OEM6          ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Comma          ) => Enigo::OEMComma      ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_0              ) => Enigo::Num0          ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_1              ) => Enigo::Num1          ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_2              ) => Enigo::Num2          ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_3              ) => Enigo::Num3          ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_4              ) => Enigo::Num4          ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_5              ) => Enigo::Num5          ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_6              ) => Enigo::Num6          ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_7              ) => Enigo::Num7          ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_8              ) => Enigo::Num8          ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_9              ) => Enigo::Num9          ,
    k if k == CGKeyCode( KeyCode::RETURN                     ) => Enigo::Return        ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Equal          ) => Enigo::OEMPlus       ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( CGKeyCode(0x5E).0                   ) => Enigo::AbntC1        ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_A              ) => Enigo::A             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_B              ) => Enigo::B             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_C              ) => Enigo::C             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_D              ) => Enigo::D             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_E              ) => Enigo::E             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_F              ) => Enigo::F             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_G              ) => Enigo::G             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_H              ) => Enigo::H             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_I              ) => Enigo::I             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_J              ) => Enigo::J             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_K              ) => Enigo::K             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_L              ) => Enigo::L             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_M              ) => Enigo::M             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_N              ) => Enigo::N             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_O              ) => Enigo::O             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_P              ) => Enigo::P             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Q              ) => Enigo::Q             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_R              ) => Enigo::R             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_S              ) => Enigo::S             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_T              ) => Enigo::T             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_U              ) => Enigo::U             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_V              ) => Enigo::V             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_W              ) => Enigo::W             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_X              ) => Enigo::X             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Y              ) => Enigo::Y             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Z              ) => Enigo::Z             ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Minus          ) => Enigo::OEMMinus      ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Period         ) => Enigo::OEMPeriod     ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Quote          ) => Enigo::OEM7          ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Semicolon      ) => Enigo::OEM1          ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Slash          ) => Enigo::OEM2          ,
    k if k == CGKeyCode( KeyCode::SPACE                      ) => Enigo::Space         ,
    k if k == CGKeyCode( KeyCode::TAB                        ) => Enigo::Tab           ,
    k if k == CGKeyCode( KeyCode::DOWN_ARROW                 ) => Enigo::DownArrow     ,
    k if k == CGKeyCode( KeyCode::LEFT_ARROW                 ) => Enigo::LeftArrow     ,
    k if k == CGKeyCode( KeyCode::RIGHT_ARROW                ) => Enigo::RightArrow    ,
    k if k == CGKeyCode( KeyCode::UP_ARROW                   ) => Enigo::UpArrow       ,
    k if k == CGKeyCode( KeyCode::FORWARD_DELETE             ) => Enigo::Delete        ,
    k if k == CGKeyCode( KeyCode::END                        ) => Enigo::End           ,
    k if k == CGKeyCode( KeyCode::ESCAPE                     ) => Enigo::Escape        ,
    k if k == CGKeyCode( KeyCode::HOME                       ) => Enigo::Home          ,
    k if k == CGKeyCode( KeyCode::PAGE_DOWN                  ) => Enigo::PageDown      ,
    k if k == CGKeyCode( KeyCode::PAGE_UP                    ) => Enigo::PageUp        ,
    k if k == CGKeyCode( KeyCode::F1                         ) => Enigo::F1            ,
    k if k == CGKeyCode( KeyCode::F10                        ) => Enigo::F10           ,
    k if k == CGKeyCode( KeyCode::F11                        ) => Enigo::F11           ,
    k if k == CGKeyCode( KeyCode::F12                        ) => Enigo::F12           ,
    k if k == CGKeyCode( KeyCode::F13                        ) => Enigo::F13           ,
    k if k == CGKeyCode( KeyCode::F14                        ) => Enigo::F14           ,
    k if k == CGKeyCode( KeyCode::F15                        ) => Enigo::F15           ,
    k if k == CGKeyCode( KeyCode::F16                        ) => Enigo::F16           ,
    k if k == CGKeyCode( KeyCode::F17                        ) => Enigo::F17           ,
    k if k == CGKeyCode( KeyCode::F18                        ) => Enigo::F18           ,
    k if k == CGKeyCode( KeyCode::F19                        ) => Enigo::F19           ,
    k if k == CGKeyCode( KeyCode::F2                         ) => Enigo::F2            ,
    k if k == CGKeyCode( KeyCode::F20                        ) => Enigo::F20           ,
    k if k == CGKeyCode( KeyCode::F3                         ) => Enigo::F3            ,
    k if k == CGKeyCode( KeyCode::F4                         ) => Enigo::F4            ,
    k if k == CGKeyCode( KeyCode::F5                         ) => Enigo::F5            ,
    k if k == CGKeyCode( KeyCode::F6                         ) => Enigo::F6            ,
    k if k == CGKeyCode( KeyCode::F7                         ) => Enigo::F7            ,
    k if k == CGKeyCode( KeyCode::F8                         ) => Enigo::F8            ,
    k if k == CGKeyCode( KeyCode::F9                         ) => Enigo::F9            ,
    #[cfg(target_os = "macos")]
    k if k == CGKeyCode( KeyCode::FUNCTION                   ) => Enigo::Function      ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_KeypadClear    ) => Enigo::Numlock       ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Keypad0        ) => Enigo::Numpad0       ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Keypad1        ) => Enigo::Numpad1       ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Keypad2        ) => Enigo::Numpad2       ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Keypad3        ) => Enigo::Numpad3       ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Keypad4        ) => Enigo::Numpad4       ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Keypad5        ) => Enigo::Numpad5       ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Keypad6        ) => Enigo::Numpad6       ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Keypad7        ) => Enigo::Numpad7       ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Keypad8        ) => Enigo::Numpad8       ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_Keypad9        ) => Enigo::Numpad9       ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_KeypadPlus     ) => Enigo::Add           ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( CGKeyCode(0x5F).0                   ) => Enigo::Separator     ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_KeypadDecimal  ) => Enigo::Decimal       ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_KeypadDivide   ) => Enigo::Divide        ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_KeypadEquals   ) => Enigo::OEMNECEqual   ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_KeypadMultiply ) => Enigo::Multiply      ,
    #[cfg(target_os = "windows")]
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_KeypadMinus    ) => Enigo::Subtract      ,
    k if k == CGKeyCode( KeyCode::HELP                       ) => Enigo::Help          ,
    k if k == CGKeyCode( KeyCode::VOLUME_DOWN                ) => Enigo::VolumeDown    ,
    k if k == CGKeyCode( KeyCode::MUTE                       ) => Enigo::VolumeMute    ,
    k if k == CGKeyCode( KeyCode::VOLUME_UP                  ) => Enigo::VolumeUp      ,
    #[cfg(target_os = "macos")]
    k if k == CGKeyCode( CGKeyCode(131).0                    ) => Enigo::Launchpad     ,
    #[cfg(target_os = "macos")]
    k if k == CGKeyCode( CGKeyCode(160).0                    ) => Enigo::MissionControl,
    #[cfg(all(target_os = "windows", not(any(target_os = "macos"))))]
    k if k == CGKeyCode( KeyCode::RIGHT_OPTION               ) => Enigo::RMenu         ,
    #[cfg(all(target_os = "windows", not(any(target_os = "macos"))))]
    k if k == CGKeyCode( KeyCode::RIGHT_COMMAND              ) => Enigo::RWin          ,
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    k if k == CGKeyCode( KeyCode::RIGHT_OPTION               ) => Enigo::Alt           ,
    k if k == CGKeyCode( KeyCodeExt::kVK_ANSI_KeypadEnter    ) => Enigo::Return        ,
    _ => return None,
  };
  Some(result)
}

impl crate::convert::Convert<CGKeyCode, Enigo> for crate::convert::Converter {
  fn convert(value: CGKeyCode) -> Option<Enigo> {
    cgkeycode_to_enigo(value)
  }
}
