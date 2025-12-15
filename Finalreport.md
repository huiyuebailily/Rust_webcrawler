# Final report:

Huiyue Bai, email address: [lily\.bai@mail\.utoronto\.ca](mailto:lily.bai@mail.utoronto.ca)

## Motivation: 

The motivation for my project stems from the intersection of two disciplines: computer science and finance\. As students who are passionate about combining these domains, I saw an opportunity to design and implement a tool that is both technically engaging and practically useful\. Finance generates massive amounts of dynamic information: stock prices, news articles, analyst reports, and economic data which must be continuously collected, parsed, and interpreted in order to make informed decisions\. At the same time, the Rust programming language has emerged as a promising tool in the systems programming and data engineering ecosystem, thanks to its emphasis on performance, memory safety, and concurrency\. Yet, despite Rust’s growing ecosystem, there are relatively few ready\-to\-use libraries or projects that bridge the gap between financial data analysis and web crawling in Rust\.

## Objective:

This motivation presented us with an opportunity that I wanted to do a project that offers a lightweight, high\-performance web crawler and analyzer written in Rust, tailored for financial data\. By focusing on Yahoo Finance as my initial data source, this project allows me to explore technical aspects of concurrent crawling, text parsing, and data analysis while aligning with our interest in financial applications\.

## This crawler can deliver: 

- 1. Efficiently crawl Yahoo Finance web pages asynchronously, enabling rapid data collection\.
- 2. Parse and extract relevant financial data such as stock tickers, news headlines, and article content using HTML parsers\.
- 3. Display the results in a simple text\-based user interface \(TUI\), allowing users to interact with the system, query specific results, and visualize patterns without leaving the terminal\.

## Features: 

- 1. The 25 most recent and popular stocks \(can be increased\) are being crawled and added to the page from the "Most Active Stocks" page on Yahoo Finance Canada\.
- 2. The stock data and the corresponding stock pages will be retrieved for each chosen stock to gather the industry, price, recent changes, and other details\. 
- 3. Then the news pages related to each stock will be crawled and the frequency of both the industry and the stock is mentioned will be counted\. 
- 4. The interface is directly based on the demo in Ratatui, which has been adapted by retaining its three\-tab style while adjusting the content of each tab\. Additionally, the crossterm portion has been preserved\. The ratatui::demo is a synchronous interface, while the crawler theme is asynchronous and multithreaded\. In Rust, interoperation between synchronous and asynchronous functions is extremely difficult\. Therefore, some functions in ratatui::demo have been modified to be asynchronous\.

## User’s Guide:

![A screenshot of a computer Description automatically generated](a.png)

As shown in the pic1, this page is the information being counted with different stocks with the code name, current price, current percentage change, volume, frequency mentioned in the news, frequency of the news article it is linked to, the company name, and the industry the stock is in \(which could be multiple\)\.

![A screenshot of a computer Description automatically generated](b.png)

As shown in pic2, this page is the information being counted with different industries with the industry name, active stock num, the frequency that the industry is mentioned in the news and the frequency that the industry is linked to in the news article\. 

For the third term, it prints out all the visited URLs which could be put into use in the future\. 

If you would like to switch between terms, you can use the right button or L button to go to the right term; you can use the left button or H button to go to the left term\. 

## Reproductivity guide:

A simple ‘cargo run’ will do everything if the anti\-crawler thing is not changing\. Use ‘q’ to exit\. 

However, if you see the page like this after it is completed: 

![A screenshot of a computer Description automatically generated](c.png)

That means there is something wrong happening in the crawling\. 

### Here is the way to deal with it if the Name here is empty:

Go to crawler\.rs, check between line 403 and line 429, copy the code between line 421 and line 429 and replace the ‘yf\-13wj1s’ in line 422 with the actual garbled text inside yahoo finance\. Here is how to find the garbled text: 

Go to [https://ca\.finance\.yahoo\.com/markets/stocks/most\-active/](https://ca.finance.yahoo.com/markets/stocks/most-active/) and choose the random one e\.g\. CNQ\.TO, click into the link, [https://ca\.finance\.yahoo\.com/quote/CNQ\.TO/](https://ca.finance.yahoo.com/quote/CNQ.TO/) , view page source, use cmd\+f or control\+f , the key is the name: Canadian Natural Resources Limited\. And scroll down and find something like “title="CNQ\.TO"&gt;CNQ\.TO&lt;/div&gt; &lt;div class="name yf\-17okwwh" title="Canadian Natural Resources Limited"&gt;Canadian Natural Resources Limited&lt;/div&gt; &lt;div class="sparkline yf\-17okwwh"&gt;”, the “yf\-17okwwh” here can be replaced for line 422 and I already put a comment in the line\. 

![A screenshot of a computer program Description automatically generated](d.png)

### Here is the way to deal with it if the Industry here is empty:

Go to crawler\.rs, replace the ‘yf\-oo2050’ in line 389 with the actual garbled text inside yahoo finance\. 

Here is how to find the garbled text: 

Go to [https://ca\.finance\.yahoo\.com/markets/stocks/most\-active/](https://ca.finance.yahoo.com/markets/stocks/most-active/) and choose the random one e\.g\. CNQ\.TO, click into the link, [https://ca\.finance\.yahoo\.com/quote/CNQ\.TO/](https://ca.finance.yahoo.com/quote/CNQ.TO/) , view page source, use cmd\+f or control\+f , the key is the industry name in the previous page: energy\. And scroll down and find something like “&lt;div class="title yf\-oo2050"&gt;&lt;h2 title="Canadian Natural Resources Limited Overview \- Oil &amp; Gas E&amp;P / Energy" class="yf\-oo2050"&gt;”, the “yf\-oo2050” here can be replaced for line 389 and I already put a comment in the line\. 

![A screen shot of a computer code Description automatically generated](e.png)

### Here is the way to deal with it if the NNum and MNum here are all 0:

Go to crawler\.rs, replace the ‘yf\-119g04z’ in line 446 with the actual garbled text inside yahoo finance\. 

Here is how to find the garbled text: 

Go to [https://ca\.finance\.yahoo\.com/markets/stocks/most\-active/](https://ca.finance.yahoo.com/markets/stocks/most-active/) and choose the random one e\.g\. CNQ\.TO, click into the link, [https://ca\.finance\.yahoo\.com/quote/CNQ\.TO/](https://ca.finance.yahoo.com/quote/CNQ.TO/) \. Scroll down and click view more to the page: [https://ca\.finance\.yahoo\.com/quote/CNQ\.TO/news/](https://ca.finance.yahoo.com/quote/CNQ.TO/news/) ,view page source, use cmd\+f or control\+f , the key is the industry name in the previous page: subtle\-link fin\-size\-small thumb\. And scroll down and find something like “&lt;a class="subtle\-link fin\-size\-small thumb      yf\-119g04z"”, the “yf\-119g04z” here can be replaced for line 446 and I already put a comment in the line\. 

![A screen shot of a computer code Description automatically generated](f.png)

## Lessons learnt and concluding remarks:

Initially, I was unaware of the existence of anti\-crawler measures on Yahoo Finance\. While this is entirely understandable, my lack of prior experience with web crawling projects meant that I did not immediately recognize the issue\. These measures are dynamic, updating every few days and varying across different regions at different times\. I had originally intended to develop additional features\. However, this expansion was not implemented due to time constraints, which stemmed from attempting to circumvent the anti\-crawling mechanisms without arriving at a perfect solution\.

