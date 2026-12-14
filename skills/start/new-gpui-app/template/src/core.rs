//! Rules and data types with no UI. Tests run them without a window.
//! Put parsers, date rules, and data rules here too.

/// One item in the list.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: i64,
    pub title: String,
    pub notes: String,
    pub starred: bool,
    /// Seconds since 1970.
    pub created_at: i64,
}

/// The sidebar pages. Snapshot mode walks through every case.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    All,
    Starred,
}

impl Page {
    pub const ALL: [Page; 2] = [Page::All, Page::Starred];

    /// Stable id: element ids, file names, and APP_SNAPSHOT_PAGES use it.
    pub fn id(self) -> &'static str {
        match self {
            Page::All => "all",
            Page::Starred => "starred",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Page::All => "All Items",
            Page::Starred => "Starred",
        }
    }

    /// Whether an item shows on this page.
    pub fn shows(self, item: &Item) -> bool {
        match self {
            Page::All => true,
            Page::Starred => item.starred,
        }
    }
}

/// Trims spaces and line breaks, collapses inner runs of spaces, and falls
/// back to "New Item" for an empty title.
pub fn clean_title(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        "New Item".to_string()
    } else {
        words.join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_titles() {
        for (input, expected) in [
            ("Buy milk", "Buy milk"),
            ("  Buy   milk \n", "Buy milk"),
            ("", "New Item"),
            ("   ", "New Item"),
        ] {
            assert_eq!(clean_title(input), expected, "input {input:?}");
        }
    }

    #[test]
    fn starred_page_shows_only_starred_items() {
        let mut item = Item { id: 1, title: "A".into(), notes: String::new(), starred: false, created_at: 0 };
        assert!(Page::All.shows(&item));
        assert!(!Page::Starred.shows(&item));
        item.starred = true;
        assert!(Page::Starred.shows(&item));
    }
}
