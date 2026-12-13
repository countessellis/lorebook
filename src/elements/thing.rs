use super::*;

///////////// Thing

#[derive(Debug,Clone)]
pub struct Thing {
  pub label: String,
  pub name: String,
}

impl Thing {
  pub fn new(label: impl Into<String>, name: impl Into<String>) -> Self {
    Self {
      label: label.into(),
      name:  name.into(),
    }
  }

  pub fn join(&self, element: &mut Element) -> u64 {
    match element {
      Element::Character(character) => {
        log::info!("Thing {}: Joining character called {}.",self.name,character.name);
        character.add(self.to_element())
      },
      Element::Setting(setting) => {
        log::info!("Thing {}: Joining setting called {}.",self.name,setting.name);
        setting.add(self.to_element())
      },
      Element::Story(story) => {
        log::info!("Thing {}: Joining story called {}.",self.name,story.name);
        story.add(self.to_element())
      },
      _ => {
        log::warn!("Character {}: Characters don't join elements of type {}.",self.name,element);
        0
      }
    }
  }

  pub fn join_story(&self, story: &mut Story) -> u64 {
    log::info!("Thing {}: Joining story called {}.",self.name,story.name);
    story.add(self.to_element())
  }

  pub fn join_setting(&self, setting: &mut Setting) -> u64 {
    log::info!("Thing {}: Joining setting called {}.",self.name,setting.name);
    setting.add(self.to_element())
  }

  pub fn join_character(&self, character: &mut Character) -> u64 {
    log::info!("Thing {}: Joining character called {}.",self.name,character.name);
    character.add(self.to_element())
  }

  pub fn to_element(&self) -> Element {
    Element::Thing(self.clone())
  }

  pub fn to_rust(&self) -> String {
    log::debug!("Thing {}: Converting to rust code.",self.name);
    let name = self.name.escape_default();
    format!("let thing: Thing = Thing::new(\"{}\");",name)
  }

  pub fn to_lore(&self) -> String {
    log::debug!("Thing {}: Converting to lorebook code.",self.name);
    let name = self.name.escape_default();
    format!("let thing = new Thing {{ name = \"{}\" }};",name)
  }
}

