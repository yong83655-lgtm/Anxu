#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::{fs, io::Read, path::PathBuf};
use tauri::{Manager, State};

mod library;
mod storage;
use storage::Db;
fn err(e: impl ToString) -> String {
    e.to_string()
}
fn init(db: &Connection) -> Result<(), String> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS workspace(id INTEGER PRIMARY KEY CHECK(id=1),revision INTEGER NOT NULL,body TEXT NOT NULL);
    INSERT OR IGNORE INTO workspace VALUES(1,0,'null');").map_err(err)
}
#[tauri::command]
fn load(db: State<Db>) -> Result<Value, String> {
    db.conn.lock()
        .map_err(err)?
        .query_row("SELECT revision, body FROM workspace WHERE id=1", [], |r| {
            Ok(json!({"revision":r.get::<_,i64>(0)?,"body":r.get::<_,String>(1)?, "root":db.root,"imported":db.imported,"missing":db.missing}))
        })
        .map_err(err)
}
fn commit(conn: &Connection, revision: i64, body: String) -> Result<i64, String> {
    let v: Value = serde_json::from_str(&body).map_err(err)?;
    if v["version"] != 1
        || !["projects", "todos", "notes", "files"]
            .iter()
            .all(|k| v[k].is_array())
    {
        return Err("工作区结构错误".into());
    }
    let rows = conn
        .execute(
            "UPDATE workspace SET revision=revision+1, body=? WHERE id=1 AND revision=?",
            params![body, revision],
        )
        .map_err(err)?;
    if rows != 1 {
        return Err("另一窗口已经更新了数据，请关闭本窗口并重新打开。".into());
    }
    Ok(revision + 1)
}
#[tauri::command]
fn save(db: State<Db>, revision: i64, body: String) -> Result<i64, String> {
    let conn = db.conn.lock().map_err(err)?;
    commit(&conn, revision, body)
}

#[tauri::command]
fn open_document(db: State<Db>, path: String) -> Result<(), String> {
    let file = referenced(&db, &path)?;
    let ext = file
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    if !matches!(
        ext.as_str(),
        "docx"
            | "xlsx"
            | "pdf"
            | "pptx"
            | "txt"
            | "md"
            | "png"
            | "jpg"
            | "jpeg"
            | "gif"
            | "webp"
            | "bmp"
            | "mp3"
            | "mp4"
    ) {
        return Err("请在文件夹中手动打开此类型的文件".into());
    }
    std::process::Command::new("explorer.exe")
        .arg(file)
        .spawn()
        .map_err(err)?;
    Ok(())
}
fn referenced(db: &Db, path: &str) -> Result<PathBuf, String> {
    db.resolve(path)
}
#[tauri::command]
fn open_storage(db: State<Db>, folder: String) -> Result<(), String> {
    if !matches!(folder.as_str(), "data" | "library" | "") {
        return Err("目录错误".into());
    }
    std::process::Command::new("explorer.exe")
        .arg(db.root.join(folder))
        .spawn()
        .map_err(err)?;
    Ok(())
}
#[tauri::command]
fn reveal(db: State<Db>, path: String) -> Result<(), String> {
    let p = referenced(&db, &path)?;
    std::process::Command::new("explorer.exe")
        .arg("/select,")
        .arg(p)
        .spawn()
        .map_err(err)?;
    Ok(())
}
#[tauri::command]
fn preview(db: State<Db>, path: String) -> Result<Value, String> {
    let p = referenced(&db, &path)?;
    let ext = p
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    let image = matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "gif");
    let limit = if image { 4 * 1024 * 1024 } else { 128 * 1024 };
    let mut buf = vec![];
    fs::File::open(&p)
        .map_err(err)?
        .take(limit + 1)
        .read_to_end(&mut buf)
        .map_err(err)?;
    let partial = buf.len() > limit as usize;
    buf.truncate(limit as usize);
    if image && !partial {
        return Ok(json!({"image":buf}));
    }
    if !image
        && !buf.contains(&0)
        && std::str::from_utf8(&buf).map_or_else(|e| e.error_len().is_none(), |_| true)
    {
        return Ok(json!({"text":String::from_utf8_lossy(&buf),"partial":partial}));
    }
    Err("该格式或大小暂不支持预览，可在文件夹中查看".into())
}
#[tauri::command]
async fn export_text(name: String, body: String) -> Result<bool, String> {
    if !matches!(name.as_str(), "AnxuR.json") {
        return Err("无效文件名".into());
    }
    let Some(path) = rfd::AsyncFileDialog::new()
        .set_file_name(name)
        .save_file()
        .await
    else {
        return Ok(false);
    };
    use std::io::Write;
    let mut out = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path.path())
        .map_err(|e| format!("请使用新文件名。{e}"))?;
    out.write_all(body.as_bytes()).map_err(err)?;
    Ok(true)
}
fn program_dir() -> std::io::Result<PathBuf> {
    Ok(std::env::current_exe()?
        .parent()
        .ok_or_else(|| std::io::Error::other("无法定位程序目录"))?
        .to_owned())
}
fn setup_database(app: &tauri::App) -> Result<Db, Box<dyn std::error::Error>> {
    let root = program_dir()?;
    let legacy = app.path().app_data_dir()?;
    let db = Db::open(&root, &legacy).map_err(|reason| {
        let notice = format!(
            "无法打开便携工作区。请确认程序目录可写、磁盘空间充足，旧版文件可读取。\n{}\n{}",
            root.display(),
            reason
        );
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("案序 R")
            .set_description(&notice)
            .show();
        std::io::Error::other(notice)
    })?;
    Ok(db)
}

