//! Rows for the features that left Labs for a settings pane
//! ([`Feature::place`]). They keep the saved switches they had as labs; a
//! choice between several of them is one menu.

use rune::El;

use super::super::controls::{
    CardRow, Paint, icon_row, icon_toggle_row, managed_row, nested, setting_row,
};
use super::super::general::{pick_row, quiet_select};
use super::super::icons::{PANEL, PASTE, TIMER, WAVE};
use super::super::platform::Os;
use super::super::{Menu, Pane, Ui};
use super::{Lab, caps_lock_light, rows as labs};
use crate::app_settings::{AppSettings, AppearanceTheme, LabsSettings, UNLOAD_IDLE_MINUTES};
use crate::desktop::i18n::{tr, tr_fill};
use crate::labs::{Feature, Place};

pub(in crate::rune_ui) const SHORTCUTS: &[Feature] = &[
    Feature::TapOrHold,
    Feature::CancelAnyMode,
    Feature::CapsLockDictation,
];
pub(in crate::rune_ui) const MODELS: &[Feature] = &[Feature::UnloadIdle];
pub(in crate::rune_ui) const INDICATOR: &[Feature] =
    &[Feature::ClassicIndicator, Feature::HudHeight];
pub(in crate::rune_ui) const APP: &[Feature] = &[
    Feature::Appearance,
    Feature::HideMenuBarIcon,
    Feature::StartInMenuBar,
];
pub(in crate::rune_ui) const HISTORY: &[Feature] = &[
    Feature::KeepCancelledWords,
    Feature::RecentDictations,
    Feature::CopyDictationAudio,
    Feature::HistoryActions,
];
pub(in crate::rune_ui) const CLEANUP: &[Feature] = &[
    Feature::FillerWords,
    Feature::SpokenFormatting,
    Feature::SpokenSymbols,
];
pub(in crate::rune_ui) const PASTING: &[Feature] = &[
    Feature::KeepOnClipboard,
    Feature::SmartSpacing,
    Feature::ReturnToApp,
];
pub(in crate::rune_ui) const MEETING_START: &[Feature] = &[Feature::MeetingShortcut];
pub(in crate::rune_ui) const MEETING_RECORDING: &[Feature] = &[
    Feature::MeetingMicrophoneMute,
    Feature::MeetingPause,
    Feature::MeetingExcludeDictation,
    Feature::StopAnyCallRecording,
];
pub(in crate::rune_ui) const MEETING_AFTER: &[Feature] =
    &[Feature::MeetingTags, Feature::MeetingRetranscribe];

/// The pane and row a moved feature's switch is on.
pub(super) fn home(ui: &Ui, feature: Feature) -> Option<(Pane, &'static str)> {
    let pane = match feature.place() {
        Place::Labs => return None,
        Place::General => Pane::General,
        Place::Output => Pane::Output,
        Place::Meetings => Pane::Meetings,
    };
    let key = match feature {
        Feature::SecondDictationShortcut
        | Feature::MoreDictationShortcuts
        | Feature::ShortcutPicksMode => "add-shortcut",
        Feature::NotchIndicator | Feature::LiquidGlassHud => key(Feature::ClassicIndicator),
        Feature::CopyOnly => key(Feature::KeepOnClipboard),
        Feature::KeepRecordings => "history-keep-audio",
        Feature::OnlyMyLanguages if super::super::general::my_languages::shown(ui) => {
            "auto-languages"
        }
        Feature::OnlyMyLanguages => "transcription-language",
        _ => key(feature),
    };
    Some((pane, key))
}

/// A row's key: the feature's name, or what a merged menu chooses.
fn key(feature: Feature) -> &'static str {
    match feature {
        Feature::ClassicIndicator => "indicator-style",
        Feature::KeepOnClipboard => "finished-dictations",
        // The recorder under it has the feature's name.
        Feature::MeetingShortcut => "meeting-shortcut-switch",
        _ => feature.name(),
    }
}

fn title(feature: Feature) -> &'static str {
    match feature {
        Feature::ClassicIndicator => "Indicator style",
        Feature::KeepOnClipboard => "Finished dictations",
        _ => feature.title(),
    }
}

