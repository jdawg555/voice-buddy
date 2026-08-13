use crate::actions::ACTION_MAP;
use crate::managers::audio::AudioRecordingManager;
use log::{debug, error, warn};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Manager};

const DEBOUNCE: Duration = Duration::from_millis(30);
/// Wait before starting bare-Option hold so Option+Space can claim the chord.
const CHORD_GRACE: Duration = Duration::from_millis(140);

/// Commands processed sequentially by the coordinator thread.
enum Command {
    Input {
        binding_id: String,
        hotkey_string: String,
        is_pressed: bool,
        push_to_talk: bool,
    },
    /// Stop whatever binding is currently recording (pill click, tray, etc.).
    StopActive {
        hotkey_string: String,
    },
    Cancel {
        recording_was_active: bool,
    },
    ProcessingFinished,
}

/// Pipeline lifecycle, owned exclusively by the coordinator thread.
enum Stage {
    Idle,
    Recording(String), // binding_id
    Processing,
}

struct PendingHold {
    binding_id: String,
    hotkey_string: String,
    deadline: Instant,
}

/// Serialises all transcription lifecycle events through a single thread
/// to eliminate race conditions between keyboard shortcuts, signals, and
/// the async transcribe-paste pipeline.
pub struct TranscriptionCoordinator {
    tx: Sender<Command>,
}

pub fn is_transcribe_binding(id: &str) -> bool {
    id == "transcribe"
        || id == "transcribe_toggle"
        || id == "transcribe_with_post_process"
        || id == "legacy_dispatch"
}

fn is_hold_binding(id: &str) -> bool {
    id == "transcribe"
}

fn is_toggle_binding(id: &str) -> bool {
    id == "transcribe_toggle"
}

