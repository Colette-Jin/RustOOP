use super::Country::Country;

pub struct Player{
    country: Country,

}
impl Player{
    pub fn new(country:Country)->Self{
        Self{
            country
        }
    }//instantiates the Player object with the given country
    pub fn inspect(&self) {
        println!("Country information:");
        println!("Name: {}", self.country.get_name());
        println!("Population: {}", self.country.get_population());
        println!("Army size: {}", self.country.get_army_size());
    }
    pub fn get_country(&mut self)->&mut Country{
        &mut self.country
    }//The `get_country` function returns a reference to the country selected by the player.
    pub fn conquer_nation(&mut self,target:&mut Country,name:&str)->bool{
        if *target.get_is_conquered(){
            println!("Fail! The target is already down!");
            true
        }else if self.country.get_name()==name{
            println!("Even your sick desires need boundaries.");
            true
        }else{
            if self.country.get_army_size()>target.get_army_size(){
                self.country.set_conquered_nations(name.to_string());
                target.set_is_conquered(true);
                self.country.set_population(*target.get_population());
                self.country.set_army_size(*target.get_army_size());
                println!("You have conquered {}",name);
                true
            }else{
                println!("You have lost your war against {}. You have been conquered.",name);
                false
            }
        }
    }//Check if the land is already conquered. 
    // Check if your destination country is your own country.

}