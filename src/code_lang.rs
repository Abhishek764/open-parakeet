//! Code-language switcher. When an answer contains a real (non-SQL) code block,
//! the overlay offers Py / C++ / Java / JS buttons that re-write the same answer
//! with its code in that language.

/// (canonical id, button label)
pub const LANGUAGES: &[(&str, &str)] = &[("python", "Py"), ("cpp", "C++"), ("java", "Java"), ("javascript", "JS")];

/// Fence tags that count as real programming code
const PROGRAMMING_FENCES: &[&str] = &[
    "cc", "python3", "rs", "go", "java", "cs", "typescript", "csharp", "py", "cpp", "c#", "swift", "node", "js",
    "golang", "ruby", "nodejs", "scala", "kt", "c++", "python", "javascript", "rb", "cxx", "kotlin", "ts", "c",
    "rust", "php",
];
/// Never offered for these
const EXCLUDED_FENCES: &[&str] = &["sql"];

/// Tag -> canonical id
fn canonical(tag: &str) -> Option<&'static str> {
    match tag.trim().to_lowercase().as_str() {
        "python" | "py" | "python3" => Some("python"),
        "cpp" | "c++" | "cxx" | "cc" => Some("cpp"),
        "java" => Some("java"),
        "javascript" | "js" | "node" | "nodejs" => Some("javascript"),
        _ => None,
    }
}

/// Language tags of every ``` / ~~~ fence opening, lower-cased
/// (a fence line is optional spaces, ``` or ~~~, then an optional tag).
fn fence_langs(answer: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut open = false;
    for line in answer.lines() {
        let t = line.trim_start_matches([' ', '\t']);
        let rest = t.strip_prefix("```").or_else(|| t.strip_prefix("~~~"));
        if let Some(rest) = rest {
            if !open {
                let tag: String = rest
                    .trim_start_matches([' ', '\t'])
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || "_+#.-".contains(*c))
                    .collect();
                out.push(tag.to_lowercase());
            }
            open = !open;
        }
    }
    out
}

/// True for any non-empty, non-SQL fence
/// whose tag is a programming language.
pub fn has_switchable_code(answer: &str) -> bool {
    fence_langs(answer)
        .iter()
        .any(|l| !l.is_empty() && !EXCLUDED_FENCES.contains(&l.as_str()) && PROGRAMMING_FENCES.contains(&l.as_str()))
}

/// The first fence that maps to one of the four.
pub fn base_lang(answer: &str) -> Option<&'static str> {
    fence_langs(answer).iter().find_map(|l| canonical(l))
}

pub fn display_name(canon: &str) -> &'static str {
    match canon {
        "python" => "Python",
        "cpp" => "C++",
        "java" => "Java",
        _ => "JavaScript",
    }
}

/// Prompt asking the AI to rewrite an answer's code in another language.
pub fn translation_prompt(base_answer: &str, target: &str) -> String {
    let lang = display_name(target);
    format!(
        "This is the answer you gave earlier:\n\n{base_answer}\n\n\
Answer the SAME question again, but write ALL of the code in {lang}. \
Keep the same section headings and the same explanation structure. \
Put a comment on every line of code saying what it does. \
Only use {lang} for code - no code in any other language."
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects() {
        assert!(has_switchable_code("x\n```python\nprint(1)\n```"));
        assert!(!has_switchable_code("```sql\nselect 1\n```"));
        assert!(!has_switchable_code("```\nplain\n```"));
        assert_eq!(base_lang("```rust\nfn\n```\n```js\nx\n```"), Some("javascript"));
    }
}
