use std::collections::HashMap;

// Standalone learning notes from the early Rust exercises.
// This file intentionally is not part of the application crate yet.

// Here’s what each function should do:
//
// `clamp(value, min, max)`
// Keeps `value` inside the range `min..max`. If it is too small, return `min`; if too large, return `max`; otherwise return `value`.
fn clamp(value: i32, min: i32, max: i32) -> i32 {
    if value < min {
        return min;
    }

    if value > max {
        return max;
    }

    value
}

fn clamp_v2(value: i32, min: i32, max: i32) -> i32 {
    // value.max(min) - поверне найбільше число між value та min, тобто якщо value - 5, а min - 10, то воно поверне 10, value.min(max) працює навпаки, поверне найменьше з 2 чисел
    value.max(min).min(max)
}

// `isEven(n)`
// Returns `true` if `n` is divisible by 2, otherwise `false`.

fn is_even(n: i32) -> bool {
    n % 2 == 0
}

// `initials(fullName)`
// Takes a full name like `"Ada Lovelace"` and returns initials like `"AL"`. Usually take the first character of each word.

fn initials(full_name: &str) -> String {
    full_name
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .collect::<String>()
        .to_uppercase()
}

// `slugify(title)`
// Converts a title into a URL-friendly string. Example: `"Hello Rust World!"` -> `"hello-rust-engine"`.

fn slugify(title: &str) -> String {
    title
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| word.to_lowercase())
        .collect::<Vec<String>>()
        .join("-")
}

// `countWords(text)`
// Counts how many words are in a string. Split by whitespace, ignore empty spaces.

fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

// `sum(numbers)`
// Adds all numbers in the array and returns the total.

fn sum(numbers: &[i32]) -> i32 {
    numbers.iter().fold(0, |acc, el| acc + el)
}

// better use fold, cause it allows to set initial value, probably better approach
fn sum_v2(numbers: &[i32]) -> i32 {
    numbers
        .iter()
        .copied() // Converts Iterator<Item = &i32> into Iterator<Item = i32>
        .reduce(|acc, el| acc + el)
        .unwrap_or(0) // reduce returns None if the slice is empty
}

// `average(numbers)`
// Returns the average value of the array. If the array is empty, return `null`.

fn average(numbers: &[i32]) -> Option<f64> {
    let number_of_elements = numbers.len();

    if number_of_elements == 0 {
        return None;
    }

    let total_sum = numbers.iter().fold(0, |acc, el| acc + el);

    Some(total_sum as f64 / number_of_elements as f64)
}

fn average_v2(numbers: &[i32]) -> Option<f64> {
    if numbers.is_empty() {
        return None;
    }

    let total_sum: i32 = numbers.iter().sum();

    Some(total_sum as f64 / numbers.len() as f64)
}

// `maxByScore(items)`
// Given objects with `name` and `score`, return the `name` of the item with the highest score. If the array is empty, return `null`.

struct PlayerScore {
    name: String,
    score: i32,
}

fn max_by_score(items: &[PlayerScore]) -> Option<&str> {
    if items.is_empty() {
        return None;
    }

    let highest_score_player = items.iter().reduce(|highest_score_player, player| {
        if player.score > highest_score_player.score {
            player
        } else {
            highest_score_player
        }
    });

    Some(&*highest_score_player?.name)
}

fn max_by_score_v2(items: &[PlayerScore]) -> Option<&str> {
    items
        .iter()
        .max_by_key(|player| player.score)
        .map(|player| player.name.as_str())
}

fn max_by_score_v3(items: &[PlayerScore]) -> Option<&str> {
    items
        .iter()
        .reduce(|highest_score_player, player| {
            if player.score > highest_score_player.score {
                player
            } else {
                highest_score_player
            }
        })
        .map(|player| player.name.as_str())
}

// `parsePort(value)`
// Converts a string to a valid port number. Return the number only if it is in `0..65535`; otherwise return `null`.

// just basically parses number from string, and if it is in range of 0..65535 <u16> type return the result, or else return None
fn parse_port(value: &str) -> Option<u16> {
    value.trim().parse().ok()
}

// `formatBytes(bytes)`
// Converts a byte count into a readable string. Example: `1024` -> `"1 KB"`, `1536` -> `"1.5 KB"`, `1048576` -> `"1 MB"`.

fn format_bytes(bytes: i64) -> String {
    const KB_BYTES_COUNT: f64 = 1024f64;
    const MB_BYTES_COUNT: f64 = KB_BYTES_COUNT * 1024f64;
    const GB_BYTES_COUNT: f64 = MB_BYTES_COUNT * 1024f64;
    const TB_BYTES_COUNT: f64 = GB_BYTES_COUNT * 1024f64;

    let f_bytes = bytes as f64;

    match f_bytes {
        f_bytes if f_bytes < KB_BYTES_COUNT => format!("{f_bytes} b"),
        f_bytes if f_bytes < MB_BYTES_COUNT => {
            format!("{:.1} KB", f_bytes / KB_BYTES_COUNT)
        }
        f_bytes if f_bytes < GB_BYTES_COUNT => {
            format!("{:.1} MB", f_bytes / MB_BYTES_COUNT)
        }
        f_bytes if f_bytes < TB_BYTES_COUNT => {
            format!("{:.1} GB", f_bytes / GB_BYTES_COUNT)
        }
        _ => {
            format!("{:.1} TB", f_bytes / TB_BYTES_COUNT)
        }
    }
}

fn format_bytes_v2(bytes: i64) -> String {
    const KB: f64 = 1024.0;
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

    if bytes < 1024 {
        return format!("{} B", bytes);
    }

    let mut size = bytes as f64;
    let mut unit_index = 0;

    while size >= KB && unit_index < UNITS.len() - 1 {
        size /= KB;
        unit_index += 1;
    }

    format!("{:.1} {}", size, UNITS[unit_index])
}

// Write a function that consumes a String, then refactor it to borrowing.

fn consume(s: String) {
    println!("{s} is consumed");
}

fn borrowing(s: &String) {
    println!("{s} is consumed");
}

fn borrowing_v2(s: &str) {
    println!("{s} is borrowed");
}

// Implement a function that counts words without cloning strings.
fn count_words_in_string(s: &str) -> usize {
    s.split_whitespace().count()
}

// Parse a small text input into Vec and HashMap counts.
struct VecAndHashMap<'a> {
    vec: Vec<&'a str>,
    hash_map: HashMap<String, usize>,
}

// розібратись з лайфтаймами, бо поки це блять якась чорна магія
fn text_to_vec_and_hash_map<'a>(s: &'a str) -> VecAndHashMap<'a> {
    let mut vec: Vec<&str> = Vec::new();
    let mut hash_map: HashMap<String, usize> = HashMap::new();

    s.split_whitespace().for_each(|word| {
        vec.push(word);

        hash_map
            .entry(String::from(word))
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    });

    VecAndHashMap { vec, hash_map }
}

fn text_to_vec_and_hash_map_v2<'a>(s: &'a str) -> VecAndHashMap<'a> {
    let mut vec: Vec<&str> = Vec::new();
    let mut hash_map: HashMap<String, usize> = HashMap::new();

    for word in s.split_whitespace() {
        vec.push(word);

        hash_map
            .entry(String::from(word))
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    VecAndHashMap { vec, hash_map }
}
