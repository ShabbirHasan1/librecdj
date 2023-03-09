use std::time::Duration;

/// Fills a destination array (buffer) from an input array
/// With start and chunk_size one can define the index and
/// length of the slice that should get written into
/// destination. If this range is out of bound of the source
/// array, all out of bound elements will be filled with zeroes
pub fn fill_buffer(start: i64, chunk_size: usize, source: &[f32], destination: &mut [f32]) {
    // TODO: handle start + chunk_size > destination[0].len()
    if start < 0 {
        // We are filling buffer before the start of any samples

        // So first fill those with zeros
        let pos_first_non_zero = start.unsigned_abs().min(chunk_size as u64) as usize;
        destination[..pos_first_non_zero].fill(0.0);

        // If we can write something, write that
        let pos_last_sample = chunk_size - pos_first_non_zero;
        if pos_last_sample > 0 {
            destination[pos_first_non_zero..chunk_size].clone_from_slice(&source[..pos_last_sample])
        }
    } else if start + chunk_size as i64 > source.len() as i64 {
        if (start as usize) >= source.len() {
            // No samples we can fill, just fill with zeros
            destination.fill(0.0);
            return;
        }

        // We still have source samples that we can fill into output
        let pos_dest_last_non_zero = (source.len() as i64 - start) as usize;

        destination[..pos_dest_last_non_zero]
            .clone_from_slice(&source[start as usize..source.len()]);
        // Fill remaining output buffer with zeros
        destination[pos_dest_last_non_zero..].fill(0.0);
    } else {
        let start = start as usize;
        destination[..chunk_size].clone_from_slice(&source[start..start + chunk_size]);
    }
}

pub trait HHMMSS {
    fn as_hhmmss(&self) -> String;
}

impl HHMMSS for Duration {
    fn as_hhmmss(&self) -> String {
        let minutes = (self.as_secs() / 60) % 60;
        let seconds = self.as_secs() % 60;
        let milli_seconds = self.subsec_millis() / 10;
        format!("{:0>2}:{:0>2}:{:0>2}", minutes, seconds, milli_seconds)
    }
}

#[cfg(test)]
mod test {
    use crate::utils::fill_buffer;

    #[test]
    fn test_fill_buffer() {
        let input = [1.0; 8];

        // Needs to fill whole output with input
        let mut output = [0.0; 8];
        fill_buffer(0, 8, &input, &mut output);
        assert_eq!(output, [1.0; 8]);

        // Needs to fill whole output with zeros
        let mut output = [0.0; 8];
        fill_buffer(-8, 8, &input, &mut output);
        assert_eq!(output, [0.0; 8]);

        // Needs to fill half output with zeros, rest with input
        let input = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
        let mut output = [0.0; 8];
        fill_buffer(-4, 8, &input, &mut output);
        assert_eq!(output, [0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0]);

        // Needs to fill the whole buffer with zeros
        let input = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
        let mut output = [0.0; 8];
        fill_buffer(-16, 8, &input, &mut output);
        assert_eq!(output, [0.0; 8]);

        // Needs to fill first element with input, rest with zeros
        let input = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
        let mut output = [-1.0; 8];
        fill_buffer(7, 8, &input, &mut output);
        assert_eq!(output, [7.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);

        // Needs to fill output with zeros
        let input = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0];
        let mut output = [-1.0; 8];
        fill_buffer(16, 8, &input, &mut output);
        assert_eq!(output, [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    }
}
