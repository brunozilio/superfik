//! The listening thread: the microphone into a Nemotron streaming
//! recognizer, reporting what was heard as it firms up and when the user
//! paused (sherpa-onnx's endpoint rules), including a pause with nothing
//! said, so the reducer can tell silence lasted. The same thread watches
//! for the wake word (`watch`): one microphone, one mode at a time.

use std::path::Path;

use crossbeam_channel::Receiver;
use sherpa_onnx::{OnlineRecognizer, OnlineRecognizerConfig, OnlineStream};

use super::Report;
use super::mic::Input;
use super::models::Models;
use super::watch::{self, Watching};
use crate::{Recognizer, VoiceEvent, VoicePrefs, VoiceProblem, WakeWord};

/// Silence before speech that gives up on an utterance, in seconds.
const IDLE_SILENCE: f32 = 2.4;
/// Silence after speech that ends it: the turn passes to the agent.
const TURN_SILENCE: f32 = 1.0;
/// The longest utterance before it is cut anyway.
const LONGEST: f32 = 25.0;
/// Silence fed before each utterance: the streaming encoder drops the
/// first word without a little context.
const LEAD_IN: f32 = 0.5;
/// What the recognizer works at.
pub(super) const RATE: i32 = 16_000;

pub(super) enum Command {
    /// Load this checkpoint now, so the first `Listen` is quick.
    Load(Recognizer),
    Listen(VoicePrefs),
    /// Wait for the wake word.
    Watch(VoicePrefs, WakeWord),
    /// The user is done: report what is left as an ended utterance.
    Finish,
    Stop,
}

struct Loaded {
    recognizer: Recognizer,
    engine: OnlineRecognizer,
}

struct Open {
    input: Input,
    stream: OnlineStream,
    prompt: Option<&'static str>,
    heard: String,
}

/// What the microphone is open for.
enum Mic {
    Listen(Open),
    Watch(Watching),
}

pub(super) fn run(models: Models, commands: Receiver<Command>, report: Report) {
    let mut loaded: Option<Loaded> = None;
    let mut open: Option<Mic> = None;
    loop {
        let command = match &open {
            None => match commands.recv() {
                Ok(command) => Some(command),
                Err(_) => return,
            },
            Some(_) => commands.try_recv().ok(),
        };
        match command {
            Some(Command::Load(recognizer)) => {
                if let Err(problem) = load(&models, &mut loaded, recognizer) {
                    report(VoiceEvent::Failed(problem));
                }
            }
            Some(Command::Listen(prefs)) => {
                open = None;
                match listen(&models, &mut loaded, prefs) {
                    Ok(listening) => open = Some(Mic::Listen(listening)),
                    Err(problem) => report(VoiceEvent::Failed(problem)),
                }
            }
            Some(Command::Watch(prefs, word)) => {
                open = None;
                let opened = ready(&models, &mut loaded, prefs).and_then(|()| watch::open(&models, prefs, word));
                match opened {
                    Ok(watching) => open = Some(Mic::Watch(watching)),
                    Err(problem) => report(VoiceEvent::Failed(problem)),
                }
            }
            Some(Command::Finish) => {
                if let (Some(Mic::Listen(listening)), Some(engine)) = (&mut open, &loaded) {
                    finish(listening, &engine.engine, &report);
                }
            }
            Some(Command::Stop) => open = None,
            None => {}
        }
        let Some(engine) = &loaded else { continue };
        let stepped = match &mut open {
            Some(Mic::Listen(listening)) => step(listening, &engine.engine, &report),
            Some(Mic::Watch(watching)) => watch::step(watching, &engine.engine, &report),
            None => Ok(()),
        };
        if let Err(problem) = stepped {
            open = None;
            report(VoiceEvent::Failed(problem));
        }
    }
}

/// The recognizer `prefs` names is on disk and loaded.
fn ready(models: &Models, loaded: &mut Option<Loaded>, prefs: VoicePrefs) -> Result<(), VoiceProblem> {
    if !models.has_recognizer(prefs.recognizer) {
        return Err(VoiceProblem::Model(format!("{} is not downloaded", prefs.recognizer.checkpoint())));
    }
    load(models, loaded, prefs.recognizer)
}

fn load(models: &Models, loaded: &mut Option<Loaded>, recognizer: Recognizer) -> Result<(), VoiceProblem> {
    if loaded.as_ref().is_some_and(|l| l.recognizer == recognizer) {
        return Ok(());
    }
    *loaded = None;
    let started = std::time::Instant::now();
    let engine = engine(&models.recognizer(recognizer))
        .ok_or_else(|| VoiceProblem::Model(format!("{} would not load", recognizer.checkpoint())))?;
    tracing::info!(checkpoint = recognizer.checkpoint(), took = ?started.elapsed(), "speech recognizer loaded");
    *loaded = Some(Loaded { recognizer, engine });
    Ok(())
}

