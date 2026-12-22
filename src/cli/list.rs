use super::*;

use crate::elements::*;

///////////// CLI

impl CLI {
  pub(crate) fn list(&mut self, element: &str) -> SubsystemResponse {
    if element == "tomes" {
      let list: Vec<(u64,String,String)> = self.library.list_tomes();
      let id_width: usize = list.iter().map(|(id,_,_)| id).max().map(|id| id.to_string().len()).unwrap_or(0);
      let label_width: usize = list.iter().map(|(_,label,_)| label.len()).max().unwrap_or(0);
      SubsystemResponse::Text(list.iter().map(|(id,label,name)| format!("{:<id_width$} {:<label_width$} {}",id,label,name)).collect::<Vec<String>>().join("\n"))
    } else if let Some(Element::Tome(tome)) = self.library.active() {
      match element {
        "characters" => {
          let list: Vec<(u64,String,String)> = tome.list_characters();
          let id_width: usize = list.iter().map(|(id,_,_)| id).max().map(|id| id.to_string().len()).unwrap_or(0);
          let label_width: usize = list.iter().map(|(_,label,_)| label.len()).max().unwrap_or(0);
          SubsystemResponse::Text(tome.list_characters().iter().map(|(id,label,name)| format!("{:<width$} {:<label_width$} {}",id,label,name,width=id_width)).collect::<Vec<String>>().join("\n"))
        },
        "settings" => {
          let list: Vec<(u64,String,String)> = tome.list_settings();
          let id_width: usize = list.iter().map(|(id,_,_)| id).max().map(|id| id.to_string().len()).unwrap_or(0);
          let label_width: usize = list.iter().map(|(_,label,_)| label.len()).max().unwrap_or(0);
          SubsystemResponse::Text(tome.list_settings().iter().map(|(id,label,name)| format!("{:<width$} {:<label_width$} {}",id,label,name,width=id_width)).collect::<Vec<String>>().join("\n"))
        },
        "stories" => {
          let list: Vec<(u64,String,String)> = tome.list_stories();
          let id_width: usize = list.iter().map(|(id,_,_)| id).max().map(|id| id.to_string().len()).unwrap_or(0);
          let label_width: usize = list.iter().map(|(_,label,_)| label.len()).max().unwrap_or(0);
          SubsystemResponse::Text(tome.list_stories().iter().map(|(id,label,name)| format!("{:<width$} {:<label_width$} {}",id,label,name,width=id_width)).collect::<Vec<String>>().join("\n"))
        },
        "things" => {
          let list: Vec<(u64,String,String)> = tome.list_things();
          let id_width: usize = list.iter().map(|(id,_,_)| id).max().map(|id| id.to_string().len()).unwrap_or(0);
          let label_width: usize = list.iter().map(|(_,label,_)| label.len()).max().unwrap_or(0);
          SubsystemResponse::Text(tome.list_things().iter().map(|(id,label,name)| format!("{:<width$} {:<label_width$} {}",id,label,name,width=id_width)).collect::<Vec<String>>().join("\n"))
        },
        _ => {
          SubsystemResponse::Error(format!("Listing {} not implemented.",element))
        },
      }
    } else {
      SubsystemResponse::Error(format!("No active tome was found, so can't list {}.",element))
    }
  }
}
