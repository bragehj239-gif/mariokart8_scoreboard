pub struct Leaderboard {
    players: Vec<Player>,
}

impl Leaderboard {
    pub fn new() -> Self {
        Leaderboard { players: Vec::new() }
    }

    pub fn add_player(&mut self, player: Player) {
        self.players.push(player);
    }

    pub fn get_player(&self, name: &str) -> Option<&Player> {
    }

    pub fn remove_player(&mut self, name: &str) {
    }
}