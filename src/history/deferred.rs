//! Bounded optional audio work for the history I/O lane.
use super::*;
use std::collections::VecDeque;
use std::sync::Mutex;

// At most 64 MiB queued plus one in-flight recording (also <=64 MiB).
const MAX_PENDING_AUDIO: usize = 64 * 1024 * 1024;

#[derive(Default)]
pub(super) struct Deferred {
    audio: VecDeque<(u64, Recording)>,
    audio_bytes: usize,
    pub(super) active_audio: Option<u64>,
    usage_clear: u64,
    usage_cleared: u64,
    #[cfg(test)]
    pub(super) audio_cap: Option<usize>,
    #[cfg(test)]
    pub(super) persist_hook: Option<std::sync::Arc<dyn Fn() + Send + Sync>>,
    #[cfg(test)]
    pub(super) recording_hook: Option<std::sync::Arc<dyn Fn() + Send + Sync>>,
}

impl Deferred {
    pub(super) fn pending(&self) -> bool {
        !self.audio.is_empty() || self.usage_clear_pending()
    }

    pub(super) fn clear_usage(&mut self) {
        self.usage_clear = self.usage_clear.wrapping_add(1);
    }

    pub(super) fn usage_clear_pending(&self) -> bool {
        self.usage_clear != self.usage_cleared
    }

    pub(super) fn recording_pending(&self, id: u64) -> bool {
        self.active_audio == Some(id) || self.audio.iter().any(|(queued, _)| *queued == id)
    }
}

impl HistoryStore {
    pub(super) fn queue_recording(&mut self, id: u64, recording: Recording) -> u64 {
        let cap = MAX_PENDING_AUDIO;
        #[cfg(test)]
        let cap = self.deferred.audio_cap.unwrap_or(cap).min(cap);
        let bytes = recording.memory_bytes();
        if bytes > cap {
            tracing::warn!("history recording exceeds the pending audio limit");
            return 0;
        }
        while self.deferred.audio_bytes + bytes > cap {
            let Some((dropped, audio)) = self.deferred.audio.pop_front() else {
                break;
            };
            self.deferred.audio_bytes -= audio.memory_bytes();
            self.recording_failed(dropped);
        }
        let wav_bytes = recording.wav_bytes();
        self.deferred.audio_bytes += bytes;
        self.deferred.audio.push_back((id, recording));
        wav_bytes
    }

    pub(super) fn cancel_recordings(&mut self) {
        let kept: std::collections::HashSet<_> = self
            .entries
            .iter()
            .filter(|entry| entry.has_recording())
            .map(|entry| entry.id)
            .collect();
        self.deferred.audio.retain(|(id, _)| kept.contains(id));
        self.deferred.audio_bytes = self
            .deferred
            .audio
            .iter()
            .map(|(_, audio)| audio.memory_bytes())
            .sum();
    }

    fn recording_failed(&mut self, id: u64) {
        if let Some(index) = self
            .entries
            .iter()
            .position(|entry| entry.id == id && entry.has_recording())
        {
            self.entries_mut()[index].recording_bytes = 0;
            self.touch();
            self.unsaved = true;
        }
    }
}

/// Runs only with the I/O lane held, never the store mutex across filesystem work.
pub(super) fn drain(store: &Mutex<HistoryStore>) {
    loop {
        let next = {
            let mut store = store.lock().unwrap_or_else(|e| e.into_inner());
            store.cancel_recordings();
            store.deferred.audio.pop_front().map(|(id, audio)| {
                store.deferred.audio_bytes -= audio.memory_bytes();
                store.deferred.active_audio = Some(id);
                (store.recordings.clone(), id, audio)
            })
        };
        let Some((directory, id, audio)) = next else {
            break;
        };
        #[cfg(test)]
        {
            let hook = store
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .deferred
                .recording_hook
                .clone();
            if let Some(hook) = hook {
                hook();
            }
        }
        let result = recordings::write(&directory, id, &audio);
        let keep = {
            let mut store = store.lock().unwrap_or_else(|e| e.into_inner());
            store.deferred.active_audio = None;
            match result {
                Ok(bytes) => {
                    if let Some(index) = store.entries.iter().position(|entry| {
                        entry.id == id && entry.has_recording() && entry.recording_bytes != bytes
                    }) {
                        store.entries_mut()[index].recording_bytes = bytes;
                        store.touch();
                        store.unsaved = true;
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, "could not keep the dictation's recording");
                    store.recording_failed(id);
                }
            }
            store
                .entries
                .iter()
                .any(|entry| entry.id == id && entry.has_recording())
        };
        // Delete/clear/prune may have cancelled an already in-flight write.
        if !keep {
            let _ = fs::remove_file(recordings::path(&directory, id));
        }
    }
    let (path, clear, generation) = {
        let store = store.lock().unwrap_or_else(|e| e.into_inner());
        (
            store.usage.clone(),
            store.deferred.usage_clear_pending(),
            store.deferred.usage_clear,
        )
    };
    if clear {
        usage::clear(&path);
        store
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .deferred
            .usage_cleared = generation;
    }
}