// Run the same one-time import without opening a window when preparing a portable installation.
#[cfg(windows)]
fn prepare_workspace(identifier: &str) -> Result<(), String> {
    let legacy =
        PathBuf::from(std::env::var_os("APPDATA").ok_or("找不到旧数据目录")?).join(identifier);
    let db = Db::open(&program_dir().map_err(err)?, &legacy)?;
    let status: String = db
        .conn
        .lock()
        .map_err(err)?
        .query_row("PRAGMA quick_check", [], |r| r.get(0))
        .map_err(err)?;
    if status != "ok" || db.missing > 0 {
        return Err("工作区需要检查".into());
    }
    Ok(())
}

fn main() {
    let context = tauri::generate_context!();
    #[cfg(windows)]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|s| s == "--prepare-workspace")
    {
        if prepare_workspace(&context.config().identifier).is_err() {
            std::process::exit(1)
        }
        return;
    }
    tauri::Builder::default()
        .manage(library::PendingDrop::default())
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::DragDrop(drag) = event {
                library::drag(window.app_handle(), drag)
            }
        })
        .on_webview_event(|view, event| {
            if let tauri::WebviewEvent::DragDrop(drag) = event {
                library::drag(view.app_handle(), drag)
            }
        })
        .setup(|app| {
            app.manage(setup_database(app)?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            load,
            save,
            open_storage,
            library::upload,
            library::import_reference,
            reveal,
            preview,
            export_text,
            open_document
        ])
        .run(context)
        .expect("启动失败");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conflict_preserves_workspace() {
        let db = Connection::open_in_memory().unwrap();
        init(&db).unwrap();
        let data = json!({"version":1,"projects":[],"todos":[],"notes":[],"files":[{"path":"a"}]})
            .to_string();
        assert_eq!(commit(&db, 0, data.clone()), Ok(1));
        assert!(commit(&db, 0, data.clone()).is_err());
        assert!(commit(&db, 1, "{}".into()).is_err());
        assert_eq!(
            db.query_row("SELECT body FROM workspace", [], |r| r.get::<_, String>(0))
                .unwrap(),
            data
        );
    }
}
