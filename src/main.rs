// use std::array;
use std::collections::HashMap;
use std::fs;
use std::fs::OpenOptions;
use std::hint::black_box;
use std::io;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

type IndexCache = HashMap<(String, String, usize), HashMap<String, Vec<String>>>;

fn main() {
    let mut indexes = IndexCache::new();
    loop {
        println!("SGBD");
        println!("1 -> Create a new Database");
        println!("2 -> Add a row");
        println!("3 -> Search rows");
        println!("4 -> Create an index");
        println!("5 -> Compare search performance");
        println!("9 -> Quit");

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            eprintln!("Could not read your choice.");
            return;
        }

        match input.trim().parse::<u32>() {
            Ok(1) => {
                if let Some(name) = create_database() {
                    if create_table_struct(&name) {
                        println!("created {name}!");
                    } else {
                        eprintln!("Database {name} was created, but table setup failed.");
                    }
                }
            }
            Ok(2) => {
                if let Some(db_name) = choose_database() {
                    if insert_row(&db_name, &mut indexes) {
                        println!("good");
                    } else {
                        println!("bad");
                    }
                }
            }
            Ok(3) => {
                if let Some(db_name) = choose_database() {
                    select_values(&db_name, &mut indexes);
                }
            }
            Ok(4) => {
                if let Some(db_name) = choose_database() {
                    create_index(&db_name, &mut indexes);
                }
            }
            Ok(5) => benchmark_lookup(),
            Ok(9) => {
                println!("END");
                return;
            }
            _ => println!("Please choose a listed action."),
        }
    }
}

fn create_database() -> Option<String> {
    let mut name = String::new();

    println!("chose a database name : ");

    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line");

    let file_path = Path::new("src/database").join(name.trim());

    if let Err(error) = fs::create_dir_all(file_path) {
        eprintln!("Could not create directory: {error}");
        return None;
    }

    Some(name.trim().to_string())
}

fn create_table_struct(database_name: &str) -> bool {
    loop {
        println!("1 -> Create a table");
        println!("9 -> Finish database");

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");
        let input: u32 = input.trim().parse().expect("Please type a number!");

        if input != 1 {
            return true;
        }

        println!("Table name : ");
        let mut table_name = String::new();
        io::stdin()
            .read_line(&mut table_name)
            .expect("Failed to read line");
        let table_name = table_name.trim();
        if table_name.is_empty()
            || table_name == "."
            || table_name == ".."
            || table_name.contains(['/', '\\'])
        {
            eprintln!("Table name cannot be empty or contain path separators.");
            return false;
        }

        let table_path = Path::new("src/database")
            .join(database_name)
            .join(table_name);
        if let Err(error) = fs::create_dir(&table_path) {
            eprintln!("Could not create table directory: {error}");
            return false;
        }

        let file_path = table_path.join("structure.txt");
        if let Err(error) = fs::write(&file_path, "ID:INT\n") {
            eprintln!("Could not create structure file: {error}");
            return false;
        }

        loop {
            println!("1 -> Add a column");
            println!("9 -> Finish table");

            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");
            let input: u32 = input.trim().parse().expect("Please type a number!");

            if input != 1 {
                break;
            }

            println!("Column name : ");
            let mut column_name = String::new();
            io::stdin()
                .read_line(&mut column_name)
                .expect("Failed to read line");
            let column_name = column_name.trim().to_uppercase();

            println!("Type : ");
            let mut type_ = String::new();
            io::stdin()
                .read_line(&mut type_)
                .expect("Failed to read line");
            let type_ = type_.trim().to_uppercase();

            let mut file = OpenOptions::new()
                .append(true)
                .open(&file_path)
                .expect("Failed to open file");
            writeln!(file, "{column_name}:{type_}").expect("Failed to write file");
        }
    }
}

fn get_all_db_names() -> std::io::Result<Vec<String>> {
    let mut names: Vec<String> = Vec::new();

    for entry in fs::read_dir("src/database")? {
        let entry = entry?;
        if entry.path().is_dir() {
            names.push(entry.file_name().to_string_lossy().to_string());
        }
    }

    Ok(names)
}

