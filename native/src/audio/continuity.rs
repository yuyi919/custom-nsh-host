//! Exact checks on the render clock. Inputs are synthetic arrays, not recordings.
use super::*;
use std::sync::atomic::Ordering;

const RATE: u32 = 8000;
fn time(i: usize) -> f64 {
    i as f64 / RATE as f64
}
fn engine(samples: Vec<Frame>) -> Mixer {
    let mut mix = Mixer::new(RATE);
    mix.volume(1.).unwrap();
    mix.replace(Some(Asset::clip(samples)));
    mix
}
fn ramp(n: usize) -> Vec<Frame> {
    (1..=n).map(|i| [i as f32 / 128.; 2]).collect()
}

#[test]
fn arbitrary_block_sizes_loop_without_dropped_or_inserted_frames() {
    let input = ramp(9);
    let mut mix = engine(input.clone());
    mix.loop_all().unwrap();
    let mut count = 0;
    for size in [2, 1, 7, 256, 47, 1031, 4096] {
        for _ in 0..size {
            assert_eq!(mix.pull(), Some(input[count % 9]));
            count += 1;
        }
    }
    let info = mix.status();
    assert_eq!(info.loop_count as usize, count / 9);
    assert_eq!(info.position, time(count % 9));
    assert_eq!((info.loop_start, info.loop_end), (0., time(9)));
    mix.seek(0.).unwrap();
    mix.loop_range(time(2), time(5)).unwrap();
    for i in 0..97 {
        assert_eq!(mix.next(), input[2 + i % 3]);
    }
    assert_eq!(mix.status().loop_count, 32);
    mix.loop_range(time(4), time(5)).unwrap();
    for _ in 0..1024 {
        assert_eq!(mix.next(), input[4]);
    }
    assert_eq!(mix.status().loop_count, 1024);
    mix.clear_loop();
    for frame in input.iter().skip(4) {
        assert_eq!(mix.pull(), Some(*frame));
    }
    assert_eq!(mix.pull(), None);
    mix.loop_all().unwrap();
    assert_eq!(mix.next(), input[0]);
    mix.replace(None);
    assert!(!mix.status().looping);
}

#[test]
fn range_permissions_errors_and_seeking() {
    let mut mix = engine(ramp(8));
    mix.loop_range(time(3), time(7)).unwrap();
    for (a, b) in [
        (0., time(9)),
        (-0.1, time(1)),
        (time(2), time(2)),
        (time(3), time(1)),
        (0., time(1) * 0.49),
        (f64::NAN, 0.),
        (0., f64::INFINITY),
    ] {
        assert!(mix.loop_range(a, b).is_err());
        assert_eq!(mix.status().loop_start, time(3));
    }
    mix.seek(time(6)).unwrap();
    assert!(mix.status().looping);
    mix.next();
    assert_eq!(mix.status().position, time(3));
    mix.seek(time(7)).unwrap();
    assert!(!mix.status().looping);
    mix.replace(Some(Asset::fixture(true, None)));
    assert!(mix.loop_all().is_err());
    assert!(mix.loop_range(0., 1.).is_err());
    assert!(mix.can_queue().is_err());
    assert!(mix.transition().is_err());
}

#[test]
fn equal_power_automatic_fade_is_exact_across_blocks() {
    let mut mix = engine(vec![[0.5, 0.]; 8]);
    let id = mix.status().track_id;
    mix.set_crossfade(time(5)).unwrap();
    mix.queue(Asset::clip(vec![[0., 0.5]; 7])).unwrap();
    assert_eq!(mix.status().queue_state, "ready");
    let mut frames = vec![];
    for block in [2, 1, 3, 1, 3] {
        for _ in 0..block {
            frames.push(mix.pull().unwrap());
        }
    }
    assert_eq!(frames.len(), 8 + 7 - 5);
    assert_eq!(frames[0..4], [[0.5, 0.]; 4]);
    assert_eq!(frames[7..], [[0., 0.5]; 3]);
    for [l, r] in &frames[3..8] {
        assert!((l * l + r * r - 0.25).abs() < 1e-6);
    }
    assert!((frames[5][0] - frames[5][1]).abs() < 1e-6);
    assert!(frames[4][0] > frames[5][0] && frames[5][0] > frames[6][0]);
    assert_eq!(mix.pull(), None);
    let result = mix.status();
    assert_eq!(result.track_id, id + 1);
    assert_eq!(result.position, time(7));
    assert_eq!(result.state, "ended");
    assert_eq!(result.queue_state, "empty");
}

#[test]
fn zero_one_and_shorter_clips_join_at_the_right_boundary() {
    for (a, b, fade) in [
        (6, 8, 0),
        (1, 1, 0),
        (4, 1, 10),
        (1, 7, 2),
        (2, 2, 1),
        (5, 2, 15),
        (4, 7, 11),
    ] {
        let mut mix = engine(vec![[0.25; 2]; a]);
        mix.queue(Asset::clip(vec![[0.5; 2]; b])).unwrap();
        mix.set_crossfade(time(fade)).unwrap();
        let overlap = fade.min(a).min(b);
        for i in 0..(a + b - overlap) {
            let frame = mix.pull().expect("no silent gaps");
            if i < a - overlap {
                assert_eq!(frame, [0.25; 2]);
            }
            if i >= a.saturating_sub(1) && overlap > 0 || i >= a {
                assert_eq!(frame, [0.5; 2]);
            }
            assert!(frame[0] > 0.);
        }
        assert_eq!(mix.pull(), None);
    }
}

