use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{self, Span};
//use ratatui::widgets::canvas::{self, Canvas, Circle, Map, MapResolution, Rectangle};
use ratatui::widgets::{
    /*Axis, BarChart, */Block, Cell, /*Chart, Dataset, */Gauge, LineGauge, List, ListItem, Paragraph, Row,
    Sparkline, Table, Tabs, Wrap,
};
use ratatui::{Frame, symbols};

use crate::app::App;
use chrono::Local;

use crate::crawler::{CrawlerTotal};		//2025-12-04

//use tokio::{sync::{Mutex}};//, Semaphore},time};
//use std::{/*collections::HashSet, */sync::Arc/*, time::Duration*/};


//pub fn render(frame: &mut Frame, app: &mut App,crawler_total:&CrawlerTotal) {
pub fn render(frame: &mut Frame, app: &mut App,crawler_total:&CrawlerTotal) {
    let chunks = Layout::vertical([Constraint::Length(3), Constraint::Min(0)]).split(frame.area());
    let tabs = app
        .tabs
        .titles
        .iter()
        .map(|t| text::Line::from(Span::styled(*t, Style::default().fg(Color::Green))))
        .collect::<Tabs>()
        .block(Block::bordered().title(app.title))
        .highlight_style(Style::default().fg(Color::Yellow))
        .select(app.tabs.index);
    frame.render_widget(tabs, chunks[0]);
    match app.tabs.index {
        0 => draw_first_tab(frame, app, chunks[1],crawler_total),
        1 => draw_second_tab(frame, app, chunks[1],crawler_total),
        2 => draw_third_tab(frame, app, chunks[1],crawler_total),
        _ => {}
    };
}

//fn draw_first_tab(frame: &mut Frame, app: &mut App, area: Rect,crawler_total:&CrawlerTotal) {
fn draw_first_tab(frame: &mut Frame, app: &mut App, area: Rect,crawler_total:& CrawlerTotal) {
    let chunks = Layout::vertical([
        Constraint::Length(9),
        Constraint::Min(8),
        Constraint::Length(7),
    ])
    .split(area);
    draw_gauges(frame, app, chunks[0],&crawler_total);
    draw_charts(frame, app, chunks[1],&crawler_total);
    draw_text(frame, chunks[2],& crawler_total.clone());
}

fn draw_gauges(frame: &mut Frame, app: &mut App, area: Rect,crawler_total:& CrawlerTotal) {
    let chunks = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(3),
        Constraint::Length(2),
    ])
    .margin(1)
    .split(area);
    let block = Block::bordered().title("Graphs");
    frame.render_widget(block, area);

    //let label = format!("{:.2}%", app.progress * 100.0);//原来
    let  label /*= Default::default() */;

    label = format!("{:.2}%", crawler_total.progress*100.0);
    app.progress=  crawler_total.progress;

    let gauge = Gauge::default()
        .block(Block::new().title("Gauge:"))
        .gauge_style(
            Style::default()
                .fg(Color::Magenta)
                .bg(Color::Black)
                .add_modifier(Modifier::ITALIC | Modifier::BOLD),
        )
        .use_unicode(app.enhanced_graphics)
        .label(label)
        .ratio(app.progress);
    frame.render_widget(gauge, chunks[0]);

    let sparkline = Sparkline::default()
        .block(Block::new().title("Sparkline:"))
        .style(Style::default().fg(Color::Green))
        .data(&app.sparkline.points)
        .bar_set(if app.enhanced_graphics {
            symbols::bar::NINE_LEVELS
        } else {
            symbols::bar::THREE_LEVELS
        });
    frame.render_widget(sparkline, chunks[1]);

    let line_gauge = LineGauge::default()
        .block(Block::new().title("LineGauge:"))
        .filled_style(Style::default().fg(Color::Magenta))
        /*.filled_symbol(if app.enhanced_graphics {
            symbols::line::THICK_HORIZONTAL
        } else {
            symbols::line::HORIZONTAL
        })
        .unfilled_symbol(if app.enhanced_graphics {
            symbols::line::THICK_HORIZONTAL
        } else {
            symbols::line::HORIZONTAL
        })*/
        .ratio(app.progress);
    frame.render_widget(line_gauge, chunks[2]);
}
fn format_string(s: &str, width: usize) -> String {
    format!("{:>width$}", s, width = width)
}

