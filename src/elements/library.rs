use ellis_std::collections::Table;

use super::*;

///////////// Library

#[derive(Debug,Clone)]
pub struct Library {
  pub tomes: Table<Element>,
}

impl Library {
  pub fn new() -> Self {
    Self {
      tomes: Table::new(),
    }
  }

  pub fn create_tome(&mut self, label: impl Into<String> + Copy, name: impl Into<String> + Copy) -> u64 {
    log::info!("Creating new tome labeled {} and called {}.",label.into(),name.into());
    let id: u64 = self.tomes.next();
    let tome: Tome = Tome::new(label.into(),name.into());
    self.tomes.insert(id,tome.to_element());
    id
  }

  pub fn list_tomes(&self) -> Vec<(u64,String,String)> {
    let tomes: Vec<(u64,String,String)> = self.tomes.iter().filter_map(|(id,tome)| match tome { Element::Tome(tome) => Some((id,tome.label.clone(),tome.name.clone())), _ => None }).collect();
    log::debug!("Returning a list of {} tomes.",tomes.len());
    tomes
  }

  pub fn active(&mut self) -> Option<&mut Element> {
    self.tomes.active()
  }

  pub fn set_active(&mut self, tome: u64) -> Option<&mut Element> {
    if self.tomes.set_active(tome) {
      self.tomes.active()
    } else { None }
  }

  pub fn to_rust(&self) -> String {
    log::debug!("Library: Converting to rust code.");
    let mut instructions: Vec<String> = Vec::new();
    instructions.push(format!("let mut library: Library = Library::new();"));
    for (id,tome) in &self.tomes {
      if let Element::Tome(tome) = tome {
        instructions.push(tome.to_rust());
        instructions.push(format!("library.tomes.insert({},tome);",id));
      }
    }
    instructions.join("\n")
  } 
    
  pub fn to_lore(&self) -> String {
    log::debug!("Library: Converting to lorebook code.");
    let mut instructions: Vec<String> = Vec::new();
    instructions.push(format!("Library;"));
    for (_,tome) in &self.tomes {
      if let Element::Tome(tome) = tome {
        instructions.push(format!("has {} = new Tome {{ name = {} }};",tome.label,tome.name));
        instructions.push(tome.to_lore());
      }
    }
    instructions.join("\n")
  }
}
