use ellis_std::collections::Table;

use super::*;

///////////// Tome

#[derive(Debug,Clone)]
pub struct Tome {
  pub label:      String,
  pub name:       String,
  pub characters: Table<Element>,
  pub stories:    Table<Element>,
  pub settings:   Table<Element>,
  pub things:     Table<Element>,
}

impl Tome {
  pub fn new(label: impl Into<String>, name: impl Into<String>) -> Self {
    Self {
      label:      label.into(),
      name:       name.into(),
      characters: Table::new(),
      stories:    Table::new(),
      settings:   Table::new(),
      things:     Table::new(),
    }
  }

  pub fn create_story(&mut self, label: &String, name: &String) -> u64 {
    log::info!("Tome {}: Creating new story called {}.",self.name,name);
    let id: u64 = self.stories.next();
    let story: Story = Story::new(label,name);
    self.stories.insert(id,story.to_element());
    id
  }

  pub fn create_character(&mut self, label: &String, name: &String) -> u64 {
    log::info!("Tome {}: Creating new character called {}.",self.name,name);
    let id: u64 = self.characters.next();
    let character: Character = Character::new(label,name);
    self.characters.insert(id,character.to_element());
    id
  }

  pub fn create_setting(&mut self, label: &String, name: &String) -> u64 {
    log::info!("Tome {}: Creating new setting called {}.",self.name,name);
    let id: u64 = self.settings.next();
    let setting: Setting = Setting::new(label,name);
    self.settings.insert(id,setting.to_element());
    id
  }

