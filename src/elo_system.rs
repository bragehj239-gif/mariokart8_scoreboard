pub struct EloSystem {
    k_factor: f64,
}

impl EloSystem {
    pub fn new(k_factor: f64) -> Self {
        EloSystem {k_factor}
    }

    pub fn expected_score(rating_a: f64, rating_b: f64) -> f64 {
        1.0 / (1.0 + 10.0_f64.powf((rating_b - rating_a) / 400.0))
    }

    pub fn average_expected_score(rating_a: f64, opponents: &[f64]) -> f64 {
        let mut total_expected_score = 0.0;
        for opponent_rating in opponents {
            total_expected_score += EloSystem::expected_score(rating_a, *opponent_rating);
        }
        total_expected_score / opponents.len() as f64
    }

    pub fn all_expected_scores(ratings: &[f64]) -> Vec<f64> {
        if ratings.len() < 2 ||ratings.len() > 8{
            panic!("A match must contain between 2 and 8 players");
        }
        let mut expected_scores: Vec<f64> = Vec::new();
        for i in 0..ratings.len() {
            let opponents = &[&ratings[..i], &ratings[i + 1..]].concat();

            expected_scores.push(EloSystem::average_expected_score(ratings[i], opponents));
        }

        expected_scores
    }

    pub fn actual_score(ratings: &[f64]) -> Vec<f64> {
        let total_players = ratings.len();
        let mut actual_scores: Vec<f64> = Vec::new();
        for i in 0..total_players {
            actual_scores.push((total_players - i - 1) as f64 / (total_players - 1) as f64);
        }

        actual_scores
    }

    pub fn update_rating(&self, 
        current_rating: f64, 
        actual_score: f64, 
        expected_score: f64
    ) -> f64 {
        current_rating + self.k_factor * (actual_score - expected_score)
    }

    pub fn all_updated_ratings(&self, ratings: &[f64]) -> Vec<f64> {
        let mut updated_ratings = Vec::new();
        let expected_scores = EloSystem::all_expected_scores(ratings);
        let actual_scores = EloSystem::actual_score(ratings);
        for i in 0..ratings.len() {
            updated_ratings.push(self.update_rating(
                ratings[i],
                actual_scores[i],
                expected_scores[i]
            ))
        }
        updated_ratings
    }
}