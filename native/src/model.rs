use super::*;
use chrono::{NaiveDateTime, NaiveTime};
use std::collections::HashSet;
pub type Outcome<T = ()> = Result<T, String>;
pub fn val<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or("")
}
pub fn id(v: &Value) -> &str {
    val(v, "id")
}
pub fn values<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v[k].as_array().map(Vec::as_slice).unwrap_or_default()
}
pub fn includes(t: &Value, f: &str) -> bool {
    values(t, "fileIds").iter().any(|x| x == f)
}
pub fn done(t: &Value) -> bool {
    !val(t, "done").is_empty()
}
pub fn parse_day(s: &str) -> Option<Date> {
    Date::parse_from_str(s, "%Y-%m-%d")
        .ok()
        .filter(|d| (1000..=9999).contains(&d.year()))
}
pub fn today() -> Date {
    Local::now().date_naive()
}
pub fn monday(d: Date) -> Date {
    d - chrono::Days::new(d.weekday().num_days_from_monday() as u64)
}
pub fn weekday(d: Date) -> &'static str {
    ["周一", "周二", "周三", "周四", "周五", "周六", "周日"]
        [d.weekday().num_days_from_monday() as usize]
}
pub fn label(d: Date) -> String {
    d.format(if d.year() == today().year() {
        "%-m月%-d日"
    } else {
        "%Y年%-m月%-d日"
    })
    .to_string()
}
pub fn short(d: Date) -> String {
    if d == today() {
        "今天".into()
    } else if d == today() + chrono::Days::new(1) {
        "明天".into()
    } else {
        label(d)
    }
}
pub fn clock(m: i32) -> String {
    let m = m.clamp(0, 1439);
    format!("{:02}:{:02}", m / 60, m % 60)
}
pub fn time(s: &str) -> Option<NaiveTime> {
    NaiveTime::parse_from_str(s, "%H:%M").ok()
}
pub fn stamp(v: &Value) -> i64 {
    v["updated"].as_i64().unwrap_or_default()
}
pub fn size(v: &Value) -> String {
    let n = v["size"].as_u64().unwrap_or_default() as f64;
    if n >= 1048576. {
        format!("{:.1} MB", n / 1048576.)
    } else if n >= 1024. {
        format!("{:.1} KB", n / 1024.)
    } else {
        format!("{n} B")
    }
}
pub fn ending(t: &Value) -> &str {
    if val(t, "end").is_empty() {
        val(t, "time")
    } else {
        val(t, "end")
    }
}
pub fn deadline(t: &Value, now: NaiveDateTime) -> (i32, String) {
    if done(t) {
        return (4, "已完成".into());
    }
    let Some(d) = parse_day(val(t, "due")) else {
        return (0, String::new());
    };
    let at =
        time(ending(t)).unwrap_or_else(|| NaiveTime::from_hms_milli_opt(23, 59, 59, 999).unwrap());
    let ms = (d.and_time(at) - now).num_milliseconds();
    if ms <= 0 {
        return (3, "已逾期".into());
    }
    if ms > 86400000 {
        return (0, String::new());
    }
    let m = (ms + 59999) / 60000;
    let text = if m < 60 {
        format!("剩 {m} 分钟")
    } else if m % 60 == 0 {
        format!("剩 {} 小时", m / 60)
    } else {
        format!("剩 {} 小时 {} 分钟", m / 60, m % 60)
    };
    (if m <= 60 { 2 } else { 1 }, text)
}
pub fn schedule(v: &mut Value, day: &str, a: &str, b: &str) -> Outcome {
    let a = a.trim();
    let b = b.trim();
    let day = day.trim();
    if !day.is_empty() {
        v["due"] = parse_day(day)
            .ok_or("请填写有效日期，如 2026-12-31")?
            .to_string()
            .into();
    } else if !a.is_empty() || !b.is_empty() {
        return Err("请先设置日期，或清空开始和截止时间".into());
    } else {
        v["due"] = "".into();
    }
    for (key, s) in [("time", a), ("end", b)] {
        v[key] = if s.is_empty() {
            "".into()
        } else {
            time(s)
                .ok_or("请使用 24 小时制，如 09:30")?
                .format("%H:%M")
                .to_string()
                .into()
        };
    }
    if !a.is_empty() && !b.is_empty() && val(v, "time") >= val(v, "end") {
        return Err("截止时间应晚于开始时间".into());
    }
    Ok(())
}
pub fn toggle_link(t: &mut Value, file: &str, on: bool) {
    if includes(t, file) == on {
        return;
    }
    if !t["fileIds"].is_array() {
        t["fileIds"] = json!([])
    }
    let list = t["fileIds"].as_array_mut().unwrap();
    if on {
        list.push(file.into())
    } else {
        list.retain(|x| x != file)
    }
}
pub fn remove(v: &mut Value, kind: &str, key: &str) {
    v[kind].as_array_mut().unwrap().retain(|x| id(x) != key);
    for t in v["todos"].as_array_mut().unwrap() {
        if kind == "files" {
            toggle_link(t, key, false)
        }
        if kind == "notes" && val(t, "noteId") == key {
            t.as_object_mut().unwrap().remove("noteId");
        }
    }
}
pub struct State {
    pub db: Db,
    pub data: Value,
    revision: i64,
    pub undo: Option<String>,
    pub date: Date,
    pub pick: Date,
    pub target: String,
    pub edit: String,
    pub source: String,
    pub selected: HashSet<String>,
    pub confirm: String,
    pub notice: slint::Timer,
    pub drops: Vec<std::path::PathBuf>,
    pub drop_timer: slint::Timer,
}
impl State {
    pub fn open(root: &std::path::Path) -> Outcome<Self> {
        let db = Db::open(root)?;
        let (revision, body): (i64, String) = db
            .conn
            .lock()
            .map_err(err)?
            .query_row("SELECT revision,body FROM workspace WHERE id=1", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .map_err(err)?;
        let mut data: Value = serde_json::from_str(&body).map_err(err)?;
        if data.is_null() {
            data = json!({"version":1,"projects":[],"templates":[],"todos":[],"notes":[],"files":[],"dark":false,"themeVersion":1,"accent":"#08796d"});
        }
        if data["version"] != 1
            || !["projects", "todos", "notes", "files"]
                .iter()
                .all(|k| data[k].is_array())
        {
            return Err("无法识别工作区，已保留原数据".into());
        }
        Ok(Self {
            db,
            data,
            revision,
            undo: None,
            date: today(),
            pick: today(),
            target: String::new(),
            edit: String::new(),
            source: String::new(),
            selected: HashSet::new(),
            confirm: String::new(),
            notice: Default::default(),
            drops: vec![],
            drop_timer: Default::default(),
        })
    }
    pub fn persist(&mut self, next: Value, undoable: bool) -> Outcome {
        let revision = commit(
            &*self.db.conn.lock().map_err(err)?,
            self.revision,
            next.to_string(),
        )?;
        self.undo = if undoable {
            Some(self.data.to_string())
        } else {
            None
        };
        self.revision = revision;
        self.data = next;
        Ok(())
    }
    pub fn find(&self, kind: &str, key: &str) -> Option<&Value> {
        values(&self.data, kind).iter().find(|x| id(x) == key)
    }
    pub fn file(&self, key: &str) -> Outcome<&Value> {
        self.find("files", if key.is_empty() { &self.edit } else { key })
            .ok_or("未找到资料".into())
    }
    pub fn todo(&mut self, key: &str, change: impl FnOnce(&mut Value)) -> Outcome {
        let mut next = self.data.clone();
        let t = next["todos"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|t| id(t) == key)
            .ok_or("待办不存在")?;
        change(t);
        self.persist(next, true)
    }
}
