use crossbeam_channel::RecvTimeoutError;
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
    while !ellis_std::protocol::is_shutting_down() {
      let request = match self.listeners.channel("cli").recv_timeout(Duration::from_millis(100)) {
        Ok(req) => req,
        Err(RecvTimeoutError::Timeout) => continue,
        Err(RecvTimeoutError::Disconnected) => break,
      };
      match request.operation.downcast::<String>() {
        Ok(command) => {
          let command: String = command.trim().to_string();
          if command.is_empty() {
            let _ = request.response.send(Box::new(SubsystemResponse::Text(String::new())));
            continue;
          }
          match self.parser.parse_cli(&mut self.library,&command) {
            Ok(result) => {
              log::debug!("Result: {}",result);
              println!("{}",result);
            },
            Err(err)   => {
              log::error!("Error: {}",err);
              eprintln!("{}",err);
            },
          }
          let mut args: Vec<&str> = command.trim().split_whitespace().collect();
          let command: String = args.remove(0).to_lowercase();
          let response: SubsystemResponse = self.process(command.as_str(),&args);
          if request.response.send(Box::new(response.clone())).is_err() {
            log::error!("Failed to send response to CLI.");
          }
          match response {
            SubsystemResponse::Exit => {
              ellis_std::protocol::trigger_shutdown();
              return;
            },
            _ => {},
          }
        },
        Err(_) => log::error!("Failed to decode command."),
      }
    }
  }
}
