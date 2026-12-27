//! A recording's mix changes at sample positions. The individual voice tracks stay as recorded.
use crate::recording::GainPoint;
use std::collections::{BTreeSet, HashMap};

#[derive(Default)]
struct Mix {
    faders: HashMap<String, f64>,
    muted: BTreeSet<String>,
    solo: BTreeSet<String>,
    points: HashMap<String, Vec<GainPoint>>,
    revision: u64,
}

enum Control {
    Fader(f64),
    Mute(bool),
    Solo(bool),
}

fn set(group: &mut BTreeSet<String>, who: &str, on: bool) -> bool {
    if on { group.insert(who.into()) } else { group.remove(who) }
}

impl Mix {
    fn fader(&self, who: &str) -> f64 {
        self.faders.get(who).copied().unwrap_or(1.0)
    }

    fn gain(&self, who: &str) -> f64 {
        if self.muted.contains(who) || (!self.solo.is_empty() && !self.solo.contains(who)) {
            return 0.0;
        }
        self.fader(who)
    }

    fn at(&self, who: &str, sample: i64) -> f64 {
        let Some(points) = self.points.get(who) else { return 1.0 };
        let end = points.partition_point(|p| p.sample <= sample);
        points[..end].last().map_or(1.0, |p| p.gain)
    }

    fn clear(&mut self) {
        *self = Self { revision: self.revision.wrapping_add(1), ..Self::default() };
    }

    fn change(&mut self, who: &str, control: Control, sample: i64, among: &[&str]) {
        let mut voices = BTreeSet::from([who]);
        if matches!(control, Control::Solo(_)) {
            voices.extend(among.iter().copied());
        }
        let before: Vec<_> = voices.into_iter().map(|name| (name, self.gain(name))).collect();
        let changed = match control {
            Control::Mute(on) => set(&mut self.muted, who, on),
            Control::Solo(on) => set(&mut self.solo, who, on),
            Control::Fader(value) => {
                let gain = if value.is_nan() { 2.0 } else { value.clamp(0.0, 2.0) };
                if gain == self.fader(who) {
                    return;
                }
                if gain == 1.0 {
                    self.faders.remove(who);
                } else {
                    self.faders.insert(who.into(), gain);
                }
                true
            }
        };
        if !changed {
            return;
        }
        let sample = sample.max(0);
        for (name, was) in before {
            let gain = self.gain(name);
            if gain == was {
                continue;
            }
            let points = self.points.entry(name.into()).or_default();
            match points.last_mut() {
                Some(last) if last.sample >= sample => last.gain = gain,
                _ => points.push(GainPoint { sample, gain }),
            }
        }
        self.revision = self.revision.wrapping_add(1);
    }
}

