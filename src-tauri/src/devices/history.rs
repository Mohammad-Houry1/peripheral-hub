//! Battery history.
use super::*;

/// Records a reading when it changed, and every 10 minutes while it stays the same.
pub fn append(samples: &mut Vec<Sample>, id: &str, r: &Reading) {
    let Some(p) = r.percent else { return };
    if r.updated == 0 {
        return;
    }
    if samples
        .iter()
        .rev()
        .find(|s| s.device == id)
        .is_some_and(|s| {
            let wait = if s.percent == p && s.cable == r.cable {
                600
            } else {
                60
            };
            s.time + wait > r.updated
        })
    {
        return;
    }
    samples.push(Sample {
        time: r.updated,
        device: id.into(),
        percent: p,
        cable: r.cable,
    });
    if samples.len() > 10080 {
        samples.drain(..samples.len() - 10080);
    }
}
pub fn persist_history(path: &std::path::Path, samples: &[Sample]) {
    if let Ok(s) = serde_json::to_vec(samples) {
        let _ = write_atomic(path, &s);
    }
    let mut csv = String::from("unix_seconds,device,battery_percent,cable_connected\r\n");
    for s in samples {
        csv.push_str(&format!(
            "{},{},{},{}\r\n",
            s.time,
            s.device,
            s.percent,
            s.cable.map(|x| x.to_string()).unwrap_or_default()
        ));
    }
    let _ = fs::write(path.with_extension("csv"), csv);
}
/// Notes a live level. The history skips repeats, so its newest entry can be minutes older.
pub fn keep_level(last: &mut Option<Sample>, id: &str, r: &Reading) {
    if let (Some(percent), 1..) = (r.percent, r.updated) {
        *last = Some(Sample {
            time: r.updated,
            device: id.into(),
            percent,
            cable: r.cable,
        });
    }
}
pub fn last_known(history: &[Sample], id: &str) -> Option<Sample> {
    history.iter().rev().find(|s| s.device == id).cloned()
}
#[cfg(test)]
mod history_tests {
    use super::*;
    #[test]
    fn repeats_are_thinned() {
        let mut s = Vec::new();
        let mut at = |time, percent, cable| {
            append(
                &mut s,
                "mouse",
                &Reading {
                    present: true,
                    percent: Some(percent),
                    cable: Some(cable),
                    updated: time,
                    ..Default::default()
                },
            );
            s.len()
        };
        assert_eq!(at(1000, 80, false), 1);
        assert_eq!(at(1060, 80, false), 1); // repeat
        assert_eq!(at(1120, 79, false), 2); // changed
        assert_eq!(at(1180, 79, true), 3); // cable changed
        assert_eq!(at(1780, 79, true), 4); // still the same after 10 minutes
    }
}
