use std::path::Path;

use super::load_events_policy;
use crate::config::FileConfig;

fn examples_dir() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples"))
}

#[test]
fn load_examples_override_tree() {
    let config_path = examples_dir().join("config.toml");
    let file = FileConfig::load(Some(&config_path)).unwrap();
    let dir = config_path.parent().unwrap();
    let policy =
        load_events_policy(&file.events, &file.paths.overrides, dir, &mut Vec::new()).unwrap();
    assert_eq!(policy.overrides.len(), 3);

    let app = policy
        .overrides
        .iter()
        .find(
            |ov| matches!(&ov.kind, notred_core::OverrideKind::App { name } if name == "some_app"),
        )
        .expect("some_app fragment");
    assert_eq!(app.nested.len(), 2);
}

#[test]
fn merge_per_app_button_left() {
    let config_path = examples_dir().join("config.toml");
    let mut file = FileConfig::load(Some(&config_path)).unwrap();
    file.events.on_button_left = Some(vec!["echo".into(), "root".into()]);
    let dir = config_path.parent().unwrap();
    let policy =
        load_events_policy(&file.events, &file.paths.overrides, dir, &mut Vec::new()).unwrap();

    let app_hooks = notred_core::EventsHooks {
        on_button_left: Some(vec!["echo".into(), "app".into()]),
        ..Default::default()
    };

    let app_idx = policy
        .overrides
        .iter()
        .position(
            |ov| matches!(&ov.kind, notred_core::OverrideKind::App { name } if name == "some_app"),
        )
        .unwrap();
    // Inject hook for test (examples file has it commented out)
    let mut policy = policy;
    policy.overrides[app_idx].hooks = app_hooks;

    let resolved = policy.resolve("some_app", notred_core::wire::Urgency::Normal);
    assert_eq!(
        resolved.on_button_left,
        Some(vec!["echo".into(), "app".into()])
    );

    let other = policy.resolve("other_app", notred_core::wire::Urgency::Normal);
    assert_eq!(
        other.on_button_left,
        Some(vec!["echo".into(), "root".into()])
    );
}

#[test]
fn a_fragment_that_includes_itself_is_an_error_not_a_crash() {
    let dir = tempfile::tempdir().unwrap();
    let frag = dir.path().join("apps/loop/config.toml");
    std::fs::create_dir_all(frag.parent().unwrap()).unwrap();
    std::fs::write(
        &frag,
        "[override]\ntype = \"app\"\nname = \"x\"\n[paths]\noverrides = [\"../loop/config.toml\"]\n",
    )
    .unwrap();
    let err = load_events_policy(
        &Default::default(),
        &["apps/loop/config.toml".into()],
        dir.path(),
        &mut Vec::new(),
    )
    .unwrap_err()
    .to_string();
    assert!(err.contains("includes itself"), "{err}");
}

#[test]
fn the_same_fragment_may_appear_in_two_branches() {
    let dir = tempfile::tempdir().unwrap();
    let write = |rel: &str, text: &str| {
        let p = dir.path().join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    };
    write(
        "u/low.toml",
        "[override]\ntype = \"urgency\"\nlevel = \"low\"\n",
    );
    for app in ["a", "b"] {
        write(
            &format!("apps/{app}.toml"),
            &format!(
                "[override]\ntype = \"app\"\nname = \"{app}\"\n[paths]\noverrides = [\"../u/low.toml\"]\n"
            ),
        );
    }
    let policy = load_events_policy(
        &Default::default(),
        &["apps/a.toml".into(), "apps/b.toml".into()],
        dir.path(),
        &mut Vec::new(),
    )
    .unwrap();
    assert_eq!(policy.overrides.len(), 2);
}