use crate::app::{StatefulList};		//2025-12-04
#[expect(clippy::too_many_lines)]   
//fn draw_charts(frame: &mut Frame, app: &mut App, area: Rect,crawler_total:&CrawlerTotal) {
fn draw_charts(frame: &mut Frame, app: &mut App, area: Rect,crawler_total:& CrawlerTotal) {
    app.show_chart = false;	//2025-12-06
    let constraints = if app.show_chart {
        vec![Constraint::Percentage(100), Constraint::Percentage(100)]
    } else {
        vec![Constraint::Percentage(100)]
    };
    let chunks = Layout::horizontal(constraints).split(area);
    {
        let chunks = Layout::vertical([Constraint::Percentage(100)/*, Constraint::Percentage(100)*/])
            .split(chunks[0]);
        {
            let chunks =
                Layout::horizontal([Constraint::Percentage(100)/*, Constraint::Percentage(100)*/])
                    .split(chunks[0]);

            // 2025-12-06
            let mut items1 = Vec::new();
            let mut _i =0;
            while _i < crawler_total.stocks.len(){
                let ss1= String::from(crawler_total.stocks[_i].symbol.clone()) ;
                let ss2=   String::from(crawler_total.stocks[_i].price.clone());
                let ss3=   String::from(crawler_total.stocks[_i].change_percent.clone());
                let ss4=   String::from(crawler_total.stocks[_i].volume.clone());
                let ss5=   crawler_total.stocks[_i].mentioned_num.clone().to_string();
                let ss6=   crawler_total.stocks[_i].news_num.clone().to_string();
                let ss7=   String::from(crawler_total.stocks[_i].name.clone());
                let ss8=   crawler_total.stocks[_i].industry.clone().join("/");
                let ss = format_string(&ss1,12)+"|"+&format_string(&ss2,8)+"|"+&format_string(&ss3,8)+"|"+
                     &format_string(&ss4,10)+"|"+&format_string(&ss5,5)+"|"+&format_string(&ss6,5)+"|"+
                     &format_string(&ss7,30)+"|"+&format_string(&ss8,20);
                items1.push(ss);
                _i += 1;
            }
            let tasks6 =  StatefulList::with_items(items1.to_vec());
            // 2025-12-06

            let tasks: Vec<ListItem> = tasks6
                .items
                .iter()
                .map(|i| ListItem::new(vec![text::Line::from(Span::raw(i.clone()))]))
                .collect();

            /*let tasks: Vec<ListItem> = app1 //原来是这样
                .tasks
                .items
                .iter()
                .map(|i| ListItem::new(vec![text::Line::from(Span::raw(*i))]))
                .collect();*/

            let tasks = List::new(tasks)
                .block(Block::bordered().title("Stock Info  |Price   |CP      |Volume    |Mnum |NNum |Name                          |Industry"))
                .highlight_style(Style::default().add_modifier(Modifier::BOLD))
                .highlight_symbol("> ");

            frame.render_stateful_widget(tasks, chunks[0], &mut app.tasks.state);
/*
            // Draw logs
            let info_style = Style::default().fg(Color::Blue);
            let warning_style = Style::default().fg(Color::Yellow);
            let error_style = Style::default().fg(Color::Magenta);
            let critical_style = Style::default().fg(Color::Red);
            let logs: Vec<ListItem> = app
                .logs
                .items
                .iter()
                .map(|&(evt, level)| {
                    let s = match level {
                        "ERROR" => error_style,
                        "CRITICAL" => critical_style,
                        "WARNING" => warning_style,
                        _ => info_style,
                    };
                    let content = vec![text::Line::from(vec![
                        Span::styled(format!("{level:<9}"), s),
                        Span::raw(evt),
                    ])];
                    ListItem::new(content)
                })
                .collect();
            let logs = List::new(logs).block(Block::bordered().title("List"));
            frame.render_stateful_widget(logs, chunks[1], &mut app.logs.state);
*/
        }
/*
        let barchart = BarChart::default()
            .block(Block::bordered().title("Bar chart"))
            .data(&app.barchart)
            .bar_width(3)
            .bar_gap(2)
            .bar_set(if app.enhanced_graphics {
                symbols::bar::NINE_LEVELS
            } else {
                symbols::bar::THREE_LEVELS
            })
            .value_style(
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Green)
                    .add_modifier(Modifier::ITALIC),
            )
            .label_style(Style::default().fg(Color::Yellow))
            .bar_style(Style::default().fg(Color::Green));
        frame.render_widget(barchart, chunks[1]);
*/
    }
/*
    if app.show_chart {
        let x_labels = vec![
            Span::styled(
                format!("{}", app.signals.window[0]),
                Style::default().add_modifier(Modifier::BOLD),
            ),
            Span::raw(format!(
                "{}",
                (app.signals.window[0] + app.signals.window[1]) / 2.0
            )),
            Span::styled(
                format!("{}", app.signals.window[1]),
                Style::default().add_modifier(Modifier::BOLD),
            ),
        ];
        let datasets = vec![
            Dataset::default()
                .name("data2")
                .marker(symbols::Marker::Dot)
                .style(Style::default().fg(Color::Cyan))
                .data(&app.signals.sin1.points),
            Dataset::default()
                .name("data3")
                .marker(if app.enhanced_graphics {
                    symbols::Marker::Braille
                } else {
                    symbols::Marker::Dot
                })
                .style(Style::default().fg(Color::Yellow))
                .data(&app.signals.sin2.points),
        ];
        let chart = Chart::new(datasets)
            .block(
                Block::bordered().title(Span::styled(
                    "Chart",
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                )),
            )
            .x_axis(
                Axis::default()
                    .title("X Axis")
                    .style(Style::default().fg(Color::Gray))
                    .bounds(app.signals.window)
                    .labels(x_labels),
            )
            .y_axis(
                Axis::default()
                    .title("Y Axis")
                    .style(Style::default().fg(Color::Gray))
                    .bounds([-20.0, 20.0])
                    .labels([
                        Span::styled("-20", Style::default().add_modifier(Modifier::BOLD)),
                        Span::raw("0"),
                        Span::styled("20", Style::default().add_modifier(Modifier::BOLD)),
                    ]),
            );
        frame.render_widget(chart, chunks[1]);
    }
*/
}

fn draw_text(frame: &mut Frame, area: Rect,crawler_total:&CrawlerTotal) {
    let line1 = format!("{}---stock num={}",crawler_total.status_line1.clone(),crawler_total.stocks.len());
    let line2 = format!("{}",crawler_total.status_line2.clone());
    let line3 = format!("{}",crawler_total.status_line3.clone());
    let mut line4 = format!("{}",crawler_total.status_line4.clone());
    if crawler_total.step == 3{
        let mut i = 0;
        let mut accessed_num = 0;
        let pgnum = crawler_total.pages.len();
        while i <pgnum {
            if crawler_total.pages[i].doc_len>0{accessed_num +=1}
            i +=1;
        }
        let now = Local::now();

        if  crawler_total.start_time < crawler_total.end_time {
            line4 = crawler_total.end_time.format("%H:%M:%S").to_string() +&String::from("    total url num=")+&pgnum.to_string()+
                 &String::from(",successlly accessed num= ")+&accessed_num.to_string()+
                 &String::from("(start time: ")+&crawler_total.start_time.format("%H:%M:%S").to_string() +
                 &String::from(",end time =")+&crawler_total.end_time.format("%H:%M:%S").to_string() +&String::from(")") ;
        } else {
            line4 = now.format("%Y-%m-%d %H:%M:%S").to_string() +&String::from("    total url num=")+&pgnum.to_string()+
                 &String::from(",successlly accessed num= ")+&accessed_num.to_string()+
                 &String::from("(start time: ")+&crawler_total.start_time.format("%H:%M:%S").to_string() +
                 &String::from(")");
        } 
    }
    let text = vec![
        text::Line::from(line1),
        text::Line::from(line2),
        text::Line::from(line3),
        text::Line::from(line4),
/*
        text::Line::from(vec![
            Span::from("For example: "),
            Span::styled("under", Style::default().fg(Color::Red)),
            Span::raw(" "),
            Span::styled("the", Style::default().fg(Color::Green)),
            Span::raw(" "),
            Span::styled("rainbow", Style::default().fg(Color::Blue)),
            Span::raw("."),
        ]),
        text::Line::from(vec![
            Span::raw("Oh and if you didn't "),
            Span::styled("notice", Style::default().add_modifier(Modifier::ITALIC)),
            Span::raw(" you can "),
            Span::styled(
                "automatically",
                Style::default().add_modifier(Modifier::BOLD),
            ),

            Span::raw(" "),
            Span::styled("wrap", Style::default().add_modifier(Modifier::REVERSED)),
            Span::raw(" your "),
            Span::styled("text", Style::default().add_modifier(Modifier::UNDERLINED)),
            Span::raw("."),
        ]),

        text::Line::from("One more thing is that it should display unicode characters: 10€"),
*/
    ];
    let block = Block::bordered().title(Span::styled(
        "Footer",
        Style::default()
            .fg(Color::Magenta)
            .add_modifier(Modifier::BOLD),
    ));
    let paragraph = Paragraph::new(text).block(block).wrap(Wrap { trim: true });
    frame.render_widget(paragraph, area);
}