fn choose_database() -> Option<String> {
    let names = match get_all_db_names() {
        Ok(names) => names,
        Err(error) => {
            eprintln!("Could not read databases: {error}");
            return None;
        }
    };
    if names.is_empty() {
        eprintln!("There are no databases.");
        return None;
    }

    println!("Choose a database:");
    for (index, name) in names.iter().enumerate() {
        println!("{} -> {name}", index + 1);
    }

    let mut choice = String::new();
    if io::stdin().read_line(&mut choice).is_err() {
        eprintln!("Could not read your choice.");
        return None;
    }
    match choice.trim().parse::<usize>() {
        Ok(choice) if choice > 0 && choice <= names.len() => Some(names[choice - 1].clone()),
        _ => {
            eprintln!("Please choose a listed database.");
            None
        }
    }
}

fn list_tables(db_name: &str) -> std::io::Result<Vec<String>> {
    let database_path = Path::new("src/database").join(db_name);
    let mut names = Vec::new();
    if database_path.join("structure.txt").is_file() {
        names.push(String::new());
    }
    for entry in fs::read_dir(database_path)? {
        let entry = entry?;
        if entry.path().is_dir() && entry.path().join("structure.txt").is_file() {
            names.push(entry.file_name().to_string_lossy().to_string());
        }
    }
    Ok(names)
}

fn choose_table(db_name: &str) -> Option<String> {
    let names = match list_tables(db_name) {
        Ok(names) => names,
        Err(error) => {
            eprintln!("Could not read tables: {error}");
            return None;
        }
    };
    if names.is_empty() {
        eprintln!("This database has no tables.");
        return None;
    }

    println!("Choose a table:");
    for (index, name) in names.iter().enumerate() {
        let display_name = if name.is_empty() { db_name } else { name };
        println!("{} -> {display_name}", index + 1);
    }

    let mut choice = String::new();
    if io::stdin().read_line(&mut choice).is_err() {
        eprintln!("Could not read your choice.");
        return None;
    }
    match choice.trim().parse::<usize>() {
        Ok(choice) if choice > 0 && choice <= names.len() => Some(names[choice - 1].clone()),
        _ => {
            eprintln!("Please choose a listed table.");
            None
        }
    }
}

fn table_path(db_name: &str, table_name: &str) -> PathBuf {
    let database_path = Path::new("src/database").join(db_name);
    if table_name.is_empty() {
        database_path
    } else {
        database_path.join(table_name)
    }
}

fn read_rows(db_name: &str, table_name: &str) -> std::io::Result<Vec<String>> {
    let data_path = table_path(db_name, table_name).join("data.txt");
    match fs::read_to_string(data_path) {
        Ok(contents) => Ok(contents.lines().map(str::to_string).collect()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

fn column_index(structure: &[String], choice: &str) -> Option<usize> {
    match choice.trim().parse::<usize>() {
        Ok(choice) if choice > 0 && choice <= structure.len() => Some(choice - 1),
        _ => {
            eprintln!("Please choose a listed column.");
            None
        }
    }
}

fn choose_column(structure: &[String]) -> Option<usize> {
    for (index, column) in structure.iter().enumerate() {
        let name = column
            .split_once(':')
            .map_or(column.as_str(), |(name, _)| name);
        println!("{} -> {name}", index + 1);
    }
    let mut choice = String::new();
    if io::stdin().read_line(&mut choice).is_err() {
        eprintln!("Could not read your choice.");
        return None;
    }
    column_index(structure, &choice)
}

fn index_path(db_name: &str, table_name: &str, column: usize) -> PathBuf {
    table_path(db_name, table_name).join(format!("index_{column}.txt"))
}

fn build_index(rows: &[String], column: usize) -> std::io::Result<HashMap<String, Vec<String>>> {
    let mut index: HashMap<String, Vec<String>> = HashMap::new();
    for row in rows {
        let value = row.split(',').nth(column).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, "Row has too few values")
        })?;
        if value.contains(['\t', '\n', '\r']) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Indexed values cannot contain tabs or newlines",
            ));
        }
        index
            .entry(value.to_string())
            .or_default()
            .push(row.clone());
    }
    Ok(index)
}

fn write_index(path: &Path, index: &HashMap<String, Vec<String>>) -> std::io::Result<()> {
    let mut contents = String::new();
    for (value, rows) in index {
        for row in rows {
            contents.push_str(value);
            contents.push('\t');
            contents.push_str(row);
            contents.push('\n');
        }
    }
    fs::write(path, contents)
}

