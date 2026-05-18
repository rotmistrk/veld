//! PtySession integration tests.

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use crate::session::PtySession;

    #[test]
    fn spawn_echo_hello() {
        let cwd = std::env::current_dir().unwrap_or_else(|_| "/tmp".into());
        let session = PtySession::spawn("echo", &["hello"], &cwd, 80, 24).expect("spawn");
        let deadline = Instant::now() + Duration::from_secs(3);
        let mut output = Vec::new();
        while Instant::now() < deadline {
            if let Some(data) = session.poll() {
                output.extend(data);
                if String::from_utf8_lossy(&output).contains("hello") {
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let text = String::from_utf8_lossy(&output);
        assert!(text.contains("hello"), "expected 'hello': {:?}", text);
    }

    #[test]
    fn resize_does_not_panic() {
        let cwd = std::env::current_dir().unwrap_or_else(|_| "/tmp".into());
        let session = PtySession::spawn("cat", &[], &cwd, 80, 24).expect("spawn");
        session.resize(120, 40);
        session.resize(40, 10);
    }
}
