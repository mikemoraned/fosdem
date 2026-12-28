#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a test reports failure by panicking"
)]

use lightningcss::stylesheet::{ParserOptions, PrinterOptions, StyleSheet};
use lightningcss::targets::{Features, Targets};

const BOOKMARKS_CSS: &str = include_str!("../../assets/bookmarks.css");

const FLAT_BOOKMARKS_CSS: &str = r#"
.hide-non-bookmarked [data-bookmark-status="false"] {
    display: none;
}

.hide-non-bookmarked button.only-show-bookmarked {
    display: none;
}

.show-all button.show-all {
    display: none;
}

.highlight-bookmarked [data-bookmark-status="true"] {
    border: 1px solid gray;
}

.highlight-bookmarked [data-bookmark-status="false"] {
    border: 1px solid transparent;
}

.navbar-item.is-disabled {
    pointer-events: none;
    color: #7a7a7a;
    opacity: 0.65;
}

[data-bookmark-status="true"] button.bookmark i.empty {
    display: none;
}

[data-bookmark-status="false"] button.bookmark i.filled {
    display: none;
}

dialog#import-dialog, dialog#export-dialog {
    border: none;
    background-color: transparent;
}
"#;

fn flatten(css: &str) -> String {
    let stylesheet = StyleSheet::parse(css, ParserOptions::default()).unwrap();
    let targets = Targets {
        include: Features::Nesting,
        ..Targets::default()
    };
    stylesheet
        .to_css(PrinterOptions {
            targets,
            ..PrinterOptions::default()
        })
        .unwrap()
        .code
}

#[test]
fn test_bookmarks_css_flattens_to_the_flat_rules() {
    assert_eq!(flatten(BOOKMARKS_CSS), flatten(FLAT_BOOKMARKS_CSS));
}
