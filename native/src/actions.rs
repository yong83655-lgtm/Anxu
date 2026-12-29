use super::*;
use chrono::{Days, Months};
use rfd::FileDialog;
use std::fs;
use std::io::{Read, Write};
use uuid::Uuid;
pub fn uid() -> String {
    Uuid::new_v4().to_string()
}
fn update_day(day: Date, shift: i32, weekly: bool) -> Date {
    if shift == 0 {
        return today();
    }
    let next = if weekly {
        day.checked_add_signed(chrono::Duration::days(shift as i64 * 7))
    } else if shift < 0 {
        day.checked_sub_months(Months::new(1))
    } else {
        day.checked_add_months(Months::new(1))
    };
    next.filter(|d| (1000..=9999).contains(&d.year()))
        .unwrap_or(day)
}
fn show_document(u: &Ui, path: PathBuf) -> Outcome {
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    if matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "gif" | "webp") {
        if path.metadata().map_err(err)?.len() > 4194304 {
            return Err("图片大于 4 MB，请打开原文件查看".into());
        }
        let mut reader = image::ImageReader::open(path).map_err(err)?;
        let mut limits = image::Limits::default();
        limits.max_alloc = Some(32 * 1024 * 1024);
        limits.max_image_height = Some(8192);
        limits.max_image_width = Some(8192);
        reader.limits(limits);
        let im = reader
            .decode()
            .map_err(|_| "无法预览该图片，请打开原文件")?
            .thumbnail(1040, 450)
            .into_rgba8();
        let pixels = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
            im.as_raw(),
            im.width(),
            im.height(),
        );
        u.set_picture(slint::Image::from_rgba8(pixels));
        u.set_has_pic(true);
    } else {
        let mut bytes = Vec::new();
        fs::File::open(path)
            .map_err(err)?
            .take(131073)
            .read_to_end(&mut bytes)
            .map_err(err)?;
        if bytes.contains(&0) || std::str::from_utf8(&bytes).is_err_and(|e| e.error_len().is_some())
        {
            return Err("此格式请使用「打开文件」查看。".into());
        }
        let partial = bytes.len() > 131072;
        bytes.truncate(131072);
        let mut text = String::from_utf8_lossy(&bytes).into_owned();
        if partial {
            text.push_str("\n… 仅预览前 128 KB")
        }
        u.set_body(text.into());
    }
    Ok(())
}
pub fn hide(u: &Ui) {
    u.set_modal("".into());
    u.set_confirm("".into());
    u.set_picker(false);
    u.set_dirty(false);
    u.set_options(Default::default());
    u.set_picture(Default::default());
    u.set_has_pic(false);
    u.set_body("".into());
    u.set_query("".into());
}
impl State {
    pub fn say(&self, app: &App, message: &str, undo: bool) {
        let u = app.global::<Ui>();
        u.set_toast(message.into());
        u.set_undo(undo);
        let weak = app.as_weak();
        self.notice.start(
            slint::TimerMode::SingleShot,
            Duration::from_secs(5),
            move || {
                if let Some(a) = weak.upgrade() {
                    a.global::<Ui>().set_toast("".into());
                }
            },
        );
    }
    fn edit(&mut self, u: &Ui, kind: &str, key: &str, day: &str, source: &str) -> Outcome {
        let (table, title) = match kind {
            "todo" => ("todos", "待办"),
            "note" => ("notes", "随手记"),
            "file" => ("files", "资料详情"),
            "search" => ("", "搜索"),
            _ => ("", "设置与关于"),
        };
        let item = if key.is_empty() {
            Value::Null
        } else {
            self.find(table, key).ok_or("记录已不存在")?.clone()
        };
        hide(u);
        u.set_toast("".into());
        self.edit = key.into();
        self.source = if source.is_empty() {
            val(&item, "noteId").to_owned()
        } else {
            source.into()
        };
        self.selected.clear();
        u.set_title(if kind == "todo" || kind == "note" {
            format!("{}{title}", if key.is_empty() { "新建" } else { "编辑" }).into()
        } else {
            title.into()
        });
        u.set_existing(!key.is_empty());
        u.set_name(val(&item, "name").into());
        u.set_pinned(item["star"] == true);
        u.set_finished(done(&item));
        u.set_begin(val(&item, "time").into());
        u.set_end(val(&item, "end").into());
        u.set_due(if key.is_empty() {
            day.into()
        } else {
            val(&item, "due").into()
        });
        u.set_source("".into());
        if kind == "todo" {
            self.selected = values(&item, "fileIds")
                .iter()
                .filter_map(|s| s.as_str().map(str::to_owned))
                .collect();
            u.set_body(val(&item, "note").into());
            if let Some(n) = self.find("notes", &self.source) {
                u.set_source(format!("来自随手记   {}", val(n, "name")).into());
                if !source.is_empty() {
                    u.set_name(val(n, "name").into());
                    u.set_body(val(n, "body").into());
                }
            }
        } else if kind == "note" {
            u.set_body(val(&item, "body").into());
        } else if kind == "file" {
            self.selected = values(&self.data, "todos")
                .iter()
                .filter(|t| includes(t, key))
                .map(|t| id(t).to_owned())
                .collect();
            u.set_managed(item["managed"] == true);
            u.set_detail(format!("{}   ·   {}", size(&item), val(&item, "path")).into());
            if let Err(e) = self
                .db
                .resolve(val(&item, "path"))
                .and_then(|p| show_document(u, p))
            {
                u.set_body(e.into());
            }
        }
        u.set_modal(kind.into());
        self.choices(u);
        Ok(())
    }
    fn save(&mut self, u: &Ui) -> Outcome<String> {
        let modal = u.get_modal();
        let kind = modal.as_str();
        let mut v = self.data.clone();
        let key = if self.edit.is_empty() {
            uid()
        } else {
            self.edit.clone()
        };
        if kind == "file" {
            for t in v["todos"].as_array_mut().unwrap() {
                let on = self.selected.contains(id(t));
                toggle_link(t, &key, on);
            }
        } else {
            let table = if kind == "todo" { "todos" } else { "notes" };
            let name = u.get_name().trim().to_string();
            let body = u.get_body();
            let name = if name.is_empty() && kind == "note" {
                body.trim()
                    .lines()
                    .next()
                    .unwrap_or("")
                    .chars()
                    .take(48)
                    .collect()
            } else {
                name
            };
            if name.is_empty() {
                return Err(if kind == "todo" {
                    "请填写待办标题"
                } else {
                    "请填写标题或内容"
                }
                .into());
            }
            let mut entry = self
                .find(table, &key)
                .cloned()
                .unwrap_or_else(|| json!({"id":key}));
            entry["name"] = name.into();
            entry["star"] = u.get_pinned().into();
            if kind == "todo" {
                schedule(&mut entry, &u.get_due(), &u.get_begin(), &u.get_end())?;
                if entry.get("pid").is_none() {
                    entry["pid"] = "".into();
                }
                if !u.get_finished() {
                    entry["done"] = "".into();
                } else if !done(&entry) {
                    entry["done"] = today().to_string().into();
                }
                entry["note"] = body.to_string().into();
                let mut links: Vec<_> = self.selected.iter().collect();
                links.sort();
                entry["fileIds"] = json!(links);
                if !self.source.is_empty() {
                    entry["noteId"] = self.source.clone().into();
                }
            } else {
                entry["body"] = body.to_string().into();
                entry["updated"] = Local::now().timestamp_millis().into();
            }
            let rows = v[table].as_array_mut().unwrap();
            if let Some(old) = rows.iter_mut().find(|x| id(x) == key) {
                *old = entry;
            } else {
                rows.insert(0, entry);
            }
        }
        self.persist(v, false)?;
        hide(u);
        Ok(key)
    }
    fn apply_day(&mut self, app: &App, date: String) -> Outcome {
        let u = app.global::<Ui>();
        match self.target.as_str() {
            "draft" => {
                if date.is_empty() {
                    u.set_begin("".into());
                    u.set_end("".into());
                }
                u.set_due(date.into());
                u.set_dirty(true);
            }
            "quick" => u.set_quick_date(date.into()),
            _ => {
                let key = self.target.clone();
                self.todo(&key, |t| {
                    if date.is_empty() {
                        t["time"] = "".into();
                        t["end"] = "".into();
                    }
                    t["due"] = date.into();
                })?;
                self.say(app, "已更新日期", true);
            }
        }
        u.set_picker(false);
        Ok(())
    }
    pub fn handle(&mut self, app: &App, k: &str, arg: &str) -> Outcome {
        let u = app.global::<Ui>();
        let modal = u.get_modal();
        let mode = modal.as_str();
        let n = arg.parse::<i32>().unwrap_or_default();
        if u.get_busy() {
            return Ok(());
        }
        if !u.get_confirm().is_empty() && !matches!(k, "yes" | "close") {
            return Ok(());
        }
        if u.get_picker() && !matches!(k, "flip" | "pick" | "shortcut" | "close" | "step" | "enter")
        {
            return Ok(());
        }
        if u.get_dirty()
            && matches!(
                k,
                "todo"
                    | "note"
                    | "new"
                    | "file"
                    | "search"
                    | "source"
                    | "convert"
                    | "settings"
                    | "page"
            )
        {
            return Err("请先保存或取消正在编辑的内容".into());
        }
        match k {
            "page" => {
                hide(&u);
                if !(matches!(n, 1..=3) && matches!(u.get_page(), 1..=3)) {
                    u.set_filter(0);
                }
                u.set_page(n);
            }
            "filter" => {
                u.set_filter(n);
                if u.get_page() == 0 && n == 0 {
                    self.date = today();
                    u.set_quick_date(self.date.to_string().into());
                }
            }
            "date" => {
                self.date = parse_day(arg).unwrap_or(self.date);
                if u.get_page() == 0 {
                    u.set_quick_date(arg.into());
                    u.set_filter(1);
                }
            }
            "flip" => {
                if u.get_picker() {
                    self.pick = update_day(self.pick, n, false)
                } else {
                    self.date = update_day(self.date, n, u.get_page() == 3);
                    if u.get_page() == 0 {
                        u.set_filter(1);
                        u.set_quick_date(self.date.to_string().into());
                    }
                }
            }
            "step" => {
                let day = if u.get_picker() {
                    &mut self.pick
                } else {
                    &mut self.date
                };
                let next = *day + chrono::Duration::days(n as i64);
                if (1000..=9999).contains(&next.year()) {
                    *day = next;
                }
            }
            "locate" => {
                u.set_filter(0);
                self.render(app);
                let i = u
                    .get_rows()
                    .iter()
                    .position(|r| r.day == u.get_today())
                    .unwrap_or_default();
                app.invoke_locate(i as i32);
                return Ok(());
            }
            "sort" => {
                u.set_reverse(u.get_sort() == arg && !u.get_reverse());
                u.set_sort(arg.into());
            }
            "linked" => u.set_link_filter(n),
            "folder" => return open_storage(&self.db, arg.into()),
            "open" | "reveal" => {
                let path = val(self.file(arg)?, "path").to_owned();
                return if k == "open" {
                    open_document(&self.db, path)
                } else {
                    reveal(&self.db, path)
                };
            }
            "dark" => {
                let mut v = self.data.clone();
                v["dark"] = (!u.get_dark()).into();
                self.persist(v, false)?;
                u.set_toast("".into());
            }
            "export" => {
                if let Some(p) = FileDialog::new().set_file_name("AnxuR.json").save_file() {
                    let mut f = fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .open(p)
                        .map_err(|e| format!("请使用新文件名。{e}"))?;
                    f.write_all(self.data.to_string().as_bytes()).map_err(err)?;
                    self.say(app, "已导出工作区记录", false);
                }
                return Ok(());
            }
            "move" => {
                self.target = arg.to_string();
                let day = match arg {
                    "quick" => u.get_quick_date().to_string(),
                    "draft" => u.get_due().to_string(),
                    _ => self
                        .find("todos", arg)
                        .map(|x| val(x, "due").to_owned())
                        .unwrap_or_default(),
                };
                self.pick = parse_day(&day).unwrap_or_else(today);
                u.set_picker(true);
                u.set_toast("".into());
            }
            "pick" => self.apply_day(app, arg.into())?,
            "shortcut" => self.apply_day(
                app,
                match n {
                    0 => today().to_string(),
                    1 => (today() + Days::new(1)).to_string(),
                    2 => (monday(today()) + Days::new(7)).to_string(),
                    _ => String::new(),
                },
            )?,
            "new" | "expand" => {
                self.edit(&u, "todo", "", arg, "")?;
                if k == "expand" {
                    u.set_name(u.get_quick());
                    u.set_due(u.get_quick_date());
                    u.set_dirty(true);
                    u.set_quick("".into());
                }
                return Ok(());
            }
            "todo" | "note" | "file" | "search" | "settings" => {
                return self.edit(&u, k, arg, "", "")
            }
            "source" => {
                let key = self.source.clone();
                return self.edit(&u, "note", &key, "", "");
            }
            "convert" => {
                let linked = values(&self.data, "todos")
                    .iter()
                    .any(|v| val(v, "noteId") == arg);
                return if linked {
                    self.edit(&u, "note", arg, "", "")
                } else {
                    self.edit(&u, "todo", "", &today().to_string(), arg)
                };
            }
            "query" => {
                self.choices(&u);
                return Ok(());
            }
            "cursor" => {
                u.set_cursor(
                    (u.get_cursor() + n).clamp(0, (u.get_options().row_count() as i32 - 1).max(0)),
                );
                return Ok(());
            }
            "enter" if u.get_picker() => self.apply_day(app, self.pick.to_string())?,
            "select" | "enter" => {
                let list = u.get_options();
                let row = if k == "enter" {
                    list.row_data(u.get_cursor() as usize)
                } else {
                    list.iter().find(|r| r.uid == arg)
                };
                if let Some(r) = row {
                    if mode == "search" || mode == "note" {
                        return self.edit(
                            &u,
                            match r.extra.as_str() {
                                "todos" => "todo",
                                "notes" => "note",
                                _ => "file",
                            },
                            &r.uid,
                            "",
                            "",
                        );
                    }
                    let key = r.uid.to_string();
                    if !self.selected.remove(&key) {
                        self.selected.insert(key);
                    }
                    u.set_dirty(true);
                    self.choices(&u);
                }
                return Ok(());
            }
            "save" | "save-convert" if matches!(mode, "todo" | "file" | "note") => {
                let key = self.save(&u)?;
                if k == "save-convert" {
                    self.edit(&u, "todo", "", &today().to_string(), &key)?;
                } else {
                    self.say(app, "已保存", false);
                }
            }
            "quick" => {
                let name = u.get_quick().trim().to_string();
                if name.is_empty() {
                    return Err("请输入待办标题".into());
                }
                let mut v = self.data.clone();
                v["todos"].as_array_mut().unwrap().insert(0,json!({"id":uid(),"name":name,"pid":"","due":u.get_quick_date().as_str(),"done":"","note":"","star":false,"time":"","end":"","fileIds":[]}));
                self.persist(v, true)?;
                u.set_quick("".into());
                if let Some(d) = parse_day(&u.get_quick_date()) {
                    if d != today() || u.get_filter() == 1 {
                        self.date = d;
                        u.set_filter(1);
                    } else {
                        u.set_filter(0);
                    }
                } else {
                    u.set_filter(0);
                }
                self.say(app, "已添加待办", true);
            }
            "done" | "star" => {
                self.todo(arg, |t| {
                    if k == "star" {
                        t["star"] = (t["star"] != true).into();
                    } else {
                        t["done"] = if done(t) {
                            "".into()
                        } else {
                            today().to_string().into()
                        };
                    }
                })?;
                self.say(
                    app,
                    if k == "star" {
                        "已更新标星"
                    } else {
                        "已更新完成状态"
                    },
                    true,
                );
            }
            "undo" => {
                if let Some(previous) = self.undo.as_ref() {
                    self.persist(serde_json::from_str(previous).map_err(err)?, false)?;
                    self.say(app, "已撤销", false);
                }
            }
            "delete" => {
                self.confirm = "delete".into();
                u.set_confirm(
                    match mode {
                        "file" => "移除记录并解除待办关联？磁盘文件将保留。",
                        "note" => "删除这条随手记？已生成的待办将保留。",
                        _ => "删除这项待办？关联的文件和原始随手记将保留。",
                    }
                    .into(),
                );
            }
            "yes" => {
                match self.confirm.as_str() {
                    "delete" => {
                        let mut v = self.data.clone();
                        remove(
                            &mut v,
                            match mode {
                                "note" => "notes",
                                "file" => "files",
                                _ => "todos",
                            },
                            &self.edit,
                        );
                        self.persist(v, true)?;
                        self.say(app, "记录已移除", true);
                    }
                    "exit" => {
                        slint::quit_event_loop().map_err(err)?;
                    }
                    _ => {}
                }
                hide(&u);
            }
            "close" => {
                if !u.get_confirm().is_empty() {
                    u.set_confirm("".into());
                } else if u.get_picker() {
                    u.set_picker(false);
                } else if u.get_dirty() {
                    self.confirm = "discard".into();
                    u.set_confirm("放弃未保存的修改？".into());
                } else {
                    hide(&u);
                    u.set_toast("".into());
                }
                return Ok(());
            }
            "exit" => {
                self.confirm = "exit".into();
                u.set_confirm("有未保存的内容，确认放弃并退出？".into());
                return Ok(());
            }
            "refresh" => {}
            _ => return Ok(()),
        }
        self.render(app);
        Ok(())
    }
}
