pub struct Player {
    name: String,
    score: f64,
    id: u32,
    username: String,
}

impl Player {
    pub fn new(id: u32, name: String, username: String) -> Self {
        Self::validate_name(&name);
        Self::validate_username(&username);

        Self {
            name,
            score: 1000.0,
            id,
            username,
        }
    }

    fn validate_name(name: &str) {
        if name.trim().is_empty() {
            panic!("Name cannot be empty");
        }
    }

    fn validate_username(username: &str) {
        if username.trim().is_empty() {
            panic!("Username cannot be empty");
        }

        if username.contains(char::is_whitespace) {
            panic!("Username cannot contain whitespace");
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn score(&self) -> f64 {
        self.score
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    pub fn username(&self) -> &str {
        &self.username
    }

    pub fn update_score(&mut self, new_score: f64) {
        self.score = new_score;
    }

    pub fn change_name(&mut self, new_name: String) {
        Self::validate_name(&new_name);
        self.name = new_name;
    }

    pub fn change_username(&mut self, new_username: String) {
        Self::validate_username(&new_username);
        self.username = new_username;
    }

    pub fn badge(&self) -> Badge {
        match self.score {
            ..1000.0 => Badge::Bronze,
            1000.0..2000.0 => Badge::Silver,
            2000.0..3000.0 => Badge::Gold,
            3000.0..4000.0 => Badge::Platinum,
            4000.0..5000.0 => Badge::Ruby,
            5000.0..6000.0 => Badge::Diamond,
            6000.0..7000.0 => Badge::Master,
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

