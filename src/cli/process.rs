use super::*;

///////////// CLI

impl CLI {
  pub(crate) fn process(&mut self, command: &str, args: &Vec<&str>) -> SubsystemResponse {
    match command {
      "open" => {
        if args.len() > 0 {
          self.open(args[0])
        } else {
          SubsystemResponse::Error(format!("To open a tome, please specify the id of the tome."))
        }
      },
      "compose"|"new"|"create" => SubsystemResponse::None,
      "contents" => {
        self.list("stories")
      },
      "list" => {
        if args.len() > 0 {
          self.list(args[0])
        } else {
          SubsystemResponse::Error(format!("To list things, please specify the thing (tomes,stories,settings,characters,things)."))
        }
      },
      "add" => {
        if args.len() > 4 {
          self.join(&args)
        } else {
          SubsystemResponse::Error(format!("To add things, please specify the thing (character), which specific thing (number), to another thing (story), and which other thing (number)."))
        }
        
      },
      "export" => {
        self.export(&args)
      },
      "exit"|"quit" => {
        self.subsystems.exit_all();
        SubsystemResponse::Exit
      },
      _ => {
        SubsystemResponse::Error(format!("Command {} not implemented.",command))
      },
    }
  }
}
