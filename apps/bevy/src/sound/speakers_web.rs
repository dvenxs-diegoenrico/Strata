//! The speakers of a browser, a tablet's included. The browser mixes and loops on a thread of its
//! own, so a slow frame never breaks the sound: the game only hands it the sounds once and turns
//! their volumes. No browser lets a page sound before it is touched, so everything starts on the
//! first press, inside the press itself, which is the one moment Safari accepts.
use std::cell::RefCell;
use std::rc::Rc;

use bevy::prelude::*;
use web_sys::wasm_bindgen::closure::Closure;
use web_sys::wasm_bindgen::{JsCast, JsValue};
use web_sys::{AudioBuffer, AudioContext, AudioContextState, GainNode};

use super::synth::{Bed, Cue, RATE};
use super::Sound;

pub const PRESENT: bool = true;

/// The sounds, worked out one a frame while the game opens, so that the first press only has to hand
/// them over.
#[derive(Default)]
struct Tapes {
    beds: Vec<Vec<f32>>,
    calls: Vec<Vec<f32>>,
}

impl Tapes {
    /// Works out the next one. False when none is left.
    fn next(&mut self) -> bool {
        if let Some(bed) = Bed::ALL.get(self.beds.len()) {
            self.beds.push(bed.samples());
        } else if let Some(cue) = Cue::ALL.get(self.calls.len()) {
            self.calls.push(cue.samples());
        } else {
            return false;
        }
        true
    }
}

struct Desk {
    context: AudioContext,
    beds: Vec<GainNode>,
    calls: Vec<AudioBuffer>,
}

impl Desk {
    fn new(tapes: Tapes) -> Result<Self, JsValue> {
        let context = AudioContext::new()?;
        let tape = |samples: Vec<f32>| -> Result<AudioBuffer, JsValue> {
            let buffer = context.create_buffer(1, samples.len() as u32, RATE as f32)?;
            buffer.copy_to_channel(&samples, 0)?;
            Ok(buffer)
        };
        let mut beds = Vec::new();
        for bed in tapes.beds {
            let source = context.create_buffer_source()?;
            source.set_buffer(Some(&tape(bed)?));
            source.set_loop(true);
            let gain = context.create_gain()?;
            gain.gain().set_value(0.0);
            source.connect_with_audio_node(&gain)?;
            gain.connect_with_audio_node(&context.destination())?;
            source.start()?;
            beds.push(gain);
        }
        let calls = tapes
            .calls
            .into_iter()
            .map(tape)
            .collect::<Result<_, _>>()?;
        Ok(Self {
            context,
            beds,
            calls,
        })
    }

    fn call(&self, cue: Cue) -> Result<(), JsValue> {
        let which = Cue::ALL.iter().position(|&other| other == cue);
        let source = self.context.create_buffer_source()?;
        source.set_buffer(which.map(|which| &self.calls[which]));
        let gain = self.context.create_gain()?;
        gain.gain().set_value(0.7);
        source.connect_with_audio_node(&gain)?;
        gain.connect_with_audio_node(&self.context.destination())?;
        source.start()
    }
}

/// Empty until the page is touched; it stays empty where the browser has no sound to give.
type Shared = Rc<RefCell<Option<Desk>>>;
type Ready = Rc<RefCell<Tapes>>;

struct Speakers {
    desk: Shared,
    tapes: Ready,
    _wake: Closure<dyn FnMut()>,
}

fn hidden() -> bool {
    let page = web_sys::window().and_then(|window| window.document());
    page.is_some_and(|page| page.hidden())
}

pub fn plug(app: &mut App) {
    let desk = Shared::default();
    let tapes = Ready::default();
    let (shared, ready) = (desk.clone(), tapes.clone());
    let mut tried = false;
    let wake = Closure::<dyn FnMut()>::new(move || {
        let mut desk = shared.borrow_mut();
        if desk.is_none() && !tried && !hidden() {
            tried = true;
            let mut tapes = ready.take();
            while tapes.next() {}
            *desk = Desk::new(tapes).ok();
        }
        // Nothing is left sounding behind another page.
        if let Some(desk) = desk.as_ref().filter(|_| hidden()) {
            let _ = desk.context.suspend();
            return;
        }
        // A tablet also stops the sound when a call comes in or the page is left.
        if let Some(desk) = desk.as_ref() {
            if desk.context.state() != AudioContextState::Running {
                let _ = desk.context.resume();
            }
        }
    });
    if let Some(window) = web_sys::window() {
        for event in ["pointerup", "touchend", "keydown"] {
            let _ = window.add_event_listener_with_callback_and_bool(
                event,
                wake.as_ref().unchecked_ref(),
                true,
            );
        }
        if let Some(page) = window.document() {
            let _ = page.add_event_listener_with_callback(
                "visibilitychange",
                wake.as_ref().unchecked_ref(),
            );
        }
    }
    app.insert_non_send(Speakers {
        desk,
        tapes,
        _wake: wake,
    })
    .add_systems(PostUpdate, play);
}

fn play(speakers: NonSend<Speakers>, mut sound: ResMut<Sound>) {
    let cue = sound.cue.take();
    let desk = speakers.desk.borrow();
    let Some(desk) = desk.as_ref() else {
        speakers.tapes.borrow_mut().next();
        return;
    };
    let now = desk.context.current_time();
    for (gain, level) in desk.beds.iter().zip(sound.levels) {
        let level = if sound.on { level } else { 0.0 };
        // Glides there, so that a step between two frames is not heard as a click.
        let _ = gain.gain().set_target_at_time(level, now, 0.05);
    }
    if let Some(cue) = cue.filter(|_| sound.on) {
        let _ = desk.call(cue);
    }
}
