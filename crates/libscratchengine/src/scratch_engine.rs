use crate::{bound_queue::BoundQueue, filter::LowPass};

enum JogWheelInput {
    JogTouch,
    JogRelease,
    Rotate(f64),
}

#[derive(Debug)]
enum ScratchEngineEvent {
    TempoChange(f32),
}

pub struct ScratchEngine {
    ticks_per_interval: u32,
    rpm: f32,
    sample_rate: f32,
    frame_size: usize,
    queue: BoundQueue<(u32, ScratchEngineEvent)>,
    last_tick: Option<Tick>,
    last_tempo: Option<f32>,
}

pub struct Tick {
    time: u32,
    tick: i32,
}

impl ScratchEngine {
    pub fn new(ticks_per_interval: u32, rpm: f32, sample_rate: f32, frame_size: usize) -> Self {
        Self {
            ticks_per_interval,
            rpm,
            sample_rate,
            frame_size,
            queue: BoundQueue::new(20),
            last_tick: None,
            last_tempo: None,
        }
    }

    pub fn on_frame_start(&mut self, frame_size: usize, sample_rate: f32) {
        self.sample_rate = sample_rate;
        self.frame_size = frame_size;
    }

    // Calculating the actual tempo is a bit involved as it depends on the size of that chunk as the resampler
    // is ramping the tempo over all that chunk.
    fn calculate_target_tempo(
        chunk_size: u32,
        sample_rate: f32,
        current_tempo: f32,
        tick: i32,
        ticks_per_round: u32,
        rpm: f32,
    ) -> f32 {
        let rounds_per_second = rpm / 60.0;
        let time_per_round = 1.0 / rounds_per_second;
        let time_advance_secs = time_per_round / (ticks_per_round as f32) * (tick as f32);
        let chunk_len_secs = (1.0 / sample_rate) * (chunk_size as f32);

        (current_tempo + (2.0 * time_advance_secs)) / chunk_len_secs
    }

    pub fn on_tick(&mut self, time: u32, tick: i32) {
        let current_tick = Tick { time, tick };
        let last_tick = self.last_tick.take();

        let last_tick_time = last_tick.as_ref().map(|lt| lt.time).unwrap_or(0);
        let last_tick_tick = last_tick.as_ref().map(|lt| lt.tick).unwrap_or(0);

        if last_tick.is_none() || current_tick.time > last_tick_time {
            // We got a tick with a newer time
            // Push last tick to queue
            let current_tempo: f32 = self.last_tempo.unwrap_or(1.0);
            let chunk_size = current_tick.time - last_tick_time;
            let tempo_change = Self::calculate_target_tempo(
                chunk_size,
                self.sample_rate,
                current_tempo,
                current_tick.tick,
                self.ticks_per_interval,
                self.rpm,
            );
            self.queue
                .push_back((
                    current_tick.time,
                    ScratchEngineEvent::TempoChange(tempo_change),
                ))
                .expect("Full");
            self.last_tempo = Some(tempo_change);
        } else {
            // Seems like a time fuckup, we got an old tick or multiple ticks at the same time
            self.last_tick = Some(Tick {
                time: current_tick.time,
                tick: current_tick.tick + last_tick_tick,
            });
        }

        self.last_tick = Some(current_tick);
    }

    pub fn on_frame_end(&mut self) {
        // Clean up any hanging ticks
        if let Some(last_tick) = self.last_tick.take() {
            let current_tempo: f32 = self.last_tempo.unwrap_or(1.0);
            let chunk_size = self.frame_size as u32 - last_tick.time;
            let tempo_change = Self::calculate_target_tempo(
                chunk_size,
                self.sample_rate,
                current_tempo,
                last_tick.tick,
                self.ticks_per_interval,
                self.rpm,
            );
            self.queue
                .push_back((
                    last_tick.time,
                    ScratchEngineEvent::TempoChange(tempo_change),
                ))
                .expect("Full");
            self.last_tempo = Some(tempo_change);
        }
    }

    pub fn pop_event(&mut self) -> Option<(u32, ScratchEngineEvent)> {
        self.queue.pop_front()
    }
}

#[cfg(test)]
mod test {
    use super::ScratchEngine;

    #[test]
    fn check_scratch_engine() {
        let mut scratch_engine = ScratchEngine::new(2000, 33.0 + 1.0 / 3.0, 44_100.0, 1024);

        scratch_engine.on_frame_start(1024, 48_000.0);
        scratch_engine.on_frame_end();
        assert!(matches!(scratch_engine.pop_event(), None));

        scratch_engine.on_frame_start(1024, 48_000.0);
        scratch_engine.on_tick(124, 1);
        scratch_engine.on_frame_end();
        let event = scratch_engine.pop_event();
        println!("{event:?}");
        assert!(matches!(event, None));
    }
}
