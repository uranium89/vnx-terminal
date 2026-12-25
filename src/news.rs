use crate::fireant::strip_html;
use anyhow::{anyhow, Context, Result};
use serde_json::Value;
use std::time::Duration;

const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0 Safari/537.36";
const NEWS_BASE_URL: &str = "https://finfo-api.ipas.com.vn/v4/news";
pub const NEWS_PAGE_SIZE: usize = 12;

#[derive(Debug, Clone, Default)]
pub struct MarketNewsItem {
    pub news_id: String,
    pub tag_codes: String,
    pub title: String,
    pub abstract_text: String,
    pub content: String,
    pub date: String,
    pub time: String,
    pub source: String,
    pub url: String,
}

#[derive(Debug, Clone, Default)]
pub struct NewsPage {
    pub items: Vec<MarketNewsItem>,
    pub page: usize,
    pub total_pages: usize,
}

fn remove_block_tag(input: &str, tag: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut out = String::with_capacity(input.len());
    let mut cursor = 0;

    while let Some(rel_start) = lower[cursor..].find(&open) {
        let start = cursor + rel_start;
        let after = lower.as_bytes().get(start + open.len()).copied();
        let is_exact_tag = matches!(
            after,
            Some(b'>' | b' ' | b'\t' | b'\n' | b'\r' | b'/')
        );
        if !is_exact_tag {
            out.push_str(&input[cursor..start + open.len()]);
            cursor = start + open.len();
            continue;
        }
        out.push_str(&input[cursor..start]);
        if let Some(rel_end) = lower[start..].find(&close) {
            cursor = start + rel_end + close.len();
        } else {
            cursor = input.len();
            break;
        }
    }
    out.push_str(&input[cursor..]);
    out
}

/// Remove `<head>`, `<script>`, `<style>`, `<header>` noise and convert HTML to clean text.
pub fn clean_article_html(input: &str) -> String {
    let mut s = remove_block_tag(input, "head");
    s = remove_block_tag(&s, "script");
    s = remove_block_tag(&s, "style");
    s = remove_block_tag(&s, "header");
    strip_html(&s)
}

fn parse_item(v: &Value) -> Option<MarketNewsItem> {
    let news_id = v.get("newsId")?.as_str()?.to_string();
    let str_of = |k: &str| {
        v.get(k)
            .and_then(|x| x.as_str())
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };
    let raw_content = str_of("newsContent");
    Some(MarketNewsItem {
        news_id,
        tag_codes: str_of("tagCodes"),
        title: strip_html(&str_of("newsTitle")),
        abstract_text: strip_html(&str_of("newsAbstract")),
        content: clean_article_html(&raw_content),
        date: str_of("newsDate"),
        time: str_of("newsTime"),
        source: str_of("newsSource"),
        url: str_of("newsUrl"),
    })
}

pub fn parse_news_page(val: &Value, fallback_page: usize) -> NewsPage {
    let items = val
        .get("data")
        .and_then(|d| d.as_array())
        .map(|arr| arr.iter().filter_map(parse_item).collect())
        .unwrap_or_default();
    let page = val
        .get("currentPage")
        .and_then(|x| x.as_u64())
        .map(|p| p as usize)
        .unwrap_or(fallback_page)
        .max(1);
    let total_pages = val
        .get("totalPages")
        .and_then(|x| x.as_u64())
        .map(|p| p as usize)
        .unwrap_or(1)
        .max(1);
    NewsPage {
        items,
        page,
        total_pages,
    }
}

#[derive(Clone)]
pub struct NewsClient {
    http: reqwest::Client,
}

impl NewsClient {
    pub fn new() -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(Duration::from_secs(12))
            .build()
            .context("failed to build news HTTP client")?;
        Ok(Self { http })
    }

    pub async fn fetch_page(&self, page: usize, size: usize) -> Result<NewsPage> {
        let url = format!(
            "{NEWS_BASE_URL}?q=newsSource:VNECONOMY,TAPCHICONGTHUONG~newsType:banking_finance_news,stock_news,company_news&sort=newsDate:desc~newsTime:desc&size={size}&page={page}"
        );
        let resp = self
            .http
            .get(&url)
            .header("Accept", "application/json")
            .send()
            .await
            .context("market news list request failed")?;
        if !resp.status().is_success() {
            return Err(anyhow!("news list HTTP {}", resp.status()));
        }
        let val: Value = resp.json().await?;
        Ok(parse_news_page(&val, page))
    }

    pub async fn fetch_detail(&self, news_id: &str) -> Result<MarketNewsItem> {
        let url = format!("{NEWS_BASE_URL}?q=newsId:{news_id}");
        let resp = self
            .http
            .get(&url)
            .header("Accept", "application/json")
            .send()
            .await
            .context("market news detail request failed")?;
        if !resp.status().is_success() {
            return Err(anyhow!("news detail HTTP {}", resp.status()));
        }
        let val: Value = resp.json().await?;
        let page = parse_news_page(&val, 1);
        page.items
            .into_iter()
            .next()
            .ok_or_else(|| anyhow!("news article {news_id} not found"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clean_article_html() {
        let raw = "<head><title>x</title></HEAD><script>alert(1)</script><header>meta</header><p>Xin ch&agrave;o</p><p>Thế giới</p>";
        assert_eq!(clean_article_html(raw), "Xin chào\nThế giới");
    }

    #[test]
    fn test_parse_news_page() {
        let raw = serde_json::json!({
            "currentPage": 1,
            "totalPages": 10,
            "data": [{
                "newsId": "11014560",
                "newsType": "company_news",
                "tagCodes": "DHB",
                "newsTitle": "Đạm Hà Bắc ",
                "newsAbstract": "Tóm tắt",
                "newsContent": "<div><p>Nội dung ch&iacute;nh</p></div>",
                "newsDate": "2026-12-24",
                "newsTime": "00:00:30",
                "newsSource": "TAPCHICONGTHUONG",
                "newsUrl": "https://example.com"
            }]
        });
        let page = parse_news_page(&raw, 1);
        assert_eq!(page.page, 1);
        assert_eq!(page.total_pages, 10);
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].news_id, "11014560");
        assert_eq!(page.items[0].content, "Nội dung chính");
    }
}
