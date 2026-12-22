use std::{
  io::{stdin,stdout,Write},
  thread,
  time::Duration,
};

use super::*;

use crate::defaults::*;
use crate::elements::*;

///////////// CLI

impl CLI {
  pub(crate) fn interact(&mut self) {
    println!("
{}
------------------------
  Type 'exit' to quit.
------------------------
",self.config.get("intro"));
    loop {
      let tome = self.library.active();
      let prompt = self.config.get("prompt");
      let template = if prompt.is_empty() { "{}> " } else { &prompt };
      if let Some(Element::Tome(tome)) = tome {
        print!("{}",template.replace("{}", &tome.name));
      } else {
        print!("{}",prompt);
      }
      stdout().flush().ok();
      let mut request = String::new();
      let _ = stdin().read_line(&mut request);
      match self.parser.parse_cli(&mut self.library,request.trim()) {
        Ok(result) => {
          log::debug!("Result: {}",result);
          println!("{}",result);
        },
        Err(err)   => {
          log::error!("Error: {}",err);
          eprintln!("{}",err);
        },
      }
      if !request.trim().is_empty() {
        let mut args: Vec<&str> = request.trim().split(" ").collect();
        let command: &str = args.remove(0);
        let command: String = command.to_lowercase();
        if command.as_str() == "exit" || command.as_str() == "quit" { break }
        self.process(command.as_str(),&args);
      }
      thread::sleep(Duration::from_secs(DEFAULT_WAIT));
    }
  }

  pub(crate) fn run(&mut self) {
    loop {
      for request in self.listeners.channel("cli").try_iter() {
        match request.operation.downcast::<String>() {
          Ok(command) => {
            match self.parser.parse_cli(&mut self.library,command.trim()) {
              Ok(result) => {
                log::debug!("Result: {}",result);
                println!("{}",result);
              },
              Err(err)   => {
                log::error!("Error: {}",err);
                eprintln!("{}",err);
              },
            }
            if !command.trim().is_empty() {
              let mut args: Vec<&str> = command.trim().split(" ").collect();
              let command: &str = args.remove(0);
              let command: String = command.to_lowercase();
              if command.as_str() == "exit" || command.as_str() == "quit" { break }
              let response: SubsystemResponse = self.process(command.as_str(),&args);
              if request.response.send(Box::new(response.clone())).is_err() {
                log::error!("Failed to send response to CLI.");
              }
              match response {
                SubsystemResponse::Exit => return,
                _ => {},
              }
            }
          },
          Err(_) => log::error!("Failed to decode command."),
        }
      }
    }
  }
}