/// The rows of `features` this OS has, in their order.
pub(in crate::rune_ui) fn rows(
    ui: &Ui,
    p: Paint,
    features: &[Feature],
    layer: &mut Vec<El>,
) -> Vec<CardRow> {
    let mut built = Vec::new();
    for (feature, entry) in listed(ui, features) {
        let key = key(feature);
        if feature.managed().is_some() {
            built.push(managed_row(p, key, Some(entry.icon), tr(title(feature))).into());
            continue;
        }
        match feature {
            Feature::ClassicIndicator => built.push(style_row(ui, p, layer)),
            Feature::KeepOnClipboard => built.push(finished_row(ui, p, layer)),
            Feature::Appearance => built.push(appearance_row(ui, p, layer)),
            Feature::UnloadIdle => built.push(unload_row(ui, p, layer)),
            _ => built.push(
                icon_toggle_row(
                    p,
                    key,
                    entry.icon,
                    entry.title,
                    entry.about.as_ref(),
                    entry.on,
                    move |ui: &mut Ui| {
                        let on = !feature.on(&ui.settings);
                        ui.update(|settings| feature.set(settings, on));
                    },
                )
                .into(),
            ),
        }
        if !entry.on {
            continue;
        }
        match feature {
            Feature::CapsLockDictation => built.push(
                nested(setting_row(
                    p,
                    "caps-lock-light-row",
                    tr("Recording light"),
                    None,
                    caps_lock_light(ui, p),
                ))
                .into(),
            ),
            #[cfg(target_os = "macos")]
            Feature::HudHeight => built.push(
                nested(setting_row(
                    p,
                    "hud-height-row",
                    tr("Height"),
                    None,
                    super::hud_height::body(ui, p),
                ))
                .into(),
            ),
            _ => {}
        }
    }
    built
}

fn listed(ui: &Ui, features: &[Feature]) -> Vec<(Feature, super::Row)> {
    let mut found: Vec<(Feature, super::Row)> = labs(ui)
        .into_iter()
        .filter_map(|row| {
            let Lab::Feature(feature) = row.lab;
            features.contains(&feature).then_some((feature, row))
        })
        .collect();
    found.sort_by_key(|(feature, _)| features.iter().position(|known| known == feature));
    found
}

/// A moved row as settings search lists it.
pub(in crate::rune_ui) struct Found {
    pub(in crate::rune_ui) key: &'static str,
    pub(in crate::rune_ui) title: &'static str,
    pub(in crate::rune_ui) about: Option<std::borrow::Cow<'static, str>>,
    /// Its name and line as a lab, in English.
    pub(in crate::rune_ui) keywords: &'static str,
}

/// What search lists for [`rows`].
pub(in crate::rune_ui) fn found(ui: &Ui, features: &[Feature]) -> Vec<Found> {
    let mut found = Vec::new();
    for (feature, entry) in listed(ui, features) {
        let plain = |key, title, keywords| Found {
            key,
            title,
            about: None,
            keywords,
        };
        found.push(match feature {
            Feature::ClassicIndicator => plain(
                key(feature),
                title(feature),
                "classic notch liquid glass hud look bar",
            ),
            Feature::KeepOnClipboard => plain(
                key(feature),
                title(feature),
                "keep dictation on clipboard copy only paste",
            ),
            _ => Found {
                key: key(feature),
                title: title(feature),
                about: Some(entry.about),
                keywords: feature.summary(),
            },
        });
        if !entry.on || feature.managed().is_some() {
            continue;
        }
        match feature {
            Feature::CapsLockDictation => found.push(plain(
                "caps-lock-light-row",
                "Recording light",
                "caps lock blink solid",
            )),
            #[cfg(target_os = "macos")]
            Feature::HudHeight => {
                found.push(plain("hud-height-row", "Height", "hud indicator dock gap"));
            }
            _ => {}
        }
    }
    found
}

/// The recording indicator's looks. Each was a switch of its own, so at most
/// one is saved on; [`Style::Standard`] is none of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    Standard,
    Notch,
    Classic,
    Glass,
}

impl Style {
    fn offered(ui: &Ui) -> Vec<Self> {
        if ui.platform.caps.os == Os::Macos {
            vec![Self::Standard, Self::Notch, Self::Classic, Self::Glass]
        } else {
            vec![Self::Standard, Self::Classic]
        }
    }

