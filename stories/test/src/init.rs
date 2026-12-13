use crate::version::*;
use crate::compose;

use lorebook::Tome;

///////////// Run

pub fn run() {
  println!("{}",version());
  log::info!("{}",version());
  let tome: Tome = compose::start();
  println!(
"  Stories:

{}

  Characters:

{}

Settings:

{}

Things:

{}
",
    tome.list_stories().iter().map(|(id,label,name)| format!("{} {}: {}",id,label,name)).collect::<Vec<String>>().join("\n"),
    tome.list_settings().iter().map(|(id,label,name)| format!("{} {}: {}",id,label,name)).collect::<Vec<String>>().join("\n"),
    tome.list_characters().iter().map(|(id,label,name)| format!("{} {}: {}",id,label,name)).collect::<Vec<String>>().join("\n"),
    tome.list_things().iter().map(|(id,label,name)| format!("{} {}: {}",id,label,name)).collect::<Vec<String>>().join("\n"),
  );
}
