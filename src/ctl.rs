use chrono::NaiveDate;
use inquire::validator::Validation;
use inquire::{DateSelect, Select, Text};
use rusqlite::Connection;

use super::db::*;
use super::models::*;

pub enum MainAction {
    Wish,
    List,
    Exit,
}

// displayメソッドをつける？
impl std::fmt::Display for MainAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MainAction::Wish => write!(f, "WISH: tell me your wish"),
            MainAction::List => write!(f, "LIST: tell you I listened"),
            MainAction::Exit => write!(f, "finish to talk"),
        }
    }
}

enum Priority {
    Immediate = 1,
    Required = 2,
    Optional = 3,
}

impl std::fmt::Display for Priority {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Priority::Immediate => write!(f, "Immediate: must you do this ?"),
            Priority::Required => write!(f, "Required: should you do this ?"),
            Priority::Optional => write!(f, "Want: are you want to do this ?"),
        }
    }
}

pub fn listin_wish(conn: &Connection) -> Result<(), Box<dyn std::error::Error>> {
    let wish = Wish {
        id: 0,
        title: Text::new("what do you want to be ?").prompt()?,
        deadline: DateSelect::new("By when do you want to make it come true ?")
            .with_validator(|d: NaiveDate| {
                let now = chrono::Utc::now().naive_utc().date();
                if d.ge(&now) {
                    Ok(Validation::Valid)
                } else {
                    Ok(Validation::Invalid("Date must be in the future !".into()))
                }
            })
            .prompt_skippable()?,

        priority: Select::new(
            "How about priority ?",
            vec![Priority::Immediate, Priority::Required, Priority::Optional],
        )
        .prompt()? as i32,
    };
    add_wish(conn, wish)?;
    Ok(())
}
