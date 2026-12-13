use std::{
  io::{stdin,stdout,Write},
};

use ellis_std::collections::Config;

use crate::elements::Library;
use crate::parser::Parser;

///////////// CLI

#[derive(Clone)]
pub(crate) struct CLI {
  pub(crate) config:  Config,
  pub(crate) library: Library,
  pub(crate) parser:  Parser,
}

impl CLI {
  pub(crate) fn new(config: &Config) -> Self {
    print!("Provide a one word label (can contain special characters and numbers) for this Lorebook tome: ");
    stdout().flush().ok();
    let mut label = String::new();
    let _ = stdin().read_line(&mut label);
    print!("Provide a name for this Lorebook tome: ");
    stdout().flush().ok();
    let mut name = String::new();
    let _ = stdin().read_line(&mut name);
    let mut library: Library = Library::new();
    let id: u64 = library.create_tome(label.trim(),name.trim());
    library.set_active(id);
    Self {
     config:  config.clone(),
     library: library,
     parser:  Parser::new(&config),
    }
  }
}
