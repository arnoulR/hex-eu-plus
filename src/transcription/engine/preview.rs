//! Live words for a model that can't stream: while a capture records, the
//! audio since its last sealed pause chunk is decoded again and again, and the
//! text so far is published for display only (General › Show live transcript).
//!
//! Previews never touch the transcript. Release cancels the running one, and
//! the finish decodes the clip as it does without them. One is in flight at a
//! time, each waits at least twice as long as the last took, and a device too
//! slow to keep up stops asking.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::time::Instant;

use transcribe_cpp::CancelToken;

use super::pause_chunks::{self, join_transcripts, trim_leading_silence, trim_trailing_silence};
use super::{Command, Partial, Partials, Worker};
use crate::transcription::models::TranscriptionSelection;

const SAMPLES_PER_MS: usize = 16;
/// The least unsealed audio worth a preview.
const FIRST_SAMPLES: usize = 600 * SAMPLES_PER_MS;
/// The least new audio between two previews.
const STEP_SAMPLES: usize = 400 * SAMPLES_PER_MS;
/// Speech that grew by less than this since the last preview says nothing new.
const UNCHANGED_SAMPLES: usize = 100 * SAMPLES_PER_MS;
/// Below this the speech detector also judges the audio, since a short noise
/// alone is what a model invents words for.
const DETECTOR_SAMPLES: usize = 3_000 * SAMPLES_PER_MS;
/// Previews in a row slower than half of real time before a capture stops
/// asking; one alone may have woken a cold model.
const MAX_SLOW: usize = 2;

/// What the capture and the engine agree on about the next preview.
struct Pace {
    /// A preview is queued or running.
    busy: AtomicBool,
    /// New audio the next one waits for.
    step: AtomicUsize,
    slow: AtomicUsize,
}

impl Pace {
    /// Sets the wait after a preview of `audio_ms` took `took_ms`.
    fn took(&self, took_ms: usize, audio_ms: usize) {
        self.step.store(
            STEP_SAMPLES.max(took_ms * 2 * SAMPLES_PER_MS),
            Ordering::Release,
        );
        if took_ms * 2 > audio_ms.max(1_000) {
            self.slow.fetch_add(1, Ordering::AcqRel);
        } else {
            self.slow.store(0, Ordering::Release);
        }
    }

    fn stop(&self) {
        self.slow.store(MAX_SLOW, Ordering::Release);
    }
}

/// A capture's side of its previews. Dropping it aborts the running one.
pub(super) struct Previews {
    partials: Partials,
    seen: u64,
    cancel: CancelToken,
    pace: Arc<Pace>,
    /// Where the clip ended when the last preview was asked for.
    asked: usize,
}

impl Previews {
    pub(super) fn new() -> Self {
        Self {
            partials: Partials::default(),
            seen: 0,
            cancel: CancelToken::new(),
            pace: Arc::new(Pace {
                busy: AtomicBool::new(false),
                step: AtomicUsize::new(STEP_SAMPLES),
                slow: AtomicUsize::new(0),
            }),
            asked: 0,
        }
    }

    /// The text so far, when it changed since the last call.
    pub(super) fn take(&mut self) -> Option<Partial> {
        self.partials.newer_than(&mut self.seen)
    }

    /// Aborts the running preview and asks for no more.
    pub(super) fn end(&self) {
        self.cancel.cancel();
    }

    fn due(&self, sealed: usize, recorded: usize) -> bool {
        !self.cancel.is_cancelled()
            && !self.pace.busy.load(Ordering::Acquire)
            && self.pace.slow.load(Ordering::Acquire) < MAX_SLOW
            && recorded.saturating_sub(sealed) >= FIRST_SAMPLES
            && recorded.saturating_sub(self.asked) >= self.pace.step.load(Ordering::Acquire)
    }

