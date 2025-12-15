//! # [Ratatui] Original Demo example
//!
//! The latest version of this example is available in the [examples] folder in the repository.
//!
//! Please note that the examples are designed to be run against the `main` branch of the Github
//! repository. This means that you may not be able to compile with the latest release version on
//! crates.io, or the one that you have installed locally.
//!
//! See the [examples readme] for more information on finding examples that match the version of the
//! library you are using.
//!
//! [Ratatui]: https://github.com/ratatui/ratatui
//! [examples]: https://github.com/ratatui/ratatui/blob/main/examples
//! [examples readme]: https://github.com/ratatui/ratatui/blob/main/examples/README.md

extern crate chrono;
use chrono::Local;
use tokio::{sync::{Mutex}};//, Semaphore},time};
use std::{/*collections::HashSet, */sync::Arc, time::Duration};


//use std::thread;
extern crate ratatui;
extern crate rand;
extern crate clap;

use std::error::Error;
//use std::time::Duration;

use clap::{Parser};

mod app;
mod crossterm;
mod ui;


mod crawler;					//2025-12-04
use  crawler::{CrawlerTotal,crawler_in_mthreads};		//2025-12-04

/// Demo
#[derive(Debug, Parser)]
struct Cli {
    /// time in ms between two ticks.
    #[arg(short, long, default_value_t = 250)]
    tick_rate: u64,

    /// whether unicode symbols are used to improve the overall look of the app
    #[arg(short, long, default_value_t = true)]
    unicode: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let tick_rate = Duration::from_millis(cli.tick_rate);

    //	
    let mut crawler_total6:CrawlerTotal = Default::default();
    crawler_total6.progress = 0.0;
    let crawler_total = Arc::new(Mutex::new(CrawlerTotal::new()));
    let mut crawler_total6  = crawler_total .clone();
    let crawler_total7  = crawler_total .clone();
    let _crawler_task;
    {
       _crawler_task =  tokio::spawn(async move {let _ = crawler_in_mthreads(&mut crawler_total6).await;});

    }
    //
    {    let mut ct3 = crawler_total7.lock().await;
         //ct3.status_line1 = String::from("Step 1: Reading most active stock name and basic info");
         let now = Local::now();
        ct3.status_line1 = now.format("%Y-%m-%d %H:%M:%S").to_string() +
             &String::from(" Step ")+&ct3.step.to_string()+&String::from(": Reading most active stock name and basic info(start time =")+
             &ct3.start_time.format("%H:%M:%S").to_string() +&String::from(")");
    }
    crate::crossterm::run(tick_rate, cli.unicode,&crawler_total .clone()).await?;
     
    //let _ = crawler_task.await;	//waiting child threads
    Ok(())
}
