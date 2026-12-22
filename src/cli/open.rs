use super::*;

use crate::elements::*;

///////////// CLI

impl CLI {
  pub(crate) fn open(&mut self, id: &str) -> SubsystemResponse {
    match id.parse::<u64>() {
      Ok(id) => {
        if let Some(Element::Tome(tome)) = self.library.set_active(id) {
          SubsystemResponse::Text(format!("Tome {} called {} is now open.",id,tome.name))
        } else {
          SubsystemResponse::Error(format!("Unable to open Tome {} which doesn't exist.",id))
        }
      },
      Err(_) => {
        SubsystemResponse::Error(format!("Unable to parse {} into a tome id, please provide the tome id.",id))
      },
    }
      
  }
}
