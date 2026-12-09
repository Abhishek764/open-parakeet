//! Reads the text out of a resume or job-description file (PDF, DOCX, TXT, MD),
//! entirely on this computer.

use std::io::Read;
use std::path::Path;

/// Largest file accepted.
pub const MAX_FILE_BYTES: u64 = 10 * 1024 * 1024;
/// Most characters kept, so one long file cannot crowd out the question.
pub const MAX_TEXT_CHARS: usize = 20_000;

pub fn extract_text(path: &Path) -> Result<String, String> {
    let meta = std::fs::metadata(path).map_err(|_| "Could not read this file".to_string())?;
    if meta.len() > MAX_FILE_BYTES {
        return Err(format!(
            "File is too large (max {} MB)",
            MAX_FILE_BYTES / (1024 * 1024)
        ));
    }
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let text = match ext.as_str() {
        "pdf" => pdf_text(path)?,
        "docx" => docx_text(path)?,
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" => {
            return Err("Images are not supported here".into())
        }
        _ => std::fs::read_to_string(path).map_err(|_| "Could not read this file".to_string())?,
    };
    let cleaned = tidy(&text);
    if cleaned.trim().is_empty() {
        return Err("No text found in this file".into());
    }
    Ok(cleaned.chars().take(MAX_TEXT_CHARS).collect())
}

fn pdf_text(path: &Path) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|_| "Could not read this file".to_string())?;
    // pdf-extract can panic on unusual PDFs; keep that from taking the app down.
    std::panic::catch_unwind(|| pdf_extract::extract_text_from_mem(&bytes))
        .map_err(|_| "Could not read this PDF".to_string())?
        .map_err(|_| "Could not read this PDF".to_string())
}

fn docx_text(path: &Path) -> Result<String, String> {
    let f = std::fs::File::open(path).map_err(|_| "Could not read this file".to_string())?;
    let mut zip = zip::ZipArchive::new(f).map_err(|_| "This is not a valid DOCX file".to_string())?;
    let mut xml = String::new();
    zip.by_name("word/document.xml")
        .map_err(|_| "This is not a valid DOCX file".to_string())?
        .take(50 * 1024 * 1024)
        .read_to_string(&mut xml)
        .map_err(|_| "Could not read this file".to_string())?;
    Ok(docx_xml_to_text(&xml))
}

/// Paragraphs and line breaks become newlines, tabs stay tabs, other tags vanish.
fn docx_xml_to_text(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len() / 4);
    let mut rest = xml;
    while let Some(lt) = rest.find('<') {
        out.push_str(&unescape(&rest[..lt]));
        let Some(gt) = rest[lt..].find('>') else { break };
        let tag = &rest[lt + 1..lt + gt];
        if tag.starts_with("/w:p") && !tag.starts_with("/w:pPr") {
            out.push('\n');
        } else if tag.starts_with("w:br") || tag.starts_with("w:cr") {
            out.push('\n');
        } else if tag.starts_with("w:tab") && !tag.starts_with("w:tabs") {
            out.push('\t');
        }
        rest = &rest[lt + gt + 1..];
    }
    out
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn tidy(s: &str) -> String {
    let mut out = String::new();
    let mut blank = 0;
    for line in s.lines() {
        let l = line.trim_end();
        if l.trim().is_empty() {
            blank += 1;
            if blank > 1 {
                continue;
            }
        } else {
            blank = 0;
        }
        out.push_str(l);
        out.push('\n');
    }
    out
}

/// Everything the AI should know about this interview, in one block.
pub fn interview_context(resume: &str, company: &str, job: &str) -> String {
    let mut s = String::new();
    if !resume.trim().is_empty() {
        s.push_str("=== CANDIDATE RESUME ===\n");
        s.push_str(resume.trim());
        s.push_str("\n\n");
    }
    if !company.trim().is_empty() {
        s.push_str("=== COMPANY ===\n");
        s.push_str(company.trim());
        s.push_str("\n\n");
    }
    if !job.trim().is_empty() {
        s.push_str("=== JOB DESCRIPTION ===\n");
        s.push_str(job.trim());
        s.push_str("\n\n");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn docx_paragraphs() {
        let xml = "<w:body><w:p><w:r><w:t>Hello &amp; hi</w:t></w:r></w:p><w:p><w:r><w:t>Two</w:t><w:tab/><w:t>x</w:t></w:r></w:p></w:body>";
        assert_eq!(docx_xml_to_text(xml), "Hello & hi\nTwo\tx\n");
    }
}
