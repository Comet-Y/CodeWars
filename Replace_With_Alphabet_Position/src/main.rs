fn alphabet_position(text: &str) -> String {
    text.to_lowercase().chars().filter(|c| c.is_ascii_alphabetic()).map(|c| (c as u8-'a' as u8+1).to_string()).collect::<Vec<String>>().join(" ").to_string()
}