use std::{
  io::{stdin,stdout,Write},
};

use ellis_std::{
  collections::Config,
  interfaces::{CompletionDictionary,CLIConfig},
};

use super::*;

use crate::elements::*;
use crate::parser::Parser;
use crate::defaults::*;

///////////// CLI

#[derive(Clone)]
pub(crate) struct CLI {
  //pub(crate) config:     Config,
  pub(crate) library:    Library,
  pub(crate) parser:     Parser,
  pub(crate) subsystems: Subsystems,
  pub(crate) listeners:  SubsystemListeners,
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
    let mut subsystems: Subsystems = Default::default();
    let mut listeners: SubsystemListeners = Default::default();
    let mut cli_config: Config = config.clone();
    let tome = library.active();
    let prompt = config.get("prompt");
    let template = if prompt.is_empty() { "{}> " } else { &prompt };
    if let Some(Element::Tome(tome)) = tome {
      cli_config.set(&"prompt".to_string(),&format!("{}",template.replace("{}", &tome.name)));
    }
    let cli_config: CLIConfig = CLIConfig { prompt: config.get("prompt"), intro: config.get("intro"), syntax: CompletionDictionary::new(LOREBOOK_SYNTAX) };
    ellis_std::interfaces::CLI::init(&cli_config,&listeners.add("cli"),&subsystems.add("cli"));
    subsystems.finalize();
    Self {
     //config:     config.clone(),
     library:    library,
     parser:     Parser::new(&config),
     subsystems: subsystems,
     listeners:  listeners,
    }
  }
}
