// This file is auto-generated. Do not edit manually.


pub fn keysym_to_enigo(value: Keysym) -> Option<Enigo> {
  let result = match value {
    #[cfg(for_windows)]
    Keysym::XF86_Back             => Enigo::BrowserBack      ,
    #[cfg(for_windows)]
    Keysym::XF86_Favorites        => Enigo::BrowserFavorites ,
    #[cfg(for_windows)]
    Keysym::XF86_Forward          => Enigo::BrowserForward   ,
    #[cfg(for_windows)]
    Keysym::XF86_HomePage         => Enigo::BrowserHome      ,
    #[cfg(for_windows)]
    Keysym::XF86_Refresh          => Enigo::BrowserRefresh   ,
    #[cfg(for_windows)]
    Keysym::XF86_Search           => Enigo::BrowserSearch    ,
    #[cfg(for_windows)]
    Keysym::XF86_Stop             => Enigo::BrowserStop      ,
    #[cfg(for_windows)]
    Keysym::XF86_Mail             => Enigo::LaunchMail       ,
    #[cfg(for_windows)]
    Keysym::XF86_AudioMedia       => Enigo::LaunchMediaSelect,
    Keysym::XF86_AudioMute        => Enigo::VolumeMute       ,
    Keysym::XF86_AudioPlay        => Enigo::MediaPlayPause   ,
    Keysym::XF86_AudioNext        => Enigo::MediaNextTrack   ,
    Keysym::XF86_AudioPrev        => Enigo::MediaPrevTrack   ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::XF86_AudioStop        => Enigo::MediaStop        ,
    Keysym::XF86_AudioLowerVolume => Enigo::VolumeDown       ,
    Keysym::XF86_AudioRaiseVolume => Enigo::VolumeUp         ,
    #[cfg(for_windows)]
    Keysym::XF86_Sleep            => Enigo::Sleep            ,
    #[cfg(for_windows)]
    Keysym::_0                    => Enigo::Num0             ,
    #[cfg(for_windows)]
    Keysym::_1                    => Enigo::Num1             ,
    #[cfg(for_windows)]
    Keysym::_2                    => Enigo::Num2             ,
    #[cfg(for_windows)]
    Keysym::_3                    => Enigo::Num3             ,
    #[cfg(for_windows)]
    Keysym::_4                    => Enigo::Num4             ,
    #[cfg(for_windows)]
    Keysym::_5                    => Enigo::Num5             ,
    #[cfg(for_windows)]
    Keysym::_6                    => Enigo::Num6             ,
    #[cfg(for_windows)]
    Keysym::_7                    => Enigo::Num7             ,
    #[cfg(for_windows)]
    Keysym::_8                    => Enigo::Num8             ,
    #[cfg(for_windows)]
    Keysym::_9                    => Enigo::Num9             ,
    #[cfg(for_windows)]
    Keysym::A                     => Enigo::A                ,
    #[cfg(for_windows)]
    Keysym::B                     => Enigo::B                ,
    #[cfg(for_windows)]
    Keysym::C                     => Enigo::C                ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::Cancel                => Enigo::Cancel           ,
    Keysym::Caps_Lock             => Enigo::CapsLock         ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::Clear                 => Enigo::Clear            ,
    #[cfg(for_windows)]
    Keysym::D                     => Enigo::D                ,
    Keysym::BackSpace             => Enigo::Backspace        ,
    Keysym::Delete                => Enigo::Delete           ,
    Keysym::Down                  => Enigo::DownArrow        ,
    #[cfg(for_windows)]
    Keysym::E                     => Enigo::E                ,
    Keysym::End                   => Enigo::End              ,
    Keysym::Escape                => Enigo::Escape           ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::Execute               => Enigo::Execute          ,
    #[cfg(for_windows)]
    Keysym::F                     => Enigo::F                ,
    Keysym::F1                    => Enigo::F1               ,
    Keysym::F10                   => Enigo::F10              ,
    Keysym::F11                   => Enigo::F11              ,
    Keysym::F12                   => Enigo::F12              ,
    Keysym::F13                   => Enigo::F13              ,
    Keysym::F14                   => Enigo::F14              ,
    Keysym::F15                   => Enigo::F15              ,
    Keysym::F16                   => Enigo::F16              ,
    Keysym::F17                   => Enigo::F17              ,
    Keysym::F18                   => Enigo::F18              ,
    Keysym::F19                   => Enigo::F19              ,
    Keysym::F2                    => Enigo::F2               ,
    Keysym::F20                   => Enigo::F20              ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::F21                   => Enigo::F21              ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::F22                   => Enigo::F22              ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::F23                   => Enigo::F23              ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::F24                   => Enigo::F24              ,
    Keysym::F3                    => Enigo::F3               ,
    Keysym::F4                    => Enigo::F4               ,
    Keysym::F5                    => Enigo::F5               ,
    Keysym::F6                    => Enigo::F6               ,
    Keysym::F7                    => Enigo::F7               ,
    Keysym::F8                    => Enigo::F8               ,
    Keysym::F9                    => Enigo::F9               ,
    #[cfg(for_windows)]
    Keysym::G                     => Enigo::G                ,
    #[cfg(for_windows)]
    Keysym::H                     => Enigo::H                ,
    Keysym::Help                  => Enigo::Help             ,
    Keysym::Home                  => Enigo::Home             ,
    #[cfg(for_windows)]
    Keysym::I                     => Enigo::I                ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::Insert                => Enigo::Insert           ,
    #[cfg(for_windows)]
    Keysym::J                     => Enigo::J                ,
    #[cfg(for_windows)]
    Keysym::K                     => Enigo::K                ,
    #[cfg(for_windows)]
    Keysym::L                     => Enigo::L                ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::Menu                  => Enigo::LMenu            ,
    Keysym::Alt_L                 => Enigo::Alt              ,
    Keysym::Left                  => Enigo::LeftArrow        ,
    Keysym::Control_L             => Enigo::Control          ,
    Keysym::Super_L               => Enigo::Meta             ,
    Keysym::Shift_L               => Enigo::LShift           ,
    #[cfg(for_windows)]
    Keysym::M                     => Enigo::M                ,
    #[cfg(for_windows)]
    Keysym::N                     => Enigo::N                ,
    #[cfg(for_windows)]
    Keysym::O                     => Enigo::O                ,
    #[cfg(for_windows)]
    Keysym::P                     => Enigo::P                ,
    Keysym::Page_Down             => Enigo::PageDown         ,
    Keysym::Page_Up               => Enigo::PageUp           ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::Pause                 => Enigo::Pause            ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::Print                 => Enigo::PrintScr         ,
    #[cfg(for_windows)]
    Keysym::Q                     => Enigo::Q                ,
    #[cfg(for_windows)]
    Keysym::R                     => Enigo::R                ,
    Keysym::Return                => Enigo::Return           ,
    #[cfg(for_windows)]
    Keysym::Alt_R                 => Enigo::RMenu            ,
    Keysym::Right                 => Enigo::RightArrow       ,
    Keysym::Control_R             => Enigo::RControl         ,
    #[cfg(for_windows)]
    Keysym::Super_R               => Enigo::RWin             ,
    Keysym::Shift_R               => Enigo::RShift           ,
    #[cfg(for_windows)]
    Keysym::S                     => Enigo::S                ,
    #[cfg(for_linux)]
    Keysym::Scroll_Lock           => Enigo::ScrollLock       ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::Select                => Enigo::Select           ,
    Keysym::space                 => Enigo::Space            ,
    #[cfg(for_windows)]
    Keysym::T                     => Enigo::T                ,
    Keysym::Tab                   => Enigo::Tab              ,
    #[cfg(for_windows)]
    Keysym::U                     => Enigo::U                ,
    Keysym::Up                    => Enigo::UpArrow          ,
    #[cfg(for_windows)]
    Keysym::V                     => Enigo::V                ,
    #[cfg(for_windows)]
    Keysym::W                     => Enigo::W                ,
    #[cfg(for_windows)]
    Keysym::X                     => Enigo::X                ,
    #[cfg(for_windows)]
    Keysym::Y                     => Enigo::Y                ,
    #[cfg(for_windows)]
    Keysym::Z                     => Enigo::Z                ,
    #[cfg(for_windows)]
    Keysym::KP_0                  => Enigo::Numpad0          ,
    #[cfg(for_windows)]
    Keysym::KP_1                  => Enigo::Numpad1          ,
    #[cfg(for_windows)]
    Keysym::KP_2                  => Enigo::Numpad2          ,
    #[cfg(for_windows)]
    Keysym::KP_3                  => Enigo::Numpad3          ,
    #[cfg(for_windows)]
    Keysym::KP_4                  => Enigo::Numpad4          ,
    #[cfg(for_windows)]
    Keysym::KP_5                  => Enigo::Numpad5          ,
    #[cfg(for_windows)]
    Keysym::KP_6                  => Enigo::Numpad6          ,
    #[cfg(for_windows)]
    Keysym::KP_7                  => Enigo::Numpad7          ,
    #[cfg(for_windows)]
    Keysym::KP_8                  => Enigo::Numpad8          ,
    #[cfg(for_windows)]
    Keysym::KP_9                  => Enigo::Numpad9          ,
    #[cfg(for_windows)]
    Keysym::KP_Subtract           => Enigo::Subtract         ,
    #[cfg(for_windows)]
    Keysym::KP_Divide             => Enigo::Divide           ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::Num_Lock              => Enigo::Numlock          ,
    #[cfg(for_windows)]
    Keysym::KP_Decimal            => Enigo::Decimal          ,
    #[cfg(for_windows)]
    Keysym::KP_Add                => Enigo::Add              ,
    #[cfg(for_windows)]
    Keysym::KP_Multiply           => Enigo::Multiply         ,
    #[cfg(for_linux)]
    Keysym::F25                   => Enigo::F25              ,
    #[cfg(for_linux)]
    Keysym::F26                   => Enigo::F26              ,
    #[cfg(for_linux)]
    Keysym::F27                   => Enigo::F27              ,
    #[cfg(for_linux)]
    Keysym::F28                   => Enigo::F28              ,
    #[cfg(for_linux)]
    Keysym::F29                   => Enigo::F29              ,
    #[cfg(for_linux)]
    Keysym::F30                   => Enigo::F30              ,
    #[cfg(for_linux)]
    Keysym::F31                   => Enigo::F31              ,
    #[cfg(for_linux)]
    Keysym::F32                   => Enigo::F32              ,
    #[cfg(for_linux)]
    Keysym::F33                   => Enigo::F33              ,
    #[cfg(for_linux)]
    Keysym::F34                   => Enigo::F34              ,
    #[cfg(for_linux)]
    Keysym::F35                   => Enigo::F35              ,
    #[cfg(for_linux)]
    Keysym::Begin                 => Enigo::Begin            ,
    #[cfg(for_linux)]
    Keysym::Break                 => Enigo::Break            ,
    #[cfg(for_macos)]
    Keysym::XF86_Eject            => Enigo::Eject            ,
    #[cfg(for_linux)]
    Keysym::Find                  => Enigo::Find             ,
    #[cfg(for_linux)]
    Keysym::Linefeed              => Enigo::Linefeed         ,
    #[cfg(for_linux)]
    Keysym::XF86_AudioMicMute     => Enigo::MicMute          ,
    #[cfg(for_linux)]
    Keysym::Redo                  => Enigo::Redo             ,
    #[cfg(for_linux)]
    Keysym::script_switch         => Enigo::ScriptSwitch     ,
    #[cfg(for_linux)]
    Keysym::Shift_Lock            => Enigo::ShiftLock        ,
    #[cfg(for_linux)]
    Keysym::Sys_Req               => Enigo::SysReq           ,
    #[cfg(for_linux)]
    Keysym::Undo                  => Enigo::Undo             ,
    #[cfg(for_windows)]
    Keysym::KP_Equal              => Enigo::OEMNECEqual      ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::Hangul                => Enigo::Hangul           ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::Kanji                 => Enigo::Kanji            ,
    #[cfg(any(for_windows, for_linux))]
    Keysym::Hangul_Hanja          => Enigo::Hanja            ,
    #[cfg(all(any(for_windows, for_linux), not(any(for_linux))))]
    Keysym::Mode_switch           => Enigo::ModeChange       ,
    #[cfg(for_windows)]
    Keysym::XF86_Launch1          => Enigo::LaunchApp1       ,
    #[cfg(for_windows)]
    Keysym::XF86_Launch2          => Enigo::LaunchApp2       ,
    #[cfg(all(for_macos, not(any(for_windows))))]
    Keysym::Alt_R                 => Enigo::ROption          ,
    #[cfg(all(for_macos, not(any(for_windows))))]
    Keysym::Super_R               => Enigo::RCommand         ,
    #[cfg(all(for_windows, not(any(for_linux))))]
    Keysym::Scroll_Lock           => Enigo::Scroll           ,
    #[cfg(not(any(for_windows, for_macos)))]
    Keysym::Alt_R                 => Enigo::Alt              ,
    _ => return None,
  };
  Some(result)
}

impl crate::convert::Convert<Keysym, Enigo> for crate::convert::Converter {
  fn convert(value: Keysym) -> Option<Enigo> {
    keysym_to_enigo(value)
  }
}
