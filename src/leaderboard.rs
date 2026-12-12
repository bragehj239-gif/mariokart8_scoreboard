use crate::player::Player;

pub struct Leaderboard {
    players: Vec<Player>,
}

impl Leaderboard {
    pub fn new() -> Self {
        Leaderboard { players: Vec::new() }
    }

    pub fn add_player(&mut self, player: Player) {
        if self.players.iter().any(|p| p.id() == player.id()) {
            panic!("Player with ID {} already exists", player.id());
        }

        if self.players.iter().any(|p| p.username() == player.username()) {
            panic!("Player with username {} already exists", player.username());
        }

        self.players.push(player);
    }

    pub fn get_player(&self, id: u32) -> Option<&Player> {
        self.players.iter().find(|player| player.id() == id)
    }

    pub fn get_player_mut(&mut self, id: u32) -> Option<&mut Player> {
        self.players.iter_mut().find(|player| player.id() == id)
    }

    pub fn get_player_by_username(&self, username: &str) -> Option<&Player> {
        self.players.iter().find(|player| player.username() == username)
    }

    pub fn remove_player(&mut self, id: u32) {
        self.players.retain(|player| player.id() != id);
    }

    pub fn sort_by_score(&self) -> Vec<&Player> {
        let mut sorted_players: Vec<&Player> = 
        self.players.iter().collect();

        sorted_players.sort_by(|a, b| {
            b.score().total_cmp(&a.score())
        });

        sorted_players
    }
}