//! General's shortcuts beside the dictation shortcut that dictate like it:
//! the second one, then, on macOS, up to four numbered rows, each with its
//! recorder, its own shortcut mode, the mode its dictations use, and a
//! Remove button. Add shortcut turns on what a new one needs.

use rune::El;

use super::super::icons::KEYBOARD;
use super::super::lists::small_button;
use super::super::platform::Os;
#[cfg(target_os = "macos")]
use super::super::shortcut_mode::Trigger;
use super::*;
#[cfg(target_os = "macos")]
use crate::app_settings::HotkeyBinding;
use crate::app_settings::MAX_EXTRA_DICTATION_SHORTCUTS;
use crate::labs::Feature;

/// The select menus for the rows' shortcut-mode choices, in row order (four
/// rows at most).
#[cfg(target_os = "macos")]
const MODE_MENUS: [&str; MAX_EXTRA_DICTATION_SHORTCUTS] = [
    "extra-dictation-mode-1",
    "extra-dictation-mode-2",
    "extra-dictation-mode-3",
    "extra-dictation-mode-4",
];

/// The select menus for the rows' dictation modes , in row order.
#[cfg(target_os = "macos")]
const DICTATION_MODE_MENUS: [&str; MAX_EXTRA_DICTATION_SHORTCUTS] = [
    "extra-dictation-dictation-mode-1",
    "extra-dictation-dictation-mode-2",
    "extra-dictation-dictation-mode-3",
    "extra-dictation-dictation-mode-4",
];

/// The second shortcut while it's bound or being recorded, the numbered
/// rows, then Add shortcut while there is room for another.
pub(super) fn rows(ui: &Ui, p: Paint, layer: &mut Vec<El>) -> Vec<CardRow> {
    let mut built = Vec::new();
    if second_shown(ui) {
        built.extend(shortcut_rows(
            ui,
            p,
            "second-dictation-shortcut",
            &KEYBOARD,
            tr("Second dictation shortcut"),
            ShortcutTarget::SecondDictation,
            None,
        ));
    }
    #[cfg(target_os = "macos")]
    if Feature::MoreDictationShortcuts.on(&ui.settings) {
        for index in 0..ui.settings.extra_dictation_hotkeys.len() {
            built.push(extra_row(ui, p, index, layer));
        }
    }
    #[cfg(not(target_os = "macos"))]
    let _ = &layer;
    if can_add(ui) {
        built.push(add_row(p));
    }
    built
}

/// An unbound second shortcut has no row: Add shortcut makes one.
pub(in crate::rune_ui) fn second_shown(ui: &Ui) -> bool {
    let target = ShortcutTarget::SecondDictation;
    let recording =
        matches!(ui.capture, Capture::Listening { target: active, .. } if active == target);
    Feature::SecondDictationShortcut.on(&ui.settings)
        && (recording || s::binding(&ui.settings, target).is_some())
}

/// Whether Add shortcut adds a numbered row, which only the Mac's listener
/// has, rather than the second shortcut.
fn numbered(ui: &Ui) -> bool {
    cfg!(target_os = "macos") && ui.platform.caps.os == Os::Macos
}

/// Whether there is room for another shortcut, and no lock against one.
pub(in crate::rune_ui) fn can_add(ui: &Ui) -> bool {
    if numbered(ui) {
        Feature::MoreDictationShortcuts.managed().is_none()
            && (!Feature::MoreDictationShortcuts.on(&ui.settings)
                || ui.settings.extra_dictation_hotkeys.len() < MAX_EXTRA_DICTATION_SHORTCUTS)
    } else {
        Feature::SecondDictationShortcut.managed().is_none() && !second_shown(ui)
    }
}

/// Adds a numbered row, or records the second shortcut where there are none.
/// Rows saved while the feature was off come back as they were.
fn add(ui: &mut Ui) {
    if numbered(ui) {
        ui.update(|settings| {
            let was_on = Feature::MoreDictationShortcuts.on(settings);
            Feature::MoreDictationShortcuts.set(settings, true);
            if was_on || settings.extra_dictation_hotkeys.is_empty() {
                let _ = settings.add_extra_dictation_hotkey();
            }
        });
    } else if Feature::SecondDictationShortcut.on(&ui.settings)
        || ui.update(|settings| Feature::SecondDictationShortcut.set(settings, true))
    {
        s::begin_capture(ui, ShortcutTarget::SecondDictation);
    }
}

