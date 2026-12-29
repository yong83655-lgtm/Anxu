use super::*;
use slint::{ModelRc, VecModel};
use std::cmp::Reverse;
use std::collections::BTreeMap;
pub fn model<T: 'static + Clone>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}
pub fn lunar(d: Date) -> &'static str {
    static TABLE: std::sync::OnceLock<Vec<&str>> = std::sync::OnceLock::new();
    let n = (d - Date::from_ymd_opt(1990, 1, 1).unwrap()).num_days();
    TABLE
        .get_or_init(|| include_str!("calendar.txt").lines().collect())
        .get(n as usize)
        .copied()
        .unwrap_or("")
}
fn task(t: &Value, now: chrono::NaiveDateTime) -> Row {
    let (kind, tag) = deadline(t, now);
    let a = val(t, "time");
    let b = val(t, "end");
    let extra = if !a.is_empty() && !b.is_empty() {
        format!("{a} – {b} ")
    } else if !ending(t).is_empty() {
        format!("{} 截止 ", ending(t))
    } else {
        String::new()
    };
    let start = time(if a.is_empty() { b } else { a })
        .map(|t| (t.hour() * 60 + t.minute()) as i32)
        .unwrap_or(-1);
    let span = time(b)
        .map_or(0, |t| (t.hour() * 60 + t.minute()) as i32 - start)
        .max(30);
    let day = val(t, "due");
    let mut meta = parse_day(day).map(short).unwrap_or("未安排".into());
    if !day.is_empty() {
        meta.push_str("  ·  ");
        meta.push_str(if extra.is_empty() {
            "全天"
        } else {
            extra.trim()
        });
    }
    let n = values(t, "fileIds").len();
    if n > 0 {
        meta.push_str(&format!("     资料 {n}"));
    }
    if !val(t, "noteId").is_empty() {
        meta.push_str("     随手记");
    }
    Row {
        uid: id(t).into(),
        name: val(t, "name").into(),
        day: day.into(),
        meta: meta.into(),
        kind,
        tag: tag.into(),
        done: done(t),
        star: t["star"] == true,
        extra: extra.into(),
        start,
        span,
        ..Default::default()
    }
}
fn document(f: &Value, n: usize) -> Row {
    let name = val(f, "name");
    let ext = name.rsplit_once('.').map_or("文件", |x| x.1);
    let kind = match ext.to_lowercase().as_str() {
        "pdf" => 3,
        "pptx" | "ppt" => 1,
        "docx" | "doc" => 4,
        _ => 0,
    };
    let date = chrono::DateTime::from_timestamp_millis(stamp(f))
        .map(|d| d.with_timezone(&Local).format("%Y-%m-%d").to_string())
        .unwrap_or_default();
    let meta = format!(
        "{}    ·    {}    ·    {}",
        size(f),
        date,
        if f["managed"] == true {
            "本地副本"
        } else {
            "原路径"
        }
    );
    Row {
        uid: id(f).into(),
        name: name.into(),
        meta: meta.into(),
        tag: if n == 0 {
            "关联待办".into()
        } else {
            format!("{n} 项待办").into()
        },
        kind,
        extra: ext.to_uppercase().into(),
        ..Default::default()
    }
}
pub fn matches(v: &Value, q: &str) -> bool {
    q.is_empty()
        || ["name", "note", "body"]
            .iter()
            .any(|k| val(v, k).to_lowercase().contains(q))
}
fn layout_week(timed: &mut [Row]) {
    timed.sort_by_key(|r| r.start);
    let mut end = 0;
    let mut first = 0;
    let mut lanes = vec![];
    for i in 0..timed.len() {
        let start = timed[i].start;
        if start >= end {
            for item in &mut timed[first..i] {
                item.lanes = lanes.len() as i32;
            }
            lanes.clear();
            first = i;
        }
        let lane = lanes
            .iter()
            .position(|&n| n <= start)
            .unwrap_or(lanes.len());
        if lane == lanes.len() {
            lanes.push(0)
        }
        lanes[lane] = start + timed[i].span;
        end = end.max(lanes[lane]);
        timed[i].lane = lane as i32;
    }
    for item in &mut timed[first..] {
        item.lanes = lanes.len() as i32;
    }
}
fn calendar(d: Date, days: &BTreeMap<String, Vec<Row>>, week: bool, full: bool) -> Vec<Day> {
    let first = d.with_day(1).unwrap();
    let base = monday(if week { d } else { first });
    let length = if week {
        7
    } else {
        ((first.checked_add_months(chrono::Months::new(1)).unwrap() - base).num_days() + 6) / 7 * 7
    };
    (0..length)
        .map(|i| {
            let date = base + chrono::Duration::days(i);
            let key = date.to_string();
            let items = days.get(&key).map(Vec::as_slice).unwrap_or_default();
            let mut timed = vec![];
            let mut anytime = vec![];
            if week {
                for t in items {
                    if t.start < 0 {
                        anytime.push(t.clone())
                    } else {
                        timed.push(t.clone())
                    }
                }
                layout_week(&mut timed);
                if anytime.len() > 1 {
                    anytime[0].extra = format!("+{}  ", anytime.len() - 1).into();
                }
            }
            Day {
                date: key.into(),
                n: date.day() as i32,
                active: date == d,
                today: date == today(),
                outside: date.month() != d.month(),
                lunar: lunar(date).into(),
                count: items.len() as i32,
                late: items.iter().any(|x| x.kind == 3),
                entries: if full {
                    model(items.to_vec())
                } else {
                    Default::default()
                },
                anytime: model(anytime),
                timed: model(timed),
            }
        })
        .collect()
}
impl State {
    pub fn render(&self, app: &App) {
        let u = app.global::<Ui>();
        let now = Local::now().naive_local();
        let current = now.date();
        let date = current.to_string();
        let page = u.get_page();
        let filter = u.get_filter();
        u.set_dark(self.data["dark"] == true);
        u.set_today(date.clone().into());
        u.set_stamp(
            format!(
                "{}     {}",
                current.format("%Y年%-m月%-d日"),
                weekday(current)
            )
            .into(),
        );
        u.set_minute((now.hour() * 60 + now.minute()) as i32);
        u.set_date_filter(if self.date == current {
            "今天".into()
        } else {
            self.date.format("%-m月%-d日").to_string().into()
        });
        u.set_date(self.date.to_string().into());
        u.set_day_label(format!("{}  {}", label(self.date), weekday(self.date)).into());
        u.set_month(self.date.format("%Y年%-m月").to_string().into());
        let monday = monday(self.date);
        u.set_range(
            format!(
                "{}  –  {}",
                label(monday),
                label(monday + chrono::Days::new(6))
            )
            .into(),
        );
        let todos = values(&self.data, "todos");
        let mut sorted: Vec<_> = todos.iter().collect();
        sorted.sort_by_cached_key(|t| {
            let d = val(t, "due");
            let time = ending(t);
            (
                done(t),
                d.is_empty(),
                d.to_owned(),
                time.is_empty(),
                time.to_owned(),
                t["star"] != true,
            )
        });
        let mut rows = vec![];
        let mut days = BTreeMap::<String, Vec<Row>>::new();
        let (mut late, mut soon, mut total) = (0, 0, 0);
        for t in sorted {
            let r = task(t, now);
            if r.kind == 3 {
                late += 1;
            }
            if r.kind == 1 || r.kind == 2 {
                soon += 1;
            }
            if !r.done {
                total += 1;
            }
            let keep = match filter {
                1 => {
                    if page == 0 {
                        r.day == u.get_date()
                    } else {
                        !r.done
                    }
                }
                2 => (1..=3).contains(&r.kind),
                3 => r.done,
                _ => page != 0 || !r.done,
            };
            if (page == 0 && !r.done) || (page != 0 && keep) {
                days.entry(r.day.to_string()).or_default().push(r.clone())
            }
            if page == 0 && keep {
                rows.push(r);
            }
        }
        u.set_late(late);
        u.set_soon(soon);
        u.set_total(total);
        u.set_agenda(model(
            days.get(&self.date.to_string())
                .cloned()
                .unwrap_or_default(),
        ));
        if page == 1 {
            let undated = days.remove("");
            if filter == 0 {
                days.entry(date.clone()).or_insert_with(|| {
                    vec![Row {
                        day: date.clone().into(),
                        ..Default::default()
                    }]
                });
            }
            let empty = String::new();
            for (day, items) in days.iter().chain(undated.as_ref().map(|v| (&empty, v))) {
                for (i, item) in items.iter().enumerate() {
                    let mut r = item.clone();
                    r.group = i == 0;
                    if let Some(d) = parse_day(day) {
                        r.heading = short(d).into();
                        r.sub = if d == current || d == current + chrono::Days::new(1) {
                            format!("{}  {}", label(d), weekday(d)).into()
                        } else {
                            weekday(d).into()
                        };
                    } else {
                        r.heading = "未安排".into();
                    }
                    rows.push(r);
                }
            }
        }
        if page == 4 {
            let query = u.get_file_query().trim().to_lowercase();
            let sort = u.get_sort();
            let mut files: Vec<_> = values(&self.data, "files")
                .iter()
                .filter(|f| val(f, "pid").is_empty())
                .collect();
            match sort.as_str() {
                "名称" => files.sort_by_cached_key(|x| val(x, "name").to_lowercase()),
                "大小" => files.sort_by_key(|f| Reverse(f["size"].as_u64())),
                _ => files.sort_by_key(|f| Reverse(stamp(f))),
            }
            if u.get_reverse() {
                files.reverse();
            }
            for f in files {
                let tasks: Vec<_> = todos.iter().filter(|t| includes(t, id(f))).collect();
                if (u.get_link_filter() == 1 && tasks.is_empty())
                    || (u.get_link_filter() == 2 && !tasks.is_empty())
                {
                    continue;
                }
                if matches(f, &query) || tasks.iter().any(|t| matches(t, &query)) {
                    rows.push(document(f, tasks.len()));
                }
            }
        }
        u.set_rows(model(rows));
        let mut notes = vec![];
        if page == 0 {
            let mut list: Vec<_> = values(&self.data, "notes").iter().collect();
            list.sort_by_key(|n| (n["star"] != true, Reverse(stamp(n))));
            for n in list {
                let count = todos.iter().filter(|t| val(t, "noteId") == id(n)).count();
                let tag = if count > 0 {
                    format!("已关联 {count}")
                } else {
                    "转待办".into()
                };
                let date = chrono::DateTime::from_timestamp_millis(stamp(n))
                    .map(|d| d.with_timezone(&Local).format("%-m月%-d日").to_string())
                    .unwrap_or_default();
                let meta = format!(
                    "{date}  ·  {}",
                    val(n, "body")
                        .lines()
                        .next()
                        .unwrap_or_default()
                        .chars()
                        .take(60)
                        .collect::<String>()
                );
                notes.push(Row {
                    uid: id(n).into(),
                    name: val(n, "name").into(),
                    star: n["star"] == true,
                    meta: meta.into(),
                    tag: tag.into(),
                    ..Default::default()
                });
            }
        }
        u.set_notes(model(notes));
        u.set_days(if page == 0 || page == 2 {
            model(calendar(self.date, &days, false, page == 2))
        } else {
            Default::default()
        });
        u.set_week(if page == 3 {
            model(calendar(self.date, &days, true, true))
        } else {
            Default::default()
        });
        if u.get_picker() {
            u.set_pick_days(model(calendar(self.pick, &days, false, false)));
            u.set_pick_title(self.pick.format("%Y年%-m月").to_string().into());
        }
    }
    pub fn choices(&self, u: &Ui) {
        let mut rows = vec![];
        let modal = u.get_modal();
        let q = u.get_query().trim().to_lowercase();
        for (key, name) in [("todos", "待办"), ("notes", "随手记"), ("files", "资料")] {
            if !match modal.as_str() {
                "search" => true,
                "todo" => key == "files",
                "note" | "file" => key == "todos",
                _ => false,
            } {
                continue;
            }
            for v in values(&self.data, key) {
                if key == "files" && !val(v, "pid").is_empty() {
                    continue;
                }
                if modal == "note" && (self.edit.is_empty() || val(v, "noteId") != self.edit) {
                    continue;
                }
                if !matches(v, &q) {
                    continue;
                }
                let meta = if key == "todos" {
                    format!(
                        "{}  {}",
                        if done(v) { "已完成" } else { name },
                        val(v, "due")
                    )
                } else if key == "files" {
                    format!("{name}  {}", size(v))
                } else {
                    name.to_owned()
                };
                rows.push(Row {
                    uid: id(v).into(),
                    name: val(v, "name").into(),
                    meta: meta.into(),
                    extra: key.into(),
                    chosen: self.selected.contains(id(v)),
                    ..Default::default()
                });
            }
        }
        if modal != "search" {
            rows.sort_by_key(|x| !x.chosen);
        }
        u.set_selected(
            if modal == "note" {
                rows.len()
            } else {
                self.selected.len()
            }
            .to_string()
            .into(),
        );
        u.set_options(model(rows));
        u.set_cursor(0);
    }
}
