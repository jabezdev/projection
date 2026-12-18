use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::convert::*;
use super::output::*;
use super::*;

fn format(rate: u32, channels: u16) -> DeviceFormat {
    DeviceFormat { rate, channels }
}

#[test]
fn conversion_resamples_and_maps_channels_without_losing_frames() {
    let mut converter = Converter::new(format(1_000, 1), format(2_000, 2));
    let mut consumed = 0;
    let mut out = vec![0.0; 2 * 8];
    converter.fill(&mut out, |input| {
        consumed += input.len();
        for (i, sample) in input.iter_mut().enumerate() {
            *sample = (i + 1) as f32;
        }
    });
    assert_eq!(consumed, 4, "8 device frames at twice the rate use 4 session frames");
    let left: Vec<f32> = out.chunks(2).map(|f| f[0]).collect();
    assert_eq!(left, [0.0, 0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 3.5], "interpolated from the previous block's last frame (silence)");
    assert!(out.chunks(2).all(|f| f[0] == f[1]), "mono is copied to both channels");

    let mut total = 0;
    for _ in 0..1_000 {
        converter.fill(&mut out[..2 * 7], |input| total += input.len());
    }
    assert_eq!(total, 3_500);
}

#[test]
fn stereo_mixes_down_to_a_mono_device_and_extra_channels_are_silent() {
    assert_eq!(map_channel(&[0.2, 0.6], 0, 1), 0.4);
    assert_eq!(map_channel(&[0.2, 0.6], 1, 6), 0.6);
    assert_eq!(map_channel(&[0.2, 0.6], 4, 6), 0.0);
    let mut converter = Converter::new(format(48_000, 2), format(48_000, 1));
    let mut out = vec![0.0; 4];
    converter.fill(&mut out, |input| input.copy_from_slice(&[1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0]));
    assert_eq!(out, [0.0, 0.5, 0.5, 0.5], "output runs one frame behind: it starts from the previous block's last frame");
}

