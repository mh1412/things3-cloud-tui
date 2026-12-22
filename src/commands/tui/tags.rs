use iocraft::prelude::{KeyCode, KeyModifiers};

use super::editor::Input;
use crate::{
    ids::ThingsId,
    store::{Tag, ThingsStore},
};

pub enum TagMode {
    Edit(Vec<ThingsId>),
    Filter,
}

pub enum TagChoice {
    Existing(Tag),
    Create(String),
    All,
}

pub struct TagPicker {
    pub mode: TagMode,
    pub query: Input,
    pub searching: bool,
    pub selected: usize,
}

impl TagPicker {
    pub fn new(mode: TagMode) -> Self {
        Self {
            searching: matches!(mode, TagMode::Filter),
            mode,
            query: Input::default(),
            selected: 0,
        }
    }

    pub fn choices(&self, store: &ThingsStore) -> Vec<TagChoice> {
        let query = tag_name_key(&self.query.value);
        let mut choices: Vec<_> = store
            .tags()
            .into_iter()
            .filter(|tag| {
                tag_name_key(&tag.title).contains(&query)
                    || abbreviation(&tag.title).to_lowercase() == query
            })
            .map(TagChoice::Existing)
            .collect();
        match self.mode {
            TagMode::Filter if query.is_empty() => choices.insert(0, TagChoice::All),
            TagMode::Edit(_) if !query.is_empty() => {
                if let Some(index) = choices.iter().position(|choice| {
                    matches!(choice, TagChoice::Existing(tag) if tag_name_key(&tag.title) == query)
                }) {
                    choices[..=index].rotate_right(1);
                } else {
                    choices.push(TagChoice::Create(self.query.value.trim().to_string()));
                }
            }
            _ => {}
        }
        choices
    }

    pub fn key(&mut self, code: KeyCode, modifiers: KeyModifiers, store: &ThingsStore) {
        if matches!(self.mode, TagMode::Edit(_)) {
            match code {
                KeyCode::Tab => {
                    self.searching = false;
                    return;
                }
                KeyCode::Up | KeyCode::Down => self.searching = false,
                KeyCode::Char('/') if !self.searching && modifiers.is_empty() => {
                    self.searching = true;
                    return;
                }
                _ => {}
            }
        }
        match code {
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down => {
                self.selected =
                    (self.selected + 1).min(self.choices(store).len().saturating_sub(1));
            }
            _ => {
                let old_query = self.query.value.clone();
                self.query.key(code, modifiers, false);
                if self.query.value != old_query {
                    self.selected = 0;
                    self.searching = true;
                }
            }
        }
    }
}

pub fn tag_name_key(title: &str) -> String {
    title.trim().to_lowercase()
}

pub fn abbreviation(title: &str) -> String {
    let mut letters = title
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_uppercase)
        .take(2)
        .collect::<String>();
    while letters.chars().count() < 2 {
        letters.push('·');
    }
    letters
}
