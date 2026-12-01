use crate::{app::test_app, model::*, planning::strings as tr};
use serde_json::{Value, json};
use uuid::Uuid;

async fn act(app: &std::sync::Arc<crate::app::App>, action: &str, body: Value) -> Result<Value, String> {
    app.do_action(action, body.to_string().as_bytes()).await.map_err(|e| e.message)
}

fn item(kind: ItemKind) -> ServiceItem { ServiceItem { id: Uuid::new_v4(), kind, background: None, notes: String::new(), theme: None } }

#[tokio::test]
async fn copy_week_action_selects_new_service_and_reports_blanks() {
    let app = test_app();
    let src = {
        let mut d = app.data();
        d.settings.date_order = Some(DateOrder::Mdy);
        let s = &mut d.services[0];
        s.name = "Service 1/4/2026".into();
        s.date = chrono::NaiveDate::from_ymd_opt(2026, 1, 4);
        s.items = vec![item(ItemKind::Song { song_id: Uuid::new_v4(), arrangement: None }), item(ItemKind::Text { title: "Hi".into(), body: "x".into(), layout: Default::default() })];
        s.id
    };
    let r = act(&app, "service/copy-week", json!({ "date": "2026-11-08", "blanks": true })).await.unwrap();
    assert_eq!((r["name"].as_str(), r["date"].as_str(), r["blanks"].as_u64()), (Some("Service 11/8/2026"), Some("2026-11-08"), Some(1)));
    let d = app.data();
    let new = d.service().unwrap();
    assert_ne!(new.id, src, "the new service is open");
    assert_eq!(new.name, "Service 11/8/2026");
    assert!(matches!(new.items[0].kind, ItemKind::Blank { .. }));
}

#[tokio::test]
async fn copy_week_without_a_date_goes_a_week_on_or_to_the_next_same_weekday() {
    let app = test_app();
    app.data().services[0].date = chrono::NaiveDate::from_ymd_opt(2020, 1, 5); // a Sunday
    let r = act(&app, "service/copy-week", json!({})).await.unwrap();
    let date = chrono::NaiveDate::parse_from_str(r["date"].as_str().unwrap(), "%Y-%m-%d").unwrap();
    use chrono::Datelike;
    assert_eq!(date.weekday(), chrono::Weekday::Sun);
    assert!(date >= chrono::Local::now().date_naive());
}

#[tokio::test]
async fn set_date_sets_and_clears() {
    let app = test_app();
    let id = app.data().services[0].id;
    act(&app, "service/set-date", json!({ "id": id, "date": "2026-11-08" })).await.unwrap();
    assert_eq!(app.data().services[0].date, chrono::NaiveDate::from_ymd_opt(2026, 11, 8));
    assert_eq!(act(&app, "service/set-date", json!({ "id": id, "date": "2026-13-01" })).await.unwrap_err(), tr::bad_date());
    act(&app, "service/set-date", json!({ "id": id, "date": null })).await.unwrap();
    assert_eq!(app.data().services[0].date, None);
    assert_eq!(act(&app, "service/set-date", json!({ "id": Uuid::new_v4(), "date": null })).await.unwrap_err(), tr::service_gone());
}

#[tokio::test]
async fn fill_replaces_blank_in_place_and_refuses_non_blank() {
    let app = test_app();
    let mut blank = item(ItemKind::Blank { label: "Song".into(), want: BlankKind::Song });
    blank.notes = "upbeat".into();
    let (bid, other) = (blank.id, item(ItemKind::Text { title: "Hi".into(), body: "x".into(), layout: Default::default() }));
    let oid = other.id;
    app.data().services[0].items = vec![other, blank];
    let song = Uuid::new_v4();
    act(&app, "service/fill", json!({ "id": bid, "item": { "kind": "song", "song_id": song } })).await.unwrap();
    {
        let d = app.data();
        let it = &d.services[0].items[1];
        assert_eq!(it.id, bid);
        assert!(matches!(it.kind, ItemKind::Song { song_id, .. } if song_id == song));
        assert_eq!(it.notes, "upbeat");
    }
    let again = act(&app, "service/fill", json!({ "id": bid, "item": { "kind": "song", "song_id": song } })).await.unwrap_err();
    assert_eq!(again, tr::not_a_blank(), "two quick fills cannot overwrite a real item");
    assert_eq!(act(&app, "service/fill", json!({ "id": oid, "item": { "kind": "song", "song_id": song } })).await.unwrap_err(), tr::not_a_blank());
    assert_eq!(act(&app, "service/fill", json!({ "id": Uuid::new_v4(), "item": { "kind": "song", "song_id": song } })).await.unwrap_err(), tr::blank_gone());
}

