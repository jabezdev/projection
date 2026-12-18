pub struct Form {
    boundary: String,
    body: Vec<u8>,
}

impl Form {
    pub fn new(boundary: &str) -> Self {
        Self { boundary: boundary.into(), body: Vec::new() }
    }

    pub fn text(mut self, name: &str, value: &str) -> Self {
        let head = format!("--{}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n", self.boundary);
        self.body.extend_from_slice(head.as_bytes());
        self
    }

    pub fn file(mut self, name: &str, filename: &str, kind: &str, bytes: &[u8]) -> Self {
        let head = format!("--{}\r\nContent-Disposition: form-data; name=\"{name}\"; filename=\"{filename}\"\r\nContent-Type: {kind}\r\n\r\n", self.boundary);
        self.body.extend_from_slice(head.as_bytes());
        self.body.extend_from_slice(bytes);
        self.body.extend_from_slice(b"\r\n");
        self
    }

    pub fn content_type(&self) -> String {
        format!("multipart/form-data; boundary={}", self.boundary)
    }

    pub fn finish(mut self) -> Vec<u8> {
        self.body.extend_from_slice(format!("--{}--\r\n", self.boundary).as_bytes());
        self.body
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_and_files_are_separated_by_the_boundary() {
        let form = Form::new("b").text("model", "base").file("file", "a.wav", "audio/wav", &[1, 2, 3]);
        assert_eq!(form.content_type(), "multipart/form-data; boundary=b");
        let body = form.finish();
        let text = String::from_utf8_lossy(&body);
        assert!(text.starts_with("--b\r\nContent-Disposition: form-data; name=\"model\"\r\n\r\nbase\r\n--b\r\n"));
        assert!(text.contains("filename=\"a.wav\"\r\nContent-Type: audio/wav\r\n\r\n"));
        assert!(text.ends_with("\r\n--b--\r\n"));
    }
}