impl TranscriptionCoordinator {
    pub fn new(app: AppHandle) -> Self {
        let (tx, rx) = mpsc::channel();

        thread::spawn(move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let mut stage = Stage::Idle;
                let mut last_press: Option<(String, Instant)> = None;
                let mut pending_hold: Option<PendingHold> = None;

                loop {
                    let cmd = if let Some(pending) = &pending_hold {
                        let wait = pending
                            .deadline
                            .saturating_duration_since(Instant::now());
                        match rx.recv_timeout(wait) {
                            Ok(cmd) => cmd,
                            Err(RecvTimeoutError::Timeout) => {
                                if let Some(pending) = pending_hold.take() {
                                    // Capture already started on press. Grace
                                    // ending means this is a real hold, not a
                                    // chord or accidental tap.
                                    debug!(
                                        "Chord grace elapsed; committed hold '{}' ({})",
                                        pending.binding_id, pending.hotkey_string
                                    );
                                }
                                continue;
                            }
                            Err(RecvTimeoutError::Disconnected) => break,
                        }
                    } else {
                        match rx.recv() {
                            Ok(cmd) => cmd,
                            Err(_) => break,
                        }
                    };

                    match cmd {
                        Command::Input {
                            binding_id,
                            hotkey_string,
                            is_pressed,
                            push_to_talk,
                        } => {
                            if is_pressed {
                                let now = Instant::now();
                                if last_press.as_ref().map_or(false, |(id, t)| {
                                    id == &binding_id && now.duration_since(*t) < DEBOUNCE
                                }) {
                                    debug!("Debounced press for '{binding_id}'");
                                    continue;
                                }
                                last_press = Some((binding_id.clone(), now));
                            }

                            if push_to_talk {
                                if is_pressed && matches!(stage, Stage::Idle) {
                                    // Start capturing immediately. Waiting for
                                    // CHORD_GRACE before opening the mic ate
                                    // ~140ms + mic-init (~80–130ms) off the
                                    // front of every hold — short takes then
                                    // arrived as ~0.5s of audio padded with
                                    // silence and Parakeet returned empty.
                                    // Option+Space still claims the chord
                                    // during grace (promote-to-toggle). A
                                    // release during grace aborts so a stray
                                    // Option tap doesn't paste.
                                    start(
                                        &app,
                                        &mut stage,
                                        &binding_id,
                                        &hotkey_string,
                                    );
                                    pending_hold = Some(PendingHold {
                                        binding_id: binding_id.clone(),
                                        hotkey_string: hotkey_string.clone(),
                                        deadline: Instant::now() + CHORD_GRACE,
                                    });
                                    debug!(
                                        "Hold '{}' started; chord grace {:?}",
                                        binding_id, CHORD_GRACE
                                    );
                                } else if !is_pressed {
                                    if pending_hold
                                        .as_ref()
                                        .is_some_and(|p| p.binding_id == binding_id)
                                    {
                                        debug!(
                                            "Option released before chord grace; aborting hold"
                                        );
                                        pending_hold = None;
                                        if matches!(stage, Stage::Recording(_)) {
                                            crate::utils::cancel_current_operation(&app);
                                            stage = Stage::Idle;
                                        }
                                    } else if matches!(&stage, Stage::Recording(id) if id == &binding_id)
                                    {
                                        // Option release only stops a hold take.
                                        stop(&app, &mut stage, &binding_id, &hotkey_string);
                                    }
                                }
                            } else if is_pressed {
                                // Toggle (Option+Space): cancel pending hold and
                                // start clean as toggle when possible.
                                if let Some(pending) = pending_hold.take() {
                                    debug!(
                                        "Option+Space claimed chord; starting toggle instead of hold '{}'",
                                        pending.binding_id
                                    );
                                }

                                if matches!(stage, Stage::Idle) {
                                    start(&app, &mut stage, &binding_id, &hotkey_string);
                                } else if matches!(&stage, Stage::Recording(id) if id == &binding_id)
                                {
                                    // Same toggle binding again → stop.
                                    stop(&app, &mut stage, &binding_id, &hotkey_string);
                                } else if let Stage::Recording(active_id) = &stage {
                                    if is_hold_binding(active_id)
                                        && is_toggle_binding(&binding_id)
                                    {
                                        // Hold already running; Space completes
                                        // Option+Space → stay recording in toggle
                                        // mode until tapped again.
                                        debug!(
                                            "Promoting hold '{active_id}' to toggle '{binding_id}'"
                                        );
                                        if let Some(audio) =
                                            app.try_state::<Arc<AudioRecordingManager>>()
                                        {
                                            audio.rebind_active_recording(&binding_id);
                                        }
                                        stage = Stage::Recording(binding_id.clone());
                                    } else {
                                        let active = active_id.clone();
                                        stop(&app, &mut stage, &active, &hotkey_string);
                                    }
                                } else {
                                    debug!("Ignoring press for '{binding_id}': pipeline busy");
                                }
                            }
                        }
                        Command::StopActive { hotkey_string } => {
                            pending_hold = None;
                            if let Stage::Recording(active_id) = &stage {
                                let active = active_id.clone();
                                debug!(
                                    "StopActive: stopping binding '{active}' via '{hotkey_string}'"
                                );
                                stop(&app, &mut stage, &active, &hotkey_string);
                            } else {
                                debug!("StopActive ignored: not recording");
                            }
                        }
                        Command::Cancel {
                            recording_was_active,
                        } => {
                            pending_hold = None;
                            if !matches!(stage, Stage::Processing)
                                && (recording_was_active || matches!(stage, Stage::Recording(_)))
                            {
                                stage = Stage::Idle;
                            }
                        }
                        Command::ProcessingFinished => {
                            stage = Stage::Idle;
                        }
                    }
                }
                debug!("Transcription coordinator exited");
            }));
            if let Err(e) = result {
                error!("Transcription coordinator panicked: {e:?}");
            }
        });

        Self { tx }
    }

    /// Send a keyboard/signal input event for a transcribe binding.
    /// For signal-based toggles, use `is_pressed: true` and `push_to_talk: false`.
    pub fn send_input(
        &self,
        binding_id: &str,
        hotkey_string: &str,
        is_pressed: bool,
        push_to_talk: bool,
    ) {
        if self
            .tx
            .send(Command::Input {
                binding_id: binding_id.to_string(),
                hotkey_string: hotkey_string.to_string(),
                is_pressed,
                push_to_talk,
            })
            .is_err()
        {
            warn!("Transcription coordinator channel closed");
        }
    }

    /// Stop the active recording regardless of hold vs toggle binding.
    pub fn stop_active(&self, hotkey_string: &str) {
        if self
            .tx
            .send(Command::StopActive {
                hotkey_string: hotkey_string.to_string(),
            })
            .is_err()
        {
            warn!("Transcription coordinator channel closed");
        }
    }

    pub fn notify_cancel(&self, recording_was_active: bool) {
        if self
            .tx
            .send(Command::Cancel {
                recording_was_active,
            })
            .is_err()
        {
            warn!("Transcription coordinator channel closed");
        }
    }

    pub fn notify_processing_finished(&self) {
        if self.tx.send(Command::ProcessingFinished).is_err() {
            warn!("Transcription coordinator channel closed");
        }
    }
}

fn start(app: &AppHandle, stage: &mut Stage, binding_id: &str, hotkey_string: &str) {
    let Some(action) = ACTION_MAP.get(binding_id) else {
        warn!("No action in ACTION_MAP for '{binding_id}'");
        return;
    };
    action.start(app, binding_id, hotkey_string);
    if app
        .try_state::<Arc<AudioRecordingManager>>()
        .map_or(false, |a| a.is_recording())
    {
        *stage = Stage::Recording(binding_id.to_string());
    } else {
        debug!("Start for '{binding_id}' did not begin recording; staying idle");
    }
}

fn stop(app: &AppHandle, stage: &mut Stage, binding_id: &str, hotkey_string: &str) {
    let Some(action) = ACTION_MAP.get(binding_id) else {
        warn!("No action in ACTION_MAP for '{binding_id}'");
        return;
    };
    action.stop(app, binding_id, hotkey_string);
    *stage = Stage::Processing;
}
