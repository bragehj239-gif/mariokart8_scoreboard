mod elo_system;
mod leaderboard;
mod player;
use elo_system::EloSystem;

fn main() {
    let elo = EloSystem::new(32.0);

    let ratings = vec![3000.0, 200.0];

    let updated = elo.all_updated_ratings(&ratings);

    println!("{:?}", updated);
}