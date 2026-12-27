//! The speakers of Windows and Mac: each bed is a loop of Bevy's own audio with its volume, and each
//! call a sound that plays once.
use std::sync::Arc;

use bevy::audio::{
    AddAudioSource, ChannelCount, Decodable, PlaybackMode, Sample, SampleRate, Source, Volume,
};
use bevy::prelude::*;

use super::synth::{Bed, Cue, RATE};
use super::Sound;

pub const PRESENT: bool = true;

/// Sound already worked out, sample by sample.
#[derive(Asset, TypePath, Clone)]
pub struct Tape(Arc<[f32]>);

pub struct Reader {
    tape: Arc<[f32]>,
    next: usize,
}

impl Iterator for Reader {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        let sample = self.tape.get(self.next).copied()?;
        self.next += 1;
        Some(sample)
    }
}

impl Source for Reader {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::MIN
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(RATE).expect("the rate is not zero")
    }

    fn total_duration(&self) -> Option<std::time::Duration> {
        None
    }
}

impl Decodable for Tape {
    type Decoder = Reader;

    fn decoder(&self) -> Reader {
        Reader {
            tape: self.0.clone(),
            next: 0,
        }
    }
}

/// A bed that is playing, by its place in [`Bed::ALL`].
#[derive(Component)]
struct Playing(usize);

#[derive(Resource)]
struct Calls([Handle<Tape>; Cue::ALL.len()]);

pub fn plug(app: &mut App) {
    app.add_audio_source::<Tape>()
        .add_systems(Startup, start)
        .add_systems(PostUpdate, (turn, call));
}

fn start(mut commands: Commands, mut tapes: ResMut<Assets<Tape>>) {
    for (i, bed) in Bed::ALL.into_iter().enumerate() {
        commands.spawn((
            Playing(i),
            AudioPlayer(tapes.add(Tape(bed.samples().into()))),
            PlaybackSettings {
                mode: PlaybackMode::Loop,
                volume: Volume::Linear(0.0),
                ..default()
            },
        ));
    }
    commands.insert_resource(Calls(
        Cue::ALL.map(|cue| tapes.add(Tape(cue.samples().into()))),
    ));
}

fn turn(sound: Res<Sound>, mut beds: Query<(&Playing, &mut AudioSink)>) {
    for (bed, mut sink) in &mut beds {
        let level = if sound.on { sound.levels[bed.0] } else { 0.0 };
        sink.set_volume(Volume::Linear(level));
    }
}

fn call(mut commands: Commands, mut sound: ResMut<Sound>, calls: Res<Calls>) {
    let Some(cue) = sound.cue.take().filter(|_| sound.on) else {
        return;
    };
    let which = Cue::ALL.iter().position(|&other| other == cue);
    commands.spawn((
        AudioPlayer(calls.0[which.expect("every call is in the list")].clone()),
        PlaybackSettings {
            mode: PlaybackMode::Despawn,
            volume: Volume::Linear(0.7),
            ..default()
        },
    ));
}
