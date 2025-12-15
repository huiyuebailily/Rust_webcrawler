use std::error::Error;
use std::io;
use std::time::{ Instant};
use tokio::{sync::{Mutex}};//, Semaphore},time};
use std::{/*collections::HashSet, */sync::Arc, time::Duration};


//use crossterm::event::Event;			//2025-12-04
use crate::crossterm::event::Event;		//2025-12-04

use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, KeyCode};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::{Backend, CrosstermBackend};

use crate::app::App;
use crate::ui;

use crate::crawler::{CrawlerTotal};		//2025-12-04



pub async fn run(tick_rate: Duration, enhanced_graphics: bool, crawler_total: & Arc<Mutex<CrawlerTotal>>) -> Result<(), Box<dyn Error>> {
    // setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // create app and run it
    let app = App::new("Crossterm Demo", enhanced_graphics);
    let app_result = run_app(&mut terminal, app, tick_rate, crawler_total).await;

    // restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = app_result {
        println!("{err:?}");
    }

    Ok(())
}


/*fn run_app<B: Backend>(
    terminal: &mut Terminal<B>,
    mut app: App,
    tick_rate: Duration,
    crawler_total:&CrawlerTotal,*/
async fn run_app<'a, B: Backend>(
    terminal: &mut Terminal<B>,
    mut app: App<'a>,
    tick_rate: Duration,
    crawler_total:& Arc<Mutex<CrawlerTotal>>,
) -> Result<(), Box<dyn Error>>
/*where
    B::Error: 'static,
2025-12-04*/
{
    let mut last_tick = Instant::now();
    //let mut  ct2:CrawlerTotal = Default::default();

    loop {
        let mut  ct2:CrawlerTotal = Default::default();
        let crawler_total6 =crawler_total.clone();
        { 
            let ct3 = crawler_total6.lock().await;
            ct2.step = ct3.step.clone() ;
            ct2.progress = ct3.progress.clone() ;
            ct2.start_time = ct3.start_time.clone() ;
            ct2.end_time = ct3.end_time.clone() ;
            ct2.status_line1 = ct3.status_line1.clone() ;
            ct2.status_line2 = ct3.status_line2.clone() ;
            ct2.status_line3 = ct3.status_line3.clone() ;
            ct2.status_line4= ct3.status_line4.clone() ;
            ct2.stocks = ct3.stocks.clone() ;
            ct2.industries = ct3.industries.clone() ;
            ct2.pages = ct3.pages.clone() ;
            //let mut crawler_total6 = crawler_total;
        }
        terminal.draw(|frame| ui::render(frame, &mut app,&ct2))?;

        let timeout = tick_rate.saturating_sub(last_tick.elapsed());
        if !event::poll(timeout)? {
            app.on_tick();
            last_tick = Instant::now();
            continue;
        }

        //if let Some(key) = event::read()?.as_key_press_event() {//原理的不管用2025-12-04
        if let Event::Key(key)= event::read()? {	//2025-12-04
            match key.code {
                KeyCode::Char('h') | KeyCode::Left => app.on_left(),
                KeyCode::Char('j') | KeyCode::Down => app.on_down(),
                KeyCode::Char('k') | KeyCode::Up => app.on_up(),
                KeyCode::Char('l') | KeyCode::Right => app.on_right(),
                KeyCode::Char(c) => app.on_key(c),
                _ => {}
            }
        }
        if app.should_quit {
            return Ok(());
        }
    }
}
