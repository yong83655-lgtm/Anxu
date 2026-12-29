#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use chrono::{Datelike, Local, NaiveDate as Date, Timelike};
use serde_json::{json, Value};
use slint::winit_030::{winit, EventResult, WinitWindowAccessor};
use slint::{ComponentHandle, Model};
use std::{cell::RefCell, path::PathBuf, rc::Rc, time::Duration};
mod actions;
mod db;
mod library;
mod model;
mod storage;
mod view;
mod window;
use db::*;
use model::*;
use storage::Db;
slint::include_modules!();
type Shared = Rc<RefCell<State>>;
fn run() -> Outcome {
    let root = std::env::current_exe()
        .map_err(err)?
        .parent()
        .ok_or("无法定位程序目录")?
        .to_path_buf();
    let bench = std::env::args().nth(1).unwrap_or_default();
    let quiet = bench == "--measure";
    let state = Rc::new(RefCell::new(State::open(&root)?));
    let backend = slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("software".into());
    let backend = if quiet {
        backend.with_winit_window_attributes_hook(|a| {
            a.with_active(false)
                .with_position(winit::dpi::PhysicalPosition::new(-25000, -25000))
        })
    } else {
        backend
    };
    backend.select().map_err(err)?;
    let app = App::new().map_err(err)?;
    let ui = app.global::<Ui>();
    ui.set_quick_date(today().to_string().into());
    ui.set_sort("入库日期".into());
    ui.set_root_path(root.display().to_string().into());
    state.borrow().render(&app);
    window::bind(&app, &state);
    let refresh = slint::Timer::default();
    let weak = app.as_weak();
    let live = state.clone();
    refresh.start(
        slint::TimerMode::Repeated,
        Duration::from_secs(15),
        move || {
            if let Some(a) = weak.upgrade() {
                if let Ok(mut s) = live.try_borrow_mut() {
                    let u = a.global::<Ui>();
                    let old = u.get_today();
                    if old != today().to_string().as_str() {
                        if s.date.to_string() == old.as_str() {
                            s.date = today();
                        }
                        if u.get_quick_date() == old && u.get_quick().is_empty() {
                            u.set_quick_date(today().to_string().into());
                        }
                    }
                    s.render(&a);
                }
            }
        },
    );
    if quiet {
        slint::Timer::single_shot(Duration::from_secs(65), || {
            let _ = slint::quit_event_loop();
        });
    }
    app.run().map_err(err)
}
#[cfg(test)]
mod screens;
#[cfg(test)]
mod tests;
fn main() {
    std::panic::set_hook(Box::new(|info| {
        if let Ok(path) = std::env::current_exe() {
            let _ = std::fs::write(path.with_extension("error.log"), info.to_string());
        }
    }));
    if let Err(e) = run() {
        if std::env::args().nth(1).is_some() {
            let _ = std::fs::write(
                std::env::current_exe().unwrap().with_extension("error.log"),
                e,
            );
        } else {
            rfd::MessageDialog::new()
                .set_title("案序 R")
                .set_level(rfd::MessageLevel::Error)
                .set_description(format!(
                    "无法启动。请检查应用目录是否可写、数据是否完整。\n{e}"
                ))
                .show();
        }
        std::process::exit(1);
    }
}
