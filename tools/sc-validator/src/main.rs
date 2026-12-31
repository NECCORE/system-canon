use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug)]
struct IndexEntry {
    id: String,
    status: String,
    version: String,
    path: String,
}

fn value_for<'a>(content: &'a str, keys: &[&str]) -> Option<&'a str> {
    for line in content.lines() {
        for key in keys {
            let trimmed = line.trim();
            let outside = format!("**{}**:", key);
            let inside = format!("**{}:**", key);
            if let Some(value) = trimmed.strip_prefix(&outside) {
                return Some(value.trim());
            }
            if let Some(value) = trimmed.strip_prefix(&inside) {
                return Some(value.trim());
            }
        }
    }
    None
}

fn markdown_target(line: &str) -> Option<String> {
    let start = line.find("](")? + 2;
    let tail = &line[start..];
    let end = tail.find(')')?;
    let mut target = tail[..end].trim();
    if target.starts_with('<') && target.ends_with('>') && target.len() >= 2 {
        target = &target[1..target.len() - 1];
    } else {
        target = target.split_whitespace().next().unwrap_or(target);
    }
    Some(target.to_string())
}

fn decode_path(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(value) = u8::from_str_radix(hex, 16) {
                out.push(value);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn parse_index(index: &str) -> Vec<IndexEntry> {
    let mut entries = Vec::new();
    for line in index.lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if cells.len() < 8 || !cells[1].starts_with("SC-") {
            continue;
        }
        let id = cells[1].to_string();
        let status = cells[5].to_string();
        let version = cells[6].to_string();
        if let Some(start) = cells[7].find("](") {
            let tail = &cells[7][start + 2..];
            if let Some(end) = tail.find(')') {
                entries.push(IndexEntry {
                    id,
                    status,
                    version,
                    path: decode_path(&tail[..end]),
                });
            }
        }
    }
    entries
}

fn validate_registry(registry: &str, indexed: &BTreeSet<String>, errors: &mut Vec<String>) {
    let mut seen = BTreeSet::new();
    let mut statuses = BTreeMap::new();
    for line in registry.lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if cells.len() < 4 || !cells[1].starts_with("SC-") {
            continue;
        }
        let id = cells[1].to_string();
        let status = cells[2].to_string();
        if !seen.insert(id.clone()) {
            errors.push(format!("Повтор идентификатора в SC_ID_REGISTRY.md: {}", id));
        }
        statuses.insert(id, status);
    }

    for n in 0..=23 {
        let id = format!("SC-{n:03}");
        if !statuses.contains_key(&id) {
            errors.push(format!("В SC_ID_REGISTRY.md отсутствует {}", id));
            continue;
        }
        let status = statuses.get(&id).map(String::as_str).unwrap_or("");
        if indexed.contains(&id) && status != "ACTIVE" {
            errors.push(format!("{} присутствует в DOCUMENT_INDEX.md, но статус реестра не ACTIVE", id));
        }
        if !indexed.contains(&id) && status == "ACTIVE" {
            errors.push(format!("{} имеет ACTIVE, но отсутствует в DOCUMENT_INDEX.md", id));
        }
    }

    for id in ["SC-016", "SC-017"] {
        if statuses.get(id).map(String::as_str) != Some("WITHDRAWN") {
            errors.push(format!("{} должен оставаться WITHDRAWN", id));
        }
    }
    for id in ["SC-007", "SC-011"] {
        if statuses.get(id).map(String::as_str) != Some("UNRESOLVED") {
            errors.push(format!("{} имеет историческое назначение и должен оставаться UNRESOLVED до восстановления истории", id));
        }
    }
}

fn validate_links(root: &Path, files: &[PathBuf], errors: &mut Vec<String>) {
    for file in files {
        let content = match fs::read_to_string(file) {
            Ok(value) => value,
            Err(error) => {
                errors.push(format!("Не удалось прочитать {}: {}", file.display(), error));
                continue;
            }
        };
        for (line_no, line) in content.lines().enumerate() {
            let mut rest = line;
            while let Some(target) = markdown_target(rest) {
                let start = match rest.find("](") {
                    Some(value) => value + 2,
                    None => break,
                };
                let tail = &rest[start..];
                let end = match tail.find(')') {
                    Some(value) => value,
                    None => break,
                };
                rest = &tail[end + 1..];

                if target.is_empty()
                    || target.starts_with('#')
                    || target.starts_with("http://")
                    || target.starts_with("https://")
                    || target.starts_with("mailto:")
                    || target.starts_with("tel:")
                    || target.starts_with("data:")
                    || target.starts_with("//")
                {
                    continue;
                }

                let path_part = target.split(['#', '?']).next().unwrap_or("");
                if path_part.is_empty() {
                    continue;
                }
                let decoded = decode_path(path_part);
                let parent = file.parent().unwrap_or(root);
                let resolved = parent.join(decoded);
                if !resolved.exists() {
                    errors.push(format!(
                        "Битая локальная ссылка: {}:{} -> {}",
                        file.display(),
                        line_no + 1,
                        target
                    ));
                }
            }
        }
    }
}

fn collect_markdown(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && path.extension().and_then(|v| v.to_str()) == Some("md") {
                files.push(path);
            }
        }
    }
    let docs = root.join("docs");
    if let Ok(entries) = fs::read_dir(docs) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && path.extension().and_then(|v| v.to_str()) == Some("md") {
                files.push(path);
            }
        }
    }
    files
}

