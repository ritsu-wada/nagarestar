use chrono::Utc;
use clap::Parser;
use dialoguer::Confirm;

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
                    let prompt = format!("??? Really Delete All ???");
                    let confirmed = Confirm::new()
                        .with_prompt(prompt)
                        .default(false)
                        .interact()
                        .unwrap_or_else(|e| {
                            eprintln!("Error: {}", e);
                            false
                        });
                    if confirmed {
                        if let Err(e) = delete_all_memo(&conn) {
                            eprintln!("Err {}", e);
                        }
                    } else {
                        println!("Canceled")
                    }
                }
            }
        },
        // start CTL
        _ => loop {},
    }
}
