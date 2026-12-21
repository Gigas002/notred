use super::*;
use crate::testing::row;

#[test]
fn the_list_marks_the_selection_and_truncates() {
    let mut screen = HistoryScreen::new();
    let long = "0123456789 0123456789 0123456789 0123456789";
    screen.rows = vec![row(7, "Inbox", &[]), row(12, long, &[])];
    screen.selected = 1;
    let vm = build(&screen);
    assert_eq!(vm.header.title, " notred-tui — 2 notification(s) ");
    assert_eq!(vm.header.status, " connected via notredctl ");
    let BodyVm::List(lines) = vm.body else {
        panic!("not the list")
    };
    assert_eq!(lines[0].text, "     7  mail              closed    Inbox");
    assert!(!lines[0].selected);
    assert_eq!(
        lines[1].text,
        "▸   12  mail              closed    0123456789 0123456789 0123456789 012345…"
    );
    assert!(lines[1].selected);
    assert_eq!(vm.detail, "#12  critical  mail\nthe body text");
}

#[test]
fn the_actions_list_a_row_s_keys_or_default() {
    let mut screen = HistoryScreen::new();
    screen.rows = vec![row(3, "Chat", &["reply", "mute"]), row(4, "Plain", &[])];
    screen.view = View::Actions {
        row_id: 3,
        selected: 1,
    };
    let BodyVm::Actions { title, lines } = build(&screen).body else {
        panic!("not the actions")
    };
    assert_eq!(title, " Actions — #3 Chat ");
    assert_eq!(
        lines,
        [
            LineVm {
                text: "  reply".into(),
                selected: false
            },
            LineVm {
                text: "▸ mute".into(),
                selected: true
            },
        ]
    );

    screen.view = View::Actions {
        row_id: 4,
        selected: 0,
    };
    let BodyVm::Actions { lines, .. } = build(&screen).body else {
        panic!("not the actions")
    };
    assert_eq!(lines[0].text, "▸ default");
}

#[test]
fn a_gone_row_s_actions_show_nothing_and_no_rows_say_so() {
    let mut screen = HistoryScreen::new();
    screen.view = View::Actions {
        row_id: 9,
        selected: 0,
    };
    screen.status = "removed 9".into();
    let vm = build(&screen);
    assert_eq!(vm.body, BodyVm::Empty);
    assert_eq!(vm.detail, "No notifications.");
    assert_eq!(vm.header.status, " removed 9 ");
}
