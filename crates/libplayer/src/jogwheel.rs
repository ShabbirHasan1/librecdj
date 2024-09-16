use crate::Tempo;

/// Calculates the advance in times from jogwheel tick
pub fn calculate_time_advance_secs(tick: f32, ticks_per_round: u32, rpm: f32) -> f32 {
    let rounds_per_second = rpm / 60.0;
    let time_per_round = 1.0 / rounds_per_second;
    let time_per_tick = time_per_round / (ticks_per_round as f32);
    time_per_tick * tick
}

/// Calculate the tempo that needs to get applied to a chunk to advance x secs.
/// Note: We expect the tempo to get linearly ramped
pub fn calculate_tempo_for_chunk_to_advance_secs(
    chunk_size: u32,
    current_tempo: Tempo,
    time_advance_secs: f32,
) -> Tempo {
    ((2.0 * time_advance_secs) as f64 / chunk_size as Tempo) + current_tempo
}

// Calculating the actual tempo is a bit involved as it depends on the size of that chunk as the resampler
// is ramping the tempo over all that chunk.
pub fn calculate_target_tempo(
    chunk_size: u32,
    current_tempo: Tempo,
    tick: f32,
    ticks_per_round: u32,
    rpm: f32,
) -> Tempo {
    let time_advance_secs = calculate_time_advance_secs(tick, ticks_per_round, rpm);
    calculate_tempo_for_chunk_to_advance_secs(chunk_size, current_tempo, time_advance_secs)
}
