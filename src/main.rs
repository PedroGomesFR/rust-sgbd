// use std::array;
use std::io;
use std::fs;
use std::path::Path;
use std::fs::OpenOptions;
use std::io::Write;

fn main() {
    println!("SGBD");
    println!("Chose an action : ");
    println!("1 -> Create a new Database");
    println!("2 -> Add a row");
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

    } else if guess == 2 {

        match get_all_db_names() {
            Ok(names) => {
                let mut i = 1;
                println!("Chose the Database : ");
                for name in &names {
                    println!("{i} -> {name}");
                    i = i + 1;
                }
                let mut db_int= String::new();
                io::stdin().read_line(&mut db_int).expect("Failed to read line");
                let mut db_int: usize = db_int.trim().parse().expect("Please type a number!");
                db_int = db_int - 1;
                let db_name: String = names[db_int].clone();

                // println!("{db_name}");
                if add_data_row("{db_name}") == true {
                    println!("good");
                }else {
                    println!("bad");
                }

            }
            Err(error) => println!("Could not read databases: {error}"),
        }


        // let db_name = "";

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

    // Start a fresh file with the ID column, once, before the loop
    if let Err(error) = fs::write(&file_path, "ID:INT\n") {
        eprintln!("Could not create structure file: {error}");
        return false;
    }

    println!("structure");
    println!("add a table structure");

    loop {
        println!("1 -> add");
        println!("9 -> quit");
        println!("Chose : ");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        let input: u32 = input.trim().parse().expect("Please type a number!");

        if input == 1 {
            println!("name : ");
            let mut name = String::new();
            io::stdin().read_line(&mut name).expect("Failed to read line");
            let name = name.trim().to_uppercase();

            println!("Type : ");
            let mut type_ = String::new();
            io::stdin().read_line(&mut type_).expect("Failed to read line");
            let type_ = type_.trim().to_uppercase();

            // Append instead of overwrite
            let mut file = OpenOptions::new()
                .append(true)
                .open(&file_path)
                .expect("Failed to open file");
            writeln!(file, "{name}:{type_}").expect("Failed to write file");
        } else {
            return true;
        }
    }
}

fn get_all_db_names() -> std::io::Result<Vec<String>> {
    //creating array
    let mut names: Vec<String> = Vec::new();

    for entry in fs::read_dir("src/database")? {
        let entry = entry?;
        if entry.path().is_dir() {
            println!("{}", entry.file_name().to_string_lossy());
            names.push(entry.file_name().to_string_lossy().to_string());
        }
    }

    Ok(names)
}

fn add_data_row(db_name: &str) -> bool {

    let structure = match get_table_structure(db_name) {
        Ok(structure) => structure,
        Err(error) => {
            eprintln!("Could not read table structure: {error}");
            return false;
        }
    };

    for struc in &structure {
        println!("{struc}");
    }

   true
}

fn get_table_structure(db_name: &str) -> std::io::Result<Vec<String>> {
    
    let file_path = Path::new("src/database").join(db_name).join("structure.txt");

    let structure: Vec<String> = Vec::new();

    let content = fs::read_to_string(&file_path)?;

    let structure: Vec<String> = content.lines().map(|line| line.to_string()).collect();

    Ok(structure)
}
