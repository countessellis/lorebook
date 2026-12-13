use std::fmt;

use super::*;

use crate::defaults::*;

///////////// Element

#[derive(Debug,Clone)]
pub enum Element {
  Library(Library),
  Tome(Tome),
  Story(Story),
  Setting(Setting),
  Character(Character),
  Thing(Thing),
}

impl fmt::Display for Element {
  fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
    match self {
      Self::Library(_)   => write!(f,"library"),
      Self::Tome(_)      => write!(f,"tome"),
      Self::Story(_)     => write!(f,"story"),
      Self::Setting(_)   => write!(f,"setting"),
      Self::Character(_) => write!(f,"character"),
      Self::Thing(_)     => write!(f,"thing"),
    }
  }
}

impl Element {
  pub fn to_lore(&self) -> String {
    match self {
      Self::Library(library) => {
        library.to_lore()
      },
      Self::Tome(tome) => {
        tome.to_lore()
      },
      Self::Story(story) => {
        story.to_lore()
      },
      Self::Setting(setting) => {
        setting.to_lore()
      },
      Self::Character(character) => {
        character.to_lore()
      },
      Self::Thing(thing) => {
        thing.to_lore()
      },
    }
  }

  pub fn to_rust(&self) -> String {
    match self {
      Self::Library(library) => {
        library.to_rust()
      },
      Self::Tome(tome) => {
        tome.to_rust()
      },
      Self::Story(story) => {
        story.to_rust()
      },
      Self::Setting(setting) => {
        setting.to_rust()
      },
      Self::Character(character) => {
        character.to_rust()
      },
      Self::Thing(thing) => {
        thing.to_rust()
      },
    }
  }
}
