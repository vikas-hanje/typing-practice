use rand::seq::SliceRandom;

pub const COMMON_WORDS: &[&str] = &[
    "the", "be", "to", "of", "and", "a", "in", "that", "have", "i",
    "it", "for", "not", "on", "with", "he", "as", "you", "do", "at",
    "this", "but", "his", "by", "from", "they", "we", "say", "her", "she",
    "or", "an", "will", "my", "one", "all", "would", "there", "their", "what",
    "so", "up", "out", "if", "about", "who", "get", "which", "go", "me",
    "when", "make", "can", "like", "time", "no", "just", "him", "know", "take",
    "people", "into", "year", "your", "good", "some", "could", "them", "see", "other",
    "than", "then", "now", "look", "only", "come", "its", "over", "think", "also",
    "back", "after", "use", "two", "how", "our", "work", "first", "well", "way",
    "even", "new", "want", "because", "any", "these", "give", "day", "most", "us",
    "is", "was", "are", "been", "has", "had", "were", "done", "said", "very",
    "many", "most", "more", "much", "little", "long", "short", "big", "small", "great",
    "every", "each", "own", "any", "both", "some", "few", "more", "less", "another",
    "life", "world", "man", "woman", "child", "family", "house", "city", "country", "area",
    "water", "food", "air", "light", "sound", "time", "date", "year", "month", "day",
    "thing", "idea", "part", "group", "system", "number", "point", "case", "fact", "word",
    "work", "job", "call", "hand", "eye", "head", "face", "body", "mind", "heart",
    "name", "book", "story", "paper", "power", "law", "god", "money", "war", "peace",
    "love", "friend", "home", "night", "morning", "sun", "moon", "star", "wind", "rain",
    "fire", "earth", "rock", "stone", "gold", "silver", "iron", "tree", "flower", "grass",
    "animal", "bird", "fish", "dog", "cat", "horse", "cow", "pig", "sheep", "goat",
    "car", "bike", "boat", "ship", "plane", "train", "road", "street", "bridge", "door",
    "wall", "window", "floor", "table", "chair", "bed", "glass", "cup", "plate", "knife",
    "fork", "spoon", "key", "box", "bag", "hat", "shoe", "shirt", "coat", "watch",
];

pub fn get_random_words(count: usize) -> Vec<String> {
    let mut rng = rand::thread_rng();
    let mut words = Vec::with_capacity(count);
    for _ in 0..count {
        if let Some(word) = COMMON_WORDS.choose(&mut rng) {
            words.push((*word).to_string());
        }
    }
    words
}