fn run(root: &Path) -> Result<usize, Vec<String>> {
    let mut errors = Vec::new();
    let index_path = root.join("DOCUMENT_INDEX.md");
    let registry_path = root.join("SC_ID_REGISTRY.md");
    let index = fs::read_to_string(&index_path)
        .map_err(|e| vec![format!("Не удалось прочитать DOCUMENT_INDEX.md: {}", e)])?;
    let registry = fs::read_to_string(&registry_path)
        .map_err(|e| vec![format!("Не удалось прочитать SC_ID_REGISTRY.md: {}", e)])?;

    let entries = parse_index(&index);
    let mut ids = BTreeSet::new();
    let mut indexed_paths = BTreeSet::new();

    for entry in &entries {
        if !ids.insert(entry.id.clone()) {
            errors.push(format!("Повтор идентификатора в DOCUMENT_INDEX.md: {}", entry.id));
        }
        if !indexed_paths.insert(entry.path.clone()) {
            errors.push(format!("Повтор пути в DOCUMENT_INDEX.md: {}", entry.path));
        }
        if entry.status != "CANONICAL" {
            continue;
        }

        let path = root.join(&entry.path);
        let content = match fs::read_to_string(&path) {
            Ok(value) => value,
            Err(error) => {
                errors.push(format!("Индексированный документ {} недоступен: {}", entry.path, error));
                continue;
            }
        };

        let doc_id = value_for(&content, &["Идентификатор", "Идентификатор документа"]);
        let doc_status = value_for(&content, &["Статус", "Статус документа"]);
        let doc_version = value_for(&content, &["Версия"]);

        if doc_id != Some(entry.id.as_str()) {
            errors.push(format!("{}: идентификатор в метаданных не совпадает с индексом", entry.path));
        }
        if doc_status != Some("CANONICAL") {
            errors.push(format!("{}: статус в метаданных не CANONICAL", entry.path));
        }
        if doc_version != Some(entry.version.as_str()) {
            errors.push(format!("{}: версия в метаданных не совпадает с индексом", entry.path));
        }
        if !content.contains("ЧЕМ НЕ ЯВЛЯЕТСЯ") {
            errors.push(format!("{}: отсутствует обязательный раздел «ЧЕМ НЕ ЯВЛЯЕТСЯ»", entry.path));
        }
    }

    let docs_dir = root.join("docs");
    let mut disk_ids = BTreeSet::new();
    if let Ok(entries_on_disk) = fs::read_dir(&docs_dir) {
        for entry in entries_on_disk.flatten() {
            let path = entry.path();
            let name = path.file_name().and_then(|v| v.to_str()).unwrap_or("");
            if !path.is_file() || !name.starts_with("SC-") || path.extension().and_then(|v| v.to_str()) != Some("md") {
                continue;
            }
            let content = fs::read_to_string(&path).unwrap_or_default();
            match value_for(&content, &["Идентификатор", "Идентификатор документа"]) {
                Some(id) => {
                    if !disk_ids.insert(id.to_string()) {
                        errors.push(format!("Повтор идентификатора среди файлов docs/: {}", id));
                    }
                    if !ids.contains(id) {
                        errors.push(format!("Документ {} отсутствует в DOCUMENT_INDEX.md", path.display()));
                    }
                }
                None => errors.push(format!("Документ {} не содержит метаданные идентификатора", path.display())),
            }
        }
    }

    validate_registry(&registry, &ids, &mut errors);
    let markdown_files = collect_markdown(root);
    validate_links(root, &markdown_files, &mut errors);

    if errors.is_empty() {
        println!(
            "PASS: {} индексированных документов; реестр SC-000—SC-023 согласован; локальные ссылки проверены.",
            entries.len()
        );
        Ok(entries.len())
    } else {
        Err(errors)
    }
}

fn main() {
    let root = env::args().nth(1).unwrap_or_else(|| ".".to_string());
    match run(Path::new(&root)) {
        Ok(_) => {}
        Err(errors) => {
            for error in &errors {
                eprintln!("FAIL: {}", error);
            }
            eprintln!("Всего ошибок: {}", errors.len());
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_index_row_with_expected_columns() {
        let index = "| SC-001 | Манифест | Тип | Категория | CANONICAL | 1.2.3 | [SC-001](docs/SC-001.md) |";
        let entries = parse_index(index);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].id, "SC-001");
        assert_eq!(entries[0].status, "CANONICAL");
        assert_eq!(entries[0].version, "1.2.3");
        assert_eq!(entries[0].path, "docs/SC-001.md");
    }

    #[test]
    fn reads_both_supported_metadata_colon_forms() {
        let content = "**Идентификатор документа:** SC-002\n**Версия:** 1.4.0";
        assert_eq!(
            value_for(content, &["Идентификатор", "Идентификатор документа"]),
            Some("SC-002")
        );
        assert_eq!(value_for(content, &["Версия"]), Some("1.4.0"));
    }

    #[test]
    fn decodes_percent_encoded_spaces_in_paths() {
        assert_eq!(decode_path("docs/SC-004_DOCUMENT%20TEMPLATE.md"), "docs/SC-004_DOCUMENT TEMPLATE.md");
    }
}
