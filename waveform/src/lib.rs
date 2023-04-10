use std::sync::Arc;
use tracing::debug;

pub type Waveform = Vec<f32>;

pub fn calculate_waveform(
    stereo_audio_samples: Arc<Vec<Vec<f32>>>,
    window_size: usize,
) -> Vec<f32> {
    let len_samples = stereo_audio_samples[0].len();

    let mut window_sums: Vec<f32> = Vec::with_capacity(len_samples / window_size);

    let mut sum_window = 0.0;
    let mut c_sum_window = 0;
    for i in 0..stereo_audio_samples[0].len() {
        let mono_sample = (stereo_audio_samples[0][i] + stereo_audio_samples[1][i]) / 2.0;
        let mono_sample_sqr = mono_sample.powf(2.0);

        sum_window += mono_sample_sqr;
        c_sum_window += 1;
        if c_sum_window == window_size {
            let sum_window_average = sum_window / window_size as f32;
            let sum_window_average_sqrt = sum_window_average.sqrt();
            window_sums.push(sum_window_average_sqrt);
            c_sum_window = 0;
            sum_window = 0.0;
        }
    }

    let window_sums: Vec<f32> = window_sums.iter().map(|s| 20.0 * s.log(10.0)).collect();

    debug!("window_sums: {:?}", &window_sums[5000..5200]);
    window_sums
}
