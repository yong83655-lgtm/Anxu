use super::*;
pub fn snapshots(app: &App, root: &std::path::Path) {
    for (i, (command, arg)) in [
        ("page", "0"),
        ("page", "1"),
        ("page", "2"),
        ("page", "3"),
        ("page", "4"),
        ("todo", "t1"),
        ("settings", ""),
        ("note", "n1"),
        ("search", ""),
        ("preview", ""),
        ("move", "t0"),
        ("night", ""),
        ("small", ""),
    ]
    .into_iter()
    .enumerate()
    {
        let weak = app.as_weak();
        let file = root.join(format!("view{i}.png"));
        slint::Timer::single_shot(Duration::from_millis(550 + 900 * i as u64), move || {
            let Some(a) = weak.upgrade() else { return };
            let u = a.global::<Ui>();
            actions::hide(&u);
            u.set_toast("".into());
            if command == "preview" {
                let key = u.get_rows().row_data(0).unwrap().uid;
                u.invoke_act("file".into(), key);
            } else if command == "small" {
                a.window().set_size(slint::LogicalSize::new(940., 620.));
                u.invoke_act("page".into(), "0".into());
            } else if command == "night" {
                u.invoke_act("page".into(), "0".into());
                u.set_dark(true);
            } else {
                u.invoke_act(command.into(), arg.into());
            }
            let weak = a.as_weak();
            slint::Timer::single_shot(Duration::from_millis(390), move || {
                if let Some(a) = weak.upgrade() {
                    if let Ok(p) = a.window().take_snapshot() {
                        let _ = image::save_buffer(
                            file,
                            p.as_bytes(),
                            p.width(),
                            p.height(),
                            image::ColorType::Rgba8,
                        );
                    }
                }
            });
        });
    }
}
