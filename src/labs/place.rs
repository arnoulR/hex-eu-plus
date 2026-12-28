//! Where a feature's switch shows. A lab that proved itself keeps its saved
//! setting, CLI name, and managed lock, and moves to the settings pane it
//! belongs to; the rest stay in Labs.

use super::Feature;

/// The part of Settings a feature's row sits in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Place {
    Labs,
    General,
    Output,
    Meetings,
}

impl Feature {
    /// Where its row shows.
    pub const fn place(self) -> Place {
        match self {
            // Shortcuts, the recording indicator, models, history, the app.
            Self::TapOrHold
            | Self::CapsLockDictation
            | Self::CancelAnyMode
            | Self::SecondDictationShortcut
            | Self::MoreDictationShortcuts
            | Self::ShortcutPicksMode
            | Self::NotchIndicator
            | Self::ClassicIndicator
            | Self::LiquidGlassHud
            | Self::HudHeight
            | Self::UnloadIdle
            | Self::OnlyMyLanguages
            | Self::KeepRecordings
            | Self::KeepCancelledWords
            | Self::RecentDictations
            | Self::CopyDictationAudio
            | Self::HistoryActions
            | Self::Appearance
            | Self::HideMenuBarIcon
            | Self::StartInMenuBar => Place::General,
            Self::FillerWords
            | Self::SpokenFormatting
            | Self::SpokenSymbols
            | Self::SmartSpacing
            | Self::ReturnToApp
            | Self::CopyOnly
            | Self::KeepOnClipboard => Place::Output,
            Self::MeetingMicrophoneMute
            | Self::MeetingPause
            | Self::MeetingTags
            | Self::MeetingShortcut
            | Self::MeetingAudioSource
            | Self::MeetingRetranscribe
            | Self::MeetingExcludeDictation
            | Self::StopAnyCallRecording => Place::Meetings,
            _ => Place::Labs,
        }
    }
}
