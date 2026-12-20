use crate::{platform, storage};

use chrono::Local;
use serde::{Deserialize, Serialize};

use std::{
    collections::{BTreeMap, VecDeque},
    sync::{
        Arc, RwLock,
        mpsc::{self, Sender, RecvTimeoutError},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[derive(
    Clone,
    Default,
    Serialize,
    Deserialize,
)]
#[serde(default)]
pub struct Usage {
    pub download: u64,
    pub upload: u64,

    #[serde(skip_deserializing)]
    pub down_speed: f64,

    #[serde(skip_deserializing)]
    pub up_speed: f64,
}

#[derive(
    Clone,
    Default,
    Serialize,
    Deserialize,
)]
#[serde(default)]
struct Daily {
    day: String,
    apps: BTreeMap<String, Usage>,
}

#[derive(Clone, Default, Serialize)]
pub struct Snapshot {
    pub running: bool,

    pub error: Option<String>,
    pub storage_error: Option<String>,

    pub download: u64,
    pub upload: u64,

    pub down_speed: f64,
    pub up_speed: f64,

    pub since: String,

    pub apps: BTreeMap<String, Usage>,

    pub history: VecDeque<(f64, f64)>,
}

enum Command {
    Stop,
    Reset,
}

pub struct Engine {
    snapshot: Arc<RwLock<Snapshot>>,
    sender: Sender<Command>,
    worker: Option<JoinHandle<()>>,
}

fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

fn now() -> String {
    Local::now().format("%H:%M").to_string()
}

fn publish(
    shared: &Arc<RwLock<Snapshot>>,
    data: &Snapshot,
) {
    let mut target = shared.write()
        .unwrap_or_else(|e| e.into_inner());

    *target = data.clone();
}

fn add_data(
    data: &mut Snapshot,
    rows: Vec<platform::Delta>,
    elapsed: f64,
) {
    data.down_speed = 0.0;
    data.up_speed = 0.0;

    for usage in data.apps.values_mut() {
        usage.down_speed = 0.0;
        usage.up_speed = 0.0;
    }

    for row in rows {
        if row.download == 0 && row.upload == 0 {
            continue;
        }

        let app = data.apps
            .entry(row.name)
            .or_default();

        app.download = app.download
            .saturating_add(row.download);

        app.upload = app.upload
            .saturating_add(row.upload);

        let down = row.download as f64 / elapsed;
        let up = row.upload as f64 / elapsed;

        app.down_speed += down;
        app.up_speed += up;

        data.download = data.download
            .saturating_add(row.download);

        data.upload = data.upload
            .saturating_add(row.upload);

        data.down_speed += down;
        data.up_speed += up;
    }
}

