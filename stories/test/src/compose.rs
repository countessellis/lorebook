#![allow(unused_mut,unused_variables,unused_imports)]

use lorebook::{Character,Setting,Story,Tome};

pub fn start() -> Tome {
  let mut lore: Tome = Tome::new("lore","Book of Lore");
  let aladdin: Character = Character::new("aladdin","Aladdin");
  lore.add(aladdin.to_element());
  let mut city_of_brass: Setting = Setting::new("city_of_brass","The City of Brass");
  city_of_brass.add(aladdin.to_element());
  lore.add(city_of_brass.to_element());
  let mut wonderous_lamp: Story = Story::new("wonderous_lamp","The Wonderous Lamp");
  wonderous_lamp.add(aladdin.to_element());
  wonderous_lamp.add(city_of_brass.to_element());
  lore.add(wonderous_lamp.to_element());
  lore
}