    /// The look `settings` draw: Classic replaces the others where more than
    /// one was left on.
    fn of(settings: &AppSettings) -> Self {
        let labs = &settings.labs;
        if labs.classic_indicator {
            Self::Classic
        } else if labs.liquid_glass_hud {
            Self::Glass
        } else if labs.notch_indicator {
            Self::Notch
        } else {
            Self::Standard
        }
    }

    fn save(self, settings: &mut AppSettings) {
        settings.labs.classic_indicator = self == Self::Classic;
        settings.labs.liquid_glass_hud = self == Self::Glass;
        settings.labs.notch_indicator = self == Self::Notch;
    }

    fn name(self) -> &'static str {
        match self {
            Self::Standard => tr("Standard"),
            Self::Notch => tr("Notch"),
            Self::Classic => tr("Classic"),
            Self::Glass => tr("Liquid Glass"),
        }
    }
}

fn style_row(ui: &Ui, p: Paint, layer: &mut Vec<El>) -> CardRow {
    let styles = Style::offered(ui);
    let current = Style::of(&ui.settings);
    pick_row(
        ui,
        p,
        "indicator-style",
        &WAVE,
        tr("Indicator style"),
        styles.iter().map(|style| style.name()).collect(),
        styles
            .iter()
            .position(|style| *style == current)
            .unwrap_or(0),
        move |ui, index| {
            let style = styles[index];
            ui.update(|settings| style.save(settings));
        },
        layer,
    )
}

/// What happens to a finished dictation. Copy only wins where both of its
/// switches were left on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Finished {
    Paste,
    PasteAndKeep,
    CopyOnly,
}

impl Finished {
    /// Linux always pastes.
    fn offered(ui: &Ui) -> Vec<Self> {
        let mut choices = vec![Self::Paste, Self::PasteAndKeep];
        if ui.platform.caps.os != Os::Linux {
            choices.push(Self::CopyOnly);
        }
        choices
    }

    fn of(settings: &AppSettings) -> Self {
        if settings.labs.copy_only {
            Self::CopyOnly
        } else if settings.labs.keep_on_clipboard {
            Self::PasteAndKeep
        } else {
            Self::Paste
        }
    }

    fn save(self, settings: &mut AppSettings) {
        settings.labs.copy_only = self == Self::CopyOnly;
        settings.labs.keep_on_clipboard = self == Self::PasteAndKeep;
    }

    fn name(self) -> &'static str {
        match self {
            Self::Paste => tr("Paste"),
            Self::PasteAndKeep => tr("Paste and keep on clipboard"),
            Self::CopyOnly => tr("Copy only"),
        }
    }
}

fn finished_row(ui: &Ui, p: Paint, layer: &mut Vec<El>) -> CardRow {
    let choices = Finished::offered(ui);
    let current = Finished::of(&ui.settings);
    pick_row(
        ui,
        p,
        "finished-dictations",
        &PASTE,
        tr("Finished dictations"),
        choices.iter().map(|choice| choice.name()).collect(),
        choices
            .iter()
            .position(|choice| *choice == current)
            .unwrap_or(0),
        move |ui, index| {
            let choice = choices[index];
            ui.update(|settings| choice.save(settings));
        },
        layer,
    )
}

/// System, light, or dark. System is the switch being off.
fn appearance_row(ui: &Ui, p: Paint, layer: &mut Vec<El>) -> CardRow {
    let labs = &ui.settings.labs;
    let current = if labs.appearance {
        labs.appearance_theme
    } else {
        AppearanceTheme::System
    };
    pick_row(
        ui,
        p,
        "appearance",
        &PANEL,
        tr("Appearance"),
        AppearanceTheme::ALL
            .iter()
            .map(|theme| tr(theme.name()))
            .collect(),
        AppearanceTheme::ALL
            .iter()
            .position(|theme| *theme == current)
            .unwrap_or(0),
        |ui, index| {
            let theme = AppearanceTheme::ALL[index];
            ui.update(|settings| {
                settings.labs.appearance = theme != AppearanceTheme::System;
                settings.labs.appearance_theme = theme;
            });
        },
        layer,
    )
}

