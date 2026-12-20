use super::{Backend, Delta, reader::Reader};

use std::collections::HashMap;

#[derive(Default)]
pub struct LinuxBackend {
    reader: Option<Reader>,
    previous: HashMap<String, (u64, u64)>,
}

impl Backend for LinuxBackend {
    fn start(&mut self) -> Result<(), String> {
        let command = [
            "/usr/sbin/nethogs",
            "/usr/bin/nethogs",
            "/usr/local/sbin/nethogs",
        ]
        .into_iter()
        .find(|path| std::path::Path::new(path).exists())
        .ok_or(
            "NetHogs is not installed. \
             Install nethogs using your distribution package manager."
        )?;

        self.reader = Some(
            Reader::start(
                command,
                &["-t", "-d", "1", "-v", "2"],
            )?
        );

        Ok(())
    }

    fn collect(&mut self) -> Result<Vec<Delta>, String> {
        let reader = self.reader.as_mut()
            .ok_or("NetHogs is not running")?;

        let mut result = Vec::new();

        for line in reader.read()? {
            let mut columns = line
                .trim()
                .rsplitn(3, '\t');

            let Some(download) = columns.next()
                .and_then(|s| s.trim().parse::<f64>().ok())
            else {
                continue;
            };

            let Some(upload) = columns.next()
                .and_then(|s| s.trim().parse::<f64>().ok())
            else {
                continue;
            };

            let Some(key) = columns.next() else {
                continue;
            };

            let key = key.trim();

            let mut parts = key.rsplitn(3, '/');

            let _uid = parts.next();
            let _pid = parts.next();

            let raw = parts.next()
                .unwrap_or(key);

            let name = raw.rsplit('/')
                .next()
                .unwrap_or(raw)
                .trim()
                .to_string();

            if name.is_empty() {
                continue;
            }

            let current = (
                download as u64,
                upload as u64,
            );

            let old = self.previous
                .insert(key.to_owned(), current)
                .unwrap_or((0, 0));

            let down = if current.0 >= old.0 {
                current.0 - old.0
            } else {
                current.0
            };

            let up = if current.1 >= old.1 {
                current.1 - old.1
            } else {
                current.1
            };

            if down != 0 || up != 0 {
                result.push(Delta {
                    name,
                    download: down,
                    upload: up,
                });
            }
        }

        Ok(result)
    }

    fn stop(&mut self) {
        if let Some(mut reader) = self.reader.take() {
            reader.stop();
        }
    }
}
