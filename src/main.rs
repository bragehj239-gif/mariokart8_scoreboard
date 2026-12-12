mod elo_system;
mod leaderboard;
mod player;

use leaderboard::Leaderboard;

fn main() {
    let mut leaderboard = Leaderboard::new();

    leaderboard.add_player("Mario".to_string(), "mario123".to_string());
    leaderboard.add_player("Luigi".to_string(), "luigi123".to_string());
    leaderboard.add_player("Yoshi".to_string(), "yoshi123".to_string());

    match leaderboard.get_player_mut(2) {
        Some(player) => player.update_score(1400.0),
        None => panic!("Player not found"),
    }

    for player in leaderboard.sort_by_score() {
        println!("{}: {}", player.name(), player.score());
    }
}