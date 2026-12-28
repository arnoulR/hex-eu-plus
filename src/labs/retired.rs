//! The labs this edition removed or made standard: `hex labs on|off` and
//! `hex settings` still know their names and say what happened. A saved
//! switch still loads and is ignored.

/// One lab that left: its CLI name, its `hex settings` key, and a sentence
/// saying where it went.
pub(crate) struct Retired {
    pub(crate) name: &'static str,
    pub(crate) settings_key: &'static str,
    pub(crate) note: &'static str,
}

const fn retired(name: &'static str, settings_key: &'static str, note: &'static str) -> Retired {
    Retired {
        name,
        settings_key,
        note,
    }
}

pub(crate) const RETIRED: &[Retired] = &[
    retired(
        "history-stats",
        "labs.history_stats",
        "history-stats was removed: the Statistics pane shows words, time saved, and apps",
    ),
    retired(
        "history-stats-strip",
        "labs.history_stats_strip",
        "history-stats-strip was removed: the Statistics pane shows words, time saved, and apps",
    ),
    retired(
        "parakeet-ultra",
        "labs.parakeet_ultra",
        "parakeet-ultra was removed: choose another speech model in the model picker",
    ),
    retired(
        "voice-remote",
        "labs.voice_remote",
        "voice-remote was removed",
    ),
    retired(
        "horizon-typing",
        "labs.horizon_typing",
        "horizon-typing was removed: dictations paste into Omnissa Horizon as into any app",
    ),
    retired(
        "paste-dictation-audio",
        "labs.paste_dictation_audio",
        "paste-dictation-audio was removed: dictations paste as text only",
    ),
    retired(
        "rise-and-fall-sounds",
        "labs.rise_and_fall_sounds",
        "rise-and-fall-sounds was removed: a saved Rise and fall choice plays Classic keys",
    ),
    retired(
        "indicator-follows-mouse",
        "labs.indicator_follows_mouse",
        "indicator-follows-mouse was removed: choose the indicator's position in General",
    ),
    retired(
        "neutral-voice",
        "labs.neutral_voice",
        "neutral-voice was removed: dictations keep your wording",
    ),
    retired(
        "signature",
        "labs.signature",
        "signature was removed: dictations no longer end with a signature",
    ),
    retired(
        "cursor-context",
        "labs.cursor_context",
        "cursor-context was removed: Hex EU+ no longer reads the text around the cursor for rewrites",
    ),
    retired(
        "local-ocr",
        "labs.local_ocr",
        "local-ocr was removed: Hex EU+ no longer reads text from the screen",
    ),
    retired(
        "speaker-diarization",
        "labs.speaker_diarization",
        "speaker-diarization was removed: Hex EU+ no longer separates voices by their sound",
    ),
    retired(
        "clean-up-apple-intelligence",
        "labs.clean_up_with_apple_intelligence",
        "clean-up-apple-intelligence was removed: Clean up what I say in Output tidies dictations",
    ),
    retired(
        "prompt-rewrite",
        "labs.prompt_rewrite",
        "prompt-rewrite was removed: give a mode its own instructions in Output",
    ),
    retired(
        "voice-prompt",
        "labs.voice_prompt",
        "voice-prompt was removed: give a mode its own instructions in Output",
    ),
    retired(
        "mouse-shortcuts",
        "labs.mouse_shortcuts",
        "mouse-shortcuts graduated: any shortcut takes a mouse button on macOS now",
    ),
    retired(
        "section-key",
        "labs.section_key_alone",
        "section-key graduated: any shortcut may be the § key alone now",
    ),
    retired(
        "microphone-key",
        "labs.microphone_key",
        "microphone-key graduated: any shortcut may be the microphone key on macOS now",
    ),
    retired(
        "double-tap-modifiers",
        "labs.double_tap_modifiers",
        "double-tap-modifiers graduated: Double-tap works with Option, Command, or Globe on macOS now",
    ),
    retired(
        "picker-sort-filter",
        "labs.picker_sort_filter",
        "picker-sort-filter graduated: the model picker always sorts and filters now",
    ),
    retired(
        "picker-downloaded",
        "labs.picker_downloaded",
        "picker-downloaded graduated: the model picker always offers Downloaded now",
    ),
    retired(
        "benchmark-details",
        "labs.benchmark_details",
        "benchmark-details graduated: the model picker always shows benchmark details now",
    ),
];
