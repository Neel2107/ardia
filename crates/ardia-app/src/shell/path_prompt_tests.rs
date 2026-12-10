use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ardia_state::{Action, ProfileId};
use ardia_ui::settings::data::{CallReply, SettingsCall};
use parking_lot::Mutex;
use serde_json::{Value, json};

use crate::tab_lifecycle::tests::World;

fn world_with_a_bookmark() -> World {
    let world = World::new(0);
    world
        .app
        .dispatch_action(Action::AddBookmark {
            profile: ProfileId::default_profile(),
            parent: None,
            title: "Ardia".into(),
            url: "https://ardia.dev/".into(),
        })
        .expect("the bookmark is added");
    world.app.take_effects();
    world
}

fn shell_for(world: &World) -> super::Shell {
    super::Shell::new(world.app.clone(), super::ShellMode::Standalone)
}

fn pump_until(world: &World, mut done: impl FnMut() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !done() {
        assert!(Instant::now() < deadline, "the picked path was never used");
        world.pump();
        world.app.poll_parked();
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn answer_of(world: &World, mut reply: CallReply) -> Result<Value, String> {
    let mut answer = None;
    pump_until(world, || {
        answer = reply.try_recv().expect("the call stays open");
        answer.is_some()
    });
    answer.expect("an answer")
}

fn ask_for_new_path(cx: &mut gpui::TestAppContext, shell: &mut super::Shell, target: &Path) {
    cx.update(|cx| shell.apply_effects(cx));
    assert!(cx.did_prompt_for_new_path(), "a save prompt was shown");
    let target = target.to_path_buf();
    cx.simulate_new_path_selection(move |_| Some(target));
}

fn ask_for_path(
    cx: &mut gpui::TestAppContext,
    shell: &mut super::Shell,
    chosen: PathBuf,
    expects_folder: bool,
) {
    cx.update(|cx| shell.apply_effects(cx));
    assert!(cx.did_prompt_for_paths(), "an open prompt was shown");
    cx.simulate_path_prompt_response(move |options| {
        assert_eq!(options.directories, expects_folder);
        assert_eq!(options.files, !expects_folder);
        assert!(!options.multiple);
        Some(vec![chosen])
    });
}

#[gpui::test]
fn export_bookmarks_writes_the_file_the_save_prompt_names(cx: &mut gpui::TestAppContext) {
    let world = world_with_a_bookmark();
    let mut shell = shell_for(&world);
    let window = world.app.store().snapshot().window_order[0].clone();
    let folder = tempfile::tempdir().expect("a scratch folder");
    let target = folder.path().join("exported.html");

    world
        .app
        .export_bookmarks_of(&window, &ProfileId::default_profile());
    ask_for_new_path(cx, &mut shell, &target);
    pump_until(&world, || target.exists());

    let html = std::fs::read_to_string(&target).expect("the export");
    assert!(html.starts_with("<!DOCTYPE NETSCAPE-Bookmark-file-1>"));
    assert!(html.contains("https://ardia.dev/"));
}

#[gpui::test]
fn settings_export_bookmarks_writes_the_file_the_save_prompt_names(cx: &mut gpui::TestAppContext) {
    let world = world_with_a_bookmark();
    let mut shell = shell_for(&world);
    let folder = tempfile::tempdir().expect("a scratch folder");
    let target = folder.path().join("exported.html");

    let reply = world
        .app
        .run_settings_call(SettingsCall::ExportBookmarks(ProfileId::default_profile()));
    ask_for_new_path(cx, &mut shell, &target);

    assert_eq!(
        answer_of(&world, reply),
        Ok(json!({ "path": target.to_string_lossy() }))
    );
    let html = std::fs::read_to_string(&target).expect("the export");
    assert!(html.contains("https://ardia.dev/"));
}

#[gpui::test]
fn load_unpacked_reads_the_folder_the_open_prompt_names(cx: &mut gpui::TestAppContext) {
    let world = World::new(0);
    world.app.take_effects();
    let mut shell = shell_for(&world);
    let folder = tempfile::tempdir().expect("a scratch folder");
    std::fs::write(
        folder.path().join("manifest.json"),
        r#"{"manifest_version": 3, "name": "Picked", "version": "1.2"}"#,
    )
    .expect("a manifest");

    let reply = world
        .app
        .run_settings_call(SettingsCall::ChooseUnpackedExtension(
            ProfileId::default_profile(),
        ));
    ask_for_path(cx, &mut shell, folder.path().to_path_buf(), true);

    let info = answer_of(&world, reply).expect("the folder is read");
    assert_eq!(info["name"], "Picked");
    assert_eq!(info["version"], "1.2");
    assert_eq!(info["path"], json!(folder.path().to_string_lossy()));
}

#[gpui::test]
fn import_passwords_saves_the_logins_in_the_csv_the_open_prompt_names(
    cx: &mut gpui::TestAppContext,
) {
    let world = World::new(0);
    world.app.take_effects();
    let saved = Arc::new(Mutex::new(Vec::new()));
    let recorder = saved.clone();
    world
        .engine
        .set_service_handler("ac_passwords_add", move |_, args| {
            recorder.lock().push((
                args["origin"].as_str().unwrap_or_default().to_owned(),
                args["username"].as_str().unwrap_or_default().to_owned(),
            ));
            Ok(json!({}))
        });
    let mut shell = shell_for(&world);
    let folder = tempfile::tempdir().expect("a scratch folder");
    let csv = folder.path().join("logins.csv");
    std::fs::write(
        &csv,
        "name,url,username,password\nExample,https://example.com/login,me,hunter2\n",
    )
    .expect("a csv");

    let reply = world
        .app
        .run_settings_call(SettingsCall::ImportPasswords(ProfileId::default_profile()));
    ask_for_path(cx, &mut shell, csv, false);

    assert_eq!(
        answer_of(&world, reply),
        Ok(json!({ "saved": 1, "skipped": 0 }))
    );
    assert_eq!(
        *saved.lock(),
        vec![("https://example.com".to_owned(), "me".to_owned())]
    );
}