fn engine(folder: &Path) -> Option<OnlineRecognizer> {
    let file = |name: &str| Some(folder.join(name).to_string_lossy().into_owned());
    let mut config = OnlineRecognizerConfig::default();
    config.model_config.transducer.encoder = file("encoder.int8.onnx");
    config.model_config.transducer.decoder = file("decoder.int8.onnx");
    config.model_config.transducer.joiner = file("joiner.int8.onnx");
    config.model_config.tokens = file("tokens.txt");
    config.model_config.num_threads = threads();
    config.decoding_method = Some("greedy_search".into());
    config.enable_endpoint = true;
    config.rule1_min_trailing_silence = IDLE_SILENCE;
    config.rule2_min_trailing_silence = TURN_SILENCE;
    config.rule3_min_utterance_length = LONGEST;
    OnlineRecognizer::create(&config)
}

/// Transcribes recorded `samples` (tools and tests; the app listens live).
pub(super) fn transcribe(
    models: &Models,
    prefs: VoicePrefs,
    samples: &[f32],
    rate: i32,
) -> Result<String, VoiceProblem> {
    let mut loaded = None;
    load(models, &mut loaded, prefs.recognizer)?;
    let engine = &loaded.as_ref().ok_or_else(|| VoiceProblem::Model("no recognizer".into()))?.engine;
    Ok(decode(engine, prefs.recognizer.prompt(prefs.heard_language()), samples, rate))
}

/// Transcribes `samples` (at `rate`) whole: a phrase already recorded.
pub(super) fn decode(engine: &OnlineRecognizer, prompt: Option<&str>, samples: &[f32], rate: i32) -> String {
    let stream = fresh(engine, prompt);
    stream.accept_waveform(rate, samples);
    stream.accept_waveform(rate, &vec![0.0; rate as usize]);
    stream.input_finished();
    while engine.is_ready(&stream) {
        engine.decode(&stream);
    }
    engine.get_result(&stream).map(|r| r.text.trim().to_owned()).unwrap_or_default()
}

/// Half the cores, two to four: recognition and speech share the machine
/// with the app.
pub(super) fn threads() -> i32 {
    let cores = std::thread::available_parallelism().map_or(4, std::num::NonZero::get);
    (cores / 2).clamp(2, 4) as i32
}

fn listen(models: &Models, loaded: &mut Option<Loaded>, prefs: VoicePrefs) -> Result<Open, VoiceProblem> {
    ready(models, loaded, prefs)?;
    let input = Input::open()?;
    let engine = &loaded.as_ref().ok_or_else(|| VoiceProblem::Model("no recognizer".into()))?.engine;
    let prompt = prefs.recognizer.prompt(prefs.heard_language());
    let stream = fresh(engine, prompt);
    tracing::info!(rate = input.rate, ?prompt, "listening");
    Ok(Open { input, stream, prompt, heard: String::new() })
}

fn fresh(engine: &OnlineRecognizer, prompt: Option<&str>) -> OnlineStream {
    let stream = engine.create_stream();
    if let Some(language) = prompt {
        stream.set_option("language", language);
    }
    stream.accept_waveform(RATE, &vec![0.0; (RATE as f32 * LEAD_IN) as usize]);
    stream
}

/// Ends the utterance now: what the stream holds is decoded to the end
/// and reported as ended, and a fresh stream listens on.
fn finish(open: &mut Open, engine: &OnlineRecognizer, report: &Report) {
    open.stream.accept_waveform(RATE, &vec![0.0; (RATE as f32 * LEAD_IN) as usize]);
    open.stream.input_finished();
    while engine.is_ready(&open.stream) {
        engine.decode(&open.stream);
    }
    let text = engine.get_result(&open.stream).map(|r| r.text.trim().to_owned()).unwrap_or_default();
    report(VoiceEvent::Heard { text, ended: true });
    open.stream = fresh(engine, open.prompt);
    open.heard.clear();
}

/// One read of the microphone through the recognizer. A pause with
/// nothing said is reported too (empty, ended): how long the user stays
/// silent is the reducer's to judge.
fn step(open: &mut Open, engine: &OnlineRecognizer, report: &Report) -> Result<(), VoiceProblem> {
    let samples = open.input.read()?;
    open.stream.accept_waveform(open.input.rate, &samples);
    while engine.is_ready(&open.stream) {
        engine.decode(&open.stream);
    }
    let text = engine.get_result(&open.stream).map(|r| r.text.trim().to_owned()).unwrap_or_default();
    let ended = engine.is_endpoint(&open.stream);
    if ended || text != open.heard {
        report(VoiceEvent::Heard { text: text.clone(), ended });
        open.heard = text;
    }
    if ended {
        open.stream = fresh(engine, open.prompt);
        open.heard.clear();
    }
    Ok(())
}
