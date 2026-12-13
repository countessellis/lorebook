use ellis_std::collections::Table;

use super::*;

///////////// Library

#[derive(Debug,Clone)]
pub struct Library {
  pub library: Table<Tome>,
}

impl Library {
  pub fn new() -> Self {
    Self {
      library: Table::new(),
    }
  }

  pub fn create_tome(&mut self, label: impl Into<String> + Copy, name: impl Into<String> + Copy) -> u64 {
    log::info!("Creating new tome labeled {} and called {}.",label.into(),name.into());
    let id: u64 = self.library.next();
    let tome: Tome = Tome::new(label.into(),name.into());
    self.library.insert(id,tome);
    id
  }

  pub fn list_tomes(&self) -> Vec<(u64,String,String)> {
    let tomes: Vec<(u64,String,String)> = self.library.iter().map(|(id,tome)| (id,tome.label.clone(),tome.name.clone())).collect();
    log::debug!("Returning a list of {} tomes.",tomes.len());
    tomes
  }

  pub fn active(&mut self) -> Option<&mut Tome> {
    self.library.active()
  }

  pub fn set_active(&mut self, tome: u64) -> Option<&mut Tome> {
    if self.library.set_active(tome) {
      self.library.active()
    } else { None }
  }

  pub fn to_rust(&self) -> String {
    log::debug!("Library: Converting to rust code.");
    let mut instructions: Vec<String> = Vec::new();
    instructions.push(format!("let mut library: Library = Library::new();"));
    for (id,tome) in &self.library {
      instructions.push(tome.to_rust());
      instructions.push(format!("library.library.insert({},tome);",id));
    }
    instructions.join("\n")
  } 
    
  pub fn to_lore(&self) -> String {
    log::debug!("Library: Converting to lorebook code.");
    let mut instructions: Vec<String> = Vec::new();
    instructions.push(format!("Library;"));
    for (id,tome) in &self.library {
      instructions.push(format!("has {} = new Tome {{ name = {} }};",tome.label,tome.name));
      instructions.push(tome.to_lore());
    }
    instructions.join("\n")
  }
}
