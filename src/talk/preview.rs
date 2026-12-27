//! The microphone, camera and hand while a device has no seat in the room yet.
use super::CallAction;
use crate::{calls, wire};

wire! {
    pub struct CallPreview {
        pub muted: bool, pub deafened: bool, pub video: bool, pub hand: bool, pub captions: bool,
    }
    pub struct CallAdmission { pub commands: Vec<CallAction>, pub video: bool }
    pub struct CallSharePlan { pub done: Option<bool>, pub check: bool, pub capture: bool }
    pub struct CallShareResult { pub sharing: bool, pub audio: bool, pub announce: bool }
    pub struct CallSetup {
        pub preview: CallPreview,
        pub mute: Option<bool>, pub deafen: Option<bool>, pub camera: Option<bool>,
    }
}

calls! {
    now {
        pub fn call_admission(preview: CallPreview, with_video: bool) -> CallAdmission {
            let mut commands = Vec::new();
            if preview.muted { commands.push(CallAction::QuietMute); }
            if preview.deafened { commands.push(CallAction::Deafen); }
            if preview.captions { commands.push(CallAction::Captions); }
            if preview.hand { commands.push(CallAction::RaiseHand); }
            CallAdmission { commands, video: with_video || preview.video }
        }
        pub fn call_share_plan(
            on: bool, current: bool, sound: bool, seated: bool, locked: bool,
        ) -> CallSharePlan {
            let done = if !on && !current { Some(true) } else if on && !seated && locked { Some(false) } else { None };
            CallSharePlan { done, check: on && seated, capture: on && sound }
        }
        pub fn call_share_result(
            on: bool, started: bool, ended: bool, audio: bool, current: bool,
        ) -> CallShareResult {
            let sharing = on && started && !ended;
            CallShareResult { sharing, audio: sharing && audio, announce: sharing && !current }
        }
        pub fn call_mic_off(preview: CallPreview, locked: bool, blocked: bool) -> bool {
            preview.muted || preview.deafened || locked || blocked
        }
        pub fn call_prepare(
            preview: CallPreview, action: CallAction, on: bool, locked: bool, no_video: bool, blocked: bool,
        ) -> Option<CallSetup> {
            let mut p = preview;
            let (mut mute, mut deafen, mut camera) = (None, None, None);
            match action {
                CallAction::Mute | CallAction::QuietMute => {
                    if !on && locked { return None; }
                    p.muted = on;
                    mute = Some(call_mic_off(p.clone(), locked, blocked));
                }
                CallAction::Deafen => {
                    p.deafened = on;
                    deafen = Some(on);
                    mute = Some(call_mic_off(p.clone(), locked, blocked));
                }
                CallAction::Camera => {
                    if on && no_video { return None; }
                    p.video = on;
                    camera = Some(on);
                }
                CallAction::RaiseHand => p.hand = on,
                CallAction::Captions => p.captions = on,
                CallAction::Away => return None,
            }
            Some(CallSetup { preview: p, mute, deafen, camera })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::Json;
    use CallAction::*;

    #[test]
    fn setup_before_joining() {
        let tape = Json::read(include_str!("../../vectors/space_room_policy_v1.json")).unwrap();
        let mut preview = CallPreview { muted: false, deafened: false, video: false, hand: false, captions: false };
        let mut mic = false;
        let mut frames = vec![];
        for (locked, actions) in [
            (false, vec![(Mute, true)]),
            (true, vec![(Mute, false), (Camera, true)]),
            (false, vec![(Deafen, true), (Mute, false), (Camera, true)]),
            (false, vec![(Deafen, false), (Captions, true), (RaiseHand, true)]),
        ] {
            for (action, on) in actions {
                if let Some(setup) = call_prepare(preview.clone(), action, on, locked, locked, false) {
                    preview = setup.preview;
                    mic = setup.mute.unwrap_or(mic);
                }
            }
            frames.push(Json::from(vec![preview.muted, preview.deafened, preview.video, preview.captions, preview.hand, mic]));
        }
        assert_eq!(frames, tape.get("media").unwrap().list().unwrap());
        let plan = call_admission(preview.clone(), false);
        assert_eq!(plan.commands, vec![Captions, RaiseHand]);
        assert!(plan.video && call_mic_off(preview, false, true));

        let mut current = false;
        let mut shares = vec![];
        for (on, locked, started, ended) in [
            (false, false, true, false), (true, true, true, false), (true, false, false, false),
            (true, false, true, true), (true, false, true, false), (false, false, true, false),
        ] {
            let plan = call_share_plan(on, current, true, false, locked);
            let mut attempts = vec![];
            if plan.done.is_none() {
                attempts.push(on);
                current = call_share_result(on, started, ended, false, current).sharing;
            }
            shares.push(crate::json!([plan.done.unwrap_or(started), current, false, attempts]));
        }
        assert_eq!(shares, tape.get("shares").unwrap().list().unwrap());
    }
}
