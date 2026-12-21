use super::{HistoryFilter, HistoryStore};
use crate::model::Notification;
use crate::wire::{HistoryState, Urgency};

fn sample(id: u32, summary: &str) -> Notification {
    Notification {
        id,
        replaces_id: 0,
        app_id: "app".into(),
        summary: summary.into(),
        body: String::new(),
        urgency: Urgency::Normal,
        timeout_ms: -1,
        icon: None,
        action_keys: vec![],
        has_actions: false,
        timestamp: id as i64,
        value: None,
        category: None,
        desktop_entry: None,
        body_markup: false,
        resident: false,
    }
}

fn temp_db(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("notred-hist-{name}-{}.db", std::process::id()))
}

#[tokio::test]
async fn cap_five_drops_oldest() {
    let path = temp_db("cap");
    let store = HistoryStore::open(&path, true).await.unwrap();
    for i in 1..=6 {
        store
            .upsert_active(&sample(i, &format!("n{i}")))
            .await
            .unwrap();
        store.enforce_cap(5).await.unwrap();
    }
    let rows = store.list(&HistoryFilter::default()).await.unwrap();
    assert_eq!(rows.len(), 5);
    assert!(rows.iter().all(|r| r.id != 1));
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn flush_wipes_on_open() {
    let path = temp_db("flush");
    {
        let store = HistoryStore::open(&path, false).await.unwrap();
        store.upsert_active(&sample(1, "a")).await.unwrap();
        assert_eq!(
            store.list(&HistoryFilter::default()).await.unwrap().len(),
            1
        );
    }
    let store = HistoryStore::open(&path, true).await.unwrap();
    assert!(
        store
            .list(&HistoryFilter::default())
            .await
            .unwrap()
            .is_empty()
    );
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn flush_false_keeps_rows() {
    let path = temp_db("keep");
    {
        let store = HistoryStore::open(&path, false).await.unwrap();
        store.upsert_active(&sample(1, "a")).await.unwrap();
    }
    let store = HistoryStore::open(&path, false).await.unwrap();
    assert_eq!(
        store.list(&HistoryFilter::default()).await.unwrap().len(),
        1
    );
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn mark_closed_and_remove() {
    let path = temp_db("state");
    let store = HistoryStore::open(&path, true).await.unwrap();
    store.upsert_active(&sample(1, "a")).await.unwrap();
    store.mark_closed(1).await.unwrap();
    let rows = store.list(&HistoryFilter::default()).await.unwrap();
    assert_eq!(rows[0].state, HistoryState::Closed);
    assert!(store.remove(1).await.unwrap());
    assert!(
        store
            .list(&HistoryFilter::default())
            .await
            .unwrap()
            .is_empty()
    );
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn zero_cap_is_unlimited() {
    let path = temp_db("unlimited");
    let store = HistoryStore::open(&path, true).await.unwrap();
    for i in 1..=10 {
        store.upsert_active(&sample(i, "x")).await.unwrap();
        store.enforce_cap(0).await.unwrap();
    }
    assert_eq!(
        store.list(&HistoryFilter::default()).await.unwrap().len(),
        10
    );
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn active_only_filter() {
    let path = temp_db("filter");
    let store = HistoryStore::open(&path, true).await.unwrap();
    store.upsert_active(&sample(1, "a")).await.unwrap();
    store.upsert_active(&sample(2, "b")).await.unwrap();
    store.mark_closed(1).await.unwrap();
    let active = store
        .list(&HistoryFilter {
            active_only: true,
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].id, 2);
    let _ = std::fs::remove_file(path);
}

#[tokio::test]
async fn max_id_is_zero_when_empty_and_the_highest_id_otherwise() {
    let dir = tempfile::tempdir().unwrap();
    let store = HistoryStore::open(&dir.path().join("h.db"), false)
        .await
        .unwrap();
    assert_eq!(store.max_id().await.unwrap(), 0);
    store.upsert_active(&sample(7, "a")).await.unwrap();
    store.upsert_active(&sample(3, "b")).await.unwrap();
    assert_eq!(store.max_id().await.unwrap(), 7);
}

#[tokio::test]
async fn the_database_is_readable_by_its_owner_only() {
    use std::os::unix::fs::PermissionsExt;
    let path = temp_db("mode");
    let _ = std::fs::remove_file(&path);
    std::fs::write(&path, b"").unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    let store = HistoryStore::open(&path, true).await.unwrap();
    store.upsert_active(&sample(1, "secret")).await.unwrap();
    let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
    let _ = std::fs::remove_file(&path);
    assert_eq!(mode, 0o600);
}