fn draw_second_tab(frame: &mut Frame, app: &mut App, area: Rect,crawler_total:&CrawlerTotal) {
    let chunks =
        Layout::horizontal([Constraint::Percentage(100)/*, Constraint::Percentage(10)*/]).split(area);
    let up_style = Style::default().fg(Color::Green);
    /*let failure_style = Style::default()
        .fg(Color::Red)
        .add_modifier(Modifier::RAPID_BLINK | Modifier::CROSSED_OUT);
    let rows = app.servers.iter().map(|s| {
        let style = if s.status == "Up" {
            up_style
        } else {
            failure_style
        };
        //Row::new(vec![s.name, s.location, s.status]).style(style)
        Row::new(vec!["aaa", "bbb", "ccc"]).style(style)
    });*/
    let rows=crawler_total.industries.iter().map(|ind| {
        let ss1= ind.active_stock_num.clone().to_string() ;
        let ss2=  ind.mentioned_num.clone().to_string();
        let ss3=  ind.news_num.clone().to_string();
        Row::new(vec![ind.industry.clone(),ss1, ss2, ss3]).style(up_style)});

 
     let table = Table::new(
        rows,
        [
            Constraint::Length(30),
            Constraint::Length(30),
            Constraint::Length(30),
            Constraint::Length(30),
        ],
    )
    .header(
        Row::new(vec!["industry", "active stock num", "mentioned num","news num"])
            .style(Style::default().fg(Color::Yellow))
            .bottom_margin(1),
    )
    .block(Block::bordered().title("Servers"));
    frame.render_widget(table, chunks[0]);
/*
    let map = Canvas::default()
        .block(Block::bordered().title("World"))
        .paint(|ctx| {
            ctx.draw(&Map {
                color: Color::White,
                resolution: MapResolution::High,
            });
            ctx.layer();
            ctx.draw(&Rectangle {
                x: 0.0,
                y: 30.0,
                width: 10.0,
                height: 10.0,
                color: Color::Yellow,
            });
            ctx.draw(&Circle {
                x: app.servers[2].coords.1,
                y: app.servers[2].coords.0,
                radius: 10.0,
                color: Color::Green,
            });
            for (i, s1) in app.servers.iter().enumerate() {
                for s2 in &app.servers[i + 1..] {
                    ctx.draw(&canvas::Line {
                        x1: s1.coords.1,
                        y1: s1.coords.0,
                        y2: s2.coords.0,
                        x2: s2.coords.1,
                        color: Color::Yellow,
                    });
                }
            }
            for server in &app.servers {
                let color = if server.status == "Up" {
                    Color::Green
                } else {
                    Color::Red
                };
                ctx.print(
                    server.coords.1,
                    server.coords.0,
                    Span::styled("X", Style::default().fg(color)),
                );
            }
        })
        .marker(if app.enhanced_graphics {
            symbols::Marker::Braille
        } else {
            symbols::Marker::Dot
        })
        .x_bounds([-180.0, 180.0])
        .y_bounds([-90.0, 90.0]);

    frame.render_widget(map, chunks[1]);
*/
}

fn draw_third_tab(frame: &mut Frame, _app: &mut App, area: Rect,crawler_total:&CrawlerTotal) {
    let chunks = Layout::horizontal([Constraint::Ratio(1, 1)/*, Constraint::Ratio(1, 2)*/]).split(area);
    /*let colors = [
        Color::Reset,
        Color::Black,
        Color::Red,
        Color::Green,
        Color::Yellow,
        Color::Blue,
        Color::Magenta,
        Color::Cyan,
        Color::Gray,
        Color::DarkGray,
        Color::LightRed,
        Color::LightGreen,
        Color::LightYellow,
        Color::LightBlue,
        Color::LightMagenta,
        Color::LightCyan,
        Color::White,
    ];
    let items: Vec<Row> = colors
        .iter()
        .map(|c| {
            let cells = vec![
                Cell::from(Span::raw(format!("{c:?}: "))),
                //Cell::from(Span::raw(format!("{c:?}: "))),

                Cell::from(Span::styled("Foreground", Style::default().fg(*c))),
                //Cell::from(Span::styled("Background", Style::default().bg(*c))),
            ];
            Row::new(cells)
        })
        .collect();
*/
    let items: Vec<Row>=crawler_total.pages.iter().map(|pg| {
        let ss1= pg.url.clone();
        let ss2= pg.doc_len.to_string() ;
            let cells = vec![Cell::from(Span::raw(format!("{ss1}: "))),
                Cell::from(Span::raw(format!("{ss2}: "))),
            ]; 
            Row::new(cells)
        })
        .collect();


    let table = Table::new(
        items,
        [
            Constraint::Ratio(5, 6),
            Constraint::Ratio(1, 6),
            //Constraint::Ratio(1, 3),
        ],
    )
    .block(Block::bordered().title("News URL"));
    frame.render_widget(table, chunks[0]);
}
