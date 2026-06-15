#![allow(non_snake_case)]
pub mod game;
use game::Player::Player;
use game::GameMap::GameMap;
use game::Country::Country;
use std::io;


fn main() {
    let mut map = GameMap::new();

    println!("| 1) Finland | 2) Sweden | 3) Norway | 4) Denmark |\nChoose your country: ");
    let mut chosen_country=String::new();
    io::stdin()
        .read_line(&mut chosen_country)
        .expect("Error reading input");
    let chosen_country:usize = chosen_country.trim().parse().expect("Error parsing!");
    let mut player:Player =match chosen_country{
        1 => Player::new(map.get_country_by_index(1).clone()),
        2 => Player::new(map.get_country_by_index(3).clone()),
        3 => Player::new(map.get_country_by_index(2).clone()),
        4 => Player::new(map.get_country_by_index(0).clone()),
        _ =>{
            println!("Invalid input!");
            return
        }
    };
    

    loop{
        let mut insp = String::new();
        println!("| Inspection on your own nation? | y = yes | n = no |");
        io::stdin()
            .read_line(&mut insp)
            .expect("Error reading input");
        insp = insp.trim().to_lowercase();
        if insp=="y"{
            println!("An inspection has been completed..");
            player.inspect();
        }else if insp =="n"{
            println!("The leader is confident. No inspection needed.");
        }
        let mut spy = String::new();
        println!("| 1) Spy on a country | 2) Invade a country | 3) Expand military |");
        io::stdin()
            .read_line(&mut spy)
            .expect("Error reading input");
        let spy:i32 = spy.trim().parse().expect("Error parsing!");
        if spy==1{
            map.list_countries();
            let mut idx = String::new();
            io::stdin()
                .read_line(&mut idx)
                .expect("Error reading input");
            let idx:usize = idx.trim().parse().expect("Error parsing to usize!");
            let spied_country = map.get_country_by_index(idx-1);
            if player.get_country() == spied_country{
                println!("You can't spy on your own nation!");
            }else{
                println!("Espionage successful.\nCountry information:");
                println!("Name: {}", spied_country.get_name());
                println!("Population: {}", spied_country.get_population());
                println!("Army size: {}", spied_country.get_army_size());
            }
        }else if spy==2{
            map.list_countries();
            let mut idx = String::new();
            io::stdin()
                .read_line(&mut idx)
                .expect("Error reading input");
            let idx:usize = idx.trim().parse().expect("Error parsing to usize!");
            let target_idx = idx-1;
            let target_name = map.get_countries()[target_idx].get_name().to_string();
            let target_c: &mut Country = map.get_country_by_index(target_idx);
            
            if !player.conquer_nation(target_c,&target_name){
                println!("Game Over!");
                break;
            }else {
                let mut countries = map.get_countries().clone();
                for c in &mut countries {
                    if c.get_name() == player.get_country().get_name() {
                        *c = player.get_country().clone();
                    }
                }
                map.set_countries(countries);
            }
            
        }else if spy==3{
            player.get_country().add_army();
            let mut countries = map.get_countries().clone();
            for c in &mut countries{
                if c.get_name()==player.get_country().get_name(){
                    *c = player.get_country().clone();
                }
            }
            map.set_countries(countries);
        }else if spy==0{
            break;
        }else{
            println!("Invalid game input. Try again.");
        }

        let player_name = player.get_country().get_name();
        let all_conquered = map.get_countries()
        .iter()
        .filter(|c| c.get_name() != player_name)
        .all(|c| *c.get_is_conquered());
    
        if all_conquered {
            println!("You have conquered all your targets. Good work, comrade!");
            break;
        }
        map.other_countries_turn(player.get_country());
        
    }
    
}
