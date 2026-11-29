fn is_cjk(c: char) -> bool {
    matches!(c as u32, 0x3400..=0x9FFF | 0xF900..=0xFAFF)
}

pub fn count_words(s: &str) -> usize {
    s.split_whitespace()
        .map(|token| {
            let cjk = token.chars().filter(|&c| is_cjk(c)).count();
            if cjk > 0 { cjk } else { 1 }
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::count_words;

    #[test]
    fn empty_text_has_no_words() {
        assert_eq!(count_words(""), 0);
        assert_eq!(count_words("   \n\t "), 0);
    }

    #[test]
    fn latin_words_are_counted_by_token() {
        assert_eq!(count_words("great deadlift tip"), 3);
        assert_eq!(count_words("  great   deadlift\ntip  "), 3);
    }

    #[test]
    fn chinese_text_is_counted_by_character() {
        assert_eq!(count_words("背闊肌訓練重點"), 7);
        assert_eq!(count_words("阿基里斯腱"), 5);
    }

    #[test]
    fn mixed_text_counts_each_part_with_its_own_rule() {
        assert_eq!(count_words("背闊肌 training 訓練"), 6);
        assert_eq!(count_words("深蹲 squat 5 組"), 5);
    }

    #[test]
    fn non_cjk_characters_in_a_cjk_token_are_ignored() {
        assert_eq!(count_words("a背闊肌b"), 3);
        assert_eq!(count_words("go!背闊肌👍"), 3);
    }
}
