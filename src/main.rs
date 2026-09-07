use clap::Parser;
use inquire::Select;

mod calc;
mod cli;
mod ctl;
mod db;
mod models;

use calc::*;
use cli::*;
use ctl::*;
use db::*;

fn main() {
    if cfg!(debug_assertions) {
        println!("!!= Now is debug build =!!");
    }
    let data_path = get_db_path();
    let conn = match setup_db(data_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error: {}", e);
            return;
        }
    };
    let args = Cli::parse();
    match args.actions {
        // need to change
        Actions::List { target } => match target {
            Some(Target::Wish { id }) => match id {
                Some(id) => {
                    let tree = make_tree(&conn);
                    let wish_block = get_single_wish(id, tree);
                    print_all_task(wish_block);
                }
                _ => match get_wishes(&conn) {
                    Ok(wish_vec) => print_wishes(wish_vec),
                    Err(e) => {
                        println!("Error: {}", e);
                    }
                },
            },
            Some(Target::All) => {
                let tree = make_tree(&conn);
                print_all_task(tree);
            }
            _ => {
                let tree = make_tree(&conn);
                let next_task = calc_next_todo(tree);
                if let Some(task) = next_task {
                    print_task(task);
                }
            }
        },
        Actions::Delete { target } => match target {
            Target::Wish { id } => {
                let value = id.expect(" need target's ID --id ");
                if let Err(e) = delete_wish(&conn, value) {
                    eprintln!("Error: {}", e);
                }
            }
            Target::Task { id } => {
                let value = id.expect(" need target's ID --id ");
                if let Err(e) = delete_task(&conn, value) {
                    eprintln!("Error: {}", e);
                }
            }
            Target::All => {
                println!("Are you Ok ? you wanna to delete all data??");
                println!("Sorry I cant sport that function")
            }
        },
        Actions::Ctl => loop {
            let options = vec![MainAction::Wish, MainAction::List, MainAction::Exit];
            let choice = Select::new("hi what do you want to do ?", options).prompt();
            match choice {
                Ok(c) => match c {
                    MainAction::Wish => {
                        if let Err(e) = listin_wish(&conn) {
                            println!("Error: {}", e);
                        };
                    }
                    MainAction::List => println!("{c}"),
                    MainAction::Exit => {
                        println!("bye~");
                        break;
                    }
                },
                Err(e) => println!("ERROR: {}", e),
            }
            println!("Ok, what do next ?");
        },
    }
}
