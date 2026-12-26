//! QNC desktop host: the desktop block and the public surfaces of the registered
//! applications (`desktop_entry` -> public adapter).

#![windows_subsystem = "windows"]

use std::{collections::HashMap, env, process};

use qnc_shell_desktop_api::EmbeddedAppFactory;

fn main() -> eframe::Result<()> {
    qnc_dev_diagnostics::log_panics("qnc-app");
    let layout = qnc_desktop::ShellLayoutContract::load_embedded().unwrap_or_else(|error| {
        eprintln!("qnc-app shell contract error: {error}");
        process::exit(1);
    });

    let qnc_root = qnc_desktop::resolve_qnc_root().unwrap_or_else(|error| {
        eprintln!("qnc-app root error: {error}");
        process::exit(1);
    });

    let app_registry = qnc_app_registry::AppRegistry::load(&qnc_root).unwrap_or_else(|error| {
        eprintln!("qnc-app registry error: {error}");
        process::exit(1);
    });

    if env::args().any(|arg| arg == "--check-contracts") {
        println!(
            "qnc-app contracts OK: shell={} layout_tabs={} registered_apps={}",
            layout.layout_id,
            layout.application_tabs.join(","),
            app_registry.summary()
        );
        return Ok(());
    }

    let roles = qnc_desktop_tabs::Roles::load().unwrap_or_else(|error| {
        eprintln!("qnc-app desktop contract error: {error}");
        process::exit(1);
    });

    qnc_form_window::run_with_own_bar("QNC", move |cc| {
        qnc_desktop::apply_app_fonts(&cc.egui_ctx, &layout);
        qnc_desktop::apply_visuals(&cc.egui_ctx, &layout);
        let shell = qnc_desktop::QncShell::new(layout, qnc_root, app_registry, embedded_app_factories(), roles);
        // The forms it holds ask it for the next one instead of opening a window.
        let ctx = cc.egui_ctx.clone();
        qnc_ai_open::hold(shell.programs(), move || ctx.request_repaint());
        shell
    })
}

fn embedded_app_factories() -> HashMap<String, EmbeddedAppFactory> {
    let project = qnc_project_desktop_adapter::factory();
    let ingest = qnc_ingest_desktop_adapter::factory();
    let media_assist_audio_ai = qnc_media_assist_audio_ai_desktop_adapter::factory();
    let media_assist_audio = qnc_media_assist_audio_desktop_adapter::factory();
    let media_assist_video = qnc_media_assist_video_desktop_adapter::factory();
    let s_story = qnc_s_story_desktop_adapter::factory();
    let ma_script = qnc_ma_script_desktop_adapter::factory();
    let story = qnc_story_desktop_adapter::factory();
    HashMap::from([
        (s_story.desktop_entry.to_string(), s_story),
        (ma_script.desktop_entry.to_string(), ma_script),
        (project.desktop_entry.to_string(), project),
        (ingest.desktop_entry.to_string(), ingest),
        (
            media_assist_audio_ai.desktop_entry.to_string(),
            media_assist_audio_ai,
        ),
        (
            media_assist_audio.desktop_entry.to_string(),
            media_assist_audio,
        ),
        (
            media_assist_video.desktop_entry.to_string(),
            media_assist_video,
        ),
        (story.desktop_entry.to_string(), story),
    ])
}
