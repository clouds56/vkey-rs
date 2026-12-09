// This file is auto-generated. Do not edit manually.


pub fn keysym_to_enigo(value: Keysym) -> Option<Enigo> {
  let result = match value {
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::Menu                   => Enigo::LMenu             ,
    Keysym::Alt_L                  => Enigo::Alt               ,
    #[cfg(target_os = "windows")]
    Keysym::Alt_R                  => Enigo::RMenu             ,
    Keysym::Caps_Lock              => Enigo::CapsLock          ,
    Keysym::Control_L              => Enigo::Control           ,
    Keysym::Control_R              => Enigo::RControl          ,
    Keysym::Super_L                => Enigo::Meta              ,
    #[cfg(target_os = "windows")]
    Keysym::Super_R                => Enigo::RWin              ,
    Keysym::Shift_L                => Enigo::LShift            ,
    #[cfg(target_os = "linux")]
    Keysym::Shift_Lock             => Enigo::ShiftLock         ,
    Keysym::Shift_R                => Enigo::RShift            ,
    Keysym::BackSpace              => Enigo::Backspace         ,
    #[cfg(target_os = "windows")]
    Keysym::_0                     => Enigo::Num0              ,
    #[cfg(target_os = "windows")]
    Keysym::_1                     => Enigo::Num1              ,
    #[cfg(target_os = "windows")]
    Keysym::_2                     => Enigo::Num2              ,
    #[cfg(target_os = "windows")]
    Keysym::_3                     => Enigo::Num3              ,
    #[cfg(target_os = "windows")]
    Keysym::_4                     => Enigo::Num4              ,
    #[cfg(target_os = "windows")]
    Keysym::_5                     => Enigo::Num5              ,
    #[cfg(target_os = "windows")]
    Keysym::_6                     => Enigo::Num6              ,
    #[cfg(target_os = "windows")]
    Keysym::_7                     => Enigo::Num7              ,
    #[cfg(target_os = "windows")]
    Keysym::_8                     => Enigo::Num8              ,
    #[cfg(target_os = "windows")]
    Keysym::_9                     => Enigo::Num9              ,
    Keysym::Return                 => Enigo::Return            ,
    #[cfg(target_os = "windows")]
    Keysym::A                      => Enigo::A                 ,
    #[cfg(target_os = "windows")]
    Keysym::B                      => Enigo::B                 ,
    #[cfg(target_os = "windows")]
    Keysym::C                      => Enigo::C                 ,
    #[cfg(target_os = "windows")]
    Keysym::D                      => Enigo::D                 ,
    #[cfg(target_os = "windows")]
    Keysym::E                      => Enigo::E                 ,
    #[cfg(target_os = "windows")]
    Keysym::F                      => Enigo::F                 ,
    #[cfg(target_os = "windows")]
    Keysym::G                      => Enigo::G                 ,
    #[cfg(target_os = "windows")]
    Keysym::H                      => Enigo::H                 ,
    #[cfg(target_os = "windows")]
    Keysym::I                      => Enigo::I                 ,
    #[cfg(target_os = "windows")]
    Keysym::J                      => Enigo::J                 ,
    #[cfg(target_os = "windows")]
    Keysym::K                      => Enigo::K                 ,
    #[cfg(target_os = "windows")]
    Keysym::L                      => Enigo::L                 ,
    #[cfg(target_os = "windows")]
    Keysym::M                      => Enigo::M                 ,
    #[cfg(target_os = "windows")]
    Keysym::N                      => Enigo::N                 ,
    #[cfg(target_os = "windows")]
    Keysym::O                      => Enigo::O                 ,
    #[cfg(target_os = "windows")]
    Keysym::P                      => Enigo::P                 ,
    #[cfg(target_os = "windows")]
    Keysym::Q                      => Enigo::Q                 ,
    #[cfg(target_os = "windows")]
    Keysym::R                      => Enigo::R                 ,
    #[cfg(target_os = "windows")]
    Keysym::S                      => Enigo::S                 ,
    #[cfg(target_os = "windows")]
    Keysym::T                      => Enigo::T                 ,
    #[cfg(target_os = "windows")]
    Keysym::U                      => Enigo::U                 ,
    #[cfg(target_os = "windows")]
    Keysym::V                      => Enigo::V                 ,
    #[cfg(target_os = "windows")]
    Keysym::W                      => Enigo::W                 ,
    #[cfg(target_os = "windows")]
    Keysym::X                      => Enigo::X                 ,
    #[cfg(target_os = "windows")]
    Keysym::Y                      => Enigo::Y                 ,
    #[cfg(target_os = "windows")]
    Keysym::Z                      => Enigo::Z                 ,
    #[cfg(target_os = "linux")]
    Keysym::Linefeed               => Enigo::Linefeed          ,
    Keysym::space                  => Enigo::Space             ,
    Keysym::Tab                    => Enigo::Tab               ,
    Keysym::Down                   => Enigo::DownArrow         ,
    Keysym::Left                   => Enigo::LeftArrow         ,
    Keysym::Right                  => Enigo::RightArrow        ,
    Keysym::Up                     => Enigo::UpArrow           ,
    #[cfg(target_os = "linux")]
    Keysym::Begin                  => Enigo::Begin             ,
    Keysym::Delete                 => Enigo::Delete            ,
    Keysym::End                    => Enigo::End               ,
    Keysym::Escape                 => Enigo::Escape            ,
    Keysym::Home                   => Enigo::Home              ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::Insert                 => Enigo::Insert            ,
    Keysym::Page_Down              => Enigo::PageDown          ,
    Keysym::Page_Up                => Enigo::PageUp            ,
    #[cfg(target_os = "linux")]
    Keysym::Scroll_Lock            => Enigo::ScrollLock        ,
    Keysym::F1                     => Enigo::F1                ,
    Keysym::F10                    => Enigo::F10               ,
    Keysym::F11                    => Enigo::F11               ,
    Keysym::F12                    => Enigo::F12               ,
    Keysym::F13                    => Enigo::F13               ,
    Keysym::F14                    => Enigo::F14               ,
    Keysym::F15                    => Enigo::F15               ,
    Keysym::F16                    => Enigo::F16               ,
    Keysym::F17                    => Enigo::F17               ,
    Keysym::F18                    => Enigo::F18               ,
    Keysym::F19                    => Enigo::F19               ,
    Keysym::F2                     => Enigo::F2                ,
    Keysym::F20                    => Enigo::F20               ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::F21                    => Enigo::F21               ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::F22                    => Enigo::F22               ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::F23                    => Enigo::F23               ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::F24                    => Enigo::F24               ,
    #[cfg(target_os = "linux")]
    Keysym::F25                    => Enigo::F25               ,
    #[cfg(target_os = "linux")]
    Keysym::F26                    => Enigo::F26               ,
    #[cfg(target_os = "linux")]
    Keysym::F27                    => Enigo::F27               ,
    #[cfg(target_os = "linux")]
    Keysym::F28                    => Enigo::F28               ,
    #[cfg(target_os = "linux")]
    Keysym::F29                    => Enigo::F29               ,
    Keysym::F3                     => Enigo::F3                ,
    #[cfg(target_os = "linux")]
    Keysym::F30                    => Enigo::F30               ,
    #[cfg(target_os = "linux")]
    Keysym::F31                    => Enigo::F31               ,
    #[cfg(target_os = "linux")]
    Keysym::F32                    => Enigo::F32               ,
    #[cfg(target_os = "linux")]
    Keysym::F33                    => Enigo::F33               ,
    #[cfg(target_os = "linux")]
    Keysym::F34                    => Enigo::F34               ,
    #[cfg(target_os = "linux")]
    Keysym::F35                    => Enigo::F35               ,
    Keysym::F4                     => Enigo::F4                ,
    Keysym::F5                     => Enigo::F5                ,
    Keysym::F6                     => Enigo::F6                ,
    Keysym::F7                     => Enigo::F7                ,
    Keysym::F8                     => Enigo::F8                ,
    Keysym::F9                     => Enigo::F9                ,
    #[cfg(target_os = "macos")]
    Keysym::XF86_Fn                => Enigo::Function          ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::Num_Lock               => Enigo::Numlock           ,
    #[cfg(target_os = "windows")]
    Keysym::KP_0                   => Enigo::Numpad0           ,
    #[cfg(target_os = "windows")]
    Keysym::KP_1                   => Enigo::Numpad1           ,
    #[cfg(target_os = "windows")]
    Keysym::KP_2                   => Enigo::Numpad2           ,
    #[cfg(target_os = "windows")]
    Keysym::KP_3                   => Enigo::Numpad3           ,
    #[cfg(target_os = "windows")]
    Keysym::KP_4                   => Enigo::Numpad4           ,
    #[cfg(target_os = "windows")]
    Keysym::KP_5                   => Enigo::Numpad5           ,
    #[cfg(target_os = "windows")]
    Keysym::KP_6                   => Enigo::Numpad6           ,
    #[cfg(target_os = "windows")]
    Keysym::KP_7                   => Enigo::Numpad7           ,
    #[cfg(target_os = "windows")]
    Keysym::KP_8                   => Enigo::Numpad8           ,
    #[cfg(target_os = "windows")]
    Keysym::KP_9                   => Enigo::Numpad9           ,
    #[cfg(target_os = "windows")]
    Keysym::KP_Add                 => Enigo::Add               ,
    #[cfg(target_os = "windows")]
    Keysym::KP_Decimal             => Enigo::Decimal           ,
    #[cfg(target_os = "windows")]
    Keysym::KP_Divide              => Enigo::Divide            ,
    #[cfg(target_os = "windows")]
    Keysym::KP_Equal               => Enigo::OEMNECEqual       ,
    #[cfg(target_os = "windows")]
    Keysym::KP_Multiply            => Enigo::Multiply          ,
    #[cfg(target_os = "windows")]
    Keysym::KP_Subtract            => Enigo::Subtract          ,
    #[cfg(target_os = "linux")]
    Keysym::Redo                   => Enigo::Redo              ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::Clear                  => Enigo::Clear             ,
    #[cfg(target_os = "linux")]
    Keysym::Find                   => Enigo::Find              ,
    Keysym::Help                   => Enigo::Help              ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::Execute                => Enigo::Execute           ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::Select                 => Enigo::Select            ,
    #[cfg(target_os = "linux")]
    Keysym::Undo                   => Enigo::Undo              ,
    Keysym::XF86_AudioLowerVolume  => Enigo::VolumeDown        ,
    Keysym::XF86_AudioMute         => Enigo::VolumeMute        ,
    Keysym::XF86_AudioRaiseVolume  => Enigo::VolumeUp          ,
    #[cfg(target_os = "macos")]
    Keysym::XF86_Eject             => Enigo::Eject             ,
    #[cfg(target_os = "macos")]
    Keysym::XF86_AudioForward      => Enigo::MediaFast         ,
    Keysym::XF86_AudioPlay         => Enigo::MediaPlayPause    ,
    #[cfg(target_os = "macos")]
    Keysym::XF86_AudioRewind       => Enigo::MediaRewind       ,
    #[cfg(target_os = "windows")]
    Keysym::XF86_AudioMedia        => Enigo::LaunchMediaSelect ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::XF86_AudioStop         => Enigo::MediaStop         ,
    Keysym::XF86_AudioNext         => Enigo::MediaNextTrack    ,
    Keysym::XF86_AudioPrev         => Enigo::MediaPrevTrack    ,
    #[cfg(target_os = "linux")]
    Keysym::XF86_AudioMicMute      => Enigo::MicMute           ,
    #[cfg(target_os = "windows")]
    Keysym::XF86_Back              => Enigo::BrowserBack       ,
    #[cfg(target_os = "windows")]
    Keysym::XF86_Favorites         => Enigo::BrowserFavorites  ,
    #[cfg(target_os = "windows")]
    Keysym::XF86_Forward           => Enigo::BrowserForward    ,
    #[cfg(target_os = "windows")]
    Keysym::XF86_HomePage          => Enigo::BrowserHome       ,
    #[cfg(target_os = "windows")]
    Keysym::XF86_Refresh           => Enigo::BrowserRefresh    ,
    #[cfg(target_os = "windows")]
    Keysym::XF86_Search            => Enigo::BrowserSearch     ,
    #[cfg(target_os = "windows")]
    Keysym::XF86_Stop              => Enigo::BrowserStop       ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::Cancel                 => Enigo::Cancel            ,
    #[cfg(target_os = "linux")]
    Keysym::Break                  => Enigo::Break             ,
    #[cfg(target_os = "macos")]
    Keysym::XF86_MonBrightnessDown => Enigo::BrightnessDown    ,
    #[cfg(target_os = "macos")]
    Keysym::XF86_MonBrightnessUp   => Enigo::BrightnessUp      ,
    #[cfg(target_os = "macos")]
    Keysym::XF86_KbdBrightnessDown => Enigo::IlluminationDown  ,
    #[cfg(target_os = "macos")]
    Keysym::XF86_KbdLightOnOff     => Enigo::IlluminationToggle,
    #[cfg(target_os = "macos")]
    Keysym::XF86_KbdBrightnessUp   => Enigo::IlluminationUp    ,
    #[cfg(target_os = "windows")]
    Keysym::XF86_Launch1           => Enigo::LaunchApp1        ,
    #[cfg(target_os = "windows")]
    Keysym::XF86_Launch2           => Enigo::LaunchApp2        ,
    #[cfg(target_os = "windows")]
    Keysym::XF86_Mail              => Enigo::LaunchMail        ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::Pause                  => Enigo::Pause             ,
    #[cfg(target_os = "macos")]
    Keysym::XF86_PowerOff          => Enigo::Power             ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::Print                  => Enigo::PrintScr          ,
    #[cfg(target_os = "windows")]
    Keysym::XF86_Sleep             => Enigo::Sleep             ,
    #[cfg(target_os = "linux")]
    Keysym::Sys_Req                => Enigo::SysReq            ,
    #[cfg(target_os = "windows")]
    Keysym::Henkan                 => Enigo::Convert           ,
    #[cfg(target_os = "windows")]
    Keysym::Hiragana_Katakana      => Enigo::Kana              ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::Kanji                  => Enigo::Kanji             ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::Hangul                 => Enigo::Hangul            ,
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    Keysym::Hangul_Hanja           => Enigo::Hanja             ,
    #[cfg(target_os = "linux")]
    Keysym::script_switch          => Enigo::ScriptSwitch      ,
    #[cfg(target_os = "windows")]
    Keysym::Muhenkan               => Enigo::NonConvert        ,
    #[cfg(all(target_os = "macos", not(any(target_os = "windows"))))]
    Keysym::Alt_R                  => Enigo::ROption           ,
    #[cfg(all(target_os = "macos", not(any(target_os = "windows"))))]
    Keysym::Super_R                => Enigo::RCommand          ,
    #[cfg(all(target_os = "windows", not(any(target_os = "linux"))))]
    Keysym::Scroll_Lock            => Enigo::Scroll            ,
    #[cfg(all(target_os = "windows", not(any(any(target_os = "windows", target_os = "linux")))))]
    Keysym::Print                  => Enigo::Snapshot          ,
    #[cfg(all(target_os = "windows", not(any(target_os = "linux"))))]
    Keysym::Sys_Req                => Enigo::Attn              ,
    #[cfg(all(target_os = "windows", not(any(any(target_os = "windows", target_os = "linux")))))]
    Keysym::Hangul                 => Enigo::Hangeul           ,
    #[cfg(all(any(target_os = "windows", target_os = "linux"), not(any(target_os = "linux"))))]
    Keysym::Mode_switch            => Enigo::ModeChange        ,
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    Keysym::Alt_R                  => Enigo::Alt               ,
    Keysym::KP_Enter               => Enigo::Return            ,
    _ => return None,
  };
  Some(result)
}

impl crate::convert::Convert<Keysym, Enigo> for crate::convert::Converter {
  fn convert(value: Keysym) -> Option<Enigo> {
    keysym_to_enigo(value)
  }
}