fn read_index(path: &Path) -> std::io::Result<HashMap<String, Vec<String>>> {
    let contents = fs::read_to_string(path)?;
    let mut index: HashMap<String, Vec<String>> = HashMap::new();
    for line in contents.lines() {
        let (value, row) = line.split_once('\t').ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::InvalidData, "Invalid index file")
        })?;
        index
            .entry(value.to_string())
            .or_default()
            .push(row.to_string());
    }
    Ok(index)
}

fn insert_row(db_name: &str, indexes: &mut IndexCache) -> bool {
    let Some(table_name) = choose_table(db_name) else {
        return false;
    };
    let structure = match get_table_structure(db_name, &table_name) {
        Ok(structure) => structure,
        Err(error) => {
            eprintln!("Could not read table structure: {error}");
            return false;
        }
    };

    let mut row = Vec::new();
    for column in &structure {
        let Some((column_name, _)) = column.split_once(':') else {
            eprintln!("Invalid column structure: {column}");
            return false;
        };
        println!("Enter {column_name}:");
        let mut value = String::new();
        if io::stdin().read_line(&mut value).is_err() {
            eprintln!("Could not read value.");
            return false;
        }
        let value = value.trim().to_string();
        if value.contains([',', '\t']) {
            eprintln!("Values cannot contain commas or tabs.");
            return false;
        }
        row.push(value);
    }

    let row = row.join(",");
    let data_path = table_path(db_name, &table_name).join("data.txt");
    let mut file = match OpenOptions::new()
        .create(true)
        .append(true)
        .open(&data_path)
    {
        Ok(file) => file,
        Err(error) => {
            eprintln!("Could not open table data file: {error}");
            return false;
        }
    };
    if let Err(error) = writeln!(file, "{row}") {
        eprintln!("Could not write row: {error}");
        return false;
    }

    for column in 0..structure.len() {
        let path = index_path(db_name, &table_name, column);
        if path.exists() {
            let value = row.split(',').nth(column).unwrap_or_default().to_string();
            let cache_key = (db_name.to_string(), table_name.clone(), column);
            if !indexes.contains_key(&cache_key) {
                match read_index(&path) {
                    Ok(index) => {
                        indexes.insert(cache_key.clone(), index);
                    }
                    Err(error) => {
                        eprintln!("Row was added, but its index could not be read: {error}");
                        return false;
                    }
                }
            }
            let mut index_file = match OpenOptions::new().append(true).open(path) {
                Ok(file) => file,
                Err(error) => {
                    eprintln!("Row was added, but its index could not be updated: {error}");
                    return false;
                }
            };
            if let Err(error) = writeln!(index_file, "{value}\t{row}") {
                eprintln!("Row was added, but its index could not be updated: {error}");
                return false;
            }
            indexes
                .entry(cache_key)
                .or_default()
                .entry(value)
                .or_default()
                .push(row.clone());
        }
    }
    true
}

fn create_index(db_name: &str, indexes: &mut IndexCache) -> bool {
    let Some(table_name) = choose_table(db_name) else {
        return false;
    };
    let structure = match get_table_structure(db_name, &table_name) {
        Ok(structure) => structure,
        Err(error) => {
            eprintln!("Could not read table structure: {error}");
            return false;
        }
    };
    if structure.is_empty() {
        eprintln!("The table has no columns.");
        return false;
    }

    println!("Choose the column to index:");
    let Some(column) = choose_column(&structure) else {
        return false;
    };
    let rows = match read_rows(db_name, &table_name) {
        Ok(rows) => rows,
        Err(error) => {
            eprintln!("Could not read table data: {error}");
            return false;
        }
    };
    let index = match build_index(&rows, column) {
        Ok(index) => index,
        Err(error) => {
            eprintln!("Could not build index: {error}");
            return false;
        }
    };
    let path = index_path(db_name, &table_name, column);
    if let Err(error) = write_index(&path, &index) {
        eprintln!("Could not save index: {error}");
        return false;
    }
    indexes.insert((db_name.to_string(), table_name, column), index);
    println!("Index created.");
    true
}

