use std::time::Duration;
use sysinfo::Networks;

use crate::model::monitor::NetworkEntry;

pub fn list(networks: &Networks, elapsed: Duration) -> (Vec<NetworkEntry>, f64, f64) {
    let seconds = elapsed.as_secs_f64().max(0.001);
    let mut download = 0.0;
    let mut upload = 0.0;
    let entries: Vec<_> = networks
        .iter()
        .map(|(name, data)| {
            let down = data.received() as f64 / seconds;
            let up = data.transmitted() as f64 / seconds;
            download += down;
            upload += up;
            NetworkEntry {
                name: name.to_string_lossy().into_owned(),
                state: data.operational_state().to_string(),
                received_bytes: data.total_received(),
                transmitted_bytes: data.total_transmitted(),
                download_rate: down,
                upload_rate: up,
            }
        })
        .collect();
    (entries, download, upload)
}
