use crate::addons::counter_db::CounterDatabase;
use crate::addons::todo::TodoDatabase;
use crate::addons::todo::TodoEditorRequest;
use crate::config::model::PersistedConfig;
use crate::displays::ActiveDisplay;
use crate::windows::{addon_panel::PanelLayout, menu_window::MenuRequest};
use crate::notifications::NotificationDb;
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{atomic::AtomicUsize, Mutex},
};

pub(crate) struct ClockState {
    pub(crate) menu_open: Mutex<HashSet<String>>,
    pub(crate) menu_request: Mutex<Option<MenuRequest>>,
    pub(crate) panel_layouts: Mutex<HashMap<String, PanelLayout>>,
    pub(crate) config: Mutex<PersistedConfig>,
    pub(crate) counter_db: Mutex<CounterDatabase>,
    pub(crate) todo_db: Mutex<TodoDatabase>,
    pub(crate) notification_db: Mutex<NotificationDb>,
    pub(crate) active_notification: Mutex<Option<String>>,
    pub(crate) interrupted_notification: Mutex<Option<String>>,
    pub(crate) todo_editor_request: Mutex<Option<TodoEditorRequest>>,
    pub(crate) settings_path: PathBuf,
    pub(crate) hotkey_errors: Mutex<Vec<String>>,
    pub(crate) active_displays: Mutex<HashMap<String, ActiveDisplay>>,
    pub(crate) main_display_id: Mutex<Option<String>>,
    pub(crate) next_window_id: AtomicUsize,
    pub(crate) next_menu_request_id: AtomicUsize,
}

impl ClockState {
    pub(crate) fn new(
        config: PersistedConfig,
        settings_path: PathBuf,
        counter_db: CounterDatabase,
        todo_db: TodoDatabase,
        notification_db: NotificationDb,
    ) -> Self {
        Self {
            menu_open: Mutex::new(HashSet::new()),
            menu_request: Mutex::new(None),
            panel_layouts: Mutex::new(HashMap::new()),
            config: Mutex::new(config),
            counter_db: Mutex::new(counter_db),
            todo_db: Mutex::new(todo_db),
            notification_db: Mutex::new(notification_db),
            active_notification: Mutex::new(None),
            interrupted_notification: Mutex::new(None),
            todo_editor_request: Mutex::new(None),
            settings_path,
            hotkey_errors: Mutex::new(Vec::new()),
            active_displays: Mutex::new(HashMap::new()),
            main_display_id: Mutex::new(None),
            next_window_id: AtomicUsize::new(1),
            next_menu_request_id: AtomicUsize::new(1),
        }
    }
}
