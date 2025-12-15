//use std::io::Cursor;
extern crate chrono;
use chrono::Local;
use chrono::DateTime;

use std::io::{/*self,*/ Read,Cursor};
use reqwest::Client;
use reqwest::header::HeaderMap;
use reqwest::header::HeaderValue;
use flate2::read::GzDecoder;
use tokio::{time,sync::{Mutex}};
use std::{sync::Arc, time::Duration};

use scraper::{Html, Selector};

const USER_AGENT: &str = "Mozilla/5.0 (compatible; AsyncCrawler/1.0)";


pub const MAX_PAGES: usize =500; // 

#[derive(Default)]
#[derive(Clone)]
pub struct StockInfo {
    pub symbol: String,		                                
    pub name: String,		                                
    pub price: String,		                                
    pub change_percent: String,		                
    pub change_percent52_week: String,		

    pub volume: String,		                               
    pub industry: Vec<String>,		               
    pub mentioned_num:u32,		                     
    pub news_num:u32,		                               
}

#[derive(Clone)]
#[derive(Default)]
pub struct IndustryInfo {
    pub industry: String,		     
    pub active_stock_num:u32,	      
    pub mentioned_num:u32,	
    pub news_num:u32,	
}

#[derive(Clone)]
#[derive(Default)]
pub struct VisitedPage {
    pub url: String,		//url
    pub status: usize,		//
    pub doc_len: usize,	//
}
 
#[derive(Default)]
#[derive(Clone)]
pub struct CrawlerTotal{
    pub start_time:DateTime<Local>,		//
    pub end_time:DateTime<Local>,		//
    pub step:u32,				                //

    pub progress:f64,				        
    pub status_line1:String,				//
    pub status_line2:String,				//
    pub status_line3:String,				//
    pub status_line4:String,				//
    pub stocks:Vec<StockInfo>,
    pub industries:Vec<IndustryInfo>,
    pub pages:Vec<VisitedPage>,
}
impl CrawlerTotal {
    pub fn new() -> Self {
        Self {
            start_time:Local::now(),
            end_time:Local::now()-chrono::Duration::seconds(100),
            step:1,
            progress:0.0,
            status_line1:String::new(),				
            status_line2:String::new(),				
            status_line3:String::new(),
            status_line4:String::new(),				
            stocks:Vec::new(),
            industries:Vec::new(),
            pages:Vec::new(),
        }
    }
}

pub async fn crawler_in_mthreads(crawler_total:& mut  Arc<Mutex<CrawlerTotal>>){
    read_most_active_stock(crawler_total).await ;
    let mut pagenum ;
    { 
        let mut ct3 = crawler_total.lock().await;
        pagenum =  ct3.pages.len() ;	//
        ct3.step = 3;
        let now = Local::now();
        ct3.status_line1 = now.format("%Y-%m-%d %H:%M:%S").to_string() +
             &String::from(" Step ")+&ct3.step.to_string()+
             &String::from(": Reading most active stock name and basic info") +
             &String::from("(start time: ")+
             &ct3.start_time.format("%H:%M:%S").to_string() +&String::from(")");
    }
    //Part 4:begin crawlering
    let  mut i:usize ;
    for _jj in 0..2{		//
        let mut tasks = vec![];	//
        {//4.1
            let ct1 = crawler_total.clone();
            i = 0;
            while i < pagenum {
                //let  ct2:mut  Arc<Mutex<CrawlerTotal>> =Default::default();  
                let mut waiting_accessed_pg_no:usize = MAX_PAGES;
                { 
                    let mut ct3 = ct1.lock().await; 
                    let mut j=0;
                    while j < pagenum {
                        if ct3.pages[j].status == 0 {
                           waiting_accessed_pg_no = j;
                           ct3.pages[j].status = 1;
                           ct3.status_line4 = ct3.pages[j].url.clone();

                           break;
                        }
                        j += 1;
                    }
                 }
                if waiting_accessed_pg_no < MAX_PAGES {	//
                    let mut ct3 = crawler_total.clone();
                    tasks.push(tokio::spawn(async move 
                        {let _ = crawl_page(waiting_accessed_pg_no,&mut ct3).await;
                    }));
                }
                i += 1;
                time::sleep(Duration::from_millis(500)).await;
            } //while
        }//end
        for task in tasks {	
            let _ = task.await;
        }
    }//end for
    { 
        let mut ct3 = crawler_total.lock().await;
        pagenum =  ct3.pages.len() ;	
        i = 0;
        let mut accessed_num = 0;
        while i < pagenum {
            if ct3.pages[i].doc_len>0{accessed_num +=1}
            i +=1;
        }
        let now = Local::now();
        ct3.end_time = now;
        ct3.progress =1.0;
        ct3.status_line4 = now.format("%Y-%m-%d %H:%M:%S").to_string() +
             &String::from(" Step ")+&ct3.step.to_string()+
             &String::from(": All threads end, url num=")+
             &pagenum.to_string()+
             &String::from(",successlly accessed num= ")+
             &accessed_num.to_string();
    }
}

