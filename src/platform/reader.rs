use std::{
    io::{BufRead, BufReader},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread::{self, JoinHandle},
};

pub struct Reader {
    child: Child,
    receiver: Receiver<String>,
    thread: Option<JoinHandle<()>>,
}

impl Reader {
    pub fn start(
        command: &str,
        args: &[&str],
    ) -> Result<Self, String> {
        let mut child = Command::new(command)
            .args(args)
            .env("LC_ALL", "C")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("{}: {}", command, e))?;

        let stdout = child.stdout.take()
            .ok_or("Missing process output")?;

        let (tx, rx) = mpsc::channel();

        let handle = thread::spawn(move || {
            let reader = BufReader::new(stdout);

            for line in reader.lines().map_while(Result::ok) {
                if tx.send(line).is_err() {
                    break;
                }
            }
        });

        Ok(Self {
            child,
            receiver: rx,
            thread: Some(handle),
        })
    }

    pub fn read(&mut self) -> Result<Vec<String>, String> {
        let lines: Vec<_> =
            self.receiver.try_iter().collect();

        if lines.is_empty() {
            if let Some(status) = self.child
                .try_wait()
                .map_err(|e| e.to_string())?
            {
                return Err(format!(
                    "Network monitor exited: {}. \
                     Check installation and permissions.",
                    status
                ));
            }
        }

        Ok(lines)
    }

    pub fn stop(&mut self) {
        let _ = self.child.kill();

        let _ = self.child.wait();

        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        self.stop();
    }
}
