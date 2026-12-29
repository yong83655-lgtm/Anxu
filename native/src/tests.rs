use super::*;
use chrono::NaiveDateTime;
use std::fs;
fn temp() -> PathBuf {
    let p = std::env::temp_dir().join(format!("anxur-{}", actions::uid()));
    fs::create_dir(&p).unwrap();
    p
}
#[test]
fn boundaries_and_dates() {
    let base: NaiveDateTime = "2026-12-29T11:00:00".parse().unwrap();
    let mut task = json!({"due":"2026-12-29","time":"09:00","end":"12:00"});
    for (offset, expected) in [(-1381, 0), (-1380, 1), (-1, 1), (0, 2), (59, 2), (60, 3)] {
        assert_eq!(
            deadline(&task, base + chrono::Duration::minutes(offset)).0,
            expected
        );
    }
    task["done"] = "2026-12-29".into();
    assert_eq!(deadline(&task, base).0, 4);
    assert!(schedule(&mut task, "2026-02-29", "", "").is_err());
    assert!(schedule(&mut task, "2024-02-29", "13:00", "12:00").is_err());
    assert!(schedule(&mut task, "2024-02-29", "9:00", "11:59").is_ok());
    assert_eq!(task["time"], "09:00");
    assert!(schedule(&mut task, "", "09:00", "").is_err());
    assert!(schedule(&mut task, "", "", "").is_ok());
    assert_eq!(
        monday(parse_day("2027-01-03").unwrap()).to_string(),
        "2026-12-28"
    );
    assert!(view::lunar(parse_day("2027-01-01").unwrap()).contains("元旦"));
}
#[test]
fn links_detach_without_destroying_history() {
    let mut v = json!({"todos":[{"id":"first","noteId":"memo"},{"id":"second","fileIds":["f2"]}],"notes":[{"id":"memo"}],"files":[{"id":"f1"},{"id":"f2"}],"legacy":{"value":12}});
    for t in v["todos"].as_array_mut().unwrap() {
        toggle_link(t, "f1", true);
        toggle_link(t, "f1", true);
    }
    assert_eq!(values(&v["todos"][0], "fileIds").len(), 1);
    remove(&mut v, "files", "f1");
    remove(&mut v, "notes", "memo");
    assert_eq!(v["todos"][1]["fileIds"], json!(["f2"]));
    assert_eq!(v["todos"][0]["fileIds"], json!([]));
    assert!(v["todos"][0].get("noteId").is_none());
    assert_eq!(v["legacy"]["value"], 12);
}
#[test]
fn move_workspace_and_reject_conflict() {
    let tmp = temp();
    let p = tmp.join("旧 目录");
    let dest = tmp.join("新目录");
    let mut first = State::open(&p).unwrap();
    let mut second = State::open(&p).unwrap();
    let orig = tmp.join("文档.txt");
    fs::write(&orig, "示例").unwrap();
    let f = library::copy_into(&p.join("library"), &orig).unwrap();
    let mut v = first.data.clone();
    v["files"] = json!([f]);
    v["unknown"] = json!({"a":5});
    first.persist(v.clone(), false).unwrap();
    assert!(second.persist(v.clone(), false).is_err());
    assert!(second.data["unknown"].is_null());
    drop(first);
    drop(second);
    fs::rename(&p, &dest).unwrap();
    fs::remove_file(&orig).unwrap();
    let moved = State::open(&dest).unwrap();
    assert_eq!(v, moved.data);
    let file = moved.db.resolve(val(&f, "path")).unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "示例");
    assert!(moved.db.resolve("library/../data/workspace.db").is_err());
    drop(moved);
    fs::remove_dir_all(tmp).unwrap();
}
fn tap(app: &App, x: f32, y: f32) {
    use slint::platform::{PointerEventButton, WindowEvent};
    let position = slint::LogicalPosition::new(x, y);
    let button = PointerEventButton::Left;
    app.window()
        .dispatch_event(WindowEvent::PointerPressed { position, button });
    app.window()
        .dispatch_event(WindowEvent::PointerReleased { position, button });
}
#[test]
fn native_window_round_trip() {
    let tmp = temp();
    let mut s = State::open(&tmp).unwrap();
    let data: Value = serde_json::from_str(include_str!("../tests/fixture.json")).unwrap();
    s.persist(data.clone(), false).unwrap();
    let state = Rc::new(RefCell::new(s));
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("software".into())
        .with_winit_window_attributes_hook(|a| {
            a.with_active(false)
                .with_position(winit::dpi::PhysicalPosition::new(-25000, -25000))
        })
        .select()
        .unwrap();
    let app = App::new().unwrap();
    let u = app.global::<Ui>();
    u.set_quick_date(today().to_string().into());
    u.set_sort("入库日期".into());
    state.borrow().render(&app);
    window::bind(&app, &state);
    app.show().unwrap();
    app.window().set_size(slint::LogicalSize::new(1380., 806.));
    let click = |cmd: &str, arg: &str| u.invoke_act(cmd.into(), arg.into());
    let frame = || {
        app.window().take_snapshot().unwrap();
    };
    frame();
    tap(&app, 1300., 36.);
    frame();
    assert_eq!(u.get_modal(), "todo");
    u.set_name("临时待办".into());
    u.set_dirty(true);
    click("select", "f0");
    click("select", "f1");
    click("save", "");
    assert_eq!(u.get_modal(), "");
    let key = id(&state.borrow().data["todos"][0]).to_owned();
    assert_eq!(
        state.borrow().data["todos"][0]["fileIds"],
        json!(["f0", "f1"])
    );
    click("file", "f0");
    assert!(u
        .get_options()
        .iter()
        .any(|r| r.uid == key.as_str() && r.chosen));
    click("select", &key);
    click("save", "");
    assert_eq!(state.borrow().data["todos"][0]["fileIds"], json!(["f1"]));
    click("done", &key);
    assert!(done(&state.borrow().data["todos"][0]));
    click("undo", "");
    assert!(!done(&state.borrow().data["todos"][0]));
    click("move", &key);
    click("pick", "2027-05-01");
    assert_eq!(state.borrow().data["todos"][0]["due"], "2027-05-01");
    click("todo", &key);
    click("delete", "");
    click("yes", "");
    assert!(state.borrow().find("todos", &key).is_none());
    click("note", "");
    u.set_name("随手记".into());
    u.set_body("原文".into());
    click("save-convert", "");
    assert_eq!(u.get_body(), "原文");
    click("save", "");
    let source = id(&state.borrow().data["notes"][0]).to_owned();
    assert_eq!(state.borrow().data["todos"][0]["noteId"], source);
    click("todo", "t1");
    u.set_dirty(true);
    u.set_name("放弃编辑".into());
    click("close", "");
    assert!(!u.get_confirm().is_empty());
    click("yes", "");
    assert_eq!(
        state.borrow().find("todos", "t1").unwrap()["name"],
        data["todos"][1]["name"]
    );
    click("page", "3");
    frame();
    tap(&app, 760., 385.);
    frame();
    assert_eq!(u.get_modal(), "todo");
    assert!(!u.get_begin().is_empty());
    click("close", "");
    u.invoke_slot("2026-12-30".into(), 570, 660);
    assert_eq!(u.get_begin(), "09:30");
    assert_eq!(u.get_end(), "11:00");
    click("close", "");
    click("page", "0");
    click("date", "2026-12-29");
    assert_eq!(
        u.get_rows().row_count(),
        4 + usize::from(today().to_string() == "2026-12-29")
    );
    click("filter", "0");
    click("search", "");
    u.set_query("确认场地".into());
    click("query", "");
    click("enter", "");
    assert_eq!(u.get_modal(), "todo");
    click("close", "");
    assert_eq!(state.borrow().data["projects"], data["projects"]);
    state.borrow_mut().persist(data, false).unwrap();
    state.borrow_mut().date = parse_day("2026-12-29").unwrap();
    u.set_toast("".into());
    let source = tmp.join("上传验证.txt");
    fs::write(&source, "资料原文").unwrap();
    window::import(&app, &state, vec![source], false);
    let output = std::env::var_os("ANXUR_SCREENSHOTS").map(PathBuf::from);
    if let Some(root) = &output {
        fs::create_dir_all(root).unwrap();
        screens::snapshots(&app, root);
    }
    slint::Timer::single_shot(
        Duration::from_secs(if output.is_some() { 14 } else { 2 }),
        || {
            slint::quit_event_loop().unwrap();
        },
    );
    slint::run_event_loop().unwrap();
    assert!(!u.get_busy());
    let db = State::open(&tmp).unwrap();
    assert_eq!(values(&db.data, "files").len(), 5);
    let path = db.db.resolve(val(&db.data["files"][4], "path")).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), "资料原文");
    click("file", id(&db.data["files"][4]));
    frame();
    assert_eq!(u.get_body(), "资料原文");
    drop(db);
    app.hide().unwrap();
    drop(app);
    drop(state);
    fs::remove_dir_all(tmp).unwrap();
}
