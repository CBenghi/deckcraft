//! Each slide's `p:sldId` survives a save and reopen, so tools that key slides on it find them
//! again; a duplicated slide gets an id of its own.

use std::sync::Arc;

use deckcraft_engine::Session;
use serde_json::json;

/// The sample deck with its first two slides given ids that a save by position would not give.
fn deck_with_ids() -> Session {
    let mut s = Session::new();
    deckcraft_engine::sample::open_sample(&mut s).expect("sample");
    s.edit(|p, _| {
        assert!(p.slides.len() >= 2, "the sample has two slides or more");
        Arc::make_mut(&mut p.slides[0]).file_id = Some(4000);
        Arc::make_mut(&mut p.slides[1]).file_id = Some(300);
        Ok(())
    })
    .expect("ids");
    s
}

fn reopened(s: &Session) -> deckcraft_model::Presentation {
    let bytes = deckcraft_pptx::export(&s.doc().expect("doc").doc).expect("export");
    deckcraft_pptx::import(&bytes).expect("import")
}

#[test]
fn slide_ids_survive_a_save_and_reopen() {
    let s = deck_with_ids();
    let back = reopened(&s);
    assert_eq!(back.slides[0].file_id, Some(4000));
    assert_eq!(back.slides[1].file_id, Some(300));
}

#[test]
fn a_duplicated_slide_gets_its_own_id() {
    let mut s = deck_with_ids();
    s.execute("slide.duplicate", &json!({"index": 0})).expect("duplicate");
    let back = reopened(&s);
    let ids: Vec<_> = back.slides.iter().map(|x| x.file_id).collect();
    assert_eq!(ids[0], Some(4000), "the original keeps its id");
    assert!(ids[1].is_some_and(|id| id != 4000), "the copy has an id of its own: {ids:?}");
    let mut unique = ids.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), ids.len(), "every slide id is unique: {ids:?}");
}
