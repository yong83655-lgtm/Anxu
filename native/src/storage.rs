use super::{err, init};
use rusqlite::Connection;

use std::{
    fs,
    path::{Component, Path, PathBuf},
    sync::Mutex,
};

pub struct Db {
    pub conn: Mutex<Connection>,
    pub root: PathBuf,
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
    pub fn open(root: &Path) -> Result<Self, String> {
        let data = root.join("data");
        fs::create_dir_all(&data).map_err(err)?;
        fs::create_dir_all(root.join("library")).map_err(err)?;
        let conn = Connection::open(data.join("workspace.db")).map_err(err)?;
        init(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
            root: root.to_owned(),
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
