#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Engine {
    pub model: String,
    pub effort: Option<String>,
}

impl Engine {
    pub fn label(&self) -> String {
        let model = model_name(&self.model);
        match self.effort.as_deref().filter(|effort| !effort.is_empty()) {
            Some(effort) => format!("{model} - {}", effort_name(effort)),
            None => model,
        }
    }
}

fn model_name(id: &str) -> String {
    if let Some(rest) = id.strip_prefix("claude-") {
        return claude_name(rest);
    }
    if let Some(rest) = id.strip_prefix("gpt-") {
        let words: Vec<String> = rest.split('-').map(capitalized).collect();
        return format!("GPT-{}", words.join(" "));
    }
    id.to_owned()
}

fn claude_name(rest: &str) -> String {
    let mut name = String::new();
    let mut after_number = false;
    for part in rest.split('-').filter(|part| !is_date(part)) {
        let number = part.starts_with(|first: char| first.is_ascii_digit());
        if !name.is_empty() {
            name.push(match number && after_number {
                true => '.',
                false => ' ',
            });
        }
        name.push_str(&capitalized(part));
        after_number = number;
    }
    name
}

fn is_date(part: &str) -> bool {
    part.len() == 8 && part.bytes().all(|byte| byte.is_ascii_digit())
}

fn effort_name(effort: &str) -> String {
    match effort {
        "xhigh" => "XHigh".to_owned(),
        other => capitalized(other),
    }
}

fn capitalized(word: &str) -> String {
    let mut characters = word.chars();
    characters
        .next()
        .map(|first| first.to_uppercase().chain(characters).collect())
        .unwrap_or_default()
}