#[test]
fn loop_defers_queue_but_manual_transition_can_take_over() {
    let mut mix = engine(vec![[0.75; 2]; 6]);
    mix.loop_all().unwrap();
    mix.queue(Asset::clip(vec![[0.25; 2]; 7])).unwrap();
    for _ in 0..6 {
        assert_eq!(mix.next(), [0.75; 2]);
    }
    mix.set_crossfade(time(4)).unwrap();
    mix.transition().unwrap();
    assert!(!mix.status().looping);
    assert_eq!(mix.next(), [0.75; 2]);
    mix.paused = true;
    let s = mix.status();
    assert!(s.transitioning);
    assert_eq!(s.queue_state, "fading");
    assert_eq!(s.fade_progress, 0.25);
    assert!(mix.set_crossfade(0.).is_err());
    assert!(mix.seek(0.).is_err());
    assert!(mix.loop_all().is_err());
    assert!(mix.clear_queue().is_err());
    for _ in 0..10 {
        assert_eq!(mix.pull(), None);
    }
    assert_eq!(mix.status().fade_progress, 0.25);
    mix.resume().unwrap();
    mix.next();
    mix.next();
    assert_eq!(mix.next(), [0.25; 2]);
    assert_eq!(mix.status().position, time(4));
    assert!(!mix.status().transitioning);
    mix.set_crossfade(0.).unwrap();
    mix.queue(Asset::clip(ramp(2))).unwrap();
    mix.transition().unwrap();
    assert_eq!(mix.next(), ramp(2)[0]);
    assert!(mix.set_crossfade(f64::NAN).is_err());
    assert!(mix.set_crossfade(-1.).is_err());
    assert!(mix.set_crossfade(31.).is_err());
}

#[test]
fn pending_or_failed_preload_preserves_current_and_stop_cancels_both() {
    let mut mix = engine(ramp(10));
    let pending = Asset::fixture(false, None);
    mix.queue(pending.clone()).unwrap();
    assert_eq!(mix.status().queue_state, "loading");
    assert!(mix.transition().is_err());
    assert_eq!(mix.next(), ramp(10)[0]);
    mix.clear_queue().unwrap();
    assert!(pending.cancelled().load(Ordering::Acquire));
    mix.queue(Asset::fixture(false, Some("bad input"))).unwrap();
    assert!(mix.transition().is_err());
    let status = mix.status();
    assert_eq!(status.queue_error, "bad input");
    assert_eq!(status.queue_state, "error");
    assert_eq!(status.state, "playing");
    assert_eq!(mix.next(), ramp(10)[1]);
    let a = mix.track.as_ref().unwrap().asset.clone();
    let b = Asset::clip(ramp(12));
    mix.queue(b.clone()).unwrap();
    mix.transition().unwrap();
    mix.next();
    mix.replace(None);
    assert!(a.cancelled().load(Ordering::Acquire));
    assert!(b.cancelled().load(Ordering::Acquire));
    assert_eq!(mix.pull(), None);
    assert_eq!(mix.status().queue_state, "empty");
    assert!(!mix.status().transitioning);
}

#[test]
fn mixed_output_is_finite_limited_and_post_gain() {
    let mut mix = engine(vec![[1., -1.]; 3]);
    mix.queue(Asset::clip(vec![[1., -1.]; 3])).unwrap();
    mix.set_crossfade(time(3)).unwrap();
    mix.effects
        .set(AudioMix {
            width: 2.,
            ..Default::default()
        })
        .unwrap();
    assert_eq!(mix.next(), [1., -1.]);
    assert_eq!(mix.next(), [1., -1.]);
    assert_eq!(mix.status().peak, 1.);
    assert_eq!(mix.status().peak, 0.);
    mix.volume(0.).unwrap();
    assert_eq!(mix.next(), [0.; 2]);
    mix.replace(Some(Asset::clip(vec![[f32::NAN, f32::INFINITY]; 2])));
    mix.volume(1.).unwrap();
    assert_eq!(mix.next(), [0.; 2]);
}

#[test]
fn resuming_an_ended_clip_with_a_pending_queue_never_rewinds() {
    for ready in [false, true] {
        let mut mix = engine(vec![[0.25; 2]]);
        mix.set_crossfade(0.).unwrap();
        assert_eq!(mix.pull(), Some([0.25; 2]));
        let next = Asset::fixture(false, None);
        mix.queue(next.clone()).unwrap();
        mix.paused = true;
        if ready {
            next.result.set(Ok(vec![[0.75; 2]])).unwrap();
        }
        mix.resume().unwrap();
        if !ready {
            assert_eq!(mix.pull(), None);
            next.result.set(Ok(vec![[0.75; 2]])).unwrap();
        }
        assert_eq!(mix.pull(), Some([0.75; 2]));
        mix.resume_pending(true).unwrap();
        assert_eq!(mix.pull(), None);
        mix.resume_pending(false).unwrap();
        assert_eq!(mix.pull(), Some([0.75; 2]));
    }
}