#[tokio::test]
async fn templates_save_make_rename_and_delete() {
    let app = test_app();
    let sid = {
        let mut d = app.data();
        let s = &mut d.services[0];
        s.items = vec![item(ItemKind::Text { title: "Welcome".into(), body: "x".into(), layout: Default::default() }), item(ItemKind::Song { song_id: Uuid::new_v4(), arrangement: None })];
        s.date = chrono::NaiveDate::from_ymd_opt(2026, 11, 4); // a Wednesday
        s.id
    };
    assert_eq!(act(&app, "template/from-service", json!({ "service": sid, "name": " " })).await.unwrap_err(), tr::template_needs_name());
    let t = act(&app, "template/from-service", json!({ "service": sid, "name": "Midweek" })).await.unwrap();
    let tid: Uuid = serde_json::from_value(t["id"].clone()).unwrap();
    assert_eq!(app.data().templates[0].day, Some(chrono::Weekday::Wed));

    let r = act(&app, "service/from-template", json!({ "template": tid, "date": "2026-11-11" })).await.unwrap();
    assert_eq!(r["blanks"], 1);
    {
        let d = app.data();
        let s = d.service().unwrap();
        assert_eq!((s.template, s.date), (Some(tid), chrono::NaiveDate::from_ymd_opt(2026, 11, 11)));
        assert!(s.name.starts_with("Midweek "), "{}", s.name);
    }
    act(&app, "template/rename", json!({ "id": tid, "name": "Wednesday" })).await.unwrap();
    act(&app, "template/day", json!({ "id": tid, "day": null })).await.unwrap();
    {
        let d = app.data();
        assert_eq!((d.templates[0].name.as_str(), d.templates[0].day), ("Wednesday", None));
    }
    act(&app, "template/delete", json!({ "id": tid })).await.unwrap();
    assert!(app.data().templates.is_empty());
    assert_eq!(act(&app, "service/from-template", json!({ "template": tid })).await.unwrap_err(), tr::template_gone());
    assert_eq!(act(&app, "template/save", json!({ "id": Uuid::new_v4(), "name": "X", "items": [] })).await.unwrap_err(), tr::template_needs_parts());
}

#[tokio::test]
async fn library_deletes_are_blocked_by_templates() {
    let app = test_app();
    let (song, media, deck) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    {
        let mut d = app.data();
        d.songs.push(Song { id: song, title: "S".into(), lyrics: "x".into(), ..Default::default() });
        d.media.push(MediaFile { id: media, name: "M".into(), kind: MediaKind::Image, asset: "a.png".into(), status: MediaStatus::Ready, original_asset: None, duration: None, thumb: None, size: None, folder: String::new() });
        d.decks.push(Deck { id: deck, title: "D".into(), slides: vec![], notes: vec![], transitions: vec![], advance_ms: vec![], show: None });
        d.templates.push(ServiceTemplate { id: Uuid::new_v4(), name: "Sunday".into(), day: None, items: vec![
            item(ItemKind::Song { song_id: song, arrangement: None }), item(ItemKind::Media { media_id: media, autoplay: true, end: EndAction::Stop, looped: false }), item(ItemKind::Deck { deck_id: deck }),
        ] });
    }
    let want = tr::in_template("Sunday");
    assert_eq!(act(&app, "song/delete", json!({ "id": song })).await.unwrap_err(), want);
    assert_eq!(act(&app, "media/delete", json!({ "id": media })).await.unwrap_err(), want);
    assert_eq!(act(&app, "deck/delete", json!({ "id": deck })).await.unwrap_err(), want);
}

#[tokio::test]
async fn new_service_is_dated_today() {
    let app = test_app();
    act(&app, "service/new", json!({ "name": "Easter" })).await.unwrap();
    assert_eq!(app.data().service().unwrap().date, Some(chrono::Local::now().date_naive()));
}

#[tokio::test]
async fn show_blank_says_choose_first_and_next_steps_over_it() {
    let app = test_app();
    let blank = item(ItemKind::Blank { label: "Song".into(), want: BlankKind::Song });
    let (a, b) = (item(ItemKind::Text { title: "A".into(), body: "a".into(), layout: Default::default() }), item(ItemKind::Text { title: "B".into(), body: "b".into(), layout: Default::default() }));
    let (bid, aid, cid) = (blank.id, a.id, b.id);
    app.data().services[0].items = vec![a, blank, b];
    let cmd = |c: crate::live::Command, base: Option<u64>| crate::live::Envelope { id: Uuid::new_v4().to_string(), base, cmd: c };
    let out = app.command(cmd(crate::live::Command::Show { item_id: bid, slide: 0 }, Some(0)));
    assert_eq!(out.error.as_deref(), Some(tr::blank_choose_first().as_str()));
    let v = app.live_view().version;
    assert!(app.command(cmd(crate::live::Command::Show { item_id: aid, slide: 0 }, Some(v))).ok);
    let v = app.live_view().version;
    assert!(app.command(cmd(crate::live::Command::Next, Some(v))).ok);
    assert_eq!(app.live_view().item.map(|i| i.item_id), Some(cid), "Next steps over the blank");
}