#[test]
fn a_failed_stream_is_reopened_with_the_original_session_format() {
    use std::sync::atomic::AtomicUsize;
    let calls = Arc::new(Mutex::new(Vec::new()));
    let failures = Arc::new(AtomicUsize::new(0));
    let flag: Arc<Mutex<Option<Arc<AtomicBool>>>> = Arc::default();
    let output = {
        let (calls, failures, flag) = (calls.clone(), failures.clone(), flag.clone());
        AudioOutput::supervise(move |_slot, failed, session| {
            calls.lock().unwrap().push(session);
            *flag.lock().unwrap() = Some(failed);
            if session.is_some() && failures.fetch_add(1, Ordering::AcqRel) == 0 {
                anyhow::bail!("device unavailable");
            }
            Ok(((), session.unwrap_or(format(48_000, 2))))
        })
        .unwrap()
    };
    assert_eq!(output.format, format(48_000, 2));
    flag.lock().unwrap().as_ref().unwrap().store(true, Ordering::Release);
    assert!(output.failed());
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while calls.lock().unwrap().len() < 3 || output.failed() {
        assert!(std::time::Instant::now() < deadline, "not recovered: {:?}", calls.lock().unwrap());
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(*calls.lock().unwrap(), [None, Some(format(48_000, 2)), Some(format(48_000, 2))]);
    assert_eq!(output.format, format(48_000, 2), "sessions keep their format");
}

#[test]
fn paused_sessions_output_silence_and_hold_the_clock() {
    let audio = SessionAudio::new(1_000, 1);
    audio.ring.push(&[0.5; 100]);
    let mut out = [1.0; 10];
    audio.render(&mut out, 0);
    assert_eq!(out, [0.0; 10]);
    assert_eq!(audio.position(1_000_000), 0);
    assert_eq!(audio.ring.len(), 100, "nothing consumed while paused");
}

#[test]
fn running_sessions_ramp_to_their_gain_and_advance_the_clock_by_frames_heard() {
    let audio = SessionAudio::new(1_000, 2);
    audio.ring.push(&[0.5; 80]);
    audio.set_running(true);
    audio.set_gain(0.5);
    let mut out = [0.0; 20];
    audio.render(&mut out, 1_000_000);
    assert!(out[0] > 0.0 && out[0] < 0.25 && out.windows(2).all(|w| w[1] >= w[0]), "the gain ramps in instead of jumping: {out:?}");
    assert_eq!(audio.position(1_000_000), 0);
    assert_eq!(audio.position(1_010_000), 10_000);
    audio.render(&mut out, 1_010_000);
    assert_eq!(out, [0.25; 20]);
    assert_eq!(audio.position(1_015_000), 15_000);
}

#[test]
fn pausing_fades_out_instead_of_cutting_the_waveform() {
    let audio = SessionAudio::new(1_000, 1);
    audio.ring.push(&[0.5; 100]);
    audio.set_running(true);
    audio.render(&mut [0.0; 20], 0);
    audio.set_running(false);
    let mut out = [0.0; 20];
    audio.render(&mut out, 20_000);
    assert!(out[0] > 0.4 && out.windows(2).all(|w| w[1] <= w[0]) && out[19] == 0.0, "{out:?}");
    let left = audio.ring.len();
    audio.render(&mut out, 40_000);
    assert_eq!((out, audio.ring.len()), ([0.0; 20], left), "silent and still once faded");
}

#[test]
fn a_restart_reanchors_the_clock_once_the_consumer_flushes() {
    let audio = Arc::new(SessionAudio::new(1_000, 1));
    *audio.attached.lock().unwrap() = true;
    audio.set_running(true);
    audio.ring.push(&[0.1; 50]);
    let mut out = [0.0; 10];
    audio.render(&mut out, 0);
    let consumer = {
        let audio = audio.clone();
        std::thread::spawn(move || {
            let mut out = [0.0; 10];
            for i in 0..100 {
                audio.render(&mut out, i * 10_000);
                std::thread::sleep(Duration::from_millis(1));
            }
        })
    };
    let started = std::time::Instant::now();
    audio.restart(60_000_000, 1.0);
    assert!(started.elapsed() < Duration::from_millis(50), "a restart never waits for the output");
    assert_eq!(audio.position(0), 60_000_000);
    consumer.join().unwrap();
    assert!(audio.ring.is_empty());
    assert_eq!(audio.position(10_000_000), 60_000_000, "no samples after the flush, so no progress");
}

#[test]
fn a_session_never_routed_to_the_device_restarts_without_waiting() {
    let audio = SessionAudio::new(1_000, 1);
    audio.ring.push(&[0.1; 50]);
    let started = std::time::Instant::now();
    audio.restart(5_000_000, 1.0);
    assert!(started.elapsed() < Duration::from_millis(100), "a prepared session must not wait for a consumer");
    assert!(audio.ring.is_empty());
    assert_eq!(audio.position(0), 5_000_000);
}

#[test]
fn after_a_seek_the_output_waits_for_a_refill_instead_of_counting_underruns() {
    let audio = SessionAudio::new(1_000, 1);
    *audio.attached.lock().unwrap() = true;
    audio.set_running(true);
    audio.ring.push(&[0.1; 200]);
    audio.render(&mut [1.0; 20], 0);
    let mut out = [1.0; 10];
    audio.restart(0, 1.0);
    audio.ring.push(&[0.3; 20]);
    audio.render(&mut out, 10_000);
    assert_eq!(out, [0.0; 10], "silence while the new position refills");
    assert_eq!(audio.underruns.load(Ordering::Relaxed), 0);
    audio.ring.push(&[0.3; 40]);
    audio.render(&mut out, 20_000);
    assert_eq!(out, [0.3; 10]);
    assert_eq!(audio.position(20_000), 0);
    assert_eq!(audio.position(30_000), 10_000);
}

#[test]
fn a_short_clip_plays_even_when_it_ends_before_the_refill_target() {
    let audio = SessionAudio::new(1_000, 1);
    audio.set_running(true);
    audio.restart(0, 1.0);
    audio.ring.push(&[0.2; 5]);
    audio.drained.store(true, Ordering::Release);
    let mut out = [0.0; 10];
    audio.render(&mut out, 0);
    assert!(out[..5].iter().all(|&s| s > 0.0) && out[5..] == [0.0; 5], "{out:?}");
    assert_eq!(audio.underruns.load(Ordering::Relaxed), 0);
}

#[test]
fn the_mixer_sums_its_inputs_and_applies_the_master_gain() {
    let mixer = Mixer::default();
    let (video, music) = (Arc::new(SessionAudio::new(1_000, 1)), Arc::new(SessionAudio::new(1_000, 1)));
    for (audio, level) in [(&video, 0.2), (&music, 0.3)] {
        audio.ring.push(&[level; 200]);
        audio.set_running(true);
        mixer.attach(audio.clone());
    }
    mixer.set_master(0.5);
    let (mut out, mut scratch) = ([0.0; 20], Vec::new());
    mixer.render(&mut out, &mut scratch, 0);
    mixer.render(&mut out, &mut scratch, 20_000);
    assert!(out.iter().all(|s| (s - 0.25).abs() < 1e-6), "{out:?}");
    mixer.detach(&video);
    mixer.render(&mut out, &mut scratch, 40_000);
    assert!(out[0] > 0.15 && out[19] - 0.15 < 1e-6, "the detached input fades out: {out:?}");
    mixer.render(&mut out, &mut scratch, 60_000);
    assert!(out.iter().all(|s| (s - 0.15).abs() < 1e-6), "{out:?}");
    let left = video.ring.len();
    mixer.render(&mut out, &mut scratch, 80_000);
    assert_eq!(video.ring.len(), left, "a faded, detached input is no longer pulled");
}

#[test]
fn a_silent_input_leaves_the_mixer_at_once() {
    let mixer = Mixer::default();
    let audio = Arc::new(SessionAudio::new(1_000, 1));
    audio.ring.push(&[0.5; 20]);
    mixer.attach(audio.clone());
    mixer.detach(&audio);
    let (mut out, mut scratch) = ([0.0; 10], Vec::new());
    audio.set_running(true);
    mixer.render(&mut out, &mut scratch, 0);
    assert_eq!((out, audio.ring.len()), ([0.0; 10], 20));
}

#[test]
fn the_mixer_clips_instead_of_wrapping() {
    let mixer = Mixer::default();
    for _ in 0..2 {
        let audio = Arc::new(SessionAudio::new(1_000, 1));
        audio.ring.push(&[0.8; 40]);
        audio.set_running(true);
        mixer.attach(audio);
    }
    let (mut out, mut scratch) = ([0.0; 20], Vec::new());
    mixer.render(&mut out, &mut scratch, 0);
    mixer.render(&mut out, &mut scratch, 20_000);
    assert_eq!(out, [1.0; 20]);
}

#[test]
fn channel_routes_pack_unpack_and_map_multichannel_frames() {
    for route in [
        AudioChannelRoute::Stereo { first: 0 },
        AudioChannelRoute::Stereo { first: 2 },
        AudioChannelRoute::Mono { channel: 0 },
        AudioChannelRoute::Mono { channel: 1 },
        AudioChannelRoute::Mono { channel: 3 },
        AudioChannelRoute::MonoSum,
    ] {
        assert_eq!(AudioChannelRoute::unpack(route.pack()), route);
    }

    let mut ch4 = [0.0f32; 4];
    route_frame(&[0.2, 0.8], &mut ch4, AudioChannelRoute::Stereo { first: 2 });
    assert_eq!(ch4, [0.0, 0.0, 0.2, 0.8]);

    let mut stereo = [0.0f32; 2];
    route_frame(&[0.2, 0.8], &mut stereo, AudioChannelRoute::Mono { channel: 1 });
    assert_eq!(stereo, [0.0, 0.5]);

    let mut mono_sum = [0.0f32; 2];
    route_frame(&[0.2, 0.8], &mut mono_sum, AudioChannelRoute::MonoSum);
    assert_eq!(mono_sum, [0.5, 0.5]);

    let mut fallback = [0.0f32; 2];
    route_frame(&[0.3, 0.7], &mut fallback, AudioChannelRoute::Stereo { first: 4 });
    assert_eq!(fallback, [0.3, 0.7]);
}

#[test]
fn mixer_routes_buses_to_separate_channel_pairs_and_tracks_peaks() {
    let mixer = Mixer::default();
    let video = Arc::new(SessionAudio::new(1_000, 2));
    video.set_bus(AudioBusKind::Video);
    video.set_route(AudioChannelRoute::Stereo { first: 0 });
    video.ring.push(&[0.2, 0.4].repeat(40));
    video.set_running(true);
    mixer.attach(video);

    let music = Arc::new(SessionAudio::new(1_000, 2));
    music.set_bus(AudioBusKind::Music);
    music.set_route(AudioChannelRoute::Stereo { first: 2 });
    music.ring.push(&[0.6, 0.8].repeat(40));
    music.set_running(true);
    mixer.attach(music);

    let (mut out, mut scratch) = ([0.0; 4 * 20], Vec::new());
    mixer.render_routed(&mut out, &mut scratch, 0, 4);
    mixer.render_routed(&mut out, &mut scratch, 20_000, 4);
    let last = &out[4 * 19..];
    assert!((last[0] - 0.2).abs() < 1e-5 && (last[1] - 0.4).abs() < 1e-5);
    assert!((last[2] - 0.6).abs() < 1e-5 && (last[3] - 0.8).abs() < 1e-5);

    let levels = mixer.take_levels();
    assert!((levels.video - 0.4).abs() < 1e-4);
    assert!((levels.music - 0.8).abs() < 1e-4);
    assert!((levels.master - 0.8).abs() < 1e-4);
    assert_eq!(mixer.take_levels(), MixerLevels::default());
}

#[test]
fn crossfade_overlaps_leaving_and_entering_tracks_smoothly() {
    let mixer = Mixer::default();
    let old_track = Arc::new(SessionAudio::new(1_000, 1));
    old_track.set_bus(AudioBusKind::Music);
    old_track.ring.push(&[0.8; 300]);
    old_track.set_running(true);
    mixer.attach(old_track.clone());
    let (mut out, mut scratch) = ([0.0; 20], Vec::new());
    mixer.render(&mut out, &mut scratch, 0);
    mixer.render(&mut out, &mut scratch, 20_000);
    assert!((out[19] - 0.8).abs() < 1e-5);

    let next_track = Arc::new(SessionAudio::new(1_000, 1));
    next_track.set_bus(AudioBusKind::Music);
    next_track.ring.push(&[0.8; 300]);
    next_track.set_fade_in(100);
    next_track.set_running(true);
    mixer.detach_with_fade(&old_track, 100);
    mixer.attach(next_track.clone());

    for block in 0..6 {
        mixer.render(&mut out, &mut scratch, (block + 2) * 20_000);
        assert!(out.iter().all(|&s| (s - 0.8).abs() < 0.08), "crossfade stays near constant level: {out:?}");
    }
    assert!(old_track.silent());
}

#[test]
fn test_chime_plays_and_leaves_the_mixer_when_drained() {
    let mixer = Mixer::default();
    let samples = test_chime_samples(1_000, 2);
    assert!(!samples.is_empty());
    let audio = Arc::new(SessionAudio::new(1_000, 2));
    audio.set_auto_leave(true);
    audio.ring.push(&samples);
    audio.drained.store(true, Ordering::Release);
    audio.set_running(true);
    mixer.attach(audio.clone());

    let (mut out, mut scratch) = (vec![0.0; 200], Vec::new());
    let mut heard = 0f32;
    for i in 0..10 {
        mixer.render_routed(&mut out, &mut scratch, i * 100_000, 2);
        for &s in &out {
            heard = heard.max(s.abs());
        }
    }
    assert!(heard > 0.1);
    assert!(audio.is_leaving() && audio.silent());
}

#[test]
fn crash_safe_wav_writer_checkpoints_header_and_measures_duration() {
    let path = std::env::temp_dir().join(format!("palto-wav-{}.wav", std::process::id()));
    let mut writer = CrashSafeWavWriter::create(&path, 48_000, 2).unwrap();
    let half_second = vec![0.5f32; 48_000];
    writer.write_f32(&half_second).unwrap();
    writer.checkpoint().unwrap();

    assert_eq!(read_wav_duration_ms(&path), Some(500));
    writer.write_f32(&half_second).unwrap();
    let total = writer.finalize().unwrap();
    assert_eq!(total, 44 + 48_000 * 4);
    assert_eq!(read_wav_duration_ms(&path), Some(1_000));
    let bytes = std::fs::read(&path).unwrap();
    assert_eq!(&bytes[0..4], b"RIFF");
    assert_eq!(&bytes[8..12], b"WAVE");
    assert_eq!(u32::from_le_bytes(bytes[40..44].try_into().unwrap()), 48_000 * 4);
    let _ = std::fs::remove_file(&path);
}

#[test]
fn program_recorder_writes_wav_and_holds_elapsed_while_paused() {
    let path = std::env::temp_dir().join(format!("palto-rec-{}.wav", std::process::id()));
    let ring = Arc::new(crate::ring::SampleRing::new(96_000));
    let recorder = AudioRecorder::start_program(ring.clone(), 48_000, 2, &path).unwrap();
    ring.push(&vec![0.4f32; 9_600]);
    std::thread::sleep(Duration::from_millis(80));
    assert_eq!(recorder.elapsed_ms(), 100);
    assert!(recorder.take_level() > 0.3);

    recorder.set_paused(true);
    ring.push(&vec![0.7f32; 9_600]);
    std::thread::sleep(Duration::from_millis(80));
    assert_eq!(recorder.elapsed_ms(), 100, "elapsed time holds while paused");
    assert!(recorder.take_level() > 0.6, "meter stays live while paused");

    let bytes = recorder.stop();
    assert_eq!(bytes, 44 + 9_600 * 2);
    assert_eq!(read_wav_duration_ms(&path), Some(100));
    let _ = std::fs::remove_file(&path);
}