    /// Asks for a preview of `recorded` past `sealed` when one is due.
    pub(super) fn observe(
        &mut self,
        session: u64,
        selection: &TranscriptionSelection,
        recorded: &[f32],
        sealed: usize,
        commands: &Sender<Command>,
    ) {
        if !self.due(sealed, recorded.len()) {
            return;
        }
        self.asked = recorded.len();
        self.pace.busy.store(true, Ordering::Release);
        // A command that can't be sent drops its guard, which frees `busy`.
        let _ = commands.send(Command::Preview(PreviewTail {
            session,
            selection: selection.clone(),
            cancel: self.cancel.clone(),
            partials: self.partials.clone(),
            guard: Busy(self.pace.clone()),
            start: sealed,
            samples: recorded[sealed..].to_vec(),
            screen_terms: crate::dictation::screen_vocabulary::live(),
        }));
    }
}

impl Drop for Previews {
    fn drop(&mut self) {
        self.end();
    }
}

struct Busy(Arc<Pace>);

impl Drop for Busy {
    fn drop(&mut self) {
        self.0.busy.store(false, Ordering::Release);
    }
}

/// The unsealed end of a capture, to decode for display.
pub(crate) struct PreviewTail {
    session: u64,
    selection: TranscriptionSelection,
    cancel: CancelToken,
    partials: Partials,
    guard: Busy,
    /// Where `samples` starts in the clip: the sealed chunks' end.
    start: usize,
    samples: Vec<f32>,
    screen_terms: Vec<String>,
}

/// The last preview the engine decoded.
pub(super) struct Shown {
    session: u64,
    start: usize,
    /// How much audio its decoder heard, silence trimmed.
    heard: usize,
    text: String,
}

/// `text` split where it stops agreeing with the pass before it: words heard
/// the same twice are settled, the rest may still change. A comma or capital
/// that comes and goes between passes unsettles nothing.
fn settle(before: &str, text: &str) -> Partial {
    let same = |was: &str, is: &str| {
        let letters = |word: &str| {
            word.chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect::<String>()
        };
        was == is || letters(was) == letters(is)
    };
    let mut settled = 0;
    let mut earlier = before.split_whitespace();
    for word in text.split_whitespace() {
        let Some(was) = earlier.next() else { break };
        // `word` is a slice of `text`, so its place is their distance.
        let start = word.as_ptr() as usize - text.as_ptr() as usize;
        if same(was, word) {
            settled = start + word.len();
            continue;
        }
        // Scripts written without spaces agree by the character.
        let agreed: usize = was
            .chars()
            .zip(word.chars())
            .take_while(|(was, is)| was == is && *is >= '\u{2E80}')
            .map(|(_, c)| c.len_utf8())
            .sum();
        if agreed > 0 {
            settled = start + agreed;
        }
        break;
    }
    Partial {
        stable: text[..settled].into(),
        tentative: text[settled..].into(),
    }
}

