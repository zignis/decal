//! Converts doc comments of types into plain text.

pub(crate) fn plain_text(comment: &str) -> String {
    with_json_names(&without_links(&unwrap_lines(comment)))
}

/// Returns a line for every paragraph and list item.
fn unwrap_lines(comment: &str) -> String {
    let mut lines: Vec<String> = Vec::new();

    for paragraph in comment.split("\n\n") {
        // headings, URLs and link targets are not plain text
        if paragraph.starts_with(['#', '<', '[']) {
            continue;
        }

        for (idx, line) in paragraph.lines().enumerate() {
            match lines.last_mut() {
                Some(last) if idx > 0 && !line.starts_with("- ") => {
                    last.push(' ');
                    last.push_str(line);
                }
                _ => lines.push(line.to_string()),
            }
        }
    }

    lines.join("\n")
}

/// Keeps only the text of links.
fn without_links(text: &str) -> String {
    let mut text = text.to_string();

    while let Some((before, link)) = text.split_once("](")
        && let Some((_, after)) = link.split_once(')')
    {
        text = format!("{before}]{after}");
    }

    text.replace("[`", "`").replace("`]", "`")
}

/// Replaces the names of types and enum values with their names in JSON.
fn with_json_names(text: &str) -> String {
    let mut result = Vec::new();

    for (idx, part) in text.split('`').enumerate() {
        // every second part is code
        if idx % 2 == 1 && part.starts_with(|first: char| first.is_ascii_uppercase()) {
            result.push(snake_case(part));
        } else {
            result.push(part.to_string());
        }
    }

    result.join("`")
}

fn snake_case(name: &str) -> String {
    let mut result = String::new();

    for character in name.chars() {
        if character.is_ascii_uppercase() && !result.is_empty() {
            result.push('_');
        }

        result.push(character.to_ascii_lowercase());
    }

    result
}
