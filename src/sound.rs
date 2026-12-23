//! Short synthesised UI blips, so no audio files are needed.
use rodio::{source::SineWave, OutputStream, OutputStreamHandle, Sink, Source};
use std::time::Duration;

thread_local! {
    static OUT: Option<(OutputStream, OutputStreamHandle)> = OutputStream::try_default().ok();
}

pub fn play(notes: &[f32]) {
    let volume = crate::settings::num("volume") / 100.0;
    if volume <= 0.0 {
        return;
    }
    OUT.with(|out| {
        let Some(sink) = out.as_ref().and_then(|o| Sink::try_new(&o.1).ok()) else { return };
        for &f in notes {
            let len = Duration::from_millis(55);
            sink.append(SineWave::new(f).take_duration(len).fade_in(Duration::from_millis(12)).amplify(0.12 * volume));
        }
        sink.detach();
    });
}
pub fn tick() { play(&[660.0]) }
pub fn confirm() { play(&[660.0, 990.0]) }
pub fn back() { play(&[660.0, 440.0]) }
