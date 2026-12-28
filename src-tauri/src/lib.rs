mod addons;
mod config;
mod diagnostics;
mod displays;
mod input;
mod notifications;
mod platform;
mod state;
mod tutorial;
mod windows;
use state::ClockState;
use std::sync::Arc;
use tauri::Manager;

pub fn run() {
    diagnostics::install_panic_hook();
    platform::webview_runtime::ensure_available();
    std::env::set_var("WEBVIEW2_DEFAULT_BACKGROUND_COLOR", "0");
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            windows::menu_window::open_clock_menu,
            windows::menu_window::open_palette_confirmation,
            windows::addon_panel::set_addon_panel_anchor,
            windows::addon_panel::set_addon_panel_size,
            input::palette::show_palette_error,
            input::palette::toggle_palette_settings,
            windows::menu_window::get_clock_menu_request,
            windows::menu_window::show_clock_menu,
            windows::menu_window::close_clock_menu,
            windows::window_commands::open_settings,
            tutorial::open_tutorial,
            tutorial::finish_tutorial,
            windows::window_commands::open_settings_folder,
            windows::window_commands::hide_settings,
            windows::window_commands::minimize_settings,
            windows::window_commands::open_release_page,
            config::commands::get_settings,
            platform::locale::get_system_locale,
            platform::fonts::get_font_families,
            config::commands::update_settings,
            tutorial::set_tutorial_language,
            config::commands::set_addon_enabled,
            addons::runtime::get_timer_state,
            addons::runtime::timer_action,
            addons::runtime::timer_set_mode,
            addons::runtime::timer_set_preset,
            addons::runtime::get_progress_timer_states,
            addons::runtime::progress_timer_action,
            addons::runtime::progress_timer_set_preset,
            notifications::commands::list_notifications,
            notifications::commands::set_notification_read,
            notifications::commands::acknowledge_notification,
            notifications::commands::delete_notification,
            notifications::commands::clear_all_notifications,
            notifications::commands::notification_action,
            notifications::commands::review_todo_batch,
            notifications::commands::get_active_notification,
            notifications::commands::test_notification,
            addons::counter::counter_action,
            addons::counter::counter_manage,
            addons::counter::get_counter_state,
            addons::counter::get_counter_history,
            addons::counter::get_counter_chart,
            addons::todo::get_todos,
            addons::todo::get_todo_archive,
            addons::todo_retention::get_todo_retention,
            addons::todo_retention::preview_todo_retention,
            addons::todo_retention::set_todo_retention,
            addons::todo_recurrence::get_todo_series,
            addons::todo_recurrence::manage_todo_series,
            addons::todo::create_todo,
            addons::todo::update_todo,
            addons::todo::complete_todo,
            addons::todo::uncomplete_todo,
            addons::todo::delete_todo,
            addons::todo::insert_todo_between,
            addons::todo_management::get_todo_snapshot,
            addons::todo_management::create_todo_project,
            addons::todo_management::update_todo_project,
            addons::todo_management::delete_todo_project,
            addons::todo_management::create_todo_tag,
            addons::todo_management::rename_todo_tag,
            addons::todo_management::delete_todo_tag,
            addons::todo_management::set_todo_dependencies,
            addons::todo_management::move_todo_to_project,
            addons::todo_management::reorder_todos,
            windows::window_commands::open_todo_editor,
            windows::window_commands::get_todo_editor_request,
            windows::window_commands::hide_todo_editor,
            config::commands::get_hotkey_errors,
            displays::positions::get_displays,
            displays::positions::reset_clock_positions,
            displays::positions::save_clock_position,
            displays::positions::set_display_enabled,
            platform::startup::get_startup_enabled,
            platform::startup::set_startup_enabled,
            platform::startup::is_packaged,
            platform::store_updates::check_store_updates,
            platform::store_updates::install_store_update,
            windows::window_commands::quit
        ])
        .setup(|app| {
            let settings_path = app.path().app_config_dir()?.join("settings.json");
            diagnostics::init(&settings_path);
            let first_run = !config::store::has_prior_settings(&settings_path);
            let config = config::store::load_config(&settings_path);
            let counter_disabled = config
                .settings
                .addons
                .iter()
                .any(|addon| addon.kind == "counter" && !addon.enabled);
            let counter_db = addons::counter_db::CounterDatabase::open(
                &settings_path.with_file_name("topclock.db"),
                &config.legacy_counter_session,
                counter_disabled,
            )
            .map_err(std::io::Error::other)?;
            let todo_db =
                addons::todo::TodoDatabase::open(&settings_path.with_file_name("todo.db"))
                    .map_err(std::io::Error::other)?;
            let notification_service = notifications::NotificationService::open(
                &settings_path.with_file_name("notifications.db"),
            )
            .map_err(std::io::Error::other)?;
            let state = Arc::new(ClockState::new(
                config,
                settings_path,
                counter_db,
                todo_db,
                notification_service,
            ));
            let saved = {
                let config = state.config.lock().unwrap();
                config::store::save_config(&state.settings_path, &config)
            };
            match saved {
                Ok(()) if first_run => {
                    tauri::async_runtime::spawn(async {
                        if let Err(error) = platform::startup::enable_on_first_run().await {
                            eprintln!("Unable to enable sign-in launch on first run: {error}");
                        }
                    });
                }
                Err(error) => eprintln!("Unable to persist startup settings: {error}"),
                Ok(()) => {}
            }
            app.manage(state);

            // Create webviews only after their commands can read the managed settings.
            for window_config in &app.config().app.windows {
                tauri::WebviewWindowBuilder::from_config(app.handle(), window_config)?.build()?;
            }

            if let Some(settings) = app.get_webview_window("settings") {
                windows::aspect_sizing::install(&settings)?;
            }

            windows::tray::setup_tray(app)?;

            let state = app.state::<Arc<ClockState>>().inner().clone();
            let window = app.get_webview_window("main").expect("clock window");
            input::interaction::start_monitor(window, state.clone());
            addons::todo_recurrence::start_monitor(app.handle().clone(),state.clone());
            addons::counter_afk::start_monitor(app.handle().clone(), state.clone());
            displays::reconcile_displays(app.handle(), &state).map_err(std::io::Error::other)?;
            tutorial::show_on_first_run(app.handle(), &state);
            displays::start_display_manager(app.handle().clone(), state.clone());
            input::hotkeys::start_hotkeys(app.handle().clone(), state);
            input::palette::start_palette(
                app.handle().clone(),
                app.state::<Arc<ClockState>>().inner().clone(),
            );
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("clock failed to start")
        .run(|app, event| {
            if let tauri::RunEvent::ExitRequested { api, .. } = event {
                if let Err(error) = addons::stop_on_quit(app) {
                    eprintln!("Unable to save Counter before exiting: {error}");
                    api.prevent_exit();
                }
            }
        });
}
