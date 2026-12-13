use ellis_std::collections::Table;

use super::*;

///////////// Setting

#[derive(Debug,Clone)]
pub struct Setting {
  pub label:      String,
  pub name:       String,
  pub characters: Table<Element>,
  pub things:     Table<Element>,
}

impl Setting {
  pub fn new(label: impl Into<String>, name: impl Into<String>) -> Self {
    Self {
      label:      label.into(),
      name:       name.into(),
      characters: Table::new(),
      things:     Table::new(),
    }
  }

  pub fn join(&self, element: &mut Element) -> u64 {
    match element {
      Element::Story(story) => {
        log::info!("Setting: {}: Joining the story {}.",self.name,story.name);
        story.add(self.to_element())
      },
      _ => {
        log::warn!("Character {}: Characters don't join elements of type {}.",self.name,element);
        0
      }
    }
  }

  pub fn join_story(&self, story: &mut Story) -> u64 {
    log::info!("Setting: {}: Joining the story {}.",self.name,story.name);
    story.add(self.to_element())
  }

  pub fn add(&mut self, element: Element) -> u64 {
    match element {
      Element::Character(ref character) => {
        let id: u64 = self.characters.next();
        log::info!("Setting {}: Welcoming the character called {} into setting.",self.name,character.name);
        self.characters.insert(id,element.clone());
        log::info!("Story {}: Importing {} things from character.",self.name,character.things.len());
        for (_,thing) in &character.things {
          self.add(thing.clone());
        }
        id
      },
      Element::Thing(ref thing) => {
        let id: u64 = self.things.next();
        log::info!("Setting {}: Welcoming the thing called {} into setting.",self.name,thing.name);
        self.things.insert(id,element.clone());
        id
      },
      _ => {
        log::warn!("Setting {}: Setting don't contain elements of type {}.",self.name,element);
        0
      }
    }
  }

  pub fn list_characters(&self) -> Vec<(u64,String)> {
    let characters: Vec<(u64,String)> = self.characters.iter().filter_map(|(id,character)| match character { Element::Character(character) => Some((id,character.name.clone())), _ => None }).collect();
    log::debug!("Setting {}: Returning a list of {} characters.",self.name,characters.len());
    characters
  }

  pub fn list_things(&self) -> Vec<(u64,String)> {
    let things: Vec<(u64,String)> = self.things.iter().filter_map(|(id,thing)| match thing { Element::Thing(thing) => Some((id,thing.name.clone())), _ => None }).collect();
    log::debug!("Setting {}: Returning a list of {} things.",self.name,things.len());
    things
  }

  pub fn to_element(&self) -> Element {
    Element::Setting(self.clone())
  }

  pub fn to_rust(&self) -> String {
    log::debug!("Setting {}: Converting to rust code.",self.name);
    let mut instructions: Vec<String> = Vec::new();
    let name = self.name.escape_default();
    instructions.push(format!("let mut setting: Setting = Setting::new(\"{}\");",name));
    for (id,character) in &self.characters {
      instructions.push(character.to_rust());
      instructions.push(format!("setting.characters.insert({},character);",id));
    }
    instructions.join("\n")
  }

  pub fn to_lore(&self) -> String {
    log::debug!("Setting {}: Converting to lorebook code.",self.name);
    let mut instructions: Vec<String> = Vec::new();
    let name = self.name.escape_default();
    instructions.push(format!("let setting = new Setting{{ name = \"{}\" }};",name));
    for (id,character) in &self.characters {
      instructions.push(character.to_lore());
      instructions.push(format!("setting.characters.insert({},character);",id));
    }
    instructions.join("\n")
  }
}
