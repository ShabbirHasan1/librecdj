#[derive(Clone, Copy, Debug)]
pub enum Ramping {
    Up,
    Down,
}

impl Ramping {
    pub fn apply(&self, buffer: &mut [f32]) {
        let buffer_size = buffer.len();

        let (mut i, a) = match self {
            Self::Up => (0.0, 1.0),
            Self::Down => (buffer.len() as f32 - 1.0, -1.0),
        };

        let step = 1.0 / (buffer_size - 1) as f32;
        for val in buffer.iter_mut() {
            *val *= (i * step) as f32;
            i += a;
        }
    }
}

#[cfg(test)]
mod test {
    use super::Ramping;
    #[test]
    fn test_ramping_up() {
        let mut buffer = vec![1.0; 8];
        Ramping::Up.apply(&mut buffer);
        assert_eq!(
            buffer,
            vec![0.0; 8]
                .into_iter()
                .enumerate()
                .map(|(i, s)| { 1.0 / (buffer.len() - 1) as f32 * i as f32 })
                .collect::<Vec<f32>>()
        );
    }

    #[test]
    fn test_ramping_down() {
        let mut buffer = vec![1.0; 8];
        Ramping::Down.apply(&mut buffer);
        assert_eq!(
            buffer,
            vec![0.0; 8]
                .into_iter()
                .enumerate()
                .map(|(i, s)| { 1.0 / (buffer.len() - 1) as f32 * (buffer.len() - 1 - i) as f32 })
                .collect::<Vec<f32>>()
        );
    }
}
