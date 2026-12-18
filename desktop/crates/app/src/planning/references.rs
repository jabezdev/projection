pub fn canonical(input: &str) -> Option<String> {
    let spans = bible::parse_reference(input.trim()).ok()?;
    Some(bible::format_reference(&spans, "en"))
}