fn select_values(db_name: &str, indexes: &mut IndexCache) -> bool {
    let Some(table_name) = choose_table(db_name) else {
        return false;
    };
    let structure = match get_table_structure(db_name, &table_name) {
        Ok(structure) => structure,
        Err(error) => {
            eprintln!("Could not read table structure: {error}");
            return false;
        }
    };
    if structure.is_empty() {
        eprintln!("The table has no columns.");
        return false;
    }
    println!("Choose the column to search:");
    let Some(column) = choose_column(&structure) else {
        return false;
    };
    let column_name = structure[column]
        .split_once(':')
        .map_or(structure[column].as_str(), |(name, _)| name);

    println!("Value to find in {column_name}:");
    let mut wanted = String::new();
    if io::stdin().read_line(&mut wanted).is_err() {
        eprintln!("Could not read search value.");
        return false;
    }
    let wanted = wanted.trim();

    let index_file = index_path(db_name, &table_name, column);
    let cache_key = (db_name.to_string(), table_name.clone(), column);
    let rows = if index_file.exists() {
        if !indexes.contains_key(&cache_key) {
            match read_index(&index_file) {
                Ok(index) => {
                    indexes.insert(cache_key.clone(), index);
                }
                Err(error) => {
                    eprintln!("Could not read index: {error}");
                    return false;
                }
            }
        }
        indexes
            .get(&cache_key)
            .and_then(|index| index.get(wanted))
            .cloned()
            .unwrap_or_default()
    } else {
        let table_rows = match read_rows(db_name, &table_name) {
            Ok(rows) => rows,
            Err(error) => {
                eprintln!("Could not read table data: {error}");
                return false;
            }
        };
        table_rows
            .into_iter()
            .filter(|row| row.split(',').nth(column) == Some(wanted))
            .collect()
    };

    if rows.is_empty() {
        println!("No rows found.");
    } else {
        for row in rows {
            println!("{row}");
        }
    }
    true
}

fn benchmark_lookup() {
    let row_count = 10_000usize;
    let query_count = 1_000usize;
    let rows: Vec<(usize, usize)> = (0..row_count).map(|id| (id, id)).collect();
    let start = Instant::now();
    let index: HashMap<usize, usize> = rows.iter().copied().collect();
    let index_build_time = start.elapsed();
    let wanted = black_box(row_count - 1);

    let start = Instant::now();
    for _ in 0..query_count {
        let result = rows.iter().find(|(id, _)| *id == wanted);
        black_box(result);
    }
    let linear_time = start.elapsed();

    let start = Instant::now();
    for _ in 0..query_count {
        let result = index.get(&wanted);
        black_box(result);
    }
    let indexed_time = start.elapsed();

    println!("Rows: {row_count}; searches: {query_count}; searched value is the last row.");
    println!("HashMap index build: {index_build_time:?}");
    println!("Linear Vec search: {linear_time:?}");
    println!("HashMap search (index already in memory): {indexed_time:?}");
}

fn get_table_structure(db_name: &str, table_name: &str) -> std::io::Result<Vec<String>> {
    let file_path = table_path(db_name, table_name).join("structure.txt");

    let content = fs::read_to_string(&file_path)?;

    let structure: Vec<String> = content.lines().map(|line| line.to_string()).collect();

    Ok(structure)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_keeps_rows_with_the_same_value() {
        let rows = vec![
            "1,Alice".to_string(),
            "2,Bob".to_string(),
            "3,Alice".to_string(),
        ];

        let index = build_index(&rows, 1).expect("index should be built");

        assert_eq!(index.get("Alice").unwrap(), &vec!["1,Alice", "3,Alice"]);
        assert_eq!(index.get("Bob").unwrap(), &vec!["2,Bob"]);
    }

    #[test]
    fn index_file_can_be_saved_and_loaded() {
        let path =
            std::env::temp_dir().join(format!("rust-sgbd-index-test-{}.txt", std::process::id()));
        let rows = vec!["1,Alice".to_string(), "2,Bob".to_string()];
        let index = build_index(&rows, 1).expect("index should be built");

        write_index(&path, &index).expect("index should be saved");
        let loaded = read_index(&path).expect("index should be loaded");
        fs::remove_file(path).expect("test index should be removed");

        assert_eq!(loaded.get("Alice").unwrap(), &vec!["1,Alice"]);
        assert_eq!(loaded.get("Bob").unwrap(), &vec!["2,Bob"]);
    }
}
