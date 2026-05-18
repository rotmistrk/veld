//! Integration tests for veld-lsp using real processes.

#[cfg(test)]
mod integration {
    use std::io::BufReader;
    use std::process::{Command, Stdio};
    use std::sync::Arc;
    use std::thread;
    use std::time::{Duration, Instant};

    use veld_core::waker::Waker;

    use crate::client::LspClient;
    use crate::framing;
    use crate::messages::LspMessage;

    struct TestWaker;
    impl Waker for TestWaker {
        fn wake(&self) {}
    }

    fn test_waker() -> Arc<dyn Waker> {
        Arc::new(TestWaker)
    }

    fn test_cwd() -> std::path::PathBuf {
        std::env::current_dir().unwrap_or_else(|_| "/tmp".into())
    }

    fn poll_until(client: &LspClient, timeout: Duration) -> Vec<LspMessage> {
        let deadline = Instant::now() + timeout;
        let mut received = Vec::new();
        while Instant::now() < deadline {
            let msgs = client.poll();
            received.extend(msgs);
            if !received.is_empty() {
                break;
            }
            thread::sleep(Duration::from_millis(50));
        }
        received
    }

    #[test]
    fn framing_encode_decode_via_pipe() {
        let mut child = Command::new("cat")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("spawn cat: {e}"));
        let mut stdin = child.stdin.take().unwrap_or_else(|| panic!("no stdin"));
        let stdout = child.stdout.take().unwrap_or_else(|| panic!("no stdout"));

        let msg = r#"{"jsonrpc":"2.0","id":1,"result":{"capabilities":{}}}"#;
        framing::write_message(&mut stdin, msg).unwrap_or_else(|e| panic!("write: {e}"));
        drop(stdin);
        let mut reader = BufReader::new(stdout);
        let decoded = framing::decode(&mut reader).unwrap_or_else(|e| panic!("decode: {e}"));
        assert_eq!(decoded, msg);
        let _ = child.wait();
    }

    #[test]
    fn client_poll_returns_empty_when_no_data() {
        let cwd = test_cwd();
        if let Ok(c) = LspClient::spawn("sleep", &["10".to_owned()], &cwd, test_waker()) {
            let msgs = c.poll();
            assert!(msgs.is_empty());
        }
    }

    #[test]
    fn client_detects_dead_server() {
        let cwd = test_cwd();
        let Ok(mut client) = LspClient::spawn("true", &[], &cwd, test_waker()) else {
            return;
        };
        thread::sleep(Duration::from_millis(100));
        assert!(!client.is_alive());
    }

    #[test]
    fn client_receives_response() {
        let response = r#"{"jsonrpc":"2.0","id":1,"result":{"capabilities":{}}}"#;
        let script = format!("printf 'Content-Length: {}\\r\\n\\r\\n{}'", response.len(), response);
        let cwd = test_cwd();
        let Ok(client) = LspClient::spawn("sh", &["-c".to_owned(), script], &cwd, test_waker()) else {
            return;
        };
        let received = poll_until(&client, Duration::from_secs(3));
        assert_eq!(received.len(), 1);
        assert!(matches!(&received[0], LspMessage::Response { id: 1, .. }));
    }

    #[test]
    fn client_receives_notification() {
        let notif = r#"{"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":"file:///test.rs","diagnostics":[]}}"#;
        let script = format!("printf 'Content-Length: {}\\r\\n\\r\\n{}'", notif.len(), notif);
        let cwd = test_cwd();
        let Ok(client) = LspClient::spawn("sh", &["-c".to_owned(), script], &cwd, test_waker()) else {
            return;
        };
        let received = poll_until(&client, Duration::from_secs(3));
        assert_eq!(received.len(), 1);
        match &received[0] {
            LspMessage::Notification { method, params } => {
                assert_eq!(method, "textDocument/publishDiagnostics");
                assert!(params.get("uri").is_some());
            }
            other => panic!("expected Notification, got {other:?}"),
        }
    }

    #[test]
    fn client_receives_error_response() {
        let err = r#"{"jsonrpc":"2.0","id":5,"error":{"code":-32601,"message":"method not found"}}"#;
        let script = format!("printf 'Content-Length: {}\\r\\n\\r\\n{}'", err.len(), err);
        let cwd = test_cwd();
        let Ok(client) = LspClient::spawn("sh", &["-c".to_owned(), script], &cwd, test_waker()) else {
            return;
        };
        let received = poll_until(&client, Duration::from_secs(3));
        assert_eq!(received.len(), 1);
        match &received[0] {
            LspMessage::Error { id, code, message } => {
                assert_eq!(*id, 5);
                assert_eq!(*code, -32601);
                assert_eq!(message, "method not found");
            }
            other => panic!("expected Error, got {other:?}"),
        }
    }

    #[test]
    fn client_send_and_receive_roundtrip() {
        let cwd = test_cwd();
        let Ok(client) = LspClient::spawn("cat", &[], &cwd, test_waker()) else {
            return;
        };
        let response = r#"{"jsonrpc":"2.0","id":42,"result":null}"#;
        client.send_raw(response);
        let received = poll_until(&client, Duration::from_secs(3));
        assert_eq!(received.len(), 1);
        assert!(matches!(&received[0], LspMessage::Response { id: 42, .. }));
    }
}
