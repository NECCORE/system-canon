use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
struct IndexEntry { id: String, status: String, version: String, path: String }

const INDEX_STATUSES: &[&str] = &["WORKING", "PROPOSAL", "DISCUSSION", "CANONICAL", "ARCHIVED", "SUPERSEDED"];
const REGISTRY_STATUSES: &[&str] = &["ACTIVE", "RESERVED", "UNRESOLVED", "WITHDRAWN", "NOT_ASSIGNED"];
const TRANSLATION_STATUSES: &[&str] = &["CURRENT", "NEEDS_REVIEW", "UNVERIFIED", "SUPERSEDED"];

fn is_backtick_fence(s: &str) -> bool {
    let chars: Vec<char> = s.chars().take(3).collect();
    chars.len() == 3 && chars.iter().all(|c| *c as u32 == 96)
}
fn is_fence(s: &str) -> bool { s.starts_with("~~~") || is_backtick_fence(s) }

fn table_cells(line: &str) -> Vec<String> {
    let trimmed = line.trim();
    if !trimmed.starts_with('|') { return Vec::new(); }
    trimmed.trim_start_matches('|').trim_end_matches('|').split('|').map(|v| v.trim().to_string()).collect()
}
fn is_separator_row(cells: &[String]) -> bool {
    !cells.is_empty() && cells.iter().all(|v| v.replace([':', '-'], "").trim().is_empty())
}
fn link_target(cell: &str) -> Option<String> {
    let start = cell.find("](")? + 2;
    let tail = &cell[start..];
    let end = tail.rfind(')')?;
    let mut target = tail[..end].trim();
    if target.starts_with('<') && target.ends_with('>') && target.len() >= 2 { target = &target[1..target.len()-1]; }
    else { target = target.split_whitespace().next().unwrap_or(target); }
    Some(target.to_string())
}
fn decode_path(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i+1..i+3]).unwrap_or("");
            if let Ok(value) = u8::from_str_radix(hex, 16) { out.push(value); i += 3; continue; }
        }
        out.push(bytes[i]); i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
