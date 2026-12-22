use super::*;

///////////// CLI

impl CLI {
  pub(crate) fn export(&mut self, args: &Vec<&str>) -> SubsystemResponse {
    if args.len() > 1 {
      if let Some(tome) = self.library.active() {
        match args[0] {
          "as" => {
            match args[1] {
              "rust" => {
                SubsystemResponse::Text(format!("{}",tome.to_rust()))
              },
              _ => {
                SubsystemResponse::Error(format!("Exporting to {} isn't implemented.",args[1]))
              },
            }
          },
          _ => {
            SubsystemResponse::Error(format!("Exporting {} isn't implemented.",args[0]))
          },
        }
      } else {
        SubsystemResponse::Error(format!("No active tome was found, so can't export."))
      }
    } else {
      SubsystemResponse::Error(format!("To export provide either 'as FORMAT' or 'THING ID as FORMAT' where FORMAT is (rust) or 'THING' is (tome,story,character,setting) and ID is the id of the thing."))
    }
  }
}
