use ellis_std::collections::Table;

use super::*;

///////////// Story

#[derive(Debug,Clone)]
pub struct Story {
  pub label:      String,
  pub name:       String,
  pub characters: Table<Element>,
  pub settings:   Table<Element>,
  pub things:     Table<Element>,
}

impl Story {
  pub fn new(label: impl Into<String>, name: impl Into<String>) -> Self {
    Self {
      label:      label.into(),
      name:       name.into(),
      characters: Table::new(),
      settings:   Table::new(),
      things:     Table::new(),
    }
  }

  pub fn add(&mut self, element: Element) -> u64 {
    match element {
      Element::Character(ref character) => {
        let id: u64 = self.characters.next();
        log::info!("Story {}: Adding the character called {}.",self.name,character.name);
        self.characters.insert(id,element.clone());
        log::info!("Story {}: Importing {} things from character.",self.name,character.things.len());
        for (_,thing) in &character.things {
          self.add(thing.clone());
        }
        id
      },
      Element::Setting(ref setting) => {
        let id: u64 = self.settings.next();
        log::info!("Story {}: Adding the setting called {}.",self.name,setting.name);
        self.settings.insert(id,element.clone());
        log::info!("Story {}: Importing {} characters from setting.",self.name,setting.characters.len());
        for (_,character) in &setting.characters {
          self.add(character.clone());
        }
        for (_,thing) in &setting.things {
          self.add(thing.clone());
        }
        id
      },
      Element::Thing(ref thing) => {
        let id: u64 = self.things.next();
        log::info!("Story {}: Adding the thing called {}.",self.name,thing.name);
        self.things.insert(id,element.clone());
        id
      },
      _ => {
        log::warn!("Story {}: Stories don't contain elements of type {}.",self.name,element);
        0
      }
    }
  }

  pub fn add_character_to_setting(&mut self, setting_id: u64, character_id: u64) -> Result<((u64,String),(u64,String)),String> {
    match self.characters.get(character_id) {
      Some(Element::Character(character)) => match self.settings.get_mut(setting_id) {
        Some(Element::Setting(setting)) => {
          character.join_setting(setting);
          Ok(((setting_id,setting.name.clone()),(character_id,character.name.clone())))
        },
        _ => Err(format!("Story {}: No setting with id {} found",self.name,setting_id)),
      },
      _ => Err(format!("Story {}: No character with id {} found",self.name,character_id)),
    }
  }

  pub fn list_characters(&self) -> Vec<(u64,String)> {
    let characters: Vec<(u64,String)> = self.characters.iter().filter_map(|(id,character)| match character { Element::Character(character) => Some((id,character.name.clone())), _ => None }).collect();
    log::debug!("Story {}: Returning a list of {} characters.",self.name,characters.len());
    characters
  }

  pub fn list_settings(&self) -> Vec<(u64,String)> {
    let settings: Vec<(u64,String)> = self.settings.iter().filter_map(|(id,setting)| match setting { Element::Setting(setting) => Some((id,setting.name.clone())), _ => None }).collect();
    log::debug!("Story {}: Returning a list of {} settings.",self.name,settings.len());
    settings
  }

  pub fn list_things(&self) -> Vec<(u64,String)> {
    let things: Vec<(u64,String)> = self.things.iter().filter_map(|(id,thing)| match thing { Element::Thing(thing) => Some((id,thing.name.clone())), _ => None }).collect();
    log::debug!("Story {}: Returning a list of {} things.",self.name,things.len());
    things
  }

  pub fn list_things_in_setting(&self, setting: u64) -> Result<Vec<(u64,String)>,String> {
    match self.settings.get(setting) {
      Some(Element::Setting(setting)) => {
        let things: Vec<(u64,String)> = setting.list_things();
        log::debug!("Story {}: Returning a list of {} things from the setting called {}.",self.name,things.len(),setting.name);
        Ok(things)
      },
      _ => Err(format!("Story {}: No setting with id {} found",self.name,setting)),
    }
  }

  pub fn list_characters_in_setting(&self, setting: u64) -> Result<Vec<(u64,String)>,String> {
    match self.settings.get(setting) {
      Some(Element::Setting(setting)) => {
        let characters: Vec<(u64,String)> = setting.list_characters();
        log::debug!("Story {}: Returning a list of {} characters from the setting called {}.",self.name,characters.len(),setting.name);
        Ok(characters)
      },
      _ => Err(format!("Story {}: No setting with id {} found",self.name,setting)),
    }
  }

  pub fn to_element(&self) -> Element {
    Element::Story(self.clone())
  }

  pub fn to_rust(&self) -> String {
    log::debug!("Story {}: Converting to rust code.",self.name);
    let mut instructions: Vec<String> = Vec::new();
    let name = self.name.escape_default();
    instructions.push(format!("let mut story: Story = Story::new(\"{}\");",name));
    for (id,character) in &self.characters {
      instructions.push(character.to_rust());
      instructions.push(format!("story.characters.insert({},character);",id));
    }
    for (id,setting) in &self.settings {
      instructions.push(setting.to_rust());
      instructions.push(format!("story.settings.insert({},setting);",id));
    }
    instructions.join("\n")
  }

  pub fn to_lore(&self) -> String {
    log::debug!("Story {}: Converting to lorebook code.",self.name);
    let mut instructions: Vec<String> = Vec::new();
    let name = self.name.escape_default();
    instructions.push(format!("let story = new Story {{ name = \"{}\" }};",name));
    for (id,character) in &self.characters {
      instructions.push(character.to_lore());
      instructions.push(format!("setting.characters.insert({},character);",id));
    }
    for (id,setting) in &self.settings {
      instructions.push(setting.to_lore());
      instructions.push(format!("story.settings.insert({},setting);",id));
    }
    instructions.join("\n")
  }
}