impl Worker {
    /// Decodes `tail` and publishes the capture's text so far.
    pub(super) fn preview(&mut self, tail: PreviewTail) {
        let PreviewTail {
            session,
            selection,
            cancel,
            partials,
            guard: Busy(pace),
            start,
            samples,
            screen_terms,
        } = &tail;
        if cancel.is_cancelled() {
            return;
        }
        let last = self.preview.take().filter(|last| last.session == *session);
        let unheard =
            samples.len() < DETECTOR_SAMPLES && pause_chunks::detector_heard_nothing(samples);
        let samples = if pause_chunks::worth_decoding(unheard, samples) {
            trim_leading_silence(trim_trailing_silence(samples.clone()))
        } else {
            Vec::new()
        };
        let heard = samples.len();
        if let Some(last) = &last
            && last.start == *start
            && heard <= last.heard + UNCHANGED_SAMPLES
        {
            // Nothing said since: what stands is what was heard.
            partials.publish(settle(&last.text, &last.text));
            self.preview = Some(Shown {
                text: last.text.clone(),
                ..*last
            });
            return;
        }
        let text = if samples.is_empty() {
            String::new()
        } else {
            let started = Instant::now();
            let decoded = crate::dictation::vocabulary::for_capture(screen_terms, || {
                self.decode_piece(selection, samples, cancel)
            });
            if cancel.is_cancelled() {
                return;
            }
            pace.took(
                started.elapsed().as_millis() as usize,
                heard / SAMPLES_PER_MS,
            );
            match decoded {
                Ok(heard) => pause_chunks::drop_silence_phrase(unheard, heard.text),
                Err(reason) => {
                    tracing::warn!(session, %reason, "a live words preview failed; showing no more");
                    pace.stop();
                    return;
                }
            }
        };
        let mut terms = screen_terms.clone();
        terms.extend(crate::dictation::vocabulary::terms());
        let sealed = self
            .chunk_cache
            .as_ref()
            .map_or_else(Vec::new, |cache| cache.texts_of(*session));
        let text = join_transcripts(sealed, &text, &terms);
        partials.publish(settle(last.as_ref().map_or("", |last| &last.text), &text));
        self.preview = Some(Shown {
            session: *session,
            start: *start,
            heard,
            text,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transcription::models::TranscriptionModelId;
    use std::sync::mpsc;

    fn selection() -> TranscriptionSelection {
        TranscriptionSelection {
            model: TranscriptionModelId::ParakeetV3,
            language: "de".into(),
        }
    }

    fn split(before: &str, text: &str) -> (String, String) {
        let Partial { stable, tentative } = settle(before, text);
        assert_eq!(format!("{stable}{tentative}"), text);
        (stable, tentative)
    }

    #[test]
    fn words_settle_once_two_passes_agree() {
        let said = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(split("", "Also ich"), said("", "Also ich"));
        assert_eq!(
            split("Also ich wollte.", "Also ich wollte dir"),
            said("Also ich wollte", " dir")
        );
        assert_eq!(
            split("Also ich wollte", "Also, ich wollte dir"),
            said("Also, ich wollte", " dir")
        );
        assert_eq!(split("Also ich", "Also ich"), said("Also ich", ""));
        // A word that only starts alike is not agreed.
        assert_eq!(split("the sched", "the schedule"), said("the", " schedule"));
        assert_eq!(split("für über", "für übel"), said("für", " übel"));
        // A correction further back unsettles what follows it.
        assert_eq!(split("we met Ann", "he met Ann"), said("", "he met Ann"));
        assert_eq!(split("帮我把", "帮我吧这"), said("帮我", "吧这"));
        assert_eq!(split("Also ich", ""), said("", ""));
    }

    fn asked(rx: &mpsc::Receiver<Command>) -> Option<PreviewTail> {
        match rx.try_recv().ok()? {
            Command::Preview(tail) => Some(tail),
            _ => panic!("only previews are sent"),
        }
    }

    #[test]
    fn one_preview_runs_at_a_time_and_each_hears_only_the_unsealed_audio() {
        let (tx, rx) = mpsc::channel();
        let mut previews = Previews::new();
        let clip = vec![0.0; 16_000 * 20];
        let hear = |previews: &mut Previews, sealed, recorded: usize| {
            previews.observe(1, &selection(), &clip[..recorded], sealed, &tx);
        };
        hear(&mut previews, 0, FIRST_SAMPLES - 1);
        assert!(asked(&rx).is_none(), "too short");
        hear(&mut previews, 0, 16_000);
        let first = asked(&rx).expect("a preview");
        hear(&mut previews, 0, 48_000);
        assert!(asked(&rx).is_none(), "one at a time");
        first.guard.0.took(500, 5_000);
        drop(first);
        // The next waits for twice what the last took.
        hear(&mut previews, 0, 16_000 + 15_999);
        assert!(asked(&rx).is_none());
        hear(&mut previews, 16_000, 48_000);
        let second = asked(&rx).expect("a preview");
        assert_eq!((second.start, second.samples.len()), (16_000, 32_000));
        drop(second);
        previews.end();
        hear(&mut previews, 16_000, 160_000);
        assert!(asked(&rx).is_none(), "release ends them");
    }

    #[test]
    fn a_slow_device_stops_asking_but_a_cold_start_does_not() {
        let previews = Previews::new();
        previews.pace.took(3_000, 2_000);
        assert!(previews.due(0, 160_000));
        previews.pace.took(100, 2_000);
        previews.pace.took(3_000, 2_000);
        assert!(previews.due(0, 160_000));
        previews.pace.took(3_000, 2_000);
        assert!(!previews.due(0, 160_000));
    }

    #[test]
    fn dropping_the_capture_aborts_its_preview() {
        let (tx, rx) = mpsc::channel();
        let mut previews = Previews::new();
        previews.observe(1, &selection(), &[0.0; 16_000], 0, &tx);
        let running = asked(&rx).expect("a preview");
        drop(previews);
        assert!(running.cancel.is_cancelled());
    }

    /// Records a clip at the speed it was spoken and prints each change of the
    /// live words, then how long the release took with and without them.
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "requires HEX_STREAM_MODEL (Parakeet v3 GGUF) and HEX_STREAM_WAVS (one 16 kHz WAV)"]
    fn previews_follow_real_speech_without_delaying_release() {
        use crate::transcription::engine::{Offline, TranscriptionEngine};
        use crate::transcription::{Transcriber, WarmTranscriber};
        use std::time::Duration;

        let path = std::path::PathBuf::from(std::env::var("HEX_STREAM_MODEL").unwrap());
        let model = crate::parakeet::Parakeet::load_from(&path, false, Some(&selection())).unwrap();
        let engine = TranscriptionEngine::start(WarmTranscriber::serving(Transcriber::Gguf(
            Box::new(model),
        )))
        .unwrap();
        let clip: Vec<f32> = hound::WavReader::open(std::env::var("HEX_STREAM_WAVS").unwrap())
            .unwrap()
            .samples::<i16>()
            .map(|sample| f32::from(sample.unwrap()) / 32_768.0)
            .collect();
        let mut released = Vec::new();
        for previews in [false, false, true] {
            let mut chunks = engine.begin_pause_chunks().unwrap();
            if previews {
                chunks = chunks.with_previews();
            }
            let started = Instant::now();
            let (mut changes, mut unsettled) = (0, 0);
            let mut stable = String::new();
            for end in (1_600..=clip.len()).step_by(1_600) {
                // Without previews only the sealed chunks need time.
                let speed = if previews { 1 } else { 6 };
                let due = started + Duration::from_millis((end / SAMPLES_PER_MS / speed) as u64);
                std::thread::sleep(due.saturating_duration_since(Instant::now()));
                chunks.observe(&clip[..end]);
                if let Some(partial) = chunks.take_preview() {
                    changes += 1;
                    unsettled += usize::from(!partial.stable.starts_with(&stable));
                    println!(
                        "{:>6} ms  {} |{}",
                        end / 16,
                        partial.stable,
                        partial.tentative
                    );
                    stable = partial.stable;
                }
            }
            chunks.end_previews();
            let offline: Offline = Box::new(|model, samples| {
                model
                    .activate(&selection())
                    .and_then(|model| model.transcribe_with_language(samples))
                    .map_err(|error| error.to_string())
            });
            let release = Instant::now();
            let done = engine
                .finish_with_chunks(None, Some(chunks), clip.clone(), offline)
                .unwrap()
                .wait()
                .unwrap();
            released.push((previews, release.elapsed().as_millis(), done.text));
            println!("previews={previews} changes={changes} corrected={unsettled}");
        }
        for (previews, ms, text) in &released {
            println!("previews={previews} release={ms} ms: {text}");
        }
        assert_eq!(
            released[0].2, released[2].2,
            "previews change no transcript"
        );
    }
}
