use std::collections::{HashMap};
use std::ops::Sub;

pub fn length_of_longest_substring(s: String) -> i32 {
    let mut str_map: HashMap<char, usize> = HashMap::with_capacity(s.len());
    let mut max_len: usize = 0;

    let mut first_pos: usize = 0;
    for (i, c) in s.char_indices() {
        if let Some(prev_start) = str_map.insert(c, i) {
            first_pos = first_pos.max(prev_start + 1);
        }

        max_len = max_len.max(i + 1 - first_pos);
    }

    max_len as i32
}

#[cfg(test)]
mod tests {
    use crate::question::longest_substr_3::length_of_longest_substring;

    #[test]
    fn longest_substring_example_1() {
        assert_eq!(length_of_longest_substring("abcabcbb".into()), 3);
    }

    #[test]
    fn longest_substring_example_2() {
        assert_eq!(length_of_longest_substring("bbbbb".into()), 1);
    }

    #[test]
    fn longest_substring_example_3() {
        assert_eq!(length_of_longest_substring("pwwkew".into()), 3);
    }

    #[test]
    fn longest_substring_empty() {
        assert_eq!(length_of_longest_substring("".into()), 0);
    }

    #[test]
    fn longest_substring_all_unique() {
        assert_eq!(length_of_longest_substring("abcdef".into()), 6);
    }

    #[test]
    fn longest_substring_example_4() {
        assert_eq!(length_of_longest_substring("abba".into()), 2);
    }
}
