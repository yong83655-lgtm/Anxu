use super::{err, init, library};
use rusqlite::{params, Connection, OpenFlags, TransactionBehavior};
use serde_json::Value;
use std::{
    fs,
    path::{Component, Path, PathBuf},
    sync::Mutex,
};

pub struct Db {
    pub conn: Mutex<Connection>,
    pub root: PathBuf,
    pub imported: bool,
    pub missing: usize,
}

// Managed paths always have the form library/<copy id>/<original name>.
fn local_file(root: &Path, relative: &Path) -> Result<PathBuf, String> {
    let mut parts = relative.components();
    if !relative.starts_with("library")
        || parts.by_ref().count() != 3
        || relative
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err("资料路径无效".into());
    }
    let path = root.join(relative);
    if !path.is_file() {
        return Err("资料文件已移动，请检查程序旁的 library 文件夹".into());
    }
    let target = path.canonicalize().map_err(err)?;
    if !target.starts_with(root.join("library").canonicalize().map_err(err)?) {
        return Err("资料不在当前资料库中".into());
    }
    Ok(path)
}

impl Db {
    pub fn open(root: &Path, legacy: &Path) -> Result<Self, String> {
        let data = root.join("data");
        fs::create_dir_all(&data).map_err(err)?;
        fs::create_dir_all(root.join("library")).map_err(err)?;
        let mut conn = Connection::open(data.join("workspace.db")).map_err(err)?;
        // Serialize first-run initialization across windows. An interrupted import has no committed workspace.
        let tx = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(err)?;
        let first = !tx.table_exists(None, "workspace").map_err(err)?;
        let mut imported = false;
        let mut missing = 0;
        init(&tx)?;
        if first && legacy.join("workspace.db").try_exists().map_err(err)? {
            let old = Connection::open_with_flags(
                legacy.join("workspace.db"),
                OpenFlags::SQLITE_OPEN_READ_ONLY,
            )
            .map_err(err)?;
            let (revision, body): (i64, String) = old
                .query_row(
                    "SELECT revision,body FROM workspace WHERE id=1",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .map_err(err)?;
            let mut value: Value = serde_json::from_str(&body).map_err(err)?;
            if !value.is_null() {
                if value["version"] != 1
                    || !["projects", "todos", "notes", "files"]
                        .iter()
                        .all(|key| value[key].is_array())
                {
                    return Err("旧数据格式无法识别，未覆盖原数据".into());
                }
                for f in value["files"].as_array_mut().unwrap() {
                    if f["managed"] != true {
                        continue;
                    }
                    let old_path = PathBuf::from(f["path"].as_str().ok_or("旧资料路径不完整")?);
                    let rel = old_path
                        .strip_prefix(legacy)
                        .map_err(|_| "旧资料位置异常，未覆盖原数据")?;
                    if !old_path.try_exists().map_err(err)? {
                        f["managed"] = false.into();
                        missing += 1;
                        continue;
                    }
                    let source = local_file(legacy, rel)?;
                    let info = library::copy_into(&root.join("library"), &source)?;
                    f["path"] = info["path"].clone();
                    f["size"] = info["size"].clone();
                }
                tx.execute(
                    "UPDATE workspace SET revision=?1,body=?2 WHERE id=1",
                    params![revision, value.to_string()],
                )
                .map_err(err)?;
                imported = true;
            }
        }
        tx.commit().map_err(err)?;
        Ok(Self {
            conn: Mutex::new(conn),
            root: root.to_owned(),
            imported,
            missing,
        })
    }

    pub fn resolve(&self, path: &str) -> Result<PathBuf, String> {
        let managed:bool=self.conn.lock().map_err(err)?.query_row(
        "SELECT COALESCE(json_extract(value,'$.managed'),0) FROM workspace,json_each(body,'$.files') WHERE json_extract(value,'$.path')=?1 LIMIT 1",
        [path],|row|row.get(0)
    ).map_err(|_|"文件未在资料库登记")?;
        let p = Path::new(path);
        if managed {
            return local_file(&self.root, p);
        }
        if !p.is_absolute() || !p.is_file() {
            return Err("文件不存在或已移动，请重新选择".into());
        }
        Ok(p.to_path_buf())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn migration_keeps_links_and_works_after_relocation() {
        let sandbox = std::env::temp_dir().join(format!(
            "anxur-portable-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&sandbox).unwrap();
        let old = sandbox.join("旧版");
        let new = sandbox.join("新版");
        let moved = sandbox.join("搬迁测试 1");
        let sub = old.join("library").join("123");
        fs::create_dir_all(&sub).unwrap();
        let original = sub.join("资料.txt");
        fs::write(&original, "一份资料").unwrap();
        let legacy = Connection::open(old.join("workspace.db")).unwrap();
        init(&legacy).unwrap();
        let payload = json!({"version":1,"projects":[{"id":"p"}],"notes":[],"todos":[{"fileIds":["doc"]}],
     "files":[{"id":"doc","path":original,"managed":true},{"path":sub.join("missing.pdf"),"managed":true},{"pid":"p","path":original}]});
        super::super::commit(&legacy, 0, payload.to_string()).unwrap();
        let portable = Db::open(&new, &old).unwrap();
        assert!(portable.imported);
        assert_eq!(portable.missing, 1);
        let snapshot = |db: &Db| -> Value {
            let body: String = db
                .conn
                .lock()
                .unwrap()
                .query_row("SELECT body FROM workspace", [], |r| r.get(0))
                .unwrap();
            serde_json::from_str(&body).unwrap()
        };
        let saved = snapshot(&portable);
        assert_eq!(saved["files"][0]["id"], "doc");
        assert_eq!(saved["files"][2], payload["files"][2]);
        assert_eq!(saved["todos"], payload["todos"]);
        assert_eq!(saved["projects"], payload["projects"]);
        assert_eq!(
            legacy
                .query_row("SELECT body FROM workspace", [], |r| r.get::<_, String>(0))
                .unwrap(),
            payload.to_string()
        );
        let path = saved["files"][0]["path"].as_str().unwrap();
        assert!(Path::new(path).is_relative());
        assert!(portable.resolve("library/bad/x.txt").is_err());
        assert!(local_file(&new, Path::new("library/../data/workspace.db")).is_err());
        drop(portable);
        drop(legacy);
        fs::rename(&new, &moved).unwrap();
        fs::write(&original, "changed").unwrap();
        let reopened = Db::open(&moved, &old).unwrap();
        assert!(!reopened.imported);
        assert_eq!(snapshot(&reopened), saved);
        let file = reopened.resolve(path).unwrap();
        assert!(file.starts_with(&moved));
        assert_eq!(fs::read_to_string(&file).unwrap(), "一份资料");
        drop(reopened);
        fs::remove_file(&file).unwrap();
        fs::remove_dir(file.parent().unwrap()).unwrap();
        fs::remove_file(&original).unwrap();
        fs::remove_dir(&sub).unwrap();
        fs::remove_file(old.join("workspace.db")).unwrap();
        fs::remove_file(moved.join("data/workspace.db")).unwrap();
        for d in [
            old.join("library"),
            moved.join("library"),
            moved.join("data"),
            old,
            moved,
            sandbox,
        ] {
            fs::remove_dir(d).unwrap();
        }
    }
}
