mod audio;
mod history;
mod media;
use crate::output::displays;
use crate::system::updates;
mod missing_media;
mod pdf;
mod playlists;
mod services;
mod songs;
mod templates;
mod themes;
mod motion_preview;
mod system;
mod transport;

pub use audio::*;
pub use history::*;
pub use media::*;
pub use missing_media::*;
pub use pdf::*;
pub use playlists::*;
pub use services::*;
pub use songs::*;
pub use templates::*;
pub use themes::*;
pub use motion_preview::*;
pub use system::*;
pub use transport::*;

pub fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        displays::get_output_sizes,
        displays::get_output_preview,
        displays::set_output_monitor,
        displays::preview_output_style,
        displays::get_output_displays,
        displays::set_output_display,
        displays::set_output_shown,
        get_startup_warnings,
        crate::library::bibles::list_bibles,
        crate::library::bibles::bible_passage,
        crate::library::bibles::search_bible,
        crate::library::bibles::bible_outline,
        crate::library::bibles::import_bible,
        crate::library::bibles::remove_bible,
        open_logs_folder,
        get_app_info,
        crate::settings::get_video_decoding,
        crate::settings::set_video_decoder,
        crate::settings::get_media_autoplay,
        crate::settings::set_media_autoplay,
        crate::settings::get_master_volume,
        crate::settings::set_master_volume,
        get_audio_devices,
        get_audio_routing,
        set_audio_routing,
        test_audio_bus,
        get_audio_levels,
        list_audio_playlists,
        save_audio_playlist,
        delete_audio_playlist,
        crate::recording::get_recording_config,
        crate::recording::set_recording_config,
        crate::recording::get_recording_status,
        crate::recording::start_recording,
        crate::recording::set_recording_paused,
        crate::recording::add_recording_marker,
        crate::recording::stop_recording,
        crate::recording::list_recordings,
        crate::recording::delete_recording,
        crate::recording::open_recordings_folder,
        crate::recording::choose_recordings_folder,
        crate::capture::get_capture_methods,
        crate::capture::set_capture_method,
        crate::capture::list_capture_sources,
        crate::capture::pick_capture_source,
        crate::capture::get_capture_status,
        updates::get_update_status,
        updates::check_for_update,
        updates::install_update,
        updates::reinstall_version,
        crate::remote::get_remote_status,
        crate::remote::set_remote_settings,
        crate::remote::start_pairing,
        crate::remote::stop_pairing,
        crate::remote::remove_remote_device,
        export_backup,
        open_backups_folder,
        list_missing_media,
        list_themes,
        save_theme,
        delete_theme,
        preview_motion,
        preview_motion_frames,
        relink_media,
        import_openlyrics,
        crate::input::get_input_bindings,
        crate::input::set_input_bindings,
        crate::input::reset_input_bindings,
        crate::input::trigger_action,
        crate::input::learn_input,
        crate::input::get_input_devices,
        crate::settings::get_output_state,
        crate::settings::set_output_state,
        resolve_media_path,
        video_thumbnail,
        image_thumbnail,
        choose_presentation_images,
        choose_pdf,
        read_chosen_pdf,
        save_slide_image,
        play,
        pause,
        stop,
        nav_next,
        nav_prev,
        cue,
        engine_command,
        go_to_item,
        go_to_step,
        seek,
        set_active_text,
        set_background,
        set_display,
        get_engine_snapshot,
        list_services,
        add_demo_service,
        create_service,
        get_service,
        load_service,
        save_service,
        end_service,
        freeze_past_services,
        delete_service,
        list_templates,
        save_template,
        delete_template,
        create_service_from_template,
        save_service_as_template,
        crate::sync::get_sync_status,
        crate::sync::pair_sync,
        crate::sync::unpair_sync,
        crate::sync::set_sync_offline,
        crate::sync::sync_now,
        crate::sync::list_sync_conflicts,
        crate::sync::resolve_sync_conflict,
        list_songs,
        create_song,
        get_song,
        get_song_version,
        update_song,
        archive_song,
        edit_history,
        undo_edit,
        redo_edit,
        delete_media,
        rename_media,
        update_media,
        import_media_files,
        list_media,
        create_media,
        choose_media_file
    ]
}
