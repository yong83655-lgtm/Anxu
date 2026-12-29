use super::Db;
use rusqlite::{params, Connection};
#[cfg(test)]
use serde_json::json;
use serde_json::Value;
use std::path::PathBuf;
pub fn err(e: impl ToString) -> String {
    e.to_string()
}
pub fn init(db: &Connection) -> Result<(), String> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS workspace(id INTEGER PRIMARY KEY CHECK(id=1),revision INTEGER NOT NULL,body TEXT NOT NULL);
    INSERT OR IGNORE INTO workspace VALUES(1,0,'null');").map_err(err)
}
pub fn commit(conn: &Connection, revision: i64, body: String) -> Result<i64, String> {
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

pub fn open_document(db: &Db, path: String) -> Result<(), String> {
    let file = referenced(db, &path)?;
    let ext = file
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    if !matches!(
        ext.as_str(),
        "docx"
            | "doc"
            | "xls"
            | "ppt"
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

pub fn open_storage(db: &Db, folder: String) -> Result<(), String> {
    if !matches!(folder.as_str(), "data" | "library" | "") {
        return Err("目录错误".into());
    }
    std::process::Command::new("explorer.exe")
        .arg(db.root.join(folder))
        .spawn()
        .map_err(err)?;
    Ok(())
}

pub fn reveal(db: &Db, path: String) -> Result<(), String> {
    let p = referenced(db, &path)?;
    std::process::Command::new("explorer.exe")
        .arg("/select,")
        .arg(p)
        .spawn()
        .map_err(err)?;
    Ok(())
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
