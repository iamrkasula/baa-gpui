//! Seed data for snapshots: APP_SEED=1 with APP_STORE set fills an empty
//! store with realistic items (short and long titles, starred and not).
//! Replace these with your app's own types. Seed only what a person can
//! create in the app, or the snapshots show features no one can use.
use crate::store::{Store, is_overridden, now};

pub fn insert_if_requested(store: &Store) {
    if std::env::var("APP_SEED").as_deref() != Ok("1") {
        return;
    }
    if !is_overridden() {
        eprintln!("APP_SEED ignored: APP_STORE must be a file in /tmp");
        return;
    }
    if store.count().unwrap_or(1) > 0 {
        return;
    }
    let samples = [
        ("Book the dentist", false),
        ("Read the article about local-first software and write down three ideas worth trying", true),
        ("Renew passport", false),
        ("Plan the weekend trip", true),
        ("Call Anna", false),
        ("Back up the photo library to the external drive before the trip", false),
        ("Groceries", false),
        ("Draft the quarterly review", true),
    ];
    let start = now();
    for (index, (title, starred)) in samples.into_iter().enumerate() {
        let _ = store.insert(title, starred, start - index as i64 * 3_600);
    }
}
