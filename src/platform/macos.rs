use super::{Backend, Delta, reader::Reader};

use std::collections::HashMap;

#[derive(Default)]
pub struct MacBackend {
    reader: Option<Reader>,
    previous: HashMap<String, (u64, u64)>,
}

impl Backend for MacBackend {
    fn start(&mut self) -> Result<(), String> {
        self.reader = Some(
            Reader::start(
                "/usr/bin/nettop",
                &[
                    "-P",
                    "-n",
                    "-x",
                    "-L", "0",
                    "-s", "1",
                    "-J", "bytes_in,bytes_out",
                ],
            )?
        );

        Ok(())
    }

    fn collect(&mut self) -> Result<Vec<Delta>, String> {
        let reader = self.reader.as_mut()
            .ok_or("nettop is not running")?;

        let mut result = Vec::new();

        for line in reader.read()? {
            let columns: Vec<_> = line
                .trim()
                .trim_end_matches(',')
                .split(',')
                .map(str::trim)
                .collect();

            if columns.len() < 3 {
                continue;
            }

            let n = columns.len();

            let Ok(download) =
                columns[n - 2].parse::<u64>()
            else {
                continue;
            };

            let Ok(upload) =
                columns[n - 1].parse::<u64>()
            else {
                continue;
            };

            let key = columns[n - 3];

            let Some((name, pid)) = key.rsplit_once('.')
            else {
                continue;
            };

            if pid.parse::<u32>().is_err() {
                continue;
            }

            let old = self.previous.insert(
                key.to_owned(),
                (download, upload),
            );

            if let Some((previous_down, previous_up)) = old {
                let down =
                    download.saturating_sub(previous_down);

                let up =
                    upload.saturating_sub(previous_up);

                if down > 0 || up > 0 {
                    result.push(Delta {
                        name: name.to_owned(),
                        download: down,
                        upload: up,
                    });
                }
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
