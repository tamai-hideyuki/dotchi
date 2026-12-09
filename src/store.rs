//! tasks.txt の読み書き。1行1タスク、上から1位・2位…の順。

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// データファイルの場所。環境変数 DOTCHI_FILE があればそれを優先する。
pub fn data_path() -> PathBuf {
    std::env::var("DOTCHI_FILE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("data/tasks.txt"))
}

/// タスク一覧を読む。ファイルがなければ空で作ってから空の一覧を返す。
pub fn load(path: &Path) -> io::Result<Vec<String>> {
    if !path.exists() {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::write(path, "")?;
        return Ok(Vec::new());
    }

    let text = fs::read_to_string(path)?;
    Ok(text
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(String::from)
        .collect())
}

/// タスク一覧を保存する。
/// 一時ファイルに全部書き終えてから rename で差し替えるので、
/// 書き込み途中で落ちても元のファイルは壊れない。
pub fn save(path: &Path, tasks: &[String]) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    let mut body = tasks.join("\n");
    body.push('\n');
    fs::write(&tmp, body)?;
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 保存して読み戻せる() {
        let dir = std::env::temp_dir().join("dotchi_test_roundtrip");
        let path = dir.join("tasks.txt");
        let _ = fs::remove_dir_all(&dir);

        // ファイルがなければ作られて空
        assert!(load(&path).unwrap().is_empty());
        assert!(path.exists());

        let tasks = vec!["タスクA".to_string(), "タスクB".to_string()];
        save(&path, &tasks).unwrap();
        assert_eq!(load(&path).unwrap(), tasks);

        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn 空行と前後の空白は無視する() {
        let dir = std::env::temp_dir().join("dotchi_test_trim");
        let path = dir.join("tasks.txt");
        fs::create_dir_all(&dir).unwrap();
        fs::write(&path, "  A  \n\n B\n").unwrap();

        assert_eq!(load(&path).unwrap(), ["A", "B"]);

        fs::remove_dir_all(&dir).unwrap();
    }
}

