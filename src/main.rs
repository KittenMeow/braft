/*
    BRAFT - Basic Rust Application for Future Tasks
*/

use std::io;
use std::io::Write;
use std::fmt;
use std::fs::OpenOptions;
use std::fs::read_to_string;
use std::fs;
use std::num::ParseIntError;

enum Priority {
    HIGH,
    MEDIUM,
    LOW,
    NONE
}

struct DateTime {
    year: u16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8
}

struct ListItem {
    name: String,
    desc: String,
    done: bool,
    deadline: DateTime,
    priority: Priority
}

impl fmt::Display for Priority {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Priority::HIGH => write!(f, "HIGH"),
            Priority::MEDIUM => write!(f, "MEDIUM"),
            Priority::LOW => write!(f, "LOW"),
            Priority::NONE => write!(f, "NONE"),
        }
    }
}

fn read_lines(filename: &str) -> Vec<String> {
    let mut result = Vec::new();

    for line in read_to_string(filename).unwrap().lines() {
        result.push(line.to_string())
    }

    result
}

fn read_time() -> Result<DateTime, String> {
    let mut date = String::new();

    print!("Enter the item date (DD/MM/YYYY): ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut date)
        .expect("Failed to read line.");

    if date.len() != 11 {
        return Err("Invalid date!".into());
    }

    let mut time = String::new();

    print!("Enter the item time (HH:MM): ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut time)
        .expect("Failed to read line.");

    if time.len() != 6 {
        return Err("Invalid time!".into());
    }

    let day: Result<u8, ParseIntError> = date[0..2].trim().parse();
    let month: Result<u8, ParseIntError> = date[3..5].trim().parse();
    let year: Result<u16, ParseIntError> = date[6..10].trim().parse();

    let hour: Result<u8, ParseIntError> = time[0..2].trim().parse();
    let minute: Result<u8, ParseIntError> = time[3..5].trim().parse();

    let day = match day {
        Ok(val) => val,
        Err(e) => { println!("Error: {}", e); return Err("Invalid date!".into()) }
    };

    let month = match month {
        Ok(val) => val,
        Err(e) => { println!("Error: {}", e); return Err("Invalid date!".into()) }
    };

    let year = match year {
        Ok(val) => val,
        Err(e) => { println!("Error: {}", e); return Err("Invalid date!".into()) }
    };

    let hour = match hour {
        Ok(val) => val,
        Err(e) => { println!("Error: {}", e); return Err("Invalid date!".into()) }
    };

    let minute = match minute {
        Ok(val) => val,
        Err(e) => { println!("Error: {}", e); return Err("Invalid date!".into()) }
    };

    return Ok(DateTime {
        year: year,
        month: month,
        day: day,
        hour: hour,
        minute: minute,
        second: 0
    });
}

fn add_item(){
    let mut name = String::new();

    print!("Enter the item name: ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read line.");

    let mut desc = String::new();

    print!("Enter the item description: ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut desc)
        .expect("Failed to read line.");

    let datetime = match read_time() {
        Ok(dt) => dt,
        Err(e) => { println!("Error: {}", e); return; }
    };

    let mut priority = String::new();

    print!("Enter the item priority (HIGH, MEDIUM, LOW, NONE): ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut priority)
        .expect("Failed to read line.");

    let priority = match priority.as_str().trim() {
        "HIGH" => Priority::HIGH,
        "MEDIUM" => Priority::MEDIUM,
        "LOW" => Priority::LOW,
        _ => Priority::NONE
    };

    let new_item = ListItem {
        name: name,
        desc: desc,
        done: false,
        deadline: datetime,
        priority: priority
    };

    println!("Name: {}\nDescription: {}\nDeadline: {:0>2}/{:0>2}/{:0>4} {:0>2}:{:0>2}:{:0>2}\nPriority: {}\n", new_item.name, new_item.desc, new_item.deadline.day, new_item.deadline.month, new_item.deadline.year, new_item.deadline.hour, new_item.deadline.minute, new_item.deadline.second, new_item.priority);

    let mut verify = String::new();

    println!("Is this correct? Y/n");

    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut verify)
        .expect("Failed to read line.");

    match verify.to_lowercase().as_str().trim() {
        "n" | "no" => return,
        _ => ()
    }

    let options = format!("{}\n{}\n{}\n{:0>2} {:0>2} {:0>4} {:0>2} {:0>2} {:0>2}\n{}", new_item.name, new_item.desc, new_item.done, new_item.deadline.day, new_item.deadline.month, new_item.deadline.year, new_item.deadline.hour, new_item.deadline.minute, new_item.deadline.second, new_item.priority);

    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .append(true)
        .open(".todo_options")
        .unwrap();

    if let Err(e) = writeln!(file, "{}", options) {
        eprintln!("Failed writing to file: {}", e);
    }

    println!("Settings saved.");
}

fn read_items() -> Vec<ListItem> {
    let contents = read_lines(".todo_options");
    let mut items: Vec<ListItem> = vec![];

    for i in (0..contents.len()).step_by(7) {
        let done: bool = match contents[i + 4].as_str() {
            "false" => false,
            "true" => true,
            _ => panic!("Done is malformed.")
        };

        let datetime = DateTime {
            year: contents[i + 5][6..10].trim().parse().expect("Time is malformed."),
            month: contents[i + 5][3..5].trim().parse().expect("Time is malformed."),
            day: contents[i + 5][0..2].trim().parse().expect("Time is malformed."),
            hour: contents[i + 5][11..13].trim().parse().expect("Time is malformed."),
            minute: contents[i + 5][14..16].trim().parse().expect("Time is malformed."),
            second: contents[i + 5][17..19].trim().parse().expect("Time is malformed.")
        };

        let priority: Priority = match contents[i + 6].as_str() {
            "HIGH" => Priority::HIGH,
            "MEDIUM" => Priority::MEDIUM,
            "LOW" => Priority::LOW,
            "NONE" => Priority::NONE,
            _ => panic!("Priority is malformed.")
        };

        items.push(ListItem {
            name: contents[i].to_owned(),
            desc: contents[i + 2].to_owned(),
            done: done,
            deadline: datetime,
            priority: priority
        });
    }

    return items;
}

fn change_items(property: u8, item_number: usize, new_property: String) -> Option<String> {
    let mut contents = read_lines(".todo_options");

    let index = item_number * 7;
    let index = index + match property {
        0 => 0, // Name
        1 => 2, // Description
        2 => 5, // Time
        3 => 6, // Priority
        4 => 4, // Done 
        _ => { println!("Error: That's not a valid property!"); return None; }
    };

    if index >= contents.len() {
        println!("Error: That's not a valid option!");
        return None;
    }

    let new_property = match property {
        0 | 1 => new_property,
        2 => {
            let deadline = match read_time() {
                Ok(dt) => dt,
                Err(e) => { println!("Error: {}", e); return None; }
            };
            format!("{:0>2} {:0>2} {:0>4} {:0>2} {:0>2} {:0>2}\n", deadline.day, deadline.month, deadline.year, deadline.hour, deadline.minute, deadline.second)
        },
        3 => match new_property.trim().to_uppercase().as_str() {
            "HIGH" | "MEDIUM" | "LOW" => new_property,
            _ => "NONE".to_string()
        },
        4 => {
                match new_property.trim() {
                    "true" | "false" => new_property,
                    _ => {
                        println!("Invalid input, assuming false...");
                        "false".to_string()
                    }
            }
        },
        _ => panic!("Unknown property!")
    };

    contents[index] = new_property.trim().to_string();

    return Some(contents.join("\n"));
}

fn change_file(new_contents: String) {
    fs::remove_file(".todo_options").unwrap();
    
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .open(".todo_options")
        .unwrap();

    let _ = write!(file, "{}", new_contents);
}

fn list_items(){
    let items = read_items();

    for i in 0..items.len() {
        let done_symbol: char = match items[i].done {
            false => 'X',
            true => '✓'
        };

        println!("{}: {} - {}", i, done_symbol, items[i].name);
    }
}

fn inspect_items(){
    let items = read_items();

    list_items();

    let mut inspected_item = String::new();

    println!("Which item would you like to inspect? (enter a number) ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut inspected_item)
        .expect("Failed to read line.");

    let inspected_item: Result<usize, ParseIntError> = inspected_item.trim().parse();

    let inspected_item = match inspected_item {
        Ok(ii) => ii,
        Err(e) => { println!("Error: {}", e); return }
    };
    
    if inspected_item >= items.len() {
        println!("That's not a valid option!");
        return;
    }

    println!("Name: {}\nDescription: {}\nCompletion: {}\nDeadline: {:0>2}/{:0>2}/{:0>4} {:0>2}:{:0>2}:{:0>2}\nPriority: {}",  items[inspected_item].name, items[inspected_item].desc, items[inspected_item].done, items[inspected_item].deadline.day, items[inspected_item].deadline.month, items[inspected_item].deadline.year, items[inspected_item].deadline.hour, items[inspected_item].deadline.minute, items[inspected_item].deadline.second, items[inspected_item].priority);
}

fn delete_item(){
    let mut contents = read_lines(".todo_options");
    
    list_items();

    let mut deleted_item = String::new();

    println!("Which item would you like to delete? (enter a number) ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut deleted_item)
        .expect("Failed to read line.");

    let deleted_item: Result<usize, ParseIntError> = deleted_item.trim().parse();

    let deleted_item = match deleted_item {
        Ok(di) => di,
        Err(e) => { println!("Error: {}", e); return }
    };

    let deleted_item = deleted_item * 7;

    if deleted_item >= contents.len() {
        println!("That's not a valid option!");
        return;
    }

    for i in 0..contents.len() {
        if (i >= deleted_item) && (i < (deleted_item + 7)) {
            contents.remove(deleted_item);
        }
    }

    let new_contents = contents.join("\n");

    change_file(new_contents);

    println!("Deleted.");
}

fn edit_item(){
    list_items();

    let mut edited_item = String::new();

    println!("Which item would you like to edit? (enter a number) ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut edited_item)
        .expect("Failed to read line.");

    let edited_item: Result<usize, ParseIntError> = edited_item.trim().parse();

    let edited_item = match edited_item {
        Ok(ei) => ei,
        Err(e) => { println!("Error: {}", e); return }
    };
    
    let mut edited_option = String::new();

    println!("Which property would you like to edit?\n1 for name\n2 for description\n3 for deadline\n4 for priority\n5 for completion (true/false)");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut edited_option)
        .expect("Failed to read line.");

    let edited_option: Result<u8, ParseIntError> = edited_option.trim().parse();

    let edited_option = match edited_option {
        Ok(eo) => eo,
        Err(e) => { println!("Error: {}", e); return }
    };

    println!("Please enter the new value for this item.");
    io::stdout().flush().unwrap();

    let mut new_value = String::new();

    if edited_option != 3 {
        io::stdin()
            .read_line(&mut new_value)
            .expect("Failed to read line.");
    }

    if edited_option < 1 || edited_option > 5 {
        println!("Error: This is not a valid property.");
        return;
    }

    let new_contents = change_items(edited_option - 1, edited_item, new_value);

    match new_contents {
        Some(newcnt) => change_file(newcnt),
        None => return
    };

    println!("Edited.");
}

fn mark_item(){
    list_items();

    let mut marked_item = String::new();

    println!("Which item would you like to mark as done? (enter a number) ");
    io::stdout().flush().unwrap();

    io::stdin()
        .read_line(&mut marked_item)
        .expect("Failed to read line.");

    let marked_item: Result<usize, ParseIntError> = marked_item.trim().parse();

    let marked_item = match marked_item {
        Ok(mi) => mi,
        Err(e) => { println!("Error: {}", e); return }
    };

    let new_contents = change_items(4, marked_item, "true".to_string());

    match new_contents {
        Some(newcnt) => change_file(newcnt),
        None => return
    };

    println!("Marked.");
}

fn help(){
    println!("These are the possible commands:\n");
    println!("add - Add a new item to the to-do list.");
    println!("list - List all items in the to-do list.");
    println!("inspect - See more detailed information about an item.");
    println!("delete - Delete an item off the list.");
    println!("edit - Edit an item on the list.");
    println!("done - Mark an item as done.");
    println!("help - Prints this help message.");
    println!("exit - Exits the program.");
}

fn main() {
    loop {
        let mut command = String::new();

        print!("> ");
        io::stdout().flush().unwrap();

        io::stdin()
            .read_line(&mut command)
            .expect("Failed to read line.");

        match command.as_str().trim() {
            "add" | "a" => add_item(),
            "list" | "ls" | "l" => list_items(),
            "inspect" | "ins" | "i" => inspect_items(),
            "delete" | "del" | "rm" | "d" => delete_item(),
            "edit" | "e" => edit_item(),
            "done" | "mark" | "m" => mark_item(),
            "help" => help(),
            "exit" | "quit" | "q" => break,
            _ => println!("Unknown command. Type `help` for help.")
        };
    }
    
    println!("Goodbye!");
}