/// Row `index`'s recorder, its shortcut mode, and the button that removes it.
#[cfg(target_os = "macos")]
fn extra_row(ui: &Ui, p: Paint, index: usize, layer: &mut Vec<El>) -> CardRow {
    let target = ShortcutTarget::ExtraDictation(index);
    let binding = ui.settings.extra_dictation_hotkeys[index].binding.as_ref();
    let control = row()
        .key(format!("extra-dictation-{index}-control"))
        .gap(4.0)
        .center_y()
        .child(keys_button(ui, p, target))
        .children(mode_select(ui, p, index, binding, layer))
        .children(dictation_mode_select(ui, p, index, layer))
        .child(super::controls::icon_button(
            p,
            &format!("remove-extra-dictation-{index}"),
            &rune_theme_opencode::icons::TRASH,
            tr("Remove"),
            move |ui: &mut Ui| {
                // A recorder still listening for this row would outlive it.
                s::cancel_capture(ui);
                ui.update(|settings| {
                    let _ = settings.remove_extra_dictation_hotkey(index);
                });
            },
        ));
    icon_described_row(
        p,
        &format!("extra-dictation-{index}"),
        &KEYBOARD,
        &tr_fill("Extra shortcut {}", &(index + 1).to_string()),
        None,
        control,
    )
    .into()
}

/// Row `index`'s shortcut mode: the choices its binding can trigger, in the
/// dictation shortcut's order.
#[cfg(target_os = "macos")]
fn mode_select(
    ui: &Ui,
    p: Paint,
    index: usize,
    binding: Option<&HotkeyBinding>,
    layer: &mut Vec<El>,
) -> Option<El> {
    let menu = *MODE_MENUS.get(index)?;
    let trigger = ui.settings.extra_dictation_mode(index);
    let modifiers_allowed = ui.settings.double_tap_modifiers_allowed();
    let available: Vec<Trigger> = Trigger::ALL
        .into_iter()
        .filter(|choice| choice.unavailable_for(binding, modifiers_allowed).is_none())
        .collect();
    let labels: Vec<String> = available
        .iter()
        .map(|choice| choice.name().to_owned())
        .collect();
    let selected = available
        .iter()
        .position(|choice| *choice == trigger)
        .unwrap_or(0);
    Some(quiet_select(
        ui,
        p,
        Menu::Pick(menu),
        format!("{menu}-control"),
        tr("Shortcut mode"),
        labels,
        selected,
        move |ui: &mut Ui, choice| {
            let Some(trigger) = available.get(choice).copied() else {
                return;
            };
            ui.update(|settings| {
                if let Some(row) = settings.extra_dictation_hotkeys.get_mut(index) {
                    row.mode = trigger;
                }
            });
        },
        layer,
    ))
}

/// Row `index`'s dictation mode, in place of the mode matching the app in
/// front, once there is a saved mode to pick. The first choice keeps the
/// app's mode.
#[cfg(target_os = "macos")]
fn dictation_mode_select(ui: &Ui, p: Paint, index: usize, layer: &mut Vec<El>) -> Option<El> {
    let picks = Feature::ShortcutPicksMode;
    if picks.managed().is_some() || ui.settings.dictation_processing.modes.is_empty() {
        return None;
    }
    let menu = *DICTATION_MODE_MENUS.get(index)?;
    let modes: Vec<String> = ui
        .settings
        .dictation_processing
        .modes
        .iter()
        .map(|mode| mode.name.clone())
        .collect();
    let saved = ui
        .settings
        .extra_dictation_hotkeys
        .get(index)?
        .dictation_mode
        .clone()
        .filter(|_| picks.on(&ui.settings));
    let selected = saved
        .and_then(|name| modes.iter().position(|mode| *mode == name).map(|at| at + 1))
        .unwrap_or(0);
    let labels: Vec<String> = std::iter::once(tr("The app's mode").to_owned())
        .chain(modes)
        .collect();
    Some(quiet_select(
        ui,
        p,
        Menu::Pick(menu),
        format!("{menu}-control"),
        tr("Dictation mode"),
        labels,
        selected,
        move |ui: &mut Ui, choice| {
            ui.update(|settings| {
                let name = choice.checked_sub(1).and_then(|picked| {
                    settings
                        .dictation_processing
                        .modes
                        .get(picked)
                        .map(|mode| mode.name.clone())
                });
                // Modes saved while the feature was off never showed here, so
                // the first pick doesn't bring the other rows' back.
                if name.is_some() && !picks.on(settings) {
                    for row in &mut settings.extra_dictation_hotkeys {
                        row.dictation_mode = None;
                    }
                    picks.set(settings, true);
                }
                if let Some(row) = settings.extra_dictation_hotkeys.get_mut(index) {
                    row.dictation_mode = name;
                }
            });
        },
        layer,
    ))
}

/// The Add row, while there is room for another shortcut.
fn add_row(p: Paint) -> CardRow {
    icon_row(
        p,
        "add-shortcut",
        &KEYBOARD,
        tr("Add shortcut"),
        Some(tr("Another key that dictates")),
        small_button(p, "add-shortcut-control", tr("Add"), |ui: &mut Ui, _| {
            add(ui)
        }),
    )
    .into()
}
