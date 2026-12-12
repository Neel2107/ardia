const ADJECTIVES: [&str; 24] = [
    "Quiet", "Swift", "Lucky", "Sleepy", "Brave", "Clever", "Cosmic", "Gentle", "Mellow", "Nimble",
    "Plucky", "Sunny", "Witty", "Zesty", "Breezy", "Curious", "Dapper", "Fuzzy", "Jolly", "Misty",
    "Noble", "Rusty", "Silky", "Velvet",
];

const CREATURES: [(&str, &str); 16] = [
    ("Otter", "🦦"),
    ("Fox", "🦊"),
    ("Owl", "🦉"),
    ("Panda", "🐼"),
    ("Koala", "🐨"),
    ("Penguin", "🐧"),
    ("Hedgehog", "🦔"),
    ("Octopus", "🐙"),
    ("Frog", "🐸"),
    ("Tiger", "🐯"),
    ("Whale", "🐳"),
    ("Sloth", "🦥"),
    ("Raccoon", "🦝"),
    ("Flamingo", "🦩"),
    ("Turtle", "🐢"),
    ("Bee", "🐝"),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    pub name: String,
    pub art: &'static str,
}

fn hash(text: &str) -> u32 {
    let mut h: u32 = 2_166_136_261;
    for unit in text.encode_utf16() {
        h = (h ^ u32::from(unit)).wrapping_mul(16_777_619);
    }
    h
}

pub fn identity(install_id: &str) -> Identity {
    let h = hash(install_id);
    let creature = CREATURES[(h as usize) % CREATURES.len()];
    let adjective = ADJECTIVES[((h as usize) / CREATURES.len()) % ADJECTIVES.len()];
    Identity {
        name: format!("{adjective} {}", creature.0),
        art: creature.1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_is_stable_and_does_not_display_the_install_id() {
        let id = "d0a3-3076-4a1c";
        let me = identity(id);
        assert_eq!(identity(id), me);
        assert!(!me.name.contains("d0a3"));
        assert!(!me.art.is_empty());
    }
}
