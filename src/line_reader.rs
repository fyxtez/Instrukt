use std::{
    io,
    sync::mpsc::{self, Receiver},
    time::Duration,
};

// Example Usage:
// let rx = spawn_stdin_reader();
// for line in rx {
//     println!("Received: {}", line);
// }
pub fn spawn_stdin_reader() -> Receiver<String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        loop {
            let mut buf = String::new();
            match io::stdin().read_line(&mut buf) {
                Ok(0) => break, // EOF
                Ok(_) => {
                    if tx.send(buf.trim().to_string()).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
    rx
}

/// Blocks until the next line of input arrives from the reader thread.
pub fn read_line(rx: &Receiver<String>) -> Option<String> {
    rx.recv().ok()
}

/// Waits for a line with a timeout. Returns None if doesnt recieve anything during the timeout or the actual text receivedW.
pub fn read_line_timeout(rx: &Receiver<String>, timeout: Duration) -> Option<String> {
    rx.recv_timeout(timeout).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn read_line_receives_message() {
        let (tx, rx) = mpsc::channel();

        tx.send("hello".into()).unwrap();

        let result = read_line(&rx);
        assert_eq!(result, Some("hello".into()));
    }

    #[test]
    fn read_line_returns_none_when_disconnected() {
        let (_tx, rx) = mpsc::channel::<String>();

        // Drop sender immediately
        drop(_tx);

        let result = read_line(&rx);
        assert_eq!(result, None);
    }

    #[test]
    fn read_line_timeout_receives_message() {
        let (tx, rx) = mpsc::channel();

        tx.send("hi".into()).unwrap();

        let result = read_line_timeout(&rx, Duration::from_millis(100));
        assert_eq!(result, Some("hi".into()));
    }

    #[test]
    fn read_line_timeout_returns_none_on_timeout() {
        let (_tx, rx) = mpsc::channel::<String>();

        let result = read_line_timeout(&rx, Duration::from_millis(50));
        assert_eq!(result, None);
    }

    #[test]
    fn read_line_timeout_returns_none_when_disconnected() {
        let (tx, rx) = mpsc::channel::<String>();
        drop(tx);

        let result = read_line_timeout(&rx, Duration::from_millis(50));
        assert_eq!(result, None);
    }
}
