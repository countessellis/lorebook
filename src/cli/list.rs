use super::cli::CLI;

use crate::elements::*;

///////////// CLI

impl CLI {
  pub(crate) fn list(&mut self, element: &str) {
    if element == "tomes" {
      let list: Vec<(u64,String,String)> = self.library.list_tomes();
      let id_width: usize = list.iter().map(|(id,_,_)| id).max().map(|id| id.to_string().len()).unwrap_or(0);
      let label_width: usize = list.iter().map(|(_,label,_)| label.len()).max().unwrap_or(0);
      list.iter().for_each(|(id,label,name)| println!("{:<id_width$} {:<label_width$} {}",id,label,name));
    } else if let Some(Element::Tome(tome)) = self.library.active() {
      match element {
        "characters" => {
          let list: Vec<(u64,String,String)> = tome.list_characters();
          let id_width: usize = list.iter().map(|(id,_,_)| id).max().map(|id| id.to_string().len()).unwrap_or(0);
          let label_width: usize = list.iter().map(|(_,label,_)| label.len()).max().unwrap_or(0);
          tome.list_characters().iter().for_each(|(id,label,name)| println!("{:<width$} {:<label_width$} {}",id,label,name,width=id_width));
        },
        "settings" => {
          let list: Vec<(u64,String,String)> = tome.list_settings();
          let id_width: usize = list.iter().map(|(id,_,_)| id).max().map(|id| id.to_string().len()).unwrap_or(0);
          let label_width: usize = list.iter().map(|(_,label,_)| label.len()).max().unwrap_or(0);
          tome.list_settings().iter().for_each(|(id,label,name)| println!("{:<width$} {:<label_width$} {}",id,label,name,width=id_width));
        },
        "stories" => {
          let list: Vec<(u64,String,String)> = tome.list_stories();
          let id_width: usize = list.iter().map(|(id,_,_)| id).max().map(|id| id.to_string().len()).unwrap_or(0);
          let label_width: usize = list.iter().map(|(_,label,_)| label.len()).max().unwrap_or(0);
          tome.list_stories().iter().for_each(|(id,label,name)| println!("{:<width$} {:<label_width$} {}",id,label,name,width=id_width));
        },
        "things" => {
          let list: Vec<(u64,String,String)> = tome.list_things();
          let id_width: usize = list.iter().map(|(id,_,_)| id).max().map(|id| id.to_string().len()).unwrap_or(0);
          let label_width: usize = list.iter().map(|(_,label,_)| label.len()).max().unwrap_or(0);
          tome.list_things().iter().for_each(|(id,label,name)| println!("{:<width$} {:<label_width$} {}",id,label,name,width=id_width));
        },
        _ => {
          log::error!("Listing {} not implemented.",element);
          eprintln!("Listing {} not implemented.",element);
        },
      }
    } else {
      log::error!("No active tome was found, so can't list {}.",element);
      eprintln!("No active tome was found, so can't list {}.",element);
    }
  }
}
