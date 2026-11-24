use chrono::Utc;
use clap::Parser;
use inquire::Select;

mod cli;
mod db;
mod models;

use cli::*;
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
    match args.args {
        Some(args) => match args {
            Args::Add { content } => {
                let now = Utc::now().to_rfc3339();
                if let Err(e) = add_memo(&conn, None, now, content) {
                    eprintln!("Err {}", e);
                }
            }
            Args::List => match get_pool(&conn) {
                Ok(pool) => {
                    for m in pool {
                        println!("ID:{},Date:{}: {}", m.id, m.timestamp, m.content);
                    }
                }
                Err(e) => {
                    eprintln!("Error:{}", e);
                }
            },
            Args::Delete { id } => {
                if let Some(v) = id {
                    if let Err(e) = delete_memo(&conn, v) {
                        eprintln!("Err {}", e);
                    }
                } else {
                    if let Err(e) = delete_all_memo(&conn) {
                        eprintln!("Err {}", e);
                    }
                }
            }
        },
        // start CTL
        _ => loop {
            println!("starting CTL !!!!!!!!!!!");
        },
    }
}
