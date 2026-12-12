pub struct Player {
    name: String,
    score: f64,
}

impl Player {
    pub fn new(name: String) -> Self {
        Player {
            name: name,
            score: 1000.0,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn score(&self) -> f64 {
        self.score
    }

    pub fn update_score(&mut self, new_score: f64) {
        self.score = new_score;
    }

    pub fn badge(&self) -> Badge {
        match self.score {
            ..999.0 => Badge::Bronze,
            1000.0..=1999.0 => Badge::Silver,
            2000.0..=2999.0 => Badge::Gold,
            3000.0..=3999.0 => Badge::Platinum,
            4000.0..=4999.0 => Badge::Ruby,
            5000.0..=5999.0 => Badge::Diamond,
            6000.0..=6999.0 => Badge::Master,
            _ => Badge::Grandmaster,
        }
    }
}

pub enum Badge {
    Bronze,
    Silver,
    Gold,
    Platinum,
    Ruby,
    Diamond,
    Master,
    Grandmaster,
}