#[tokio::test]
async fn print_write_saves_options_and_writes_the_page() {
    let app = test_app();
    let id = app.data().services[0].id;
    let dest = app.store.root.join("order.html");
    let r = act(&app, "print/write", json!({ "service": id, "what": "order", "notes": false, "scripture": true, "song_per_page": true, "paper": "a4", "path": dest })).await.unwrap();
    assert_eq!(r["path"].as_str().map(std::path::PathBuf::from), Some(dest.clone()));
    assert!(std::fs::read_to_string(&dest).unwrap().contains("size: A4"));
    let p = app.data().settings.print.clone();
    assert_eq!(p, PrintSettings { what: PrintWhat::Order, notes: false, scripture: true, song_per_page: true, paper: Some(Paper::A4) });
    let r = act(&app, "print/write", json!({ "service": id, "what": "both", "notes": true, "scripture": true, "song_per_page": false, "paper": null })).await.unwrap();
    let opened = std::path::PathBuf::from(r["path"].as_str().unwrap());
    assert!(opened.starts_with(crate::report_page::reports_dir(&app.store.root)));
    assert!(crate::report_page::testing::OPENED.lock().unwrap().contains(&opened));
}

#[tokio::test]
async fn copy_week_keeps_the_start_time_and_each_kept_parts_automation() {
    use crate::automation::advance::AutoAdvance;
    let app = test_app();
    let (song, sung, loop_) = (
        item(ItemKind::Song { song_id: Uuid::new_v4(), arrangement: None }),
        item(ItemKind::Song { song_id: Uuid::new_v4(), arrangement: Some(vec!["V1".into()]) }),
        item(ItemKind::Text { title: "Notices".into(), body: "x".into(), layout: Default::default() }),
    );
    let go = AutoAdvance { secs: 8, loop_item: true };
    let src = {
        let mut d = app.data();
        let s = &mut d.services[0];
        s.items = vec![song.clone(), sung.clone(), loop_.clone()];
        let src = s.id;
        let a = &mut d.automation;
        a.starts_at.insert(src, crate::timers::TimeOfDay::new(10, 30));
        for i in [&song, &sung, &loop_] {
            a.advance.insert(i.id, go);
            a.follow.insert(i.id, crate::follow::Mode::Auto);
            a.slide_actions.insert(i.id, std::collections::BTreeMap::from([(0, vec![])]));
        }
        src
    };
    act(&app, "service/copy-week", json!({ "source": src, "date": "2026-11-08" })).await.unwrap();
    {
        let d = app.data();
        let new = d.service().unwrap();
        let a = &d.automation;
        assert_eq!(a.starts_at.get(&new.id), Some(&crate::timers::TimeOfDay::new(10, 30)), "the countdown still has a start time");
        for i in &new.items {
            assert_eq!(a.advance.get(&i.id), Some(&go));
            assert_eq!(a.follow.get(&i.id), Some(&crate::follow::Mode::Auto));
        }
        assert!(a.slide_actions.contains_key(&new.items[0].id));
        assert!(!a.slide_actions.contains_key(&new.items[1].id), "its song order was dropped, so its slides are not the same");
        assert!(a.slide_actions.contains_key(&new.items[2].id));
    }
    // With blanks, the songs become blanks and keep nothing; the notices keep theirs.
    act(&app, "service/copy-week", json!({ "source": src, "date": "2026-11-15", "blanks": true })).await.unwrap();
    let d = app.data();
    let new = d.service().unwrap();
    assert!(!d.automation.advance.contains_key(&new.items[0].id) && !d.automation.slide_actions.contains_key(&new.items[0].id));
    assert_eq!(d.automation.advance.get(&new.items[2].id), Some(&go));
}

#[tokio::test]
async fn templates_keep_the_start_time_and_auto_advance_until_deleted() {
    use crate::automation::advance::AutoAdvance;
    let app = test_app();
    let notices = item(ItemKind::Text { title: "Notices".into(), body: "x".into(), layout: Default::default() });
    let go = AutoAdvance { secs: 8, loop_item: true };
    let sid = {
        let mut d = app.data();
        d.services[0].items = vec![notices.clone()];
        let sid = d.services[0].id;
        d.automation.starts_at.insert(sid, crate::timers::TimeOfDay::new(9, 0));
        d.automation.advance.insert(notices.id, go);
        sid
    };
    let t = act(&app, "template/from-service", json!({ "service": sid, "name": "Sunday" })).await.unwrap();
    let tid: Uuid = serde_json::from_value(t["id"].clone()).unwrap();
    act(&app, "service/from-template", json!({ "template": tid, "date": "2026-11-08" })).await.unwrap();
    {
        let d = app.data();
        let new = d.service().unwrap();
        assert_eq!(d.automation.starts_at.get(&new.id), Some(&crate::timers::TimeOfDay::new(9, 0)));
        assert_eq!(d.automation.advance.get(&new.items[0].id), Some(&go));
    }
    let part = app.data().templates[0].items[0].id;
    act(&app, "template/delete", json!({ "id": tid })).await.unwrap();
    let d = app.data();
    assert!(!d.automation.starts_at.contains_key(&tid) && !d.automation.advance.contains_key(&part), "nothing is left behind");
}