impl Engine {
    pub fn start() -> Result<Self, String> {
        let (sender, receiver) = mpsc::channel();

        let snapshot = Arc::new(
            RwLock::new(Snapshot::default())
        );

        let shared = Arc::clone(&snapshot);

        let worker = thread::Builder::new()
            .name("netracker-engine".into())
            .spawn(move || {
                let mut backend = platform::create();

                let loaded =
                    storage::load::<Daily>("usage.json");

                let mut data = Snapshot::default();

                data.since = now();

                let mut day = today();

                match loaded {
                    Ok(saved) if saved.day == day => {
                        data.apps = saved.apps;

                        for app in data.apps.values() {
                            data.download =
                                data.download.saturating_add(
                                    app.download
                                );

                            data.upload =
                                data.upload.saturating_add(
                                    app.upload
                                );
                        }
                    }

                    Err(error) => {
                        data.storage_error = Some(error);
                    }

                    _ => {}
                }

                if let Err(error) = backend.start() {
                    data.error = Some(error);

                    publish(&shared, &data);

                    backend.stop();

                    return;
                }

                data.running = true;

                publish(&shared, &data);

                let mut last = Instant::now();
                let mut saved_at = Instant::now();

                let mut dirty = false;

                loop {
                    let wait = Duration::from_secs(1)
                        .saturating_sub(last.elapsed());

                    match receiver.recv_timeout(wait) {
                        Ok(Command::Stop)
                        | Err(RecvTimeoutError::Disconnected) => {
                            break;
                        }

                        Ok(Command::Reset) => {
                            let _ = backend.collect();

                            data.apps.clear();
                            data.history.clear();

                            data.download = 0;
                            data.upload = 0;

                            data.down_speed = 0.0;
                            data.up_speed = 0.0;

                            data.since = now();

                            dirty = true;

                            match storage::save(
                                "usage.json",
                                &Daily {
                                    day: day.clone(),
                                    apps: BTreeMap::new(),
                                }
                            ) {
                                Ok(()) => {
                                    dirty = false;
                                    data.storage_error = None;
                                }
                                Err(e) => {
                                    data.storage_error = Some(e);
                                }
                            }

                            last = Instant::now();

                            publish(&shared, &data);

                            continue;
                        }

                        Err(RecvTimeoutError::Timeout) => {}
                    }

                    let elapsed = last.elapsed()
                        .as_secs_f64()
                        .max(0.001);

                    last = Instant::now();

                    let new_day = today();

                    if new_day != day {
                        day = new_day;

                        data.apps.clear();
                        data.history.clear();

                        data.download = 0;
                        data.upload = 0;
                        data.since = now();

                        dirty = true;
                    }

                    match backend.collect() {
                        Ok(rows) => {
                            if !rows.is_empty() {
                                dirty = true;
                            }

                            add_data(
                                &mut data,
                                rows,
                                elapsed,
                            );

                            data.error = None;
                            data.running = true;
                        }

                        Err(error) => {
                            add_data(
                                &mut data,
                                Vec::new(),
                                elapsed,
                            );

                            data.error = Some(error);
                            data.running = false;
                        }
                    }

                    if data.history.len() >= 60 {
                        data.history.pop_front();
                    }

                    data.history.push_back((
                        data.down_speed,
                        data.up_speed,
                    ));

                    if dirty &&
                        saved_at.elapsed().as_secs() >= 15
                    {
                        let record = Daily {
                            day: day.clone(),
                            apps: data.apps.clone(),
                        };

                        match storage::save(
                            "usage.json",
                            &record,
                        ) {
                            Ok(()) => {
                                data.storage_error = None;
                                dirty = false;
                            }

                            Err(error) => {
                                data.storage_error =
                                    Some(error);
                            }
                        }

                        saved_at = Instant::now();
                    }

                    publish(&shared, &data);
                }

                if let Ok(rows) = backend.collect() {
                    if !rows.is_empty() {
                        dirty = true;
                    }

                    add_data(
                        &mut data,
                        rows,
                        last.elapsed()
                            .as_secs_f64()
                            .max(0.001),
                    );
                }

                backend.stop();

                if dirty {
                    let _ = storage::save(
                        "usage.json",
                        &Daily {
                            day,
                            apps: data.apps.clone(),
                        },
                    );
                }

                data.running = false;

                publish(&shared, &data);
            })
            .map_err(|e| e.to_string())?;

        Ok(Self {
            snapshot,
            sender,
            worker: Some(worker),
        })
    }

    pub fn snapshot(&self) -> Snapshot {
        self.snapshot
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn reset(&self) -> Result<(), String> {
        self.sender
            .send(Command::Reset)
            .map_err(|e| e.to_string())
    }

    pub fn stop(&mut self) {
        if let Some(worker) = self.worker.take() {
            let _ = self.sender.send(Command::Stop);

            let _ = worker.join();
        }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregates_identical_applications() {
        let mut snapshot = Snapshot::default();

        add_data(
            &mut snapshot,
            vec![
                platform::Delta {
                    name: "browser".into(),
                    download: 500,
                    upload: 100,
                },
                platform::Delta {
                    name: "browser".into(),
                    download: 300,
                    upload: 200,
                },
            ],
            2.0,
        );

        assert_eq!(snapshot.apps.len(), 1);
        assert_eq!(snapshot.download, 800);
        assert_eq!(snapshot.upload, 300);
        assert_eq!(snapshot.down_speed, 400.0);
    }
}