fn parse_index(index: &str) -> Result<Vec<IndexEntry>, Vec<String>> {
    let mut entries = Vec::new();
    let mut errors = Vec::new();
    let mut in_table = false;
    let mut found_table = false;

    for (line_no, line) in index.lines().enumerate() {
        let trimmed = line.trim();
        let cells = table_cells(line);

        if cells.len() >= 2 && cells[0] == "Идентификатор" && cells[1] == "Название" {
            in_table = true;
            found_table = true;
            continue;
        }
        if !in_table { continue; }
        if trimmed.is_empty() { in_table = false; continue; }
        if !trimmed.starts_with('|') { in_table = false; continue; }
        if is_separator_row(&cells) { continue; }

        if cells.len() != 7 {
            errors.push(format!("SCV-E001 DOCUMENT_INDEX.md:{}: строка индекса должна содержать ровно 7 колонок, найдено {}", line_no + 1, cells.len()));
            continue;
        }
        if !cells[0].starts_with("SC-") {
            errors.push(format!("SCV-E001 DOCUMENT_INDEX.md:{}: строка таблицы не содержит корректный SC-ID", line_no + 1));
            continue;
        }
        let target = match link_target(&cells[6]) {
            Some(value) if !value.is_empty() => value,
            _ => {
                errors.push(format!("SCV-E001 DOCUMENT_INDEX.md:{}: отсутствует корректная ссылка на файл", line_no + 1));
                continue;
            }
        };
        let path = target.split(['#', '?']).next().unwrap_or("").to_string();
        if path.is_empty() {
            errors.push(format!("SCV-E001 DOCUMENT_INDEX.md:{}: путь документа пуст", line_no + 1));
            continue;
        }
        entries.push(IndexEntry {
            id: cells[0].clone(),
            status: cells[4].clone(),
            version: cells[5].clone(),
            path: decode_path(&path),
        });
    }

    if !found_table || entries.is_empty() {
        errors.push("SCV-E001 DOCUMENT_INDEX.md: таблица индекса отсутствует или не содержит ни одной записи SC-*".to_string());
    }
    if errors.is_empty() { Ok(entries) } else { Err(errors) }
}
fn parse_metadata(content: &str) -> (BTreeMap<String,String>, Vec<String>) {
    let mut values = BTreeMap::new();
    let mut errors = Vec::new();
    let mut in_fence = false;
    let mut header_closed = false;
    for (line_no,line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if is_fence(trimmed) { in_fence = !in_fence; continue; }
        if in_fence { continue; }
        if trimmed == "---" { header_closed = true; continue; }
        for key in ["Идентификатор документа","Идентификатор","Статус документа","Статус","Версия"] {
            let prefix = format!("**{}:**",key);
            if let Some(value) = trimmed.strip_prefix(&prefix) {
                let canonical = match key {
                    "Идентификатор документа" | "Идентификатор" => "id",
                    "Статус документа" | "Статус" => "status",
                    "Версия" => "version",
                    _ => unreachable!()
                };
                if header_closed {
                    errors.push(format!("SCV-E005: метаданные '{}' находятся вне заголовка, строка {}",canonical,line_no+1));
                } else if values.contains_key(canonical) {
                    errors.push(format!("SCV-E005: повтор метаданных '{}' в строке {}",canonical,line_no+1));
                } else {
                    values.insert(canonical.to_string(),value.trim().to_string());
                }
            }
        }
    }
    (values,errors)
}
fn has_required_heading(content: &str) -> bool {
    let mut in_fence = false;
    for line in content.lines() {
        let trimmed = line.trim();
        if is_fence(trimmed) { in_fence = !in_fence; continue; }
        if in_fence { continue; }
        if trimmed.starts_with('#') && trimmed.trim_start_matches('#').to_uppercase().contains("ЧЕМ НЕ ЯВЛЯЕТСЯ") {
            return true;
        }
    }
    false
}
fn validate_registry(registry: &str, indexed: &BTreeSet<String>, errors: &mut Vec<String>) {
    let mut seen = BTreeSet::new();
    let mut statuses = BTreeMap::new();
    let mut in_table = false;
    let mut found_table = false;

    for (line_no, line) in registry.lines().enumerate() {
        let trimmed = line.trim();
        let cells = table_cells(line);
        if cells.len() >= 2 && cells[0] == "Идентификатор" && cells[1] == "Статус" {
            in_table = true;
            found_table = true;
            continue;
        }
        if !in_table { continue; }
        if trimmed.is_empty() { in_table = false; continue; }
        if !trimmed.starts_with('|') { in_table = false; continue; }
        if is_separator_row(&cells) { continue; }
        if cells.len() != 6 {
            errors.push(format!("SCV-E007 SC_ID_REGISTRY.md:{}: строка реестра должна содержать ровно 6 колонок", line_no + 1));
            continue;
        }
        let id = cells[0].clone();
        let status = cells[1].clone();
        if !id.starts_with("SC-") {
            errors.push(format!("SCV-E007 SC_ID_REGISTRY.md:{}: строка реестра не содержит корректный SC-ID", line_no + 1));
            continue;
        }
        if !seen.insert(id.clone()) {
            errors.push(format!("SCV-E007: повтор идентификатора в SC_ID_REGISTRY.md: {}", id));
        }
        if !REGISTRY_STATUSES.contains(&status.as_str()) {
            errors.push(format!("SCV-E007: недопустимый статус реестра '{}' для {}", status, id));
        }
        statuses.insert(id, status);
    }

    if !found_table || statuses.is_empty() {
        errors.push("SCV-E007: таблица SC_ID_REGISTRY.md отсутствует или не содержит записей".to_string());
    }
    for id in indexed {
        match statuses.get(id) {
            Some(status) if status == "ACTIVE" => {}
            Some(status) => errors.push(format!("SCV-E007: индексированный документ {} имеет статус реестра {}, ожидался ACTIVE", id, status)),
            None => errors.push(format!("SCV-E007: {} отсутствует в SC_ID_REGISTRY.md", id)),
        }
    }
    for (id, status) in &statuses {
        if status == "ACTIVE" && !indexed.contains(id) {
            errors.push(format!("SCV-E007: {} имеет ACTIVE в реестре, но отсутствует в DOCUMENT_INDEX.md", id));
        }
    }
}
fn validate_translations(index: &str, root: &Path, errors: &mut Vec<String>) {
    let mut seen = BTreeSet::new();
    let mut in_table = false;
    let mut found_table = false;

    for (line_no, line) in index.lines().enumerate() {
        let trimmed = line.trim();
        let cells = table_cells(line);
        if cells.len() >= 2 && cells[0] == "Идентификатор" && cells[1].starts_with("Версия") {
            in_table = true;
            found_table = true;
            continue;
        }
        if !in_table { continue; }
        if trimmed.is_empty() { in_table = false; continue; }
        if !trimmed.starts_with('|') { in_table = false; continue; }
        if is_separator_row(&cells) { continue; }
        if cells.len() != 7 {
            errors.push(format!("SCV-E008 TRANSLATION_INDEX.md:{}: строка перевода должна содержать ровно 7 колонок", line_no + 1));
            continue;
        }
        if cells[0] == "—" { continue; }
        let id = cells[0].clone();
        if !id.starts_with("SC-") {
            errors.push(format!("SCV-E008 TRANSLATION_INDEX.md:{}: запись перевода не содержит корректный SC-ID", line_no + 1));
            continue;
        }
        if !seen.insert((id.clone(), cells[3].clone(), cells[4].clone())) {
            errors.push(format!("SCV-E008: повтор записи перевода для {}", id));
        }
        let sha = cells[2].trim();
        let valid_sha = (sha.len() == 40 || sha.len() == 64) && sha.chars().all(|ch| ch.is_ascii_hexdigit());
        if !valid_sha {
            errors.push(format!("SCV-E008: {}: SHA исходного русского снимка отсутствует или имеет неверный формат", id));
        }
        if cells[1].is_empty() || cells[3].is_empty() || cells[4].is_empty() {
            errors.push(format!("SCV-E008: {}: не заполнены обязательные поля перевода", id));
        }
        if !TRANSLATION_STATUSES.contains(&cells[5].as_str()) {
            errors.push(format!("SCV-E008: {}: неизвестный статус перевода '{}'", id, cells[5]));
        }
        match link_target(&cells[6]) {
            Some(target) if !target.is_empty() => {
                let path = decode_path(target.split(['#', '?']).next().unwrap_or(""));
                if !path.is_empty() && !root.join(path).exists() {
                    errors.push(format!("SCV-E008: {}: файл перевода не найден: {}", id, target));
                }
            }
            _ => errors.push(format!("SCV-E008: {}: отсутствует ссылка на перевод", id)),
        }
    }
    if !found_table {
        errors.push("SCV-E008: таблица TRANSLATION_INDEX.md отсутствует".to_string());
    }
}
fn collect_markdown(root: &Path) -> Vec<PathBuf> {
    fn visit(dir:&Path,out:&mut Vec<PathBuf>) {
        let entries=match fs::read_dir(dir) { Ok(v)=>v,Err(_)=>return };
        for entry in entries.flatten() {
            let path=entry.path(); let name=path.file_name().and_then(|v|v.to_str()).unwrap_or("");
            if path.is_dir() {
                if name==".git" || name=="target" || name=="node_modules" { continue; }
                visit(&path,out);
            } else if path.extension().and_then(|v|v.to_str())==Some("md") { out.push(path); }
        }
    }
    let mut files=Vec::new(); visit(root,&mut files); files.sort(); files
}
fn heading_slug(heading:&str)->String {
    let mut result=String::new(); let mut pending_dash=false;
    for ch in heading.trim().trim_start_matches('#').trim().to_lowercase().chars() {
        if ch.is_alphanumeric() || ch=='_' || ch=='-' {
            if pending_dash && !result.is_empty() && !result.ends_with('-') { result.push('-'); }
            pending_dash=false; result.push(ch);
        } else if ch.is_whitespace() { pending_dash=true; }
    }
    result
}
fn anchors_for(content:&str)->BTreeSet<String> {
    let mut anchors=BTreeSet::new(); let mut in_fence=false;
    for line in content.lines() {
        let trimmed=line.trim();
        if is_fence(trimmed) {in_fence = !in_fence;continue;}
        if in_fence {continue;}
        if trimmed.starts_with('#') {anchors.insert(heading_slug(trimmed));}
        if let Some(start)=trimmed.find("id=\"") {
            let tail=&trimmed[start+4..]; if let Some(end)=tail.find('"'){anchors.insert(tail[..end].to_string());}
        }
    }
    anchors
}
fn validate_target(root:&Path,file:&Path,target:&str,line_no:usize,errors:&mut Vec<String>) {
    let target=target.trim().trim_matches('<').trim_matches('>');
    if target.is_empty() || target.starts_with("http://") || target.starts_with("https://") ||
       target.starts_with("mailto:") || target.starts_with("tel:") || target.starts_with("data:") || target.starts_with("//") {return;}
    let mut split=target.splitn(2,'#'); let path_part=split.next().unwrap_or("");
    let fragment=split.next().map(decode_path);
    let decoded=decode_path(path_part.split('?').next().unwrap_or(""));
    let parent=file.parent().unwrap_or(root);
    let mut resolved=if decoded.is_empty(){file.to_path_buf()}else{parent.join(decoded)};
    if resolved.is_dir() {
        let readme = resolved.join("README.md");
        let index = resolved.join("index.md");
        if readme.exists() { resolved = readme; }
        else if index.exists() { resolved = index; }
        else if fragment.is_none() { return; }
    }
    if !resolved.exists() {
        errors.push(format!("SCV-E009: битая локальная ссылка {}:{} -> {}",file.strip_prefix(root).unwrap_or(file).display(),line_no,target));return;
    }
    if let Some(anchor)=fragment {
        if !anchor.is_empty() {
            if let Ok(content)=fs::read_to_string(&resolved) {
                if !anchors_for(&content).contains(&anchor) {
                    errors.push(format!("SCV-E009: отсутствует якорь '{}' в ссылке {}:{} -> {}",anchor,file.strip_prefix(root).unwrap_or(file).display(),line_no,target));
                }
            }
        }
    }
}
fn strip_inline_code(line:&str)->String {
    let mut out=String::new();let mut in_code=false;
    for ch in line.chars(){if ch as u32==96{in_code = !in_code;}else if !in_code{out.push(ch);}}
    out
}
fn validate_links(root:&Path,files:&[PathBuf],errors:&mut Vec<String>) {
    for file in files {
        let content=match fs::read_to_string(file){Ok(v)=>v,Err(e)=>{errors.push(format!("SCV-E009: не удалось прочитать {}: {}",file.display(),e));continue;}};
        let mut in_fence=false;
        for (line_no,line) in content.lines().enumerate() {
            let trimmed=line.trim();
            if is_fence(trimmed){in_fence = !in_fence;continue;}
            if in_fence{continue;}
            if let Some(colon)=trimmed.find("]:") {
                if trimmed.starts_with('[') {
                    let target=trimmed[colon+2..].trim().trim_start_matches('<');
                    let target=target.split('>').next().unwrap_or(target);
                    validate_target(root,file,target,line_no+1,errors);continue;
                }
            }
            let visible=strip_inline_code(line);let mut rest=visible.as_str();
            while let Some(start)=rest.find("](") {
                let after=&rest[start+2..];let end=match after.find(')'){Some(v)=>v,None=>break};
                let target=after[..end].split_whitespace().next().unwrap_or("");
                validate_target(root,file,target,line_no+1,errors);rest=&after[end+1..];
            }
        }
    }
}
fn run(root:&Path)->Result<usize,Vec<String>> {
    let mut errors=Vec::new();
    let index=fs::read_to_string(root.join("DOCUMENT_INDEX.md")).map_err(|e|vec![format!("SCV-E001: не удалось прочитать DOCUMENT_INDEX.md: {}",e)])?;
    let registry=fs::read_to_string(root.join("SC_ID_REGISTRY.md")).map_err(|e|vec![format!("SCV-E007: не удалось прочитать SC_ID_REGISTRY.md: {}",e)])?;
    let translations=fs::read_to_string(root.join("TRANSLATION_INDEX.md")).map_err(|e|vec![format!("SCV-E008: не удалось прочитать TRANSLATION_INDEX.md: {}",e)])?;
    let entries=match parse_index(&index){Ok(v)=>v,Err(mut e)=>{errors.append(&mut e);Vec::new()}};
    let mut ids=BTreeSet::new();let mut indexed_paths=BTreeSet::new();
    for entry in &entries {
        if !INDEX_STATUSES.contains(&entry.status.as_str()){errors.push(format!("SCV-E002: {} имеет неизвестный статус '{}'",entry.id,entry.status));}
        if !ids.insert(entry.id.clone()){errors.push(format!("SCV-E004: повтор идентификатора в DOCUMENT_INDEX.md: {}",entry.id));}
        if !indexed_paths.insert(entry.path.clone()){errors.push(format!("SCV-E004: повтор пути в DOCUMENT_INDEX.md: {}",entry.path));}
        let path=root.join(&entry.path);
        let content=match fs::read_to_string(&path){Ok(v)=>v,Err(e)=>{errors.push(format!("SCV-E003: индексированный файл {} недоступен: {}",entry.path,e));continue;}};
        let (metadata,meta_errors)=parse_metadata(&content);
        errors.extend(meta_errors.into_iter().map(|e|format!("{} ({})",e,entry.path)));
        if metadata.get("id").map(String::as_str)!=Some(entry.id.as_str()){errors.push(format!("SCV-E005: {}: ID заголовочных метаданных не совпадает с индексом",entry.path));}
        if metadata.get("status").map(String::as_str)!=Some(entry.status.as_str()){errors.push(format!("SCV-E005: {}: статус заголовочных метаданных не совпадает с индексом",entry.path));}
        if metadata.get("version").map(String::as_str)!=Some(entry.version.as_str()){errors.push(format!("SCV-E005: {}: версия заголовочных метаданных не совпадает с индексом",entry.path));}
        if !has_required_heading(&content){errors.push(format!("SCV-E006: {}: отсутствует обязательный заголовок раздела «ЧЕМ НЕ ЯВЛЯЕТСЯ»",entry.path));}
    }
    let mut disk_ids=BTreeSet::new();
    for path in collect_markdown(&root.join("docs")) {
        let name=path.file_name().and_then(|v|v.to_str()).unwrap_or("");
        if !name.starts_with("SC-"){continue;}
        let content=match fs::read_to_string(&path){Ok(v)=>v,Err(e)=>{errors.push(format!("SCV-E007: не удалось прочитать {}: {}",path.display(),e));continue;}};
        let (metadata,meta_errors)=parse_metadata(&content);errors.extend(meta_errors);
        match metadata.get("id") {
            Some(id)=>{
                if !disk_ids.insert(id.clone()){errors.push(format!("SCV-E007: повтор ID среди файлов docs/: {}",id));}
                if !ids.contains(id){errors.push(format!("SCV-E007: документ {} с ID {} отсутствует в DOCUMENT_INDEX.md",path.strip_prefix(root).unwrap_or(&path).display(),id));}
            },
            None=>errors.push(format!("SCV-E007: документ {} не содержит ID в заголовочных метаданных",path.display()))
        }
    }
    validate_registry(&registry,&ids,&mut errors);
    validate_translations(&translations,root,&mut errors);
    validate_links(root,&collect_markdown(root),&mut errors);
    if errors.is_empty(){println!("PASS: {} документов; статусы, реестр ID, переводы и локальные ссылки проверены.",entries.len());Ok(entries.len())}
    else{Err(errors)}
}
fn main(){
    let root=env::args().nth(1).unwrap_or_else(||".".to_string());
    match run(Path::new(&root)){Ok(_)=>{},Err(errors)=>{for e in &errors{eprintln!("{}",e);}eprintln!("Всего ошибок: {}",errors.len());std::process::exit(1);}}
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize,Ordering};
    static NEXT:AtomicUsize=AtomicUsize::new(0);
    fn fixture()->PathBuf {
        let root=env::temp_dir().join(format!("sc-validator-{}-{}",std::process::id(),NEXT.fetch_add(1,Ordering::Relaxed)));
        fs::create_dir_all(root.join("docs")).unwrap();
        fs::write(root.join("DOCUMENT_INDEX.md"),"# Index\n\n| Идентификатор | Название | Тип | Категория | Статус | Версия | Файл |\n|---|---|---|---|---|---|---|\n| SC-001 | One | Canon | Core | CANONICAL | 1.0.0 | [SC-001](docs/SC-001.md) |\n").unwrap();
        fs::write(root.join("SC_ID_REGISTRY.md"),"# Registry\n\n| Идентификатор | Статус | Основание | Дата обнаружения | Источник | Условие закрытия |\n|---|---|---|---|---|---|\n| SC-001 | ACTIVE | Fixture | — | — | — |\n").unwrap();
        fs::write(root.join("TRANSLATION_INDEX.md"),"# Translations\n\n| Идентификатор | Версия оригинала | SHA исходного снимка | Язык | Версия перевода | Статус | Ссылка |\n|---|---|---|---|---|---|---|\n| — | — | — | — | — | НЕТ ЗАРЕГИСТРИРОВАННЫХ ПЕРЕВОДОВ | — |\n").unwrap();
        fs::write(root.join("docs/SC-001.md"),"# SC-001\n\n**Идентификатор документа:** SC-001\n**Статус:** CANONICAL\n**Версия:** 1.0.0\n\n---\n\n## ЧЕМ НЕ ЯВЛЯЕТСЯ\n\nText.\n").unwrap();root
    }
    fn cleanup(root:&Path){let _=fs::remove_dir_all(root);}
    fn assert_code(result:Result<usize,Vec<String>>,code:&str){
        let errors=result.expect_err("fixture должен завершиться FAIL");
        assert!(errors.iter().any(|e|e.contains(code)),"ожидался код {}, ошибки: {:?}",code,errors);
    }
    #[test]fn rejects_malformed_index_row(){let r=fixture();fs::write(r.join("DOCUMENT_INDEX.md"),"| Идентификатор | Название |\n|---|---|\n| SC-001 | broken |\n").unwrap();assert_code(run(&r),"SCV-E001");cleanup(&r);}
    #[test]fn rejects_empty_index(){let r=fixture();fs::write(r.join("DOCUMENT_INDEX.md"),"| Идентификатор | Название | Тип | Категория | Статус | Версия | Файл |\n|---|---|---|---|---|---|---|\n").unwrap();assert_code(run(&r),"SCV-E001");cleanup(&r);}
    #[test]fn rejects_unknown_index_status(){let r=fixture();let s=fs::read_to_string(r.join("DOCUMENT_INDEX.md")).unwrap().replace("CANONICAL","CANONICAAL");fs::write(r.join("DOCUMENT_INDEX.md"),s).unwrap();assert_code(run(&r),"SCV-E002");cleanup(&r);}
    #[test]fn rejects_duplicate_index_id(){let r=fixture();let mut s=fs::read_to_string(r.join("DOCUMENT_INDEX.md")).unwrap();s.push_str("| SC-001 | Duplicate | Canon | Core | CANONICAL | 1.0.0 | [duplicate](docs/SC-001.md) |\n");fs::write(r.join("DOCUMENT_INDEX.md"),s).unwrap();assert_code(run(&r),"SCV-E004");cleanup(&r);}
    #[test]fn rejects_missing_indexed_file_for_proposal(){let r=fixture();let s=fs::read_to_string(r.join("DOCUMENT_INDEX.md")).unwrap().replace("CANONICAL | 1.0.0 | [SC-001](docs/SC-001.md)","PROPOSAL | 0.2.0 | [SC-001](docs/missing.md)");fs::write(r.join("DOCUMENT_INDEX.md"),s).unwrap();assert_code(run(&r),"SCV-E003");cleanup(&r);}
    #[test]fn rejects_document_not_registered_in_index(){let r=fixture();fs::write(r.join("docs/SC-002.md"),"# SC-002\n\n**Идентификатор документа:** SC-002\n**Статус:** CANONICAL\n**Версия:** 1.0.0\n\n## ЧЕМ НЕ ЯВЛЯЕТСЯ\n").unwrap();assert_code(run(&r),"SCV-E007");cleanup(&r);}
    #[test]fn rejects_missing_required_section(){let r=fixture();fs::write(r.join("docs/SC-001.md"),"# SC-001\n\n**Идентификатор документа:** SC-001\n**Статус:** CANONICAL\n**Версия:** 1.0.0\n\nВ тексте упоминается ЧЕМ НЕ ЯВЛЯЕТСЯ, но отдельного заголовка нет.\n\n## Назначение\n").unwrap();assert_code(run(&r),"SCV-E006");cleanup(&r);}
    #[test]fn rejects_broken_local_link(){let r=fixture();fs::write(r.join("README.md"),"[missing](not-found.md)\n").unwrap();assert_code(run(&r),"SCV-E009");cleanup(&r);}
    #[test]fn rejects_translation_without_source_sha(){let r=fixture();fs::write(r.join("TRANSLATION_INDEX.md"),"| Идентификатор | Версия оригинала | SHA исходного снимка | Язык | Версия перевода | Статус | Ссылка |\n|---|---|---|---|---|---|---|\n| SC-001 | 1.0.0 | — | en | 1.0.0 | CURRENT | [translation](translation.md) |\n").unwrap();fs::write(r.join("translation.md"),"translation").unwrap();assert_code(run(&r),"SCV-E008");cleanup(&r);}
    #[test]fn rejects_duplicate_metadata(){let r=fixture();let mut s=fs::read_to_string(r.join("docs/SC-001.md")).unwrap();s.push_str("\n**Версия:** 9.9.9\n");fs::write(r.join("docs/SC-001.md"),s).unwrap();assert_code(run(&r),"SCV-E005");cleanup(&r);}
    #[test]fn rejects_unknown_registry_status(){let r=fixture();let s=fs::read_to_string(r.join("SC_ID_REGISTRY.md")).unwrap().replace("ACTIVE","ACTIVEE");fs::write(r.join("SC_ID_REGISTRY.md"),s).unwrap();assert_code(run(&r),"SCV-E007");cleanup(&r);}
    #[test]fn rejects_broken_anchor(){let r=fixture();fs::write(r.join("README.md"),"[anchor](docs/SC-001.md#missing-anchor)\n").unwrap();assert_code(run(&r),"SCV-E009");cleanup(&r);}
    #[test]fn checks_reference_link_definitions(){let r=fixture();fs::write(r.join("README.md"),"[source]: missing-reference.md\n\n[use][source]\n").unwrap();assert_code(run(&r),"SCV-E009");cleanup(&r);}
    #[test]fn rejects_broken_link_under_memory_tree(){let r=fixture();fs::create_dir_all(r.join("MEMORY/nested")).unwrap();fs::write(r.join("MEMORY/nested/state.md"),"[bad](missing.md)\n").unwrap();assert_code(run(&r),"SCV-E009");cleanup(&r);}
    #[test]fn rejects_unknown_translation_status(){let r=fixture();let sha="0123456789abcdef0123456789abcdef01234567";let content=format!("| Идентификатор | Версия русского оригинала | SHA исходного снимка | Язык перевода | Версия перевода | Статус | Ссылка |\n|---|---|---|---|---|---|---|\n| SC-001 | 1.0.0 | {} | en | 1.0.0 | UNKNOWN | [translation](translation.md) |\n",sha);fs::write(r.join("TRANSLATION_INDEX.md"),content).unwrap();fs::write(r.join("translation.md"),"translation").unwrap();assert_code(run(&r),"SCV-E008");cleanup(&r);}
    #[test]fn parses_percent_encoded_paths(){let parsed=parse_index("| Идентификатор | Название | Тип | Категория | Статус | Версия | Файл |\n|---|---|---|---|---|---|---|\n| SC-004 | Template | Canon | Core | CANONICAL | 1.0.0 | [SC-004](docs/SC-004_DOCUMENT%20TEMPLATE.md) |").unwrap();assert_eq!(parsed[0].path,"docs/SC-004_DOCUMENT TEMPLATE.md");}
    #[test]fn ignores_links_inside_code(){let r=fixture();fs::write(r.join("README.md"),"Directory: [docs](docs/)\nCode: \x60[bad](missing-inline.md)\x60\n\n~~~md\n[bad](missing-fenced.md)\n~~~\n").unwrap();assert!(run(&r).is_ok());cleanup(&r);}
}
