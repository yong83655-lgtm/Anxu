use super::{err, referenced, Db};
use serde_json::{json, Value};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::Mutex,
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, State};
#[derive(Default)]
pub struct PendingDrop(Mutex<Vec<PathBuf>>);

pub fn drag(handle: &AppHandle, event: &DragDropEvent) {
    let phase = match event {
        DragDropEvent::Enter { .. } => "enter",
        DragDropEvent::Leave => "leave",
        DragDropEvent::Drop { paths, .. } => {
            let pending = handle.state::<PendingDrop>();
            let Ok(mut files) = pending.0.lock() else {
                return;
            };
            files.clone_from(paths);
            "drop"
        }
        _ => return,
    };
    let _ = handle.emit("library-drag", phase);
}

// Reserve a separate directory per import, including same-name files in one selection.
pub(crate) fn copy_into(root: &Path, source: &Path) -> Result<Value, String> {
    let name = source.file_name().ok_or("无效文件名")?;
    if !source.is_file() {
        return Err("文件不存在或已移动".into());
    }
    fs::create_dir_all(root).map_err(err)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(err)?;
    let mut index = 0u64;
    let dir = loop {
        let candidate = root.join(format!("{:x}-{index}", now.as_nanos()));
        match fs::create_dir(&candidate) {
            Ok(()) => break candidate,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => index += 1,
            Err(e) => return Err(err(e)),
        }
    };
    let dest = dir.join(name);
    let size = fs::copy(source, &dest).map_err(|e| {
        let _ = fs::remove_file(&dest);
        let _ = fs::remove_dir(&dir);
        err(e)
    })?;
    Ok(
        json!({"name":name.to_string_lossy(),"path":dest.strip_prefix(root.parent().ok_or("缺少资料库目录")?).map_err(err)?.to_string_lossy(),"size":size,"updated":now.as_millis(),"managed":true}),
    )
}

#[tauri::command]
pub async fn upload(
    db: State<'_, Db>,
    pending: State<'_, PendingDrop>,
    dropped: bool,
) -> Result<Value, String> {
    let root = db.root.join("library");
    let files: Vec<PathBuf> = if dropped {
        std::mem::take(&mut *pending.0.lock().map_err(err)?)
    } else {
        let Some(files) = rfd::AsyncFileDialog::new()
            .set_title("上传到本地资料库")
            .pick_files()
            .await
        else {
            return Ok(Value::Null);
        };
        files.into_iter().map(|f| f.path().to_owned()).collect()
    };
    tauri::async_runtime::spawn_blocking(move || {
        let mut items = Vec::new();
        let mut failures = Vec::new();
        for f in files {
            match copy_into(&root, &f) {
                Ok(item) => items.push(item),
                Err(e) => failures.push(format!(
                    "{}（{}）",
                    f.file_name().unwrap_or_default().to_string_lossy(),
                    e
                )),
            }
        }
        json!({"items":items,"failures":failures})
    })
    .await
    .map_err(err)
}

#[tauri::command]
pub async fn import_reference(db: State<'_, Db>, path: String) -> Result<Value, String> {
    let root = db.root.join("library");
    let source = referenced(&db, &path)?;
    tauri::async_runtime::spawn_blocking(move || copy_into(&root, &source))
        .await
        .map_err(err)?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_copies_and_duplicate_names() {
        let dir = std::env::temp_dir().join(format!(
            "anxur-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        let root = dir.join("library");
        let src = dir.join("测试 1.txt");
        assert!(copy_into(&root, &src).is_err());
        assert!(copy_into(&root, &dir).is_err());
        fs::write(&src, "one").unwrap();
        let a = copy_into(&root, &src).unwrap();
        assert_eq!(fs::read_to_string(&src).unwrap(), "one");
        fs::write(&src, "第二版").unwrap();
        let b = copy_into(&root, &src).unwrap();
        assert_ne!(a["path"], b["path"]);
        assert_eq!(a["size"], 3);
        assert_eq!(b["name"], "测试 1.txt");
        fs::remove_file(&src).unwrap();
        for (entry, expected) in [(a, "one"), (b, "第二版")] {
            let rel = Path::new(entry["path"].as_str().unwrap());
            assert!(rel.is_relative());
            let absolute = dir.join(rel);
            let path = absolute.as_path();
            assert!(path.starts_with(&root));
            assert_eq!(fs::read_to_string(path).unwrap(), expected);
            fs::remove_file(path).unwrap();
            fs::remove_dir(path.parent().unwrap()).unwrap();
        }
        fs::remove_dir(&root).unwrap();
        fs::remove_dir(&dir).unwrap();
    }
}