async fn fetch_url(url: &str) -> Result<String, reqwest::Error> {
    let client = Client::builder()
        .timeout(Duration::from_secs(600))
        .build()
        .expect("Failed to build client");

    let mut headers = HeaderMap::new();
    
    // set Accept head as "text/html, application/xhtml+xml, application/xml;q=0.9, */*;q=0.8"
    headers.insert("Accept", HeaderValue::from_static(
        "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,image/apng,*/*;q=0.8,application/signed-exchange;v=b3;q=0.7"));

    let response = client.get(url)
        .header("User-Agent", 
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/132.0.0.0 Safari/537.36")
        .header("User-Agent", "reqwest")
        .headers(headers)
        .send().await?;
 
    let body:String/*= Default::default()*/;  
    if response.headers().get("Content-Encoding").map(|v| v == "gzip").unwrap_or(false) {
        // read gzip body
        let bodyzip = response.bytes().await?;
        let mut gzip_decoder = GzDecoder::new(Cursor::new(bodyzip.to_vec()));
        let mut content = Vec::new();
        let _ =gzip_decoder.read_to_end(&mut content)/*.await?*/;
        body = String::from_utf8_lossy(&content).to_string();
        //println!("Decompressed content: {:?}", String::from_utf8_lossy(&content));
    } else {
        // process none gzip body
        body = response.text().await?;
        //println!("Response body: {}", body);
    }
    Ok(body)
}

pub async fn read_one_url(url:&str,html:&mut String )/* -> Result<(), reqwest::Error> */{
    *html = fetch_url(url).await.expect("REASON"); 
}

pub async fn read_most_active_stock(crawler_total:&mut   Arc<Mutex<CrawlerTotal>>) {
    //Part 1: read most active stocks
    let mut html: String= Default::default(); 
    let mut crawler_total6 :CrawlerTotal = Default::default();
    read_one_url("https://ca.finance.yahoo.com/markets/stocks/most-active/",&mut html).await;
    parase_most_active_stock(& html,&mut crawler_total6).await;
    {    let mut ct3 = crawler_total.lock().await;
         ct3.progress = 0.01;
         ct3.stocks = crawler_total6.stocks.clone();
         let now = Local::now();
         ct3.status_line2 = now.format("%Y-%m-%d %H:%M:%S").to_string() +
            &String::from(" -----Have read most active stock first page");
     }
    let mut i=0;
    //Part 2: read industries of most active stocks
    for st in crawler_total6.stocks.clone().iter_mut() {
        read_one_url(&("https://ca.finance.yahoo.com/quote/".to_owned()+&st.symbol+"/"),&mut html).await;
        parase_one_stock_industry(& html,st);

        {    let mut ct3 = crawler_total.lock().await;
             ct3.progress += 0.09/crawler_total6.stocks.clone().len() as f64;
            
             ct3.stocks[i] = st.clone();
             crawler_total6.stocks[i] = st.clone();

             let now = Local::now();
             ct3.status_line2 = now.format("%Y-%m-%d %H:%M:%S").to_string() +
                 &format!(" -----have read most active stock industries info({}/{})",
                 i,crawler_total6.stocks.clone().len());
         }
         i += 1;
    }
    {    let mut ct3 = crawler_total.lock().await;

         //ct3.stocks = crawler_total6.stocks.clone();
         let now = Local::now();
         ct3.status_line2 = now.format("%Y-%m-%d %H:%M:%S").to_string() +
                 &format!(" -----have read most active stock industries info");
     }

    //Part 3:read news of most active stocks
    i = 0;

    for st in crawler_total6.stocks.clone().iter_mut() {
        read_one_url(&("https://ca.finance.yahoo.com/quote/".to_owned()+
            &st.symbol+"/news/"),&mut html).await;
        parase_one_stock_news(&html,st,&mut crawler_total6).await;
        { 
             let mut ct3 = crawler_total.lock().await;
             ct3.step = 2;
             ct3.progress += 0.15/crawler_total6.stocks.clone().len() as f64;

             let now = Local::now();
             ct3.status_line1 = now.format("%Y-%m-%d %H:%M:%S").to_string() +
                 &String::from(" Step ")+
                 &ct3.step.to_string()+
                 &String::from(": Reading most active stock name and basic info")+
                 &String::from("(start time: ")+
                 &ct3.start_time.format("%H:%M:%S").to_string() +&String::from(")");
             ct3.stocks[i].news_num = st.news_num ;
             ct3.pages = crawler_total6.pages.clone();
             let now = Local::now();
             ct3.status_line3 = now.format("%Y-%m-%d %H:%M:%S").to_string() +
                 &format!(" +++++ successfully read news url for the {}th stock/total stock num={},url num={}",
                 i,crawler_total6.stocks.clone().len(),st.news_num);
             ct3.status_line4 = format!("        stock symbol={},name={},price={},volume={},news={},industry={:?}",
                 ct3.stocks[i].symbol,
                 ct3.stocks[i].name,
                 ct3.stocks[i].price,
                 ct3.stocks[i].volume,
                 ct3.stocks[i].news_num,
                 ct3.stocks[i].industry);
         }
        i += 1;
    }
    {    
         let mut ct3 = crawler_total.lock().await;
         ct3.pages = crawler_total6.pages.clone();
         let now = Local::now();
         ct3.status_line3 = now.format("%Y-%m-%d %H:%M:%S").to_string() +
                 &format!(" -----have read news urls num={}, now crawlerring them...... ",
                 crawler_total6.pages.clone().len());
     }
    generate_indusrty_info(&mut crawler_total6).await;
    { 
        let mut ct3 = crawler_total.lock().await;
         ct3.industries = crawler_total6.industries.clone();
         let now = Local::now();
         ct3.status_line2 = now.format("%Y-%m-%d %H:%M:%S").to_string() +
                 &format!(" -----total industries num={}",ct3.industries.len());
     }
}

async fn parase_most_active_stock( html:&String,crawler_total6:&mut CrawlerTotal) {
    let document = Html::parse_document(&html);
    let selector = Selector::parse("fin-streamer[data-test=\"change\"]").unwrap();

    //Part 1 
    for element in document.select(&selector) {
        let _text: &str = element.text().next().unwrap_or_default();
        if element.attr("data-field").expect("REASON").to_string() == "regularMarketPrice" {
            let mut st:StockInfo = Default::default(); 
            st.symbol = element.attr("data-symbol").expect("REASON").to_string();	 //stock name
            st.price= element.attr("data-value").expect("REASON").to_string();		//price
            st.change_percent= "".to_string();		//%
            st.change_percent52_week= "".to_string();		//52 week %

            crawler_total6.stocks.push(st);

        } 
        else if element.attr("data-field").expect("REASON").to_string() == "regularMarketVolume" {
            for st in crawler_total6.stocks.iter_mut() {
                if st.symbol == element.attr("data-symbol").expect("REASON").to_string() {
                    st.volume = element.inner_html();
                }
            }
        }
    }

   //Part 2
    let selector = Selector::parse("fin-streamer[data-test=\"colorChange\"]").unwrap();

    //2.1
    for element in document.select(&selector) {
        let _text: &str = element.text().next().unwrap_or_default();
        if element.attr("data-field").expect("REASON").to_string() == "regularMarketChangePercent" {
            if let Some(ds) = element.attr("data-symbol") {
                for st in crawler_total6.stocks.iter_mut() {
                    if st.symbol == ds.to_string()  {
                       let _tmp:String = element.inner_html();
                       let Some(first_char) = _tmp.chars().next() else { todo!() };
                       let Some(last_char) = _tmp.chars().last() else { todo!() };
                       if _tmp == "--" || (first_char == '-' ||first_char == '+' ||first_char == '0') && last_char == '%'{
                           st.change_percent  = _tmp;
                       } 
                       else {
                           let _start:u32;
                           let _end:u32;
                           let Some(_start) = _tmp.find('>') else { todo!() };
                           let Some(_end) = _tmp[_start..].find('<') else { todo!() };
                           st.change_percent  = _tmp[_start+1.._start+_end].to_string();
                       }
                    }
               }
            }
        }
        if element.attr("data-field").expect("REASON").to_string() == "fiftyTwoWeekChangePercent" {
            if let Some(ds) = element.attr("data-symbol") {
                for st in crawler_total6.stocks.iter_mut() {
                    if st.symbol == ds.to_string()  {
                       let _tmp:String = element.inner_html();
                       let Some(first_char) = _tmp.chars().next() else { todo!() };
                       let Some(last_char) = _tmp.chars().last() else { todo!() };
                       if _tmp == "--" || (first_char == '-' ||first_char == '+' ||first_char == '0') && last_char == '%'{
                           st.change_percent52_week = _tmp;
                       }
                       else {
                           let _start:u32;
                           let _end:u32;
                           let Some(_start) = _tmp.find('>') else { todo!() };
                           let Some(_end) = _tmp[_start..].find('<') else { todo!() };
                           st.change_percent52_week  = _tmp[_start+1.._start+_end].to_string();
                       }
                   }
               }
            }
        }
    }
}

fn one_industry_exist( industry:&String,industry_info:&mut Vec<IndustryInfo> )->bool {
    let mut i = 0;
    let mut industry_info6 = industry_info.clone();
    for _ind in industry_info6.iter_mut() {
        if industry_info[i].industry == industry.to_string(){
            industry_info[i].active_stock_num +=1 ;
            return true;
        }
        i += 1;
    }
    return false;
}

fn parase_one_stock_industry( html:& String,st:&mut StockInfo) {
    if  html.len()< 2{
        return ;
    }
    //Part1:
    let document = Html::parse_document(&html);
    let selector = Selector::parse("span.titleInfo.yf-oo2050").unwrap();   //might need to change here
    //
    for element in document.select(&selector) {
        let att = element.inner_html().replace("&amp;", "&");
        //st.industry = att.replace("&amp;", "&");
        st.industry= att.split(" / ")
                          .map(|part| part.to_string())
                          .collect();
        if st.industry.len() > 0{
             break;
        }
        //println!("888888c={:?},{}", element,element.inner_html());
    }
    //Part2:
    let selector = Selector::parse("div.name.yf-17okwwh").unwrap();
    for element in document.select(&selector) {
        let tmp = element.attr("title").expect("REASON").to_string();
        if tmp.len() > 0{
             st.name  = tmp;
             break;
        }
        //println!("999999 name={}", st.name);
    }
    if st.name.len() > 0{return;}
    let selector = Selector::parse("div.name.yf-1buwiqr").unwrap();
    for element in document.select(&selector) {
        let tmp = element.attr("title").expect("REASON").to_string();
        if tmp.len() > 0{
             st.name  = tmp;
             break;
        }
    }
    if st.name.len() > 0{return;}
    let selector = Selector::parse("div.name.yf-13wj1s").unwrap();   // might need to change here
    for element in document.select(&selector) {
        let tmp = element.attr("title").expect("REASON").to_string();
        if tmp.len() > 0{
             st.name  = tmp;
             break;
        }
    }


    
}


async fn parase_one_stock_news( html:& String,st:&mut StockInfo, crawler_total6:&mut CrawlerTotal) {
    if  html.len()< 2{
       return ;
    }
    let document = Html::parse_document(&html);
    let selector = Selector::parse("a").unwrap();
    let mut i = 0;
    for element in document.select(&selector) {
        let attr = element.attr("class");
        if attr.expect("REASON").contains("subtle-link fin-size-small thumb") && 
            (attr.expect("REASON").contains("yf-1211h5v") ||attr.expect("REASON").contains("yf-119g04z")){  //might need to change here
            let Some(news_url) = element.attr("href") else { todo!() } ;
            if crawler_total6.pages.len() <  MAX_PAGES {
                let page = VisitedPage {url: news_url.to_string(),status: 0,doc_len:0};
                crawler_total6.pages.push(page);
            }
            i +=1;
        }
    }
    st.news_num = i;
}
pub async fn generate_indusrty_info(crawler_total6:&mut CrawlerTotal ) {
    for st in crawler_total6.stocks.iter_mut() {
        for ind1 in &st.industry{
            if  one_industry_exist(&ind1,&mut crawler_total6.industries) {} else {
                let ind2 = IndustryInfo {industry: ind1.to_string(),active_stock_num: 1,
                    mentioned_num:0,news_num:0 };
                crawler_total6.industries.push(ind2);
            }
        }
    }

}

pub async fn crawl_page(
    pg_no:usize,
    crawler_total:& mut  Arc<Mutex<CrawlerTotal>>) -> 
    Result<(),  Box<dyn std::error::Error>> {
    //Part 0:
    let  pages:Vec<VisitedPage>;
    { 
        let ct2= crawler_total.lock().await;
        pages =  ct2.pages.clone();	
    }

     //Part 4: 
    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(30))
        .build()?;
    //Part 5: 
    let response = match client.get(&pages[pg_no].url).send().await {
        Ok(res) => res,
        Err(_e) => {
            //eprintln!("Request failed: {} - {}", pages[pg_no], e);
            return Ok(());
        }
    };
    //Part 6: 
    if !response.status().is_success() {
        eprintln!("HTTP error: {} - {}", pages[pg_no].url, response.status());
        return Ok(());
    }
    //Part 7: 
    let mut html = match response.text().await {
        Ok(html) => html,
        Err(_e) => {
            //eprintln!("Failed to get text: {} - {}", pages[pg_no], e);
            return Ok(());
        }
    };
    reduce_html(&mut  html);
    { 
        let mut ct1= crawler_total.lock().await;
        ct1.progress += 0.75/ct1.pages.clone().len() as f64;
        if  ct1.progress >1.0 {ct1.progress = 0.999;} 
        ct1.pages[pg_no].status = 2;	
        ct1.pages[pg_no].doc_len = html.len();
        let mut i = 0; 

        while i <ct1.stocks.len(){	//
            let num = count_substring_occurrences(&html, &ct1.stocks[i].name).await;
            if num > 0{
                ct1.stocks[i].mentioned_num += num;
                //ct1.stocks[i].news_num += 1;
            }
             i += 1;
        }
        i = 0; 
        while i <ct1.industries.len(){	//
            let num = count_substring_occurrences(&html, &ct1.industries[i].industry).await;
            if num > 0{
                ct1.industries[i].mentioned_num += num;
                ct1.industries[i].news_num += 1;
            }
            i += 1;
        }
        let now = Local::now();
        ct1.status_line1 = now.format("%Y-%m-%d %H:%M:%S").to_string() +
             &String::from(" Step ")+&ct1.step.to_string()+&String::from(": crawlering news pages")+
             &String::from("(start time: ")+&ct1.start_time.format("%H:%M:%S").to_string() +&String::from(")");

    }
    Ok(())
}

async fn count_substring_occurrences(haystack: &str, needle: &str) -> u32 {
    haystack.matches(needle).count().try_into().unwrap()
}

fn reduce_html(html_or: &mut String){
    let mut html_new:String =Default::default();  
    let document = Html::parse_document(html_or);
    let selector = Selector::parse("p").unwrap();
    for element in document.select(&selector) {
        let text = element.text().collect::<Vec<_>>().join(" ");
        html_new = html_new+&text;
    }
    *html_or = html_new;
}


