use std::io;
use std::fs;
use std::path::Path;

fn main() {
    println!("SGBD");
    println!("Chose an action : ");
    println!("1 -> Create a new Database");
    println!("9 -> Quit");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read line");

    let guess: u32 = input.trim().parse().expect("Please type a number!");

    if guess == 1 {

        if let Some(name) = create_database() {
            create_structure_file(&name);
            println!("created {name}!");
        } else {
            println!("error");
        }

    } else {
        println!("END");
    }
}

fn create_database() -> Option<String> {

    let mut name = String::new();

    println!("chose a database name : ");

    io::stdin().read_line(&mut name).expect("Failed to read line");

    let file_path = Path::new("src/database").join(name.trim());

    if let Err(error) = fs::create_dir_all(file_path) {
        eprintln!("Could not create directory: {error}");
        return None;
    }

    Some(name.trim().to_string())
}

fn create_structure_file(name: &str) -> bool {

    let file_path = Path::new("src/database").join(name).join("structure.txt");

    println!("structure");
    println!("add a table structure");

    let mut end = false;
    while !end {
        println!("1 -> add");
        println!("9 -> quit");
        println!("Chose : ");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");

        let input: u32 = input.trim().parse().expect("Please type a number!");

        let _ = fs::write(&file_path, "ID:INT\n");

        if input == 1 {

            println!("name : ");
            let mut name = String::new();
            io::stdin().read_line(&mut name).expect("Failed to read line");
            let name = name.trim().to_uppercase();

            println!("Type : ");
            let mut type_ = String::new();
            io::stdin().read_line(&mut type_).expect("Failed to read line");
            let type_ = type_.trim().to_uppercase();

            fs::write(&file_path, format!("{name}:{type_}\n")).expect("Failed to write file");
        } else {
            end = true;
            return true;
        }
    }

    

    true
}


