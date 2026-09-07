use chrono::*;
use clap::{Parser, Subcommand};

use crate::models::*;

#[derive(Parser)]
#[command(
    name= "ns",
    after_help = format!("Local now: {}", Local::now().date_naive() /* .to_rfc3339() */)
)]
pub struct Cli {
    #[command(subcommand)]
    pub actions: Actions,
}

#[derive(Subcommand)]
pub enum Target {
    #[command(alias = "w")]
    Wish {
        /// your target's id
        #[arg(short, long)]
        id: Option<i32>,
    },
    #[command(alias = "t")]
    Task {
        /// your target's id
        #[arg(short, long)]
        id: Option<i32>,
    },
    #[command(alias = "a")]
    All,
}

#[derive(Subcommand)]
pub enum Actions {
    /// show list of tasks
    #[command(alias = "ls")] // alias for list
    List {
        #[command(subcommand)]
        target: Option<Target>,
    },
    /// add wish
    #[command(alias = "d")]
    Delete {
        #[command(subcommand)]
        target: Target,
    },
    /// start ctl
    Ctl,
}

pub fn print_wishes(wish_vec: Vec<Wish>) {
    for wish in wish_vec {
        println!("[ID:{} wish]:", wish.id);
        if let Some(date) = wish.deadline {
            print!("DeadLine: {}\n", date);
        }
        println!("　　TITLE: {}", wish.title);
        println!("    PRIORITY : {}", wish.priority);
    }
}

pub fn print_task(task: Task) {
    println!("├─[Task] ID: {} -", task.id);
    println!("│  Title: {}", task.title);
    println!("│  Input: {}", task.input);
    println!("│  Action: {}", task.action);
    println!("│  Output: {}", task.output);
    if let Some(not_to_do) = task.not_to_do {
        println!("│  Not to Do: {}", not_to_do);
    }
    if let Some(scheduled_at) = task.scheduled_at {
        println!("│  Scheduled At: {}", scheduled_at);
    }
    println!("└  Weight: {}", task.weight);
}

pub fn print_all_task(tree: Vec<WishBlock>) {
    let print_related_tasks = |task: &Task| {
        println!("　　　├─[Task] ID: {} -", task.id);
        println!("　　　│  Title: {}", task.title);
        println!("　　　│  Input: {}", task.input);
        println!("　　　│  Action: {}", task.action);
        println!("　　　│  Output: {}", task.output);
        println!("　　　└  Weight: {}", task.weight);
    };
    let print_wish_block = |block: &WishBlock| {
        println!("[ID:{} wish]:", block.wish.id);
        if let Some(deadline) = block.wish.deadline {
            println!(" DeadLine: {}", deadline);
        }
        println!(" TITLE: {}", block.wish.title);
    };
    for block in tree {
        print_wish_block(&block);
        for task in block.tasks {
            print_related_tasks(&task);
        }
    }
}
