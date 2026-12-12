use crate::player::Player;

pub struct Leaderboard {
    players: Vec<Player>,
    next_id: u32,
}

impl Leaderboard {
    pub fn new() -> Self {
        Self { 
            players: Vec::new(),
            next_id: 1
        }
    }

    pub fn add_player(&mut self, name: String, username: String) {
        if self.players.iter().any(|p| p.username() == username) {
            panic!("Player with username {} already exists", username);
        }

        let player = Player::new(self.next_id, name, username);

        self.players.push(player);
        self.next_id += 1;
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

    pub fn change_username(&mut self, id: u32, new_username: String) {
        if self.players.iter().any(|p| p.username() == new_username) {
            panic!("Player with username {} already exists", new_username);
        }

        match self.get_player_mut(id) {
            Some(player) => player.change_username(new_username),
            None => panic!("Player not found")
        }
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