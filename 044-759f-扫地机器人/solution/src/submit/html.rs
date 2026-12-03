use super::{store::Map, Task};
use reqwest::Url;
use scraper::{Html, Selector};
use std::collections::BTreeMap;

pub struct Page {
    pub map: Map,
    pub fields: BTreeMap<String, String>,
}

fn text_nodes(document: &Html) -> impl Iterator<Item = &str> {
    document.tree.root().descendants().filter_map(|node| {
        let text = node.value().as_text()?;
        let hidden =
            node.ancestors()
                .filter_map(|a| a.value().as_element())
                .any(|element| {
                    matches!(
                        element.name(),
                        "head" | "script" | "style" | "template" | "noscript"
                    ) || element.attr("hidden").is_some()
                        || element.attr("style").is_some_and(|style| {
                            style.split(';').filter_map(|s| s.split_once(':')).any(
                                |(key, value)| {
                                    key.trim().eq_ignore_ascii_case("display")
                                        && value.trim().eq_ignore_ascii_case("none")
                                },
                            )
                        })
                });
        (!hidden).then_some(text.text.as_ref())
    })
}

fn map_line(line: &str) -> Result<Map, String> {
    let mut fields = line.split('&');
    let mut number = |key: &str| -> Result<usize, String> {
        fields
            .next()
            .and_then(|s| s.strip_prefix(key))
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|v| v.parse().ok())
            .ok_or_else(|| "invalid numeric field in current map".into())
    };
    let level = number("level=")?;
    let x = number("x=")?;
    let y = number("y=")?;
    let tiles = fields
        .next()
        .and_then(|s| s.strip_prefix("map="))
        .ok_or("missing map tiles")?;
    if fields.next().is_some() {
        return Err("unexpected field in current map".into());
    }
    let map = Map {
        level,
        x,
        y,
        map: tiles.to_owned(),
    };
    map.validate()?;
    Ok(map)
}

// The second task advertises the dimensions in page text and the level in
// a download link. Its verified inputs are already archived locally.
fn linked_map(
    document: &Html,
    base: &Url,
    load: impl FnOnce(usize) -> Result<Map, String>,
) -> Result<Map, String> {
    let selector = Selector::parse("a[href]").unwrap();
    let mut links = document.select(&selector).filter_map(|link| {
        let url = base.join(link.attr("href")?).ok()?;
        let digits = url
            .as_str()
            .strip_prefix("https://qlcoder.app/uploads/automap2/")?
            .strip_suffix(".txt")?;
        digits
            .bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| digits.parse::<usize>().ok())
            .flatten()
    });
    let level = links.next().ok_or("missing current level download link")?;
    if level > Task::Robot2.last() || links.any(|n| n != level) {
        return Err("invalid or conflicting current level download links".into());
    }
    let mut headers = text_nodes(document)
        .flat_map(|text| text.split("level=").skip(1))
        .filter_map(|text| {
            let (n, tail) = text.split_once("&x=")?;
            let (x, tail) = tail.split_once("&y=")?;
            let y = &tail[..tail.bytes().take_while(u8::is_ascii_digit).count()];
            Some((
                n.parse::<usize>().ok()?,
                x.parse::<usize>().ok()?,
                y.parse::<usize>().ok()?,
            ))
        });
    let header = headers.next().ok_or("missing advertised map dimensions")?;
    if headers.next().is_some() || header.0 != level {
        return Err("map header differs from current download link".into());
    }
    let map = load(level)?;
    if header != (map.level, map.x, map.y) {
        return Err("archived JSON differs from advertised level or dimensions".into());
    }
    Ok(map)
}

pub fn current(
    html: &str,
    task: Task,
    load: impl FnOnce(usize) -> Result<Map, String>,
) -> Result<Page, String> {
    let document = Html::parse_document(html);
    let base = Url::parse(task.entry()).expect("fixed submission page URL");
    let forms = Selector::parse("form").unwrap();
    let mut answer_forms = document.select(&forms).filter(|form| {
        form.attr("action")
            .and_then(|a| base.join(a).ok())
            .is_some_and(|url| url.as_str() == task.judge())
    });
    let form = answer_forms
        .next()
        .ok_or("missing answer form; check login and current level")?;
    if answer_forms.next().is_some()
        || !form
            .attr("method")
            .is_some_and(|m| m.eq_ignore_ascii_case("post"))
    {
        return Err("expected one POST answer form".into());
    }

    let controls =
        Selector::parse("input[name]:not([disabled]), textarea[name]:not([disabled])").unwrap();
    let mut fields = BTreeMap::new();
    for control in form.select(&controls) {
        let name = control.attr("name").unwrap();
        if !matches!(name, "_token" | "x" | "y" | "path") {
            continue;
        }
        if fields
            .insert(
                name.to_owned(),
                control.attr("value").unwrap_or("").to_owned(),
            )
            .is_some()
        {
            return Err(format!("duplicate answer field {name}"));
        }
    }
    if fields.len() != 4
        || fields
            .get("_token")
            .is_none_or(|token| token.trim().is_empty())
    {
        return Err("answer form must contain x, y, path and a CSRF token".into());
    }

    let map = match task {
        Task::Robot => {
            let mut lines = text_nodes(&document)
                .flat_map(str::split_whitespace)
                .filter(|s| s.starts_with("level=") && s.contains("&map="));
            let line = lines.next().ok_or("missing current map")?;
            if lines.next().is_some() {
                return Err("ambiguous current map".into());
            }
            map_line(line)?
        }
        Task::Robot2 => linked_map(&document, &base, load)?,
    };
    Ok(Page { map, fields })
}

pub fn accepted(html: &str) -> bool {
    let document = Html::parse_document(html);
    let mut text = text_nodes(&document);
    text.any(|node| {
        let message = node.trim().trim_end_matches(['!', '！', '。']);
        message
            .split_once([',', '，'])
            .is_some_and(|(greeting, outcome)| {
                greeting == "恭喜你"
                    && matches!(
                        outcome.trim(),
                        "成功通过此关卡" | "全部通关" | "通过全部关卡"
                    )
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOARD: &str = "<p>level=12&amp;x=1&amp;y=2&amp;map=00</p>";
    const FORM: &str =
        "<form method='POST' action='/train/crcheck'><input name='_token' value='abc&amp;1'>\
                        <input name='x'><input name='y'><textarea name='path'></textarea></form>";

    fn inline(html: &str) -> Result<Page, String> {
        current(html, Task::Robot, |_| {
            panic!("inline map does not use archive")
        })
    }

    #[test]
    fn reads_linked_archive_only_when_level_and_dimensions_match() {
        let form = FORM.replace("/crcheck", "/crcheck2");
        let header = "<p>当前关卡：level=4&amp;x=1&amp;y=2</p>";
        let link = "<a href='/uploads/automap2/4.txt'>下载地图</a>";
        let load = |n| {
            Ok(Map {
                level: n,
                x: 1,
                y: 2,
                map: "00".into(),
            })
        };
        let parse = |source: String| current(&source, Task::Robot2, load);
        let page = parse(format!("{header}{link}{form}")).unwrap();
        assert_eq!(
            (page.map.level, page.fields["_token"].as_str()),
            (4, "abc&1")
        );
        assert!(parse(format!("{header}{link}{FORM}")).is_err());
        assert!(parse(format!(
            "{header}{link}{form}{}",
            link.replace("4.txt", "5.txt")
        ))
        .is_err());
        assert!(parse(format!("{header}{form}{}", link.replace("4.txt", "5.txt"))).is_err());
        assert!(parse(format!("{link}{form}{}", header.replace("y=2", "y=20"))).is_err());
        assert!(parse(format!(
            "{header}{form}{}",
            link.replace("/uploads", "https://other.test/uploads")
        ))
        .is_err());
    }

    #[test]
    fn reads_one_live_map_and_the_answer_form() {
        let other = "<form method='post' action='/train/autocr'><input name='level'></form>";
        let page = inline(&format!(
            "{other}{BOARD}{FORM}<script>level=0&x=1&y=1&map=1</script>"
        ))
        .unwrap();
        assert_eq!((page.map.level, page.map.x, page.map.y), (12, 1, 2));
        assert_eq!(page.map.map, "00");
        assert_eq!(page.fields["_token"], "abc&1");
        assert!(inline(&format!("{FORM}{BOARD}{BOARD}")).is_err());
        assert!(inline(&format!("{FORM}{FORM}{BOARD}")).is_err());
        assert!(inline(&format!("{FORM}{}", BOARD.replace("map=00", "map=0x"))).is_err());
    }

    #[test]
    fn accepts_only_a_visible_verdict() {
        assert!(accepted("<p>恭喜你,成功通过此关卡</p>"));
        assert!(!accepted(
            "<!-- 恭喜你,成功通过此关卡 --><script>恭喜你,成功通过此关卡</script>"
        ));
        assert!(!accepted(
            "<div hidden>恭喜你,成功通过此关卡</div><p>验证失败</p>"
        ));
        assert!(!accepted("<p>示例：恭喜你,成功通过此关卡</p>"));
    }
}
