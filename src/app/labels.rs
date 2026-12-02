//! Queue label helpers for the (possibly repeated) tags MPD reports.

use super::*;
use crate::sanitize::sanitize_text;
use mpd_client::tag::Tag;

/// The song's title (preferred reported value, trimmed and sanitized).
pub(crate) fn song_title(song: &Song) -> Option<String> {
  tag_value(song, Tag::Title)
}

/// The song's artist (preferred reported value, trimmed and sanitized).
pub(crate) fn song_artist(song: &Song) -> Option<String> {
  tag_value(song, Tag::Artist)
}

/// The song's album (preferred reported value, trimmed and sanitized).
pub(crate) fn song_album(song: &Song) -> Option<String> {
  tag_value(song, Tag::Album)
}

fn tag_value(song: &Song, tag: Tag) -> Option<String> {
  preferred_value(song.tags.get(&tag)?)
}

fn preferred_value(values: &[String]) -> Option<String> {
  // WAV can expose a lossy RIFF INFO value before the Unicode ID3 value.
  // Preserve order among good candidates and retain a question-mark title
  // if there is no better value; do not strip punctuation from any label.
  let mut fallback = None;
  for raw in values {
    let value = sanitize_text(raw.trim());
    if value.is_empty() {
      continue;
    }
    if value != "?" && !value.contains("??") {
      return Some(value);
    }
    fallback.get_or_insert(value);
  }
  fallback
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn prefers_readable_duplicate_tags() {
    let pick =
      |values: &[&str]| preferred_value(&values.iter().map(|s| s.to_string()).collect::<Vec<_>>());
    assert_eq!(pick(&["????", "完美主义"]).as_deref(), Some("完美主义"));
    assert_eq!(
      pick(&["???.????", "我落泪·情绪零落"]).as_deref(),
      Some("我落泪·情绪零落")
    );
    assert_eq!(pick(&["Why?", "Other"]).as_deref(), Some("Why?"));
    assert_eq!(pick(&["??"]).as_deref(), Some("??"));
    assert_eq!(pick(&["\x1b", " "]), None);
  }
}