  pub fn create_thing(&mut self, label: &String, name: &String) -> u64 {
    log::info!("Tome {}: Creating new thing called {}.",self.name,name);
    let id: u64 = self.things.next();
    let thing: Thing = Thing::new(label,name);
    self.things.insert(id,thing.to_element());
    id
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
      Element::Story(ref story) => {
        let id: u64 = self.stories.next();
        log::info!("Tome {}: Adding the story called {}.",self.name,story.name);
        self.settings.insert(id,element.clone());
        log::info!("Tome {}: Importing {} settings from story.",self.name,story.settings.len());
        for (_,setting) in &story.settings {
          self.add(setting.clone());
        }
        log::info!("Tome {}: Importing {} characters from story.",self.name,story.characters.len());
        for (_,character) in &story.characters {
          self.add(character.clone());
        }
        log::info!("Tome {}: Importing {} things from story.",self.name,story.things.len());
        for (_,thing) in &story.things {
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

  pub fn list_stories(&self) -> Vec<(u64,String,String)> {
    let stories: Vec<(u64,String,String)> = self.stories.iter().filter_map(|(id,story)| match story { Element::Story(story) => Some((id,story.label.clone(),story.name.clone())), _ => None }).collect();
    log::debug!("Tome {}: Returning a list of {} stories.",self.name,stories.len());
    stories
  }

  pub fn list_characters(&self) -> Vec<(u64,String,String)> {
    let characters: Vec<(u64,String,String)> = self.characters.iter().filter_map(|(id,character)| match character { Element::Character(character) => Some((id,character.label.clone(),character.name.clone())), _ => None }).collect();
    log::debug!("Tome {}: Returning a list of {} characters.",self.name,characters.len());
    characters
  }

  pub fn list_settings(&self) -> Vec<(u64,String,String)> {
    let settings: Vec<(u64,String,String)> = self.settings.iter().filter_map(|(id,setting)| match setting { Element::Setting(setting) => Some((id,setting.label.clone(),setting.name.clone())), _ => None }).collect();
    log::debug!("Tome {}: Returning a list of {} settings.",self.name,settings.len());
    settings
  }

  pub fn list_things(&self) -> Vec<(u64,String,String)> {
    let things: Vec<(u64,String,String)> = self.things.iter().filter_map(|(id,thing)| match thing { Element::Thing(thing) => Some((id,thing.label.clone(),thing.name.clone())), _ => None }).collect();
    log::debug!("Tome {}: Returning a list of {} things.",self.name,things.len());
    things
  }

  pub fn list_characters_in_story(&self, story_id: u64) -> Result<Vec<(u64,String)>,String> {
    match self.stories.get(story_id) {
      Some(Element::Story(story)) => {
        let characters: Vec<(u64,String)> = story.list_characters();
        log::debug!("Tome {}: Returning a list of {} characters from the story called {}.",self.name,characters.len(),story.name);
        Ok(characters)
      },
      _ => Err(format!("Tome {}: No story with id {} found",self.name,story_id)),
    }
  }

  pub fn list_settings_in_story(&self, story_id: u64) -> Result<Vec<(u64,String)>,String> {
    match self.stories.get(story_id) {
      Some(Element::Story(story)) => {
        let settings: Vec<(u64,String)> = story.list_settings();
        log::debug!("Tome {}: Returning a list of {} settings from the story called {}.",self.name,settings.len(),story.name);
        Ok(settings)
      },
      _ => Err(format!("Tome {}: No story with id {} found",self.name,story_id)),
    }
  }

  pub fn list_things_in_story(&self, story_id: u64) -> Result<Vec<(u64,String)>,String> {
    match self.stories.get(story_id) {
      Some(Element::Story(story)) => {
        let things: Vec<(u64,String)> = story.list_things();
        log::debug!("Tome {}: Returning a list of {} things from the story called {}.",self.name,things.len(),story.name);
        Ok(things)
      },
      _ => Err(format!("Tome {}: No story with id {} found",self.name,story_id)),
    }
  }

  pub fn list_characters_in_setting_in_story(&self, story_id: u64, setting_id: u64) -> Result<Vec<(u64,String)>,String> {
    match self.stories.get(story_id) {
      Some(Element::Story(story)) => {
        let settings: Vec<(u64,String)> = match story.list_characters_in_setting(setting_id) {
          Ok(settings) => settings,
          Err(err) => {
            log::error!("Tome {}: Failed to get list of characters from setting in story: {}",self.name,err);
            return Err(format!("Tome {}: Failed to get list of characters from setting in story: {}",self.name,err));
          }
        };
        log::debug!("Tome {}: Returning a list of {} settings from the story called {}.",self.name,settings.len(),story.name);
        Ok(settings)
      },
      _ => Err(format!("Tome {}: No story with id {} found",self.name,story_id)),
    }
  }

  pub fn list_things_in_setting_in_story(&self, story_id: u64, setting_id: u64) -> Result<Vec<(u64,String)>,String> {
    match self.stories.get(story_id) {
      Some(Element::Story(story)) => {
        let things: Vec<(u64,String)> = match story.list_things_in_setting(setting_id) {
          Ok(things) => things,
          Err(err) => {
            log::error!("Tome {}: Failed to get list of things from setting in story: {}",self.name,err);
            return Err(format!("Tome {}: Failed to get list of things from setting in story: {}",self.name,err));
          }
        };
        log::debug!("Tome {}: Returning a list of {} settings from the story called {}.",self.name,things.len(),story.name);
        Ok(things)
      },
      _ => Err(format!("Tome {}: No story with id {} found",self.name,story_id)),
    }
  }

  pub fn add_character_to_story(&mut self, story_id: u64, character_id: u64) -> Result<((u64,String),(u64,String)),String> {
    match self.characters.get(character_id) {
      Some(Element::Character(character)) => match self.stories.get_mut(story_id) {
        Some(Element::Story(story)) => {
          character.join_story(story);
          Ok(((character_id,character.name.clone()),(story_id,story.name.clone())))
        },
        _ => Err(format!("Tome {}: No story with id {} found",self.name,story_id)),
      },
      _ => Err(format!("Tome {}: No character with id {} found",self.name,character_id)),
    }
  }

  pub fn add_setting_to_story(&mut self, story_id: u64, setting_id: u64) -> Result<((u64,String),(u64,String)),String> {
    match self.settings.get(setting_id) {
      Some(Element::Setting(setting)) => match self.stories.get_mut(story_id) {
        Some(Element::Story(story)) => {
          setting.join_story(story);
          Ok(((story_id,story.name.clone()),(setting_id,setting.name.clone())))
        },
        _ => Err(format!("Tome {}: No story with id {} found",self.name,story_id)),
      },
      _ => Err(format!("Tome {}: No setting with id {} found",self.name,setting_id)),
    }
  }

  pub fn add_character_to_setting(&mut self, setting_id: u64, character_id: u64) -> Result<((u64,String),(u64,String)),String> {
    match self.characters.get(character_id) {
      Some(Element::Character(character)) => match self.settings.get_mut(setting_id) {
        Some(Element::Setting(setting)) => {
          character.join_setting(setting);
          Ok(((character_id,character.name.clone()),(setting_id,setting.name.clone())))
        },
        _ => Err(format!("Tome {}: No setting with id {} found",self.name,setting_id)),
      },
      _ => Err(format!("Tome {}: No character with id {} found",self.name,character_id)),
    }
  }

  pub fn add_character_to_setting_in_story(&mut self, story_id: u64, setting_id: u64, character_id: u64) -> Result<((u64,String),(u64,String),(u64,String)),String> {
    match self.stories.get_mut(story_id) {
      Some(Element::Story(story)) => {
        match story.add_character_to_setting(setting_id,character_id) {
          Ok(((_,setting_name),(_,character_name))) => Ok(((story_id,story.name.clone()),(setting_id,setting_name),(character_id,character_name))),
          Err(err) => Err(err),
        } 
      },
      _ => Err(format!("Tome {}: No story with id {} found",self.name,story_id)),
    }
  }

  pub fn to_element(&self) -> Element {
    Element::Tome(self.clone())
  }

  pub fn to_rust(&self) -> String {
    log::debug!("Tome {}: Converting to rust code.",self.name);
    let mut instructions: Vec<String> = Vec::new();
    let name = self.name.escape_default();
    instructions.push(format!("let mut tome: Tome = Tome::new(\"{}\");",name));
    for (id,character) in &self.characters {
      instructions.push(character.to_rust());
      instructions.push(format!("tome.characters.insert({},character);",id));
    }
    for (id,setting) in &self.settings {
      instructions.push(setting.to_rust());
      instructions.push(format!("tome.settings.insert({},setting);",id));
    }
    for (id,story) in &self.stories {
      instructions.push(story.to_rust());
      instructions.push(format!("tome.stories.insert({},story);",id));
    }
    instructions.join("\n")
  }

  pub fn to_lore(&self) -> String {
    log::debug!("Tome {}: Converting to lorebook code.",self.name);
    let mut instructions: Vec<String> = Vec::new();
    let name = self.name.escape_default();
    instructions.push(format!("let story = new Tome {{ name = \"{}\" }};",name));
    for (id,character) in &self.characters { 
      instructions.push(character.to_lore());
      instructions.push(format!("setting.characters.insert({},character);",id));
    }
    for (id,setting) in &self.settings {
      instructions.push(setting.to_lore());
      instructions.push(format!("story.settings.insert({},setting);",id)); 
    }
    for (id,story) in &self.stories {
      instructions.push(story.to_lore());
      instructions.push(format!("tome.stories.insert({},story);",id));
    }
    instructions.join("\n")
  }
}