/// Correct a one-frame clock difference at the smallest step across both channels. Ties take the first pair.
fn drift(samples: &[i16], more: bool) -> Vec<i16> {
    let frames = samples.len() / 2;
    if frames < 4 {
        return samples.to_vec();
    }
    let samples = &samples[..frames * 2];
    let span = if more { 1 } else { 2 };
    let before = (0..frames - span).min_by_key(|&i| {
        let step = |channel: usize| {
            let at = 2 * i + channel;
            u32::from(samples[at].abs_diff(samples[at + 2 * span]))
        };
        step(0) + step(1)
    }).unwrap();
    let split = 2 * (before + 1);
    let mut out = Vec::with_capacity(samples.len() + 2);
    out.extend_from_slice(&samples[..split]);
    if more {
        for i in split..split + 2 {
            out.push(((i32::from(samples[i - 2]) + i32::from(samples[i])) / 2) as i16);
        }
        out.extend_from_slice(&samples[split..]);
    } else {
        out.extend_from_slice(&samples[split + 2..]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::Json;

    #[test]
    fn mix_and_clock_steps() {
        let cases = Json::read(include_str!("../../vectors/call_media_v1.json")).unwrap();
        let mut mix = Mix::default();
        for row in cases.get("mix").unwrap().list().unwrap() {
            let r = row.list().unwrap();
            let control = match r[0].str().unwrap() {
                "fader" => Control::Fader(r[2].real().unwrap()),
                "mute" => Control::Mute(r[2].bool().unwrap()),
                "solo" => Control::Solo(r[2].bool().unwrap()),
                _ => panic!("unknown control"),
            };
            mix.change(r[1].str().unwrap(), control, r[3].int().unwrap(), &["a", "b"]);
            assert_eq!(mix.revision as i64, r[4].int().unwrap());
            assert_eq!(mix.gain("a"), r[5].real().unwrap());
            assert_eq!(mix.gain("b"), r[6].real().unwrap());
        }
        for name in ["a", "b"] {
            let expected = cases.get("points").unwrap().get(name).unwrap().list().unwrap();
            assert_eq!(mix.points[name].len(), expected.len());
            for (point, row) in mix.points[name].iter().zip(expected) {
                let r = row.list().unwrap();
                assert_eq!(point.sample, r[0].int().unwrap());
                assert_eq!(point.gain, r[1].real().unwrap());
            }
        }
        assert_eq!(mix.at("a", 19), 0.0);
        assert_eq!(mix.at("a", 20), 1.25);
        mix.clear();
        assert_eq!(mix.gain("a"), 1.0);
        assert!(mix.points.is_empty());
        for row in cases.get("drift").unwrap().list().unwrap() {
            let r = row.list().unwrap();
            let samples = |i: usize| r[i].list().unwrap().iter().map(|v| v.int().unwrap() as i16).collect::<Vec<_>>();
            assert_eq!(drift(&samples(0), false), samples(1));
            assert_eq!(drift(&samples(0), true), samples(2));
        }
    }
}

use crate::{calls,wire};

wire! {
    /// A mixer snapshot is owned by its recording. Independent previews never share state.
    pub struct RecordingVoice {
        pub key: String,
        pub fader: f64,
        pub muted: bool,
        pub solo: bool,
        pub gain: f64,
        pub points: Vec<GainPoint>,
    }
    pub struct RecordingControls {
        pub voices: Vec<RecordingVoice>,
        pub revision: i64,
    }
}

impl Mix {
    fn restore(state: RecordingControls) -> Self {
        let mut mix=Self{revision:state.revision as u64,..Default::default()};
        for voice in state.voices {
            if voice.muted { mix.muted.insert(voice.key.clone()); }
            if voice.solo { mix.solo.insert(voice.key.clone()); }
            if voice.fader!=1.0 { mix.faders.insert(voice.key.clone(),voice.fader); }
            mix.points.insert(voice.key,voice.points);
        }
        mix
    }

    fn controls(mut self) -> RecordingControls {
        let keys:BTreeSet<String>=self.faders.keys().chain(&self.muted).chain(&self.solo).chain(self.points.keys()).cloned().collect();
        let voices=keys.into_iter().map(|key|RecordingVoice {
            fader:self.fader(&key), muted:self.muted.contains(&key), solo:self.solo.contains(&key),
            gain:self.gain(&key), points:self.points.remove(&key).unwrap_or_default(), key,
        }).collect();
        RecordingControls{voices,revision:self.revision as i64}
    }
}

calls! {
    now {
        /// Effective gain automation, including every voice affected by a solo.
        pub fn recording_change(state: RecordingControls, key: &str, control: &str, value: f64, sample: i64, among: Vec<&str>) -> RecordingControls {
            let mut mix=Mix::restore(state);
            let change=match control {
                "mute"=>Control::Mute(value!=0.0),
                "solo"=>Control::Solo(value!=0.0),
                "clear"=>{mix.clear();return mix.controls();},
                _=>Control::Fader(value),
            };
            mix.change(key,change,sample,&among);
            mix.controls()
        }
        pub fn recording_gain(points: Vec<GainPoint>, sample: i64) -> f64 {
            let mut mix=Mix::default();
            mix.points.insert(String::new(),points);
            mix.at("",sample)
        }
        /// One frame of stereo drift, at the smallest possible discontinuity.
        pub fn music_drift(samples: Vec<i16>, more: bool) -> Vec<i16> {
            drift(&samples,more)
        }
    }
}