/// Off, or how long the model sits unused before it unloads.
fn unload_row(ui: &Ui, p: Paint, layer: &mut Vec<El>) -> CardRow {
    let labs = &ui.settings.labs;
    let labels = std::iter::once(tr("Off").to_owned())
        .chain(
            UNLOAD_IDLE_MINUTES
                .iter()
                .map(|minutes| tr_fill("{} min", &minutes.to_string())),
        )
        .collect();
    let at = |wanted: u32| {
        UNLOAD_IDLE_MINUTES
            .iter()
            .position(|minutes| *minutes == wanted)
    };
    let selected = if labs.unload_idle {
        // Minutes set by hand that the menu doesn't offer show the default.
        at(labs.unload_idle_minutes)
            .or_else(|| at(LabsSettings::default().unload_idle_minutes))
            .map_or(0, |index| index + 1)
    } else {
        0
    };
    let control = quiet_select(
        ui,
        p,
        Menu::Pick("unload-idle"),
        "unload-idle-control".to_owned(),
        tr(Feature::UnloadIdle.title()),
        labels,
        selected,
        |ui, index| {
            ui.update(|settings| {
                settings.labs.unload_idle = index > 0;
                if index > 0 {
                    settings.labs.unload_idle_minutes = UNLOAD_IDLE_MINUTES[index - 1];
                }
            });
        },
        layer,
    );
    icon_row(
        p,
        "unload-idle",
        &TIMER,
        tr(Feature::UnloadIdle.title()),
        Some(tr(Feature::UnloadIdle.summary())),
        control,
    )
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_style_saves_exactly_its_own_switch_and_reads_old_combinations() {
        let mut settings = AppSettings::default();
        assert_eq!(Style::of(&settings), Style::Standard);
        for style in [Style::Notch, Style::Classic, Style::Glass, Style::Standard] {
            style.save(&mut settings);
            assert_eq!(Style::of(&settings), style);
            let labs = &settings.labs;
            let on = [
                labs.classic_indicator,
                labs.liquid_glass_hud,
                labs.notch_indicator,
            ];
            assert_eq!(
                on.iter().filter(|on| **on).count(),
                usize::from(style != Style::Standard)
            );
        }
        settings.labs.classic_indicator = true;
        settings.labs.notch_indicator = true;
        assert_eq!(Style::of(&settings), Style::Classic);
    }

    #[test]
    fn finished_dictations_choose_one_of_the_two_old_switches() {
        let mut settings = AppSettings::default();
        assert_eq!(Finished::of(&settings), Finished::Paste);
        for choice in [Finished::PasteAndKeep, Finished::CopyOnly, Finished::Paste] {
            choice.save(&mut settings);
            assert_eq!(Finished::of(&settings), choice);
        }
        settings.labs.copy_only = true;
        settings.labs.keep_on_clipboard = true;
        assert_eq!(Finished::of(&settings), Finished::CopyOnly);
    }

    /// A moved feature without a row would be reachable only from the CLI.
    #[test]
    fn every_moved_feature_has_one_place_that_draws_it() {
        let lists = [
            SHORTCUTS,
            MODELS,
            INDICATOR,
            APP,
            HISTORY,
            CLEANUP,
            PASTING,
            MEETING_START,
            MEETING_RECORDING,
            MEETING_AFTER,
        ];
        // Drawn by a merged menu or by the pane itself.
        let elsewhere = [
            Feature::SecondDictationShortcut,
            Feature::MoreDictationShortcuts,
            Feature::ShortcutPicksMode,
            Feature::NotchIndicator,
            Feature::LiquidGlassHud,
            Feature::CopyOnly,
            Feature::KeepRecordings,
            Feature::OnlyMyLanguages,
            Feature::MeetingAudioSource,
        ];
        for feature in Feature::ALL {
            let drawn = lists.iter().flat_map(|list| list.iter());
            let count = drawn.filter(|known| **known == feature).count()
                + usize::from(elsewhere.contains(&feature));
            assert_eq!(
                count,
                usize::from(feature.place() != Place::Labs),
                "{feature:?}"
            );
        }
    }
}
