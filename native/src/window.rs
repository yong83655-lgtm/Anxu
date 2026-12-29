use super::*;
use std::sync::mpsc;
use winit::event::{ElementState, WindowEvent};
use winit::keyboard::{KeyCode, ModifiersState, PhysicalKey};
pub(crate) fn import(app: &App, store: &Shared, paths: Vec<PathBuf>, local: bool) {
    let u = app.global::<Ui>();
    if paths.is_empty() || u.get_busy() {
        return;
    }
    if !matches!(u.get_modal().as_str(), "todo" | "" | "file")
        || !u.get_confirm().is_empty()
        || u.get_picker()
        || (!local && u.get_modal() == "file")
    {
        store.borrow().say(app, "请先关闭当前窗口再上传", false);
        return;
    }
    let (tx, rx) = mpsc::channel();
    let dir = store.borrow().db.root.join("library");
    u.set_busy(true);
    u.set_toast("".into());
    std::thread::spawn(move || {
        let result: Vec<_> = paths.iter().map(|p| library::copy_into(&dir, p)).collect();
        let _ = tx.send(result);
    });
    let weak = app.as_weak();
    let state = store.clone();
    fn poll(
        weak: slint::Weak<App>,
        state: Shared,
        rx: mpsc::Receiver<Vec<Outcome<Value>>>,
        local: bool,
    ) {
        slint::Timer::single_shot(Duration::from_millis(40), move || {
            let Some(a) = weak.upgrade() else { return };
            let result = match rx.try_recv() {
                Ok(v) => v,
                Err(mpsc::TryRecvError::Empty) => {
                    poll(weak, state, rx, local);
                    return;
                }
                _ => vec![Err("复制中断".into())],
            };
            let mut s = state.borrow_mut();
            let u = a.global::<Ui>();
            u.set_busy(false);
            let mut data = s.data.clone();
            let mut ids = vec![];
            let mut failures = vec![];
            for result in result {
                match result {
                    Ok(mut f) => {
                        if local {
                            if let Some(old) = data["files"]
                                .as_array_mut()
                                .unwrap()
                                .iter_mut()
                                .find(|x| id(x) == s.edit)
                            {
                                for k in ["path", "managed", "size"] {
                                    old[k] = f[k].clone();
                                }
                                ids.push(s.edit.clone());
                            }
                        } else {
                            let key = actions::uid();
                            f["id"] = key.clone().into();
                            f["pid"] = "".into();
                            f["relative"] = f["name"].clone();
                            f["kind"] = val(&f, "name")
                                .rsplit_once('.')
                                .map(|p| p.1)
                                .unwrap_or("")
                                .to_lowercase()
                                .into();
                            ids.push(key);
                            data["files"].as_array_mut().unwrap().push(f);
                        }
                    }
                    Err(e) => failures.push(e),
                }
            }
            if !ids.is_empty() {
                if let Err(e) = s.persist(data, false) {
                    s.say(&a, &format!("副本已保留，记录保存失败。{e}"), false);
                    return;
                }
                if u.get_modal() == "todo" {
                    s.selected.extend(ids.clone());
                    u.set_query("".into());
                    u.set_dirty(true);
                    s.choices(&u);
                }
                if local {
                    u.set_managed(true);
                    if let Ok(f) = s.file("") {
                        u.set_detail(format!("{}   ·   {}", size(f), val(f, "path")).into());
                    }
                }
                if u.get_page() == 4 {
                    u.set_link_filter(0);
                    u.set_file_query("".into());
                }
                s.render(&a);
            }
            let note = if failures.is_empty() {
                format!("已上传 {} 份资料", ids.len())
            } else {
                format!(
                    "成功 {} 份，失败 {} 份。{}",
                    ids.len(),
                    failures.len(),
                    failures[0]
                )
            };
            s.say(&a, &note, false);
        });
    }
    poll(weak, state, rx, local);
}
pub fn bind(app: &App, store: &Shared) {
    let weak = app.as_weak();
    let shared = Rc::downgrade(store);
    app.global::<Ui>().on_act(move |k, v| {
        let Some(a) = weak.upgrade() else { return };
        let Some(live) = shared.upgrade() else { return };
        if k == "upload" {
            let files = rfd::FileDialog::new()
                .set_title("上传到本地资料库")
                .pick_files()
                .unwrap_or_default();
            import(&a, &live, files, false);
            return;
        }
        if k == "local" {
            let path = {
                let s = live.borrow();
                s.file("").and_then(|f| s.db.resolve(val(f, "path")))
            };
            match path {
                Ok(p) => import(&a, &live, vec![p], true),
                Err(e) => live.borrow().say(&a, &e, false),
            }
            return;
        }
        if let Ok(mut s) = live.try_borrow_mut() {
            if let Err(e) = s.handle(&a, &k, &v) {
                s.say(&a, &e, false);
            }
        };
    });
    let weak = app.as_weak();
    app.global::<Ui>().on_slot(move |day, start, end| {
        if let Some(a) = weak.upgrade() {
            let u = a.global::<Ui>();
            u.invoke_act("new".into(), day);
            u.set_begin(clock(start).into());
            u.set_end(clock(end).into());
        }
    });
    let weak = app.as_weak();
    app.window().on_close_requested(move || {
        if let Some(a) = weak.upgrade() {
            let u = a.global::<Ui>();
            if u.get_busy() {
                return slint::CloseRequestResponse::KeepWindowShown;
            }
            if u.get_dirty() || !u.get_quick().trim().is_empty() {
                u.set_confirm("".into());
                u.set_picker(false);
                u.invoke_act("exit".into(), "".into());
                return slint::CloseRequestResponse::KeepWindowShown;
            }
        }
        slint::CloseRequestResponse::HideWindow
    });
    let weak = app.as_weak();
    let shared = Rc::downgrade(store);
    let mut mods = ModifiersState::empty();
    app.window().on_winit_window_event(move |_, event| {
        let Some(a) = weak.upgrade() else {
            return EventResult::Propagate;
        };
        let u = a.global::<Ui>();
        match event {
            WindowEvent::HoveredFile(_) => u.set_dragging(true),
            WindowEvent::HoveredFileCancelled => u.set_dragging(false),
            WindowEvent::DroppedFile(p) => {
                u.set_dragging(false);
                let Some(live) = shared.upgrade() else {
                    return EventResult::Propagate;
                };
                let mut s = live.borrow_mut();
                s.drops.push(p.clone());
                let store = Rc::downgrade(&live);
                let window = weak.clone();
                s.drop_timer.start(
                    slint::TimerMode::SingleShot,
                    Duration::from_millis(120),
                    move || {
                        if let (Some(s), Some(a)) = (store.upgrade(), window.upgrade()) {
                            let files = std::mem::take(&mut s.borrow_mut().drops);
                            import(&a, &s, files, false);
                        }
                    },
                );
            }
            WindowEvent::ModifiersChanged(m) => mods = m.state(),
            WindowEvent::Focused(false) => mods = ModifiersState::empty(),
            WindowEvent::KeyboardInput { event: e, .. } if e.state == ElementState::Pressed => {
                use KeyCode::*;
                let PhysicalKey::Code(key) = e.physical_key else {
                    return EventResult::Propagate;
                };
                let today = u.get_today();
                let action = if key == Escape {
                    Some(("close", ""))
                } else if u.get_picker() {
                    match key {
                        ArrowLeft => Some(("step", "-1")),
                        ArrowRight => Some(("step", "1")),
                        ArrowUp => Some(("step", "-7")),
                        ArrowDown => Some(("step", "7")),
                        Enter | NumpadEnter => Some(("enter", "")),
                        _ => None,
                    }
                } else if mods.control_key() {
                    match key {
                        KeyK => Some(("search", "")),
                        KeyN if mods.shift_key() => Some(("note", "")),
                        KeyN => Some(("new", today.as_str())),
                        Enter | NumpadEnter if u.get_modal().is_empty() => Some(("expand", "")),
                        Enter | NumpadEnter => Some(("save", "")),
                        _ => None,
                    }
                } else {
                    None
                };
                if let Some((cmd, arg)) = action {
                    if !e.repeat {
                        u.invoke_act(cmd.into(), arg.into());
                    }
                    return EventResult::PreventDefault;
                }
                if u.get_picker() || !u.get_confirm().is_empty() {
                    return EventResult::PreventDefault;
                }
            }
            _ => {}
        }
        EventResult::Propagate
    });
}
