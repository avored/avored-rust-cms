/// Converts a human-readable string into a snake_case identifier.
///
/// Examples:
/// - "Blog Post" → "blog_post"
/// - "My Entity!" → "my_entity"
/// - "__leading__" → "leading"
pub fn to_identifier(input: &str) -> String {
    let mut result = String::new();
    let mut prev_underscore = false;

    for ch in input.to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            result.push(ch);
            prev_underscore = false;
        } else if !prev_underscore && !result.is_empty() {
            result.push('_');
            prev_underscore = true;
        }
    }

    if result.ends_with('_') {
        result.pop();
    }

    result
}
