use libplayer::{PlayMode, Player, PlayerActionSender, PlayerStateReceiver};

/// AudioDeck handles one audio track on the timeline. An AudioDeck
/// can contain an arbitrary number of AudioClips.
pub struct AudioDeck {
    pub player: Player,
    pub player_send_action: PlayerActionSender,
    pub player_recv_state: PlayerStateReceiver,
    pub buffer_out: Vec<Vec<f32>>,
}

impl AudioDeck {
    pub fn new() -> AudioDeck {
        let (player, player_send_action, player_recv_state) = Player::new();
        AudioDeck {
            player,
            player_send_action,
            player_recv_state,
            buffer_out: vec![Vec::<f32>::new(); 2],
        }
    }
    pub fn load_file(&mut self, path: String) {
        self.player.load(path);
    }

    pub fn set_play_mode(&mut self, play_mode: PlayMode) {
        self.player.change_play_mode(play_mode);
    }

    pub fn seek_clip(&mut self, pos: i64) {
        self.player.jump_to(pos)
    }

    pub fn set_tempo_ratio(&mut self, tempo_ratio: f32) -> Option<f32> {
        self.player.change_tempo(tempo_ratio)
    }

    pub fn process(
        &mut self,
        buffer_left: &mut [f32],
        buffer_right: &mut [f32],
        sample_rate_out: usize,
    ) -> f32 {
        self.player
            .proceed_and_fill_buffer(buffer_left, buffer_right, sample_rate_out);
        0.0
    }
}
