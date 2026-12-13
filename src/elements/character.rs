use ellis_std::collections::Table;

use super::*;

///////////// Character

#[derive(Debug,Clone)]
pub struct Character {
  pub label:  String,
  pub name:   String,
  pub things: Table<Element>,
}

impl Character {
  pub fn new(label: impl Into<String>, name: impl Into<String>) -> Self {
    Self {
      label:  label.into(),
      name:   name.into(),
      things: Table::new(),
    }
  }

  pub fn join(&self, element: &mut Element) -> u64 {
    match element {
      Element::Setting(setting) => {
        log::info!("Character {}: Joining setting called {}.",self.name,setting.name);
        setting.add(self.to_element())
      },
      Element::Story(story) => {
        log::info!("Character {}: Joining story called {}.",self.name,story.name);
        story.add(self.to_element())
      },
      _ => {
        log::warn!("Character {}: Characters don't join elements of type {}.",self.name,element);
        0
      }
    }
  }

  pub fn join_story(&self, story: &mut Story) -> u64 {
    log::info!("Character {}: Joining story called {}.",self.name,story.name);
    story.add(self.to_element())
  }

  pub fn join_setting(&self, setting: &mut Setting) -> u64 {
    log::info!("Character {}: Joining setting called {}.",self.name,setting.name);
    setting.add(self.to_element())
  }

  pub fn add(&mut self, element: Element) -> u64 {
    match element {
      Element::Thing(ref thing) => {
        let id: u64 = self.things.next();
        log::info!("Character {}: Now bearing the thing called {}.",self.name,thing.name);
        self.things.insert(id,element.clone());
        id
      },
      _ => {
        log::warn!("Character {}: Characters don't bear elements of type {}.",self.name,element);
        0
      }
    }
  }

  pub fn list_things(&self) -> Vec<(u64,String)> {
    let things: Vec<(u64,String)> = self.things.iter().filter_map(|(id,thing)| match thing { Element::Thing(thing) => Some((id,thing.name.clone())), _ => None }).collect();
    log::debug!("Setting {}: Returning a list of {} things.",self.name,things.len());
    things
  }

  pub fn to_element(&self) -> Element {
    Element::Character(self.clone())
  }

  pub fn to_rust(&self) -> String {
    log::debug!("Character {}: Converting to rust code.",self.name);
    let name = self.name.escape_default();
    format!("let character: Character = Character::new(\"{}\");",name)
  }

  pub fn to_lore(&self) -> String {
    log::debug!("Character {}: Converting to lorebook code.",self.name);
    let name = self.name.escape_default();
    format!("let character = new Character {{ name = \"{}\" }};",name)
  }
}
