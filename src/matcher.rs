/// Score how well `needle` matches `haystack` as a fuzzy subsequence.
///
/// Returns `None` when the characters of `needle` do not appear in order in
/// `haystack`. Higher scores mean tighter matches: consecutive characters and
/// matches at path boundaries are rewarded, gaps and long paths are penalised.
pub fn fuzzy_score(haystack: &str, needle: &str) -> Option<i32> {
    if needle.is_empty() {
        return Some(0);
    }

    let h: Vec<char> = haystack.chars().flat_map(|c| c.to_lowercase()).collect();
    let n: Vec<char> = needle.chars().flat_map(|c| c.to_lowercase()).collect();

    let mut score: i32 = 0;
    let mut cursor = 0usize;
    let mut last_match: Option<usize> = None;

    for &nc in &n {
        let found = (cursor..h.len()).find(|&i| h[i] == nc)?;

        if let Some(prev) = last_match {
            if found == prev + 1 {
                score += 8;
            }
        }
        if found == 0 || is_boundary(h.get(found - 1).copied()) {
            score += 6;
        }
        score -= (found - cursor) as i32;

        last_match = Some(found);
        cursor = found + 1;
    }

    // Prefer shorter paths when the match quality is otherwise equal.
    Some(score - (h.len() as i32 / 8))
}

fn is_boundary(previous: Option<char>) -> bool {
    matches!(previous, Some('/') | Some('_') | Some('-') | Some('.') | Some(' '))
}

#[cfg(test)]
mod tests {
    use super::fuzzy_score;

    #[test]
    fn requires_ordered_subsequence() {
        assert!(fuzzy_score("src/main.rs", "smin").is_some());
        assert!(fuzzy_score("src/main.rs", "nims").is_none());
    }

    #[test]
    fn empty_query_matches_everything() {
        assert_eq!(fuzzy_score("Cargo.toml", ""), Some(0));
    }

    #[test]
    fn consecutive_and_boundary_matches_score_higher() {
        let tight = fuzzy_score("src/preview.rs", "prev").unwrap();
        let loose = fuzzy_score("src/preview.rs", "pvw").unwrap();
        assert!(tight > loose);
    }

    #[test]
    fn matching_is_case_insensitive() {
        assert_eq!(fuzzy_score("README.md", "readme"), fuzzy_score("README.md", "README"));
    }
}
