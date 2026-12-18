#[derive(Debug, Clone, PartialEq)]
pub struct Utterance {
    pub program: String,
    pub args: Vec<String>,
    pub input: String,
}

fn quote(text: &str) -> String {
    text.replace('\'', "''")
}

pub fn windows(text: &str, voice: &str, rate: i32) -> Utterance {
    let mut script = String::from("Add-Type -AssemblyName System.Speech; $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; ");
    script.push_str(&format!("$s.Rate = {}; ", rate.clamp(-10, 10)));
    if !voice.trim().is_empty() {
        script.push_str(&format!("try {{ $s.SelectVoice('{}') }} catch {{}}; ", quote(voice.trim())));
    }
    script.push_str("$s.Speak([Console]::In.ReadToEnd())");
    Utterance { program: "powershell.exe".into(), args: vec!["-NoProfile".into(), "-NonInteractive".into(), "-Command".into(), script], input: text.into() }
}

pub fn linux(text: &str, voice: &str, rate: i32) -> Utterance {
    let words_per_minute = (175.0 * 1.1f64.powi(rate.clamp(-10, 10))).round() as i32;
    let mut args = vec!["-s".to_string(), words_per_minute.to_string()];
    if !voice.trim().is_empty() {
        args.push("-v".into());
        args.push(voice.trim().chars().filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '+')).collect());
    }
    args.push("--stdin".into());
    Utterance { program: "espeak-ng".into(), args, input: text.into() }
}

pub fn announcement(text: &str) -> String {
    let flat: Vec<&str> = text.split_whitespace().collect();
    flat.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_speech_reads_the_words_from_input_not_from_the_script() {
        let u = windows("Welcome'; Remove-Item *", "Microsoft Zira Desktop", 2);
        assert_eq!(u.program, "powershell.exe");
        assert_eq!(u.input, "Welcome'; Remove-Item *");
        let script = u.args.last().unwrap();
        assert!(!script.contains("Remove-Item") && script.contains("$s.Rate = 2") && script.contains("SelectVoice('Microsoft Zira Desktop')"));
    }

    #[test]
    fn voice_names_cannot_break_out_of_the_script() {
        let u = windows("hi", "x'); Remove-Item * #", 0);
        assert!(u.args.last().unwrap().contains("SelectVoice('x''); Remove-Item * #')"));
        let l = linux("hi", "en-us; rm -rf /", 100);
        assert_eq!(l.args, ["-s", "454", "-v", "en-usrm-rf", "--stdin"].map(String::from));
    }

    #[test]
    fn announcements_are_flattened_to_one_breath() {
        assert_eq!(announcement("Welcome\n\n  to   church "), "Welcome to church");
    }
}
