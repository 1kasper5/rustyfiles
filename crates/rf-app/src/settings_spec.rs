//! The settings registry of the redesign (notes/settings-redesign/design.md, section 4.1): what every setting is and where it
//! lives, as data the pages, the search, the resets and the tests can all read, so they stop drifting apart.
//!
//! It is built step by step (design 5.1). This first step holds the placement table only: every field of `struct Settings` with
//! the page that becomes its one home in the new layout and what it is there (design section 1, as data). No page reads it yet;
//! the test below holds it against the struct, so a new field fails until it is placed, and against the reset lists of
//! `settings_reset`, so a field cannot be bookkeeping in one place and a setting in another.
//!
//! It also holds what a row needs before it does anything and how a row that does nothing is drawn (design 4.5). They were the
//! Dock page's own and moved here unchanged (step M1), so every page can use them as it moves onto the registry.

use gpui::{
    Animation, AnimationExt as _, AnyElement, App, ClickEvent, ClipboardItem, Div, ElementId, InteractiveElement as _, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, Pixels, Point, SharedString, StatefulInteractiveElement as _, Styled, Window, div, px,
};
use rf_ui::{FluentBuilder as _, h_flex};

use crate::settings::Settings;
use crate::settings_view::switch;
use crate::t;
use crate::theme::Palette;

/// The pages of the new layout (design section 1, "Categories and pages"), in the order of the left list. The old
/// `settings_nav::Sub` keeps drawing the window until each page moves over (design 5.1).
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Page {
    Overview,
    WindowsExplorer,
    WindowsStartup,
    WindowsDialogs,
    AppearanceTheme,
    AppearanceGlass,
    AppearanceText,
    AppearanceWindow,
    AppearanceBars,
    AppearanceSidebar,
    AppearanceHome,
    AppearanceDecorations,
    Dock,
    DockLook,
    DockStart,
    DockApps,
    DockTray,
    DockAltTab,
    DockDesktop,
    FilesView,
    FilesLayout,
    FilesBehaviour,
    FilesDelete,
    FilesCopy,
    FilesArchives,
    FilesSizes,
    FilesTags,
    FilesAliases,
    FilesTypes,
    TabsOpening,
    Tabs,
    DualPane,
    ContextMenu,
    PreviewPane,
    DirectLook,
    DirectLookContent,
    HyperSearch,
    SearchFiles,
    Shortcuts,
    ShortcutsGlobal,
    Mouse,
    HyperMouse,
    AddonStore,
    AddonHyperDownload,
    AddonHyperTask,
    AddonInalterm,
    AddonHypersnip,
    AddonHyperdrive,
    Ferry,
    Organizer,
    Language,
    Updates,
    Backup,
    Performance,
    Permissions,
    Tools,
    Diagnostics,
    Privacy,
    About,
    Help,
}

#[cfg_attr(not(test), allow(dead_code))]
impl Page {
    pub(crate) const ALL: [Page; 60] = [
        Page::Overview,
        Page::WindowsExplorer, Page::WindowsStartup, Page::WindowsDialogs,
        Page::AppearanceTheme, Page::AppearanceGlass, Page::AppearanceText, Page::AppearanceWindow, Page::AppearanceBars,
        Page::AppearanceSidebar, Page::AppearanceHome, Page::AppearanceDecorations,
        Page::Dock, Page::DockLook, Page::DockStart, Page::DockApps, Page::DockTray, Page::DockAltTab, Page::DockDesktop,
        Page::FilesView, Page::FilesLayout, Page::FilesBehaviour, Page::FilesDelete, Page::FilesCopy, Page::FilesArchives,
        Page::FilesSizes, Page::FilesTags, Page::FilesAliases, Page::FilesTypes,
        Page::TabsOpening, Page::Tabs, Page::DualPane,
        Page::ContextMenu,
        Page::PreviewPane, Page::DirectLook, Page::DirectLookContent,
        Page::HyperSearch, Page::SearchFiles,
        Page::Shortcuts, Page::ShortcutsGlobal, Page::Mouse, Page::HyperMouse,
        Page::AddonStore, Page::AddonHyperDownload, Page::AddonHyperTask, Page::AddonInalterm, Page::AddonHypersnip,
        Page::AddonHyperdrive, Page::Ferry, Page::Organizer,
        Page::Language, Page::Updates, Page::Backup, Page::Performance, Page::Permissions, Page::Tools, Page::Diagnostics,
        Page::Privacy,
        Page::About, Page::Help,
    ];

    /// The page's address, `category/page`, as `--settings=` and "Copy link" will take it (design 4.13). An add-on's page is
    /// under its id in `addons.json`.
    pub(crate) fn address(self) -> &'static str {
        match self {
            Page::Overview => "overview",
            Page::WindowsExplorer => "windows/explorer",
            Page::WindowsStartup => "windows/startup",
            Page::WindowsDialogs => "windows/dialogs",
            Page::AppearanceTheme => "appearance/theme",
            Page::AppearanceGlass => "appearance/glass",
            Page::AppearanceText => "appearance/text",
            Page::AppearanceWindow => "appearance/window",
            Page::AppearanceBars => "appearance/bars",
            Page::AppearanceSidebar => "appearance/sidebar",
            Page::AppearanceHome => "appearance/home",
            Page::AppearanceDecorations => "appearance/decorations",
            Page::Dock => "dock/dock",
            Page::DockLook => "dock/look",
            Page::DockStart => "dock/start",
            Page::DockApps => "dock/apps",
            Page::DockTray => "dock/tray",
            Page::DockAltTab => "dock/alttab",
            Page::DockDesktop => "dock/desktop",
            Page::FilesView => "files/view",
            Page::FilesLayout => "files/layout",
            Page::FilesBehaviour => "files/behaviour",
            Page::FilesDelete => "files/delete",
            Page::FilesCopy => "files/copy",
            Page::FilesArchives => "files/archives",
            Page::FilesSizes => "files/sizes",
            Page::FilesTags => "files/tags",
            Page::FilesAliases => "files/aliases",
            Page::FilesTypes => "files/filetypes",
            Page::TabsOpening => "tabs/opening",
            Page::Tabs => "tabs/tabs",
            Page::DualPane => "tabs/dualpane",
            Page::ContextMenu => "contextmenu",
            Page::PreviewPane => "preview/pane",
            Page::DirectLook => "preview/directlook",
            Page::DirectLookContent => "preview/content",
            Page::HyperSearch => "search/hypersearch",
            Page::SearchFiles => "search/files",
            Page::Shortcuts => "input/shortcuts",
            Page::ShortcutsGlobal => "input/global",
            Page::Mouse => "input/mouse",
            Page::HyperMouse => "input/hypermouse",
            Page::AddonStore => "addons/store",
            Page::AddonHyperDownload => "addons/hyperdownload",
            Page::AddonHyperTask => "addons/hypertask",
            Page::AddonInalterm => "addons/inalterm",
            Page::AddonHypersnip => "addons/hypersnip",
            Page::AddonHyperdrive => "addons/hyperdrive",
            Page::Ferry => "addons/ferry",
            Page::Organizer => "addons/organizer",
            Page::Language => "system/language",
            Page::Updates => "system/updates",
            Page::Backup => "system/backup",
            Page::Performance => "system/performance",
            Page::Permissions => "system/permissions",
            Page::Tools => "system/tools",
            Page::Diagnostics => "system/diagnostics",
            Page::Privacy => "system/privacy",
            Page::About => "about/about",
            Page::Help => "about/help",
        }
    }
}

/// What a field is on its page (design 1.0).
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    /// The page's one master switch at the top (Use the rustyfiles Dock, DirectLook, HyperSearch, Alt+Tab, the desktop, Ferry):
    /// the other rows need it through `Needs`, it is nobody's parent.
    Hero,
    /// A row of its own on the page (with or without children under it).
    Top,
    /// A row inside its parent's expander.
    Child,
    /// No control: state that the sidebar, a dialog, a bar's own menu or a migration sets, kept with the page that owns it so the
    /// page's reset reaches it (the "(no control)" rows of section 1).
    State,
    /// Not a setting: the run's bookkeeping and the window placement (design 1.14). No page, never reset: in
    /// `settings_reset::KEEP_ALWAYS` or `KEEP_PRIVATE`.
    Bookkeeping,
}

/// One field of `Settings` and its home.
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Debug, Clone, Copy)]
pub(crate) struct Place {
    pub field: &'static str,
    /// The page that is the field's one home; `None` only for [`Role::Bookkeeping`].
    pub page: Option<Page>,
    pub role: Role,
}

#[cfg_attr(not(test), allow(dead_code))]
const fn p(field: &'static str, page: Option<Page>, role: Role) -> Place {
    Place { field, page, role }
}

/// Every field of `struct Settings` once, with its home (design section 1, in its order; 479 fields on cfde774c6).
///
/// A field drawn as several rows (the sidebar's and Home's sections, the list's columns, the right-click menu's commands, the
/// toolbar's buttons) is one entry here: the rows are entries of that one field, and the field takes the role of its first row.
/// A row over several fields (the Dock style, the size format, the sidebar row height) gives each of its fields the same place.
/// A field that is private (`settings_reset::KEEP_PRIVATE`) still has the page it is shown or set on.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) const PLACEMENT: &[Place] = {
    use Page::*;
    use Role::*;
    &[
    // 1.1 windows/explorer
    p("catch_explorer_windows", Some(WindowsExplorer), Child),
    // 1.1 windows/startup
    p("run_in_background", Some(WindowsStartup), Top),
    p("hide_tray_icon", Some(WindowsStartup), Child),
    // 1.1 windows/dialogs
    p("picker_see_through", Some(WindowsDialogs), Child),
    p("picker_sidebar_rail", Some(WindowsDialogs), Child),
    p("dialog_placement", Some(WindowsDialogs), Child),
    p("dialog_folders", Some(WindowsDialogs), Child),
    p("dialog_windows_apps", Some(WindowsDialogs), Top),
    p("dialog_last_folders", Some(WindowsDialogs), State),
    p("picker_preview_open", Some(WindowsDialogs), State),
    p("picker_size", Some(WindowsDialogs), State),
    p("picker_search_everywhere", Some(WindowsDialogs), State),
    // 1.2 appearance/theme
    p("theme", Some(AppearanceTheme), Top),
    p("accent_color", Some(AppearanceTheme), Top),
    p("accent_active_tab", Some(AppearanceTheme), Child),
    p("accent_address_bar", Some(AppearanceTheme), Child),
    p("accent_commandbar", Some(AppearanceTheme), Child),
    p("toolbar_accent_icons", Some(AppearanceTheme), Child),
    p("tint", Some(AppearanceTheme), Top),
    p("background_image", Some(AppearanceTheme), Top),
    p("background_opacity", Some(AppearanceTheme), Child),
    p("icon_theme", Some(AppearanceTheme), Top),
    p("icon_theme_pack", Some(AppearanceTheme), Top),
    p("app_icon", Some(AppearanceTheme), Top),
    p("theme_folder", Some(AppearanceTheme), Top),
    p("before_bundle", Some(AppearanceTheme), State),
    // 1.2 appearance/glass
    p("backdrop", Some(AppearanceGlass), Top),
    p("solid_cleartype", Some(AppearanceGlass), Child),
    p("menu_material", Some(AppearanceGlass), Top),
    p("hg_frost", Some(AppearanceGlass), Child),
    p("hg_tint", Some(AppearanceGlass), Child),
    p("hg_refraction", Some(AppearanceGlass), Child),
    p("hg_saturation", Some(AppearanceGlass), Child),
    p("hg_surface", Some(AppearanceGlass), Child),
    p("hg_flat_maximized", Some(AppearanceGlass), Child),
    p("hg_freeze_behind", Some(AppearanceGlass), Child),
    p("dock_opaque", Some(AppearanceGlass), Top),
    p("dock_opacity", Some(AppearanceGlass), Top),
    p("dock_adaptive_tone", Some(AppearanceGlass), Top),
    p("dock_icon_shadow", Some(AppearanceGlass), Top),
    p("dock_performance", Some(AppearanceGlass), Top),
    // 1.2 appearance/text
    p("font", Some(AppearanceText), Top),
    p("text_percent", Some(AppearanceText), Top),
    p("sidebar_text_percent", Some(AppearanceText), Top),
    p("compact_window", Some(AppearanceText), Top),
    p("sidebar_compact", Some(AppearanceText), Top),
    p("sidebar_medium", Some(AppearanceText), Top),
    p("sidebar_extra_compact", Some(AppearanceText), Top),
    // 1.2 appearance/window
    p("windows_file_explorer_theme", Some(AppearanceWindow), Top),
    p("explorer_metrics", Some(AppearanceWindow), Child),
    p("compact_menus", Some(AppearanceWindow), Child),
    p("commandbar_over_list", Some(AppearanceWindow), Child),
    p("animations", Some(AppearanceWindow), Top),
    p("folder_animations", Some(AppearanceWindow), Child),
    p("show_scrollbar", Some(AppearanceWindow), Top),
    p("scrollbar_always", Some(AppearanceWindow), Child),
    p("show_statusbar", Some(AppearanceWindow), Top),
    p("statusbar_media_duration", Some(AppearanceWindow), Child),
    p("show_perf_info", Some(AppearanceWindow), Child),
    p("sidebar_windows_icons", Some(AppearanceWindow), Top),
    p("toolbar_windows_icons", Some(AppearanceWindow), Top),
    p("menu_windows_icons", Some(AppearanceWindow), Top),
    // 1.2 appearance/bars
    p("show_toolbar", Some(AppearanceBars), Top),
    p("command_bar_height", Some(AppearanceBars), Child),
    p("commandbar_on_home", Some(AppearanceBars), Child),
    p("commandbar_on_home_explorer_look", Some(AppearanceBars), Child),
    p("toolbar_icon_size", Some(AppearanceBars), Child),
    p("toolbar_hidden", Some(AppearanceBars), Top),
    p("toolbar_extra", Some(AppearanceBars), Top),
    p("toolbar_order", Some(AppearanceBars), Top),
    p("toolbar_right_order", Some(AppearanceBars), Top),
    p("toolbar_look", Some(AppearanceBars), Top),
    p("toolbar_commands", Some(AppearanceBars), Child),
    p("address_commands", Some(AppearanceBars), Top),
    p("address_real_names", Some(AppearanceBars), Top),
    p("bookmarks_bar", Some(AppearanceBars), Top),
    p("bookmarks_live_drag", Some(AppearanceBars), Child),
    p("bookmarks_bar_tab_height", Some(AppearanceBars), State),
    // 1.2 appearance/sidebar
    p("sidebar_rail", Some(AppearanceSidebar), Top),
    p("sidebar_user_folders", Some(AppearanceSidebar), Top),
    p("sidebar_recent", Some(AppearanceSidebar), Top),
    p("sidebar_groups_on", Some(AppearanceSidebar), Top),
    p("sidebar_groups", Some(AppearanceSidebar), State),
    p("sidebar_hidden", Some(AppearanceSidebar), Top),
    p("sidebar_drive_bars", Some(AppearanceSidebar), Child),
    p("sidebar_drive_space", Some(AppearanceSidebar), Child),
    p("sidebar_drive_free", Some(AppearanceSidebar), Child),
    p("hidden_drives", Some(AppearanceSidebar), Child),
    p("hidden_places", Some(AppearanceSidebar), Child),
    p("drive_places", Some(AppearanceSidebar), State),
    p("drive_place_icons", Some(AppearanceSidebar), State),
    p("show_libraries", Some(AppearanceSidebar), Top),
    p("sidebar_network_drives_apart", Some(AppearanceSidebar), Child),
    p("sidebar_recycle_place", Some(AppearanceSidebar), Child),
    p("sidebar_bin_in_list", Some(AppearanceSidebar), State),
    p("sidebar_tree", Some(AppearanceSidebar), Top),
    p("sidebar_tree_follow", Some(AppearanceSidebar), Child),
    p("sidebar_open", Some(AppearanceSidebar), State),
    p("sidebar_width", Some(AppearanceSidebar), State),
    p("explorer_sidebar_width", Some(AppearanceSidebar), State),
    p("pinned", Some(AppearanceSidebar), State),
    p("recycle_pin_position", Some(AppearanceSidebar), State),
    p("sidebar_folded", Some(AppearanceSidebar), State),
    // 1.2 appearance/home
    p("home_hidden", Some(AppearanceHome), Top),
    p("home_split_drives", Some(AppearanceHome), Child),
    p("home_drives_list", Some(AppearanceHome), Child),
    p("recent_arrivals", Some(AppearanceHome), Child),
    p("recent_hidden", Some(AppearanceHome), State),
    p("recent_removed", Some(AppearanceHome), State),
    p("recent_cleared_ms", Some(AppearanceHome), State),
    // 1.2 appearance/decorations
    p("seasonal_decor", Some(AppearanceDecorations), Top),
    p("seasonal_decor_no_dock", Some(AppearanceDecorations), Child),
    p("seasonal_desktop_snow", Some(AppearanceDecorations), Top),
    p("seasonal_snow_amount", Some(AppearanceDecorations), Child),
    p("seasonal_snow_density", Some(AppearanceDecorations), Child),
    p("seasonal_snow_size", Some(AppearanceDecorations), Child),
    p("seasonal_snow_speed", Some(AppearanceDecorations), Child),
    p("seasonal_snow_sway", Some(AppearanceDecorations), Child),
    // 1.3 dock/dock
    p("dock_enabled", Some(Dock), Hero),
    p("dock_size", Some(Dock), Top),
    p("dock_side_same", Some(Dock), Child),
    p("dock_side_size", Some(Dock), Child),
    p("dock_side_tall", Some(Dock), Top),
    p("dock_position", Some(Dock), Top),
    p("dock_edge_gap", Some(Dock), Top),
    p("dock_all_monitors", Some(Dock), Top),
    p("dock_apps_where", Some(Dock), Child),
    p("dock_pins_main_only", Some(Dock), Child),
    p("dock_start_main_only", Some(Dock), Child),
    p("dock_autohide", Some(Dock), Top),
    p("dock_autohide_windows", Some(Dock), Child),
    p("dock_autohide_delay", Some(Dock), Child),
    p("dock_autohide_slide", Some(Dock), Child),
    p("dock_reveal_delay", Some(Dock), Child),
    p("dock_reserve", Some(Dock), Top),
    p("dock_fullscreen_ignored_apps", Some(Dock), Top),
    p("shell_hide_taskbar", Some(Dock), Top),
    p("shell_taskbar_fully_hidden", Some(Dock), Child),
    p("dock_minimize_flight", Some(Dock), Child),
    p("dock_gap_menu", Some(Dock), Top),
    // 1.3 dock/look
    p("dock_backdrop_always", Some(DockLook), Top),
    p("dock_maximized_backdrop", Some(DockLook), Top),
    p("dock_bar_app_theme", Some(DockLook), Child),
    p("dock_window_titles", Some(DockLook), Child),
    p("dock_window_title_size", Some(DockLook), Child),
    p("dock_backdrop_hide_maximized", Some(DockLook), Child),
    p("dock_magnify", Some(DockLook), Top),
    p("dock_thin_when_maximized", Some(DockLook), Top),
    p("dock_keep_thin_on_hover", Some(DockLook), Child),
    p("dock_compact_when_thin", Some(DockLook), Child),
    p("dock_middle_low", Some(DockLook), Top),
    p("dock_corner_radius", Some(DockLook), Top),
    p("dock_labels", Some(DockLook), Top),
    p("dock_text_color", Some(DockLook), Top),
    p("dock_lively", Some(DockLook), Top),
    p("dock_start_grow", Some(DockLook), Top),
    p("dock_lock_icons", Some(DockLook), Top),
    // 1.3 dock/start
    p("dock_apps_left", Some(DockStart), Top),
    p("dock_left_centre", Some(DockStart), Top),
    p("dock_left_centre_space", Some(DockStart), Child),
    p("dock_own_start", Some(DockStart), Top),
    p("dock_start_icon", Some(DockStart), Child),
    p("dock_start_app_overview", Some(DockStart), Child),
    p("dock_start_recommended", Some(DockStart), Child),
    p("dock_start_size", Some(DockStart), Child),
    p("dock_power_skip_confirmation", Some(DockStart), Child),
    p("shell_win_key", Some(DockStart), Top),
    p("dock_win_search", Some(DockStart), Child),
    p("dock_search", Some(DockStart), Top),
    p("dock_search_hypersearch", Some(DockStart), Child),
    p("dock_weather_city", Some(DockStart), Top),
    p("dock_weather_location", Some(DockStart), Child),
    // 1.3 dock/apps
    p("dock_hyperisland", Some(DockApps), Top),
    p("dock_hyperisland_lock_keys", Some(DockApps), Child),
    p("dock_hover_previews", Some(DockApps), Top),
    p("dock_preview_size", Some(DockApps), Child),
    p("dock_preview_middle_close", Some(DockApps), Child),
    p("dock_app_menu", Some(DockApps), Top),
    p("dock_scroll_volume", Some(DockApps), Top),
    p("dock_scroll_volume_overall", Some(DockApps), Top),
    p("dock_attention_bounce", Some(DockApps), Top),
    p("dock_app_badges", Some(DockApps), Top),
    p("dock_pins_left", Some(DockApps), Top),
    p("dock_running_divider", Some(DockApps), Top),
    p("dock_recent_apps", Some(DockApps), Top),
    p("dock_hide_recycle_bin", Some(DockApps), Top),
    p("dock_hide_downloads", Some(DockApps), Top),
    p("dock_hide_places", Some(DockApps), State),
    p("dock_show_task_manager", Some(DockApps), Top),
    p("dock_ignored_apps", Some(DockApps), Top),
    // 1.3 dock/tray
    p("shell_tray_host", Some(DockTray), Top),
    p("dock_tray_all_icons", Some(DockTray), Child),
    p("dock_tray_compact", Some(DockTray), Child),
    p("dock_tray_two_rows", Some(DockTray), Child),
    p("dock_status_order", Some(DockTray), Top),
    p("dock_status_hidden", Some(DockTray), Top),
    p("dock_show_desktop", Some(DockTray), Top),
    p("dock_own_control_centre", Some(DockTray), Top),
    p("dock_cc_hidden", Some(DockTray), Child),
    p("dock_monitor_brightness", Some(DockTray), Child),
    p("dock_volume_preview_sound", Some(DockTray), Child),
    p("dock_volume_mixer", Some(DockTray), Child),
    p("dock_volume_right_click_menu", Some(DockTray), Top),
    p("shell_volume_keys", Some(DockTray), Top),
    p("dock_own_calendar", Some(DockTray), Top),
    p("dock_calendar_url", Some(DockTray), Child),
    p("dock_clock_seconds", Some(DockTray), Top),
    p("dock_clock_hide_date", Some(DockTray), Top),
    p("dock_own_notifications", Some(DockTray), Top),
    p("dock_battery_level", Some(DockTray), Top),
    p("dock_battery_block", Some(DockTray), Child),
    p("dock_language_hint", Some(DockTray), Top),
    // 1.3 dock/alttab
    p("shell_own_switcher", Some(DockAltTab), Hero),
    p("dock_switcher_hover_selects", Some(DockAltTab), Top),
    p("dock_switcher_glass", Some(DockAltTab), Top),
    p("dock_switcher_leave_grave", Some(DockAltTab), Top),
    // 1.3 dock/desktop
    p("shell_desktop_cover", Some(DockDesktop), Hero),
    p("desktop_show_icons", Some(DockDesktop), Top),
    p("desktop_corner_radius", Some(DockDesktop), Top),
    p("desktop_live_wallpaper", Some(DockDesktop), Top),
    p("desktop_copy_windows", Some(DockDesktop), Top),
    p("desktop_icon_this_pc", Some(DockDesktop), Top),
    p("desktop_icon_user_files", Some(DockDesktop), Top),
    p("desktop_icon_network", Some(DockDesktop), Top),
    p("desktop_icon_recycle_bin", Some(DockDesktop), Top),
    p("desktop_icon_control_panel", Some(DockDesktop), Top),
    // 1.4 files/view
    p("show_extensions", Some(FilesView), Top),
    p("hide_shortcut_extensions", Some(FilesView), Child),
    p("hide_shortcut_arrows", Some(FilesView), Top),
    p("show_overlays", Some(FilesView), Top),
    p("show_checkboxes", Some(FilesView), Top),
    p("parent_row", Some(FilesView), Top),
    p("show_hidden", Some(FilesView), Top),
    p("show_system_files", Some(FilesView), Child),
    p("show_dot_files", Some(FilesView), Child),
    p("show_thumbnails", Some(FilesView), Top),
    p("list_thumbnails", Some(FilesView), Child),
    p("video_badge", Some(FilesView), Child),
    p("video_badge_corner", Some(FilesView), Child),
    p("thumb_app_badge", Some(FilesView), Child),
    p("windows_placeholder_icons", Some(FilesView), Child),
    p("windows_preview_icons", Some(FilesView), Child),
    p("own_thumbnails", Some(FilesView), State),
    p("compact_items", Some(FilesView), Top),
    p("alternating_rows", Some(FilesView), Top),
    p("tile_name_lines", Some(FilesView), Top),
    p("tile_size_line", Some(FilesView), Top),
    p("heatmap", Some(FilesView), Top),
    p("heatmap_style", Some(FilesView), Child),
    // 1.4 files/layout
    p("sync_layout", Some(FilesLayout), Top),
    p("default_view", Some(FilesLayout), Top),
    p("default_row_size", Some(FilesLayout), Top),
    p("default_grid_size", Some(FilesLayout), Top),
    p("default_sort", Some(FilesLayout), Top),
    p("default_sort_desc", Some(FilesLayout), Top),
    p("folders_first", Some(FilesLayout), Top),
    p("default_group", Some(FilesLayout), Top),
    p("files_first", Some(FilesLayout), State),
    p("default_sort_then", Some(FilesLayout), State),
    p("list_columns_first", Some(FilesLayout), State),
    p("list_item_width", Some(FilesLayout), State),
    p("columns", Some(FilesLayout), Child),
    // 1.4 files/behaviour
    p("single_click", Some(FilesBehaviour), Top),
    p("double_click_up", Some(FilesBehaviour), Top),
    p("ctrl_double_new_tab", Some(FilesBehaviour), Top),
    p("this_pc_opens_home", Some(FilesBehaviour), Top),
    p("item_hover_details", Some(FilesBehaviour), Top),
    p("type_to_filter", Some(FilesBehaviour), Top),
    p("type_to_search", Some(FilesBehaviour), Top),
    p("filter_arrow_navigation", Some(FilesBehaviour), Top),
    p("select_on_hover", Some(FilesBehaviour), Top),
    p("row_selection_box", Some(FilesBehaviour), Top),
    p("details_name_only", Some(FilesBehaviour), Top),
    p("select_previous_on_up", Some(FilesBehaviour), Top),
    // 1.4 files/delete
    p("delete_to_bin", Some(FilesDelete), Top),
    p("fast_recycle", Some(FilesDelete), Child),
    p("confirm_delete", Some(FilesDelete), Top),
    p("warn_extension_change", Some(FilesDelete), Top),
    p("fix_name_characters", Some(FilesDelete), Top),
    p("rename_several_in_place", Some(FilesDelete), Top),
    p("rename_new_item", Some(FilesDelete), Top),
    // 1.4 files/copy
    p("plain_drag", Some(FilesCopy), Top),
    p("spring_folders", Some(FilesCopy), Top),
    p("paste_image_format", Some(FilesCopy), Top),
    p("fast_file_ops", Some(FilesCopy), Top),
    p("copy_disk_kinds", Some(FilesCopy), Child),
    p("wsl_drop_zone", Some(FilesCopy), Child),
    p("copy_verify", Some(FilesCopy), Child),
    p("copy_speed_limit", Some(FilesCopy), Child),
    p("copy_queue_one", Some(FilesCopy), Top),
    p("transfer_progress", Some(FilesCopy), Top),
    p("status_clear_hours", Some(FilesCopy), Top),
    p("notify_long_ops", Some(FilesCopy), Top),
    p("sound_long_ops", Some(FilesCopy), Top),
    // 1.4 files/archives
    p("browse_archives", Some(FilesArchives), Top),
    p("archives_open_in", Some(FilesArchives), Child),
    p("archive_remember_passwords", Some(FilesArchives), Top),
    p("quick_compress", Some(FilesArchives), Top),
    p("quick_extract", Some(FilesArchives), Top),
    p("open_after_extract", Some(FilesArchives), Top),
    p("extract_taken", Some(FilesArchives), Top),
    p("archive_choices", Some(FilesArchives), State),
    p("convert_defaults", Some(FilesArchives), State),
    // 1.4 files/sizes
    p("calculate_folder_sizes", Some(FilesSizes), Top),
    p("folder_sizes_on_network", Some(FilesSizes), Child),
    p("folder_size_on_disk", Some(FilesSizes), Child),
    p("folder_size_on_hover", Some(FilesSizes), Top),
    p("preview_folder_size_on_request", Some(FilesSizes), Top),
    p("folder_sizes_everything", Some(FilesSizes), Top),
    p("duplicates_min_mb", Some(FilesSizes), Top),
    // 1.4 files/aliases
    p("folder_aliases", Some(FilesAliases), Top),
    // 1.4 files/filetypes
    p("open_rules", Some(FilesTypes), Top),
    p("open_packaged_alone", Some(FilesTypes), Top),
    // 1.5 tabs/opening
    p("launch_in_new_window", Some(TabsOpening), Top),
    p("reuse_window_on_launch", Some(TabsOpening), Top),
    p("reuse_existing_tab", Some(TabsOpening), Top),
    p("open_folders_in_new_tab", Some(TabsOpening), Top),
    p("pages_in_new_tab", Some(TabsOpening), Top),
    p("sessions_in_this_window", Some(TabsOpening), Top),
    p("startup", Some(TabsOpening), Top),
    p("startup_pages", Some(TabsOpening), Child),
    p("restore_session", Some(TabsOpening), State),
    p("session_tabs", Some(TabsOpening), State),
    p("session_active", Some(TabsOpening), State),
    p("session_panes", Some(TabsOpening), State),
    p("session_tab_marks", Some(TabsOpening), State),
    p("saved_sessions", Some(TabsOpening), State),
    // 1.5 tabs/tabs
    p("new_tab_opens", Some(Tabs), Top),
    p("new_tab_folder", Some(Tabs), Child),
    p("new_tab_address", Some(Tabs), Top),
    p("new_tabs_beside", Some(Tabs), Top),
    p("focus_new_tab", Some(Tabs), Top),
    p("last_tab_close", Some(Tabs), Top),
    p("double_click_closes_tab", Some(Tabs), Top),
    p("tab_close_buttons", Some(Tabs), Top),
    p("tabs_fit_names", Some(Tabs), Top),
    p("tab_shows_path", Some(Tabs), Top),
    p("tab_terminal_button", Some(Tabs), Top),
    p("tabs_reach_top", Some(Tabs), Top),
    p("vertical_tabs", Some(Tabs), Top),
    p("vertical_tabs_collapsed", Some(Tabs), Child),
    p("vertical_tabs_width", Some(Tabs), State),
    p("ctrl_number_tabs", Some(Tabs), Top),
    p("ctrl_9_last_tab", Some(Tabs), Child),
    // 1.5 tabs/dualpane
    p("dual_pane_new_tabs", Some(DualPane), Top),
    p("reveal_single_pane", Some(DualPane), Child),
    p("dual_pane_vertical", Some(DualPane), Top),
    p("dual_pane_close", Some(DualPane), Top),
    p("dual_pane_paths", Some(DualPane), Top),
    p("pane_nav_buttons", Some(DualPane), Top),
    p("dual_pane_tab_titles", Some(DualPane), Top),
    p("dual_pane_tab_card", Some(DualPane), Top),
    p("dual_pane_split", Some(DualPane), State),
    // 1.6 contextmenu
    p("menu", Some(ContextMenu), Top),
    p("menu_show_all", Some(ContextMenu), Top),
    p("show_flatten", Some(ContextMenu), Top),
    p("menu_side_buttons", Some(ContextMenu), Top),
    // 1.7 preview/pane
    p("preview_open", Some(PreviewPane), Top),
    p("preview_position", Some(PreviewPane), Child),
    p("preview_details", Some(PreviewPane), Child),
    p("preview_autoplay_video", Some(PreviewPane), Child),
    p("preview_narrow_mode", Some(PreviewPane), Child),
    p("preview_compare", Some(PreviewPane), Child),
    p("preview_width", Some(PreviewPane), State),
    p("preview_height", Some(PreviewPane), State),
    p("preview_picture_height", Some(PreviewPane), State),
    // 1.7 preview/directlook
    p("directlook_enabled", Some(DirectLook), Hero),
    p("space_quicklook", Some(DirectLook), Top),
    p("space_seer", Some(DirectLook), Top),
    p("quicklook_path", Some(DirectLook), Child),
    p("look_pictures_open", Some(DirectLook), Top),
    // 1.8 search/hypersearch
    p("quick_search", Some(HyperSearch), Hero),
    p("quick_search_keys", Some(HyperSearch), Top),
    p("quick_search_file_limit", Some(HyperSearch), Top),
    p("web_search", Some(HyperSearch), Top),
    p("quick_search_bookmarks", Some(HyperSearch), Top),
    p("quick_search_recent", Some(HyperSearch), Top),
    p("quick_search_bar", Some(HyperSearch), Top),
    p("quick_search_bar_moved", Some(HyperSearch), Child),
    // 1.8 search/files
    p("name_index", Some(SearchFiles), Top),
    p("index_hard_drives", Some(SearchFiles), Child),
    p("index_drives", Some(SearchFiles), Child),
    p("index_clouds", Some(SearchFiles), Child),
    p("index_excluded", Some(SearchFiles), Child),
    p("search_index", Some(SearchFiles), Top),
    p("search_max_results", Some(SearchFiles), State),
    p("search_history", Some(SearchFiles), State),
    // 1.9 input/shortcuts
    p("keybindings", Some(Shortcuts), Top),
    p("palette_folder_history", Some(Shortcuts), Top),
    p("tab_focus_cycle", Some(Shortcuts), Top),
    p("backspace_to_parent", Some(Shortcuts), Top),
    p("tc_keys", Some(Shortcuts), Top),
    p("tc_confirm_ops", Some(Shortcuts), Child),
    p("tc_arrows_unmark", Some(Shortcuts), Child),
    // 1.9 input/global
    p("shell_clip_panel", Some(ShortcutsGlobal), Top),
    p("emoji_panel", Some(ShortcutsGlobal), Top),
    p("usb_stop_hotkey", Some(ShortcutsGlobal), Top),
    p("usb_stop_hotkey_keys", Some(ShortcutsGlobal), Child),
    p("snip_autosave", Some(ShortcutsGlobal), Top),
    p("snip_sound", Some(ShortcutsGlobal), Top),
    // 1.9 input/mouse
    p("smooth_scroll", Some(Mouse), Top),
    p("ctrl_wheel_layouts", Some(Mouse), Top),
    p("ctrl_wheel_scrolls", Some(Mouse), Top),
    p("pinch_zoom", Some(Mouse), Top),
    // 1.9 input/hypermouse
    p("cursor_blur", Some(HyperMouse), Top),
    p("cursor_blur_opacity", Some(HyperMouse), Child),
    p("cursor_blur_length", Some(HyperMouse), Child),
    p("cursor_blur_speed", Some(HyperMouse), Child),
    p("cursor_blur_hide", Some(HyperMouse), Child),
    p("cursor_shake", Some(HyperMouse), Top),
    // 1.10 Add-on store
    p("addons_auto_update", Some(AddonStore), Top),
    // 1.10 HyperDownload
    p("hd_downloads", Some(AddonHyperDownload), Top),
    p("hd_own_window", Some(AddonHyperDownload), Top),
    p("hd_pinned_top", Some(AddonHyperDownload), Top),
    // 1.10 HyperTask
    p("dock_hypertask", Some(AddonHyperTask), Top),
    p("hypertask_key", Some(AddonHyperTask), Top),
    // 1.10 hypersnip
    p("hypersnip_snip", Some(AddonHypersnip), Top),
    // 1.10 hyperdrive
    p("hyperdrive_enabled", Some(AddonHyperdrive), Top),
    p("hyperdrive_letters", Some(AddonHyperdrive), State),
    // 1.10 addons/ferry
    p("ferry_enabled", Some(Ferry), Hero),
    p("ferry_visibility", Some(Ferry), Child),
    p("ferry_name", Some(Ferry), Child),
    p("ferry_inbox", Some(Ferry), Child),
    p("ferry_auto_accept_trusted", Some(Ferry), Child),
    // 1.11 Language and region
    p("language", Some(Language), Top),
    p("date_format", Some(Language), Top),
    p("decimal_sizes", Some(Language), Top),
    p("binary_prefixes", Some(Language), Top),
    // 1.11 Updates
    p("auto_update", Some(Updates), Top),
    p("beta_updates", Some(Updates), Top),
    p("show_whats_new", Some(Updates), Top),
    p("dismissed_update", Some(Updates), Top),
    // 1.11 Performance
    p("renderer", Some(Performance), Top),
    p("thumb_cache_mb", Some(Performance), Top),
    p("thumb_disk_cache", Some(Performance), Top),
    p("thumb_disk_mb", Some(Performance), Child),
    // 1.11 Tools
    p("terminal_path", Some(Tools), Top),
    p("terminal_profile", Some(Tools), Child),
    p("terminal_arguments", Some(Tools), Child),
    p("text_editor_path", Some(Tools), Top),
    p("ide_path", Some(Tools), Top),
    p("ide_button", Some(Tools), Child),
    p("git_integration", Some(Tools), Top),
    p("git_path", Some(Tools), Child),
    p("state_api", Some(Tools), Top),
    // 1.12 Help and tips
    p("quick_setup_closed", Some(Help), Top),
    p("tips_off", Some(Help), Top),
    // 1.14 not settings
    p("strip_answered_ms", None, Bookkeeping),
    p("discord_shown_ms", None, Bookkeeping),
    p("discord_answered_ms", None, Bookkeeping),
    p("discord_next_ms", None, Bookkeeping),
    p("review_shown_ms", None, Bookkeeping),
    p("review_answered_ms", None, Bookkeeping),
    p("review_next_ms", None, Bookkeeping),
    p("donate_never", None, Bookkeeping),
    p("donate_next_ms", None, Bookkeeping),
    p("donate_seen", None, Bookkeeping),
    p("first_start_ms", None, Bookkeeping),
    p("star_asked", None, Bookkeeping),
    p("starts", None, Bookkeeping),
    p("adaptive_offered", None, Bookkeeping),
    p("background_offered", None, Bookkeeping),
    p("background_notice_due", None, Bookkeeping),
    p("flight_offered", None, Bookkeeping),
    p("live_wallpaper_offered", None, Bookkeeping),
    p("live_wallpaper_notice_due", None, Bookkeeping),
    p("quick_setup_clicked", None, Bookkeeping),
    p("tip_answered_ms", None, Bookkeeping),
    p("tips_done", None, Bookkeeping),
    p("tips_waiting", None, Bookkeeping),
    p("seasonal_notice", None, Bookkeeping),
    p("seasonal_strip_seen", None, Bookkeeping),
    p("seasonal_reset_done", None, Bookkeeping),
    p("whats_new_seen", None, Bookkeeping),
    p("dock_one_switch", None, Bookkeeping),
    p("parts_unnamed_in_old_file", None, Bookkeeping),
    p("window", None, Bookkeeping),
    p("window_display", None, Bookkeeping),
    p("props_size", None, Bookkeeping),
    ]
};

/// What a setting needs before it does anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Needs {
    /// Nothing: it is the switch that starts the dock.
    Nothing,
    /// The dock runs: the islands, the panels and the shell host are all one process, started only by the dock switch.
    DockOn,
    /// The dock runs and hides automatically: the settings of how it hides and comes back do nothing otherwise (the user, 2026-12-20:
    /// "Slide away" looked like a setting of its own while auto-hide was off).
    AutoHide,
    /// The dock runs with HyperIsland on: the settings of what HyperIsland shows.
    HyperIsland,
}

impl Needs {
    /// Whether the control can be used with these settings.
    pub(crate) fn met(self, s: &Settings) -> bool {
        match self {
            Needs::Nothing => true,
            Needs::DockOn => s.dock_enabled,
            Needs::AutoHide => s.dock_enabled && s.dock_autohide,
            Needs::HyperIsland => s.dock_enabled && s.dock_hyperisland,
        }
    }

    /// The one line shown under a control that cannot be used yet.
    pub(crate) fn reason(self) -> &'static str {
        match self {
            Needs::Nothing => "",
            Needs::DockOn => t!("Dock kapalı: bu ayar yalnızca Dock çalışırken işe yarar. Açmak için sayfanın başındaki Dock anahtarını kullanın."),
            Needs::AutoHide => t!("Otomatik gizleme kapalı: bu ayar yalnızca \"Dock'u otomatik gizle\" açıkken işe yarar."),
            Needs::HyperIsland => t!("HyperIsland kapalı: bu ayar yalnızca HyperIsland açıkken işe yarar."),
        }
    }
}

/// How an entry is drawn with the current settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RowState {
    /// Fully usable.
    Live,
    /// The dock is off: dimmed, nothing to click, one line says why.
    Inert,
}

/// A row's body as its state draws it: an inert one dimmed (the opacity is the body's own: it reaches the icon, the texts and
/// the control).
pub(crate) fn dimmed<E: Styled>(body: E, state: RowState) -> E {
    if state == RowState::Inert { body.opacity(0.55) } else { body }
}

/// The line under an inert row that says what it needs.
pub(crate) fn reason_line(p: &Palette, needs: Needs) -> Div {
    note_line(p, needs.reason(), false)
}

/// A line under a row, lined up with the row's texts: why it is inert, or another note about it (`warning` in the danger colour).
pub(crate) fn note_line(p: &Palette, text: impl Into<SharedString>, warning: bool) -> Div {
    div().pl(px(50.)).pr_4().pb_3().text_xs().text_color(if warning { p.danger } else { p.text_secondary }).child(text.into())
}

/// What stands where a switch would be on an inert row: its state, with nothing to click.
pub(crate) fn inert_switch(id: &'static str, p: &Palette, on: bool) -> AnyElement {
    // over glass the same liquid switch as the live ones (a click does nothing); the card around it is dimmed
    if p.liquid {
        return switch(id, p, on, |_, _| {});
    }
    h_flex()
        .gap_3()
        .items_center()
        .child(div().text_sm().text_color(p.text_secondary).child(if on { t!("Açık") } else { t!("Kapalı") }))
        .child(
            h_flex()
                .w(px(40.))
                .h(px(20.))
                .px(px(3.))
                .items_center()
                .rounded_full()
                .border_1()
                .border_color(p.text_secondary)
                .when(on, |d| d.justify_end())
                .child(div().size(px(12.)).rounded_full().bg(p.text_secondary)),
        )
        .into_any_element()
}

/// What stands where any other control would be on an inert row: the current value in a plain box, nothing to click.
pub(crate) fn inert_value(p: &Palette, text: String) -> AnyElement {
    div().h(px(32.)).px_3().flex().items_center().rounded(crate::theme::RADIUS_SM).border_1().border_color(p.border).text_sm().child(text).into_any_element()
}

// ---------------------------------------------------------------- the Modified bar and the row's menu (design 4.3, step M9)

/// The settings file as a table, made once per page drawn: what every row's Modified bar compares with the defaults. It is the
/// compare `settings_reset::changed_on` makes, so a row shows the bar exactly when the page's reset would put that row back.
pub(crate) struct Changes(toml::Table);

impl Changes {
    pub(crate) fn of(s: &Settings) -> Self {
        Changes(toml::Table::try_from(s).unwrap_or_default())
    }

    /// Whether any of `fields` differs from its value in `Settings::default()`.
    pub(crate) fn any(&self, fields: &[&str]) -> bool {
        let defaults = default_table();
        fields.iter().any(|f| self.0.get(*f) != defaults.get(*f))
    }
}

/// `Settings::default()` as a table, made once: the defaults do not change while the program runs, and every page drawn compares
/// each of its rows with them.
fn default_table() -> &'static toml::Table {
    static DEFAULTS: std::sync::OnceLock<toml::Table> = std::sync::OnceLock::new();
    DEFAULTS.get_or_init(|| toml::Table::try_from(Settings::default()).unwrap_or_default())
}

/// What a row's … menu and its Modified bar know about the row.
#[derive(Clone)]
pub(crate) struct RowMenu {
    /// The row's own id: the button's and the bar's element ids are made from it.
    pub id: &'static str,
    /// The fields the row's control writes: the bar shows while one of them differs from its default.
    pub fields: Vec<&'static str>,
    /// Where the row is, as Turkish sources: "Ayarlar", the category, the page (when the category has more than one) and the title.
    pub path: Vec<&'static str>,
    /// The default in words ("Kapalı"), for "Varsayılana döndür (Kapalı)" and the bar's tip; `None` where no short word says it (a
    /// text, a list).
    pub default: Option<String>,
    /// Puts the row back to its default. Through the control's own setter where it has one, so what a setter keeps together (the
    /// Dock's style and its backdrop) stays together. `None`: the row cannot be reset from here (it is held, as the Dock switch is
    /// while rustyfiles is the shell).
    pub reset: Option<std::rc::Rc<dyn Fn(&mut Settings)>>,
}

/// The group the … button shows with: hovering anywhere on the row brings it up (`group_hover` finds the innermost row).
const ROW_GROUP: &str = "set-row";

/// A setting's card with the Modified bar and the … menu (design 4.3): the card's shell around `body` (the row as the page draws
/// it, dimmed or not), the … button after it, and a right-click anywhere on the card opening the same menu. The caller adds the
/// lines that go under the row.
pub(crate) fn card_for(p: &Palette, row: RowMenu, changed: bool, body: impl IntoElement) -> Div {
    let menu = row.clone();
    crate::settings_view::shell(p)
        .relative()
        .group(ROW_GROUP)
        .on_mouse_down(MouseButton::Right, move |ev: &MouseDownEvent, window, cx| {
            open_row_menu(&menu, ev.position, window, cx);
            cx.stop_propagation();
        })
        // (the … button stands outside the row's body, so a dimmed row's opacity does not reach it: the one way to reset a row
        // whose parent is off stays readable)
        .child(h_flex().w_full().items_center().child(div().flex_1().min_w_0().child(body)).child(menu_button(p, row.clone())))
        .when(changed, |d| d.child(modified_bar(p, &row)))
}

/// The 3 px accent bar at the card's left edge while the row differs from its default, with the default in its tip.
fn modified_bar(p: &Palette, row: &RowMenu) -> AnyElement {
    let tip: SharedString = changed_tip(row.default.as_deref()).into();
    // (the bar is 3 px, its hit area 8 px, so the tip can be found with the mouse)
    let bar = div()
        .id(ElementId::Name(format!("{}-changed", row.id).into()))
        .absolute()
        .left_0()
        .top(px(10.))
        .bottom(px(10.))
        .w(px(8.))
        .child(div().h_full().w(px(3.)).rounded(px(2.)).bg(p.accent))
        .tooltip(move |_, cx| rf_ui::tooltip::text(tip.clone(), cx));
    if crate::settings::animations() {
        bar.with_animation(ElementId::Name(format!("{}-changed-fade", row.id).into()), Animation::new(rf_ui::tokens::motion::QUICK), |el, t| el.opacity(t))
            .into_any_element()
    } else {
        bar.into_any_element()
    }
}

/// The … button at the row's end: drawn on hover only (it keeps its room, so nothing moves when it comes), 32 px to hit.
fn menu_button(p: &Palette, row: RowMenu) -> AnyElement {
    let pressed = p.pressed;
    div()
        .id(ElementId::Name(format!("{}-menu", row.id).into()))
        .flex_shrink_0()
        .size(px(32.))
        .mr(rf_ui::tokens::space::SM)
        .flex()
        .items_center()
        .justify_center()
        .rounded(crate::theme::RADIUS_SM)
        .cursor_pointer()
        .opacity(0.)
        .group_hover(ROW_GROUP, |s| s.opacity(1.))
        .hover(move |s| s.bg(pressed))
        .tooltip(|_, cx| rf_ui::tooltip::text(t!("Diğer seçenekler"), cx))
        .child(rf_ui::Icon::new(rf_ui::IconName::Ellipsis).size(rf_ui::tokens::icon::SM).text_color(p.text_secondary))
        .on_click(move |ev: &ClickEvent, window, cx| {
            open_row_menu(&row, ev.position(), window, cx);
            cx.stop_propagation();
        })
        .into_any_element()
}

/// The row's menu: Reset to default (only while the row differs and the reset brings it back) and Copy path, in the interface's
/// language and, outside English, in English too (the answers on Discord and GitHub are written in English).
pub(crate) fn open_row_menu(row: &RowMenu, pos: Point<Pixels>, window: &mut Window, cx: &mut App) {
    use crate::fluent_menu::{Item, Menu, MenuIcon};
    let s = cx.global::<Settings>().clone();
    let can_reset = row.reset.as_ref().is_some_and(|reset| {
        let mut after = s.clone();
        reset(&mut after);
        Changes::of(&s).any(&row.fields) && !Changes::of(&after).any(&row.fields)
    });
    let reset = row.reset.clone();
    let mut items = vec![
        Item::action(reset_label(row.default.as_deref()), MenuIcon::Lucide(rf_ui::IconName::RotateCcw), move |window, cx| {
            if let Some(reset) = reset.clone() {
                crate::settings::update(cx, |s| reset(s));
            }
            window.refresh();
        })
        .enabled(can_reset),
    ];
    let path = row.path.clone();
    items.push(Item::action(t!("Yolu kopyala"), MenuIcon::Lucide(rf_ui::IconName::Copy), move |_, cx| {
        cx.write_to_clipboard(ClipboardItem::new_string(path_words(&path, false)));
    }));
    if crate::i18n::active().resolve() != crate::i18n::Lang::En {
        let path = row.path.clone();
        items.push(Item::action(t!("Yolu İngilizce kopyala"), MenuIcon::None, move |_, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(path_words(&path, true)));
        }));
    }
    crate::fluent_menu::show(Menu { quick: Vec::new(), items }, pos, window, cx);
}

/// "Varsayılana döndür (Kapalı)", or without the brackets when no short word says the default.
pub(crate) fn reset_label(default: Option<&str>) -> String {
    match default {
        Some(word) => format!("{} ({word})", t!("Varsayılana döndür")),
        None => t!("Varsayılana döndür").to_string(),
    }
}

/// The bar's tip: "Değiştirildi · varsayılan: Kapalı".
pub(crate) fn changed_tip(default: Option<&str>) -> String {
    match default {
        Some(word) => format!("{} · {} {word}", t!("Değiştirildi"), t!("varsayılan:")),
        None => t!("Değiştirildi").to_string(),
    }
}

/// A row's path as one line ("Ayarlar › Dock ve kabuk › Dock › Dock'u otomatik gizle"): each part in the interface's language, or
/// in English (`english`) from the English table, the Turkish source where it has no English.
pub(crate) fn path_words(path: &[&'static str], english: bool) -> String {
    path.iter()
        .map(|part| {
            if english {
                rf_i18n::i18n_en::EN.iter().find(|(tr, _)| tr == part).map_or(*part, |(_, en)| *en)
            } else {
                crate::i18n::t(part)
            }
        })
        .collect::<Vec<_>>()
        .join(" › ")
}

/// The place of `field`, if it is a field of `Settings`.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn place_of(field: &str) -> Option<&'static Place> {
    PLACEMENT.iter().find(|p| p.field == field)
}

/// The names of the fields of `struct Settings`, read from its source in declaration order (the way the Dock page's tests read
/// it), so the tests see a new field the moment it is written, even one that leaves no key in the default's file.
#[cfg(test)]
pub(crate) fn struct_fields() -> Vec<&'static str> {
    let src = include_str!("../../rf-settings/src/lib.rs");
    let body = src.split_once("\npub struct Settings {").expect("struct Settings in rf-settings").1;
    let body = body.split_once("\n}").expect("the end of struct Settings").0;
    body.lines()
        .filter_map(|l| {
            let rest = l.trim_start().strip_prefix("pub ")?;
            let (name, _) = rest.split_once(':')?;
            let name = name.trim();
            name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_').then_some(name)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Guard 1 of the design (5.2): every field of `Settings` has exactly one home in the table, and the table names nothing
    /// else. A new field fails here until it is placed.
    #[test]
    fn every_struct_field_is_placed_once() {
        let fields = struct_fields();
        assert!(fields.len() >= 479, "the source scan found too little: {}", fields.len());
        let mut seen = HashSet::new();
        let twice: Vec<&str> = PLACEMENT.iter().map(|p| p.field).filter(|f| !seen.insert(*f)).collect();
        assert!(twice.is_empty(), "fields placed twice: {twice:?}");
        let missing: Vec<&str> = fields.iter().copied().filter(|f| place_of(f).is_none()).collect();
        assert!(missing.is_empty(), "fields of Settings with no place (add each to PLACEMENT, design section 1): {missing:?}");
        let unknown: Vec<&str> = PLACEMENT.iter().map(|p| p.field).filter(|f| !fields.contains(f)).collect();
        assert!(unknown.is_empty(), "placed names that are not fields of Settings: {unknown:?}");
        // a page for every setting, none for the bookkeeping
        let wrong: Vec<&str> = PLACEMENT.iter().filter(|p| p.page.is_none() != (p.role == Role::Bookkeeping)).map(|p| p.field).collect();
        assert!(wrong.is_empty(), "a setting with no page, or bookkeeping with one: {wrong:?}");
    }

    /// Guard 2 of the design (5.2), in the form it has until the resets are derived from the registry (M25): the reset lists
    /// and the table agree on what is a setting. Bookkeeping is exactly what no reset touches and that has no page; every
    /// setting is reset by a page or by the reset-all, or kept as this PC's own.
    #[test]
    fn the_reset_lists_agree_with_the_placement() {
        use crate::settings_reset as r;
        let kept: HashSet<&str> = r::KEEP_ALWAYS.iter().chain(r::KEEP_PRIVATE.iter()).copied().collect();
        let on_pages: HashSet<&str> = r::FIELDS_ON.iter().flat_map(|(_, f)| f.iter().copied()).collect();
        let reset_all: HashSet<&str> = r::ONLY_RESET_ALL.iter().copied().collect();
        for place in PLACEMENT {
            let f = place.field;
            if place.role == Role::Bookkeeping {
                assert!(kept.contains(f), "{f} is bookkeeping (design 1.14) but a reset touches it");
                assert!(!on_pages.contains(f) && !reset_all.contains(f), "{f} is bookkeeping but on a reset list");
            } else {
                assert!(!r::KEEP_ALWAYS.contains(&f), "{f} has a page but is in KEEP_ALWAYS");
                assert!(on_pages.contains(f) || reset_all.contains(f) || kept.contains(f), "{f} has a page but nothing resets or keeps it");
            }
        }
    }

    /// The new pages that the rows of each old sub-page go to (design section 1, with 4.13 for the sub-pages that reset
    /// nothing). An old page can split over several new ones, so this is a list; until M25 derives the resets from the
    /// registry, it is what holds the hand-kept `FIELDS_ON` lists against the table page by page. The match has no `_` arm,
    /// so a new old-style sub-page fails to build here until it is mapped.
    fn new_pages_of(sub: crate::settings_nav::Sub) -> &'static [Page] {
        use crate::settings_nav::Sub as S;
        use Page::*;
        match sub {
            // quick_setup_closed and tips_off (the first-run card and the tips) move to Help, startup to TabsOpening
            S::GeneralLanguage => &[Language, Help, TabsOpening],
            S::GeneralStartup => &[WindowsStartup, Help, TabsOpening],
            S::GeneralOps => &[FilesCopy],
            S::GeneralBackup => &[Backup],
            S::GeneralSeasonal => &[AppearanceDecorations],
            S::AppearanceTheme => &[AppearanceTheme, AppearanceGlass, AppearanceText],
            S::AppearanceWindow => &[AppearanceWindow, AppearanceText],
            S::AppearanceBars => &[AppearanceBars, AppearanceWindow, AppearanceTheme],
            S::AppearanceSidebar => &[AppearanceSidebar, AppearanceText, AppearanceWindow],
            S::AppearanceHome => &[AppearanceHome],
            S::Tabs => &[Tabs, TabsOpening],
            S::TwinPane => &[DualPane],
            S::FilesView => &[FilesView, FilesLayout],
            S::FilesLayout => &[FilesLayout, Mouse],
            S::FilesBehaviour => &[FilesBehaviour, FilesView, AppearanceBars, Shortcuts, TabsOpening],
            S::FilesDelete => &[FilesDelete],
            S::FilesCopy => &[FilesCopy],
            S::FilesArchives => &[FilesArchives],
            S::FilesSizes => &[FilesSizes],
            S::FilesPreview => &[PreviewPane, FilesSizes],
            S::Tags => &[FilesTags],
            S::Aliases => &[FilesAliases],
            S::FileTypes => &[FilesTypes],
            S::ContextMenu => &[ContextMenu, AppearanceWindow],
            S::Shortcuts => &[Shortcuts, ShortcutsGlobal],
            S::Scrolling => &[Mouse],
            S::HyperMouse => &[HyperMouse],
            S::HyperSearch => &[HyperSearch],
            S::FileSearch => &[SearchFiles],
            S::DockGeneral => &[Dock, DockLook, DockStart, DockApps, DockTray, DockAltTab, DockDesktop, AppearanceGlass, AddonHyperTask],
            S::DockLeft => &[DockStart, Dock],
            S::DockMiddle => &[DockApps, Dock, DockLook],
            S::DockRight => &[DockTray],
            S::Desktop => &[DockDesktop],
            S::Integration => &[WindowsExplorer, WindowsDialogs],
            S::LookWindow => &[DirectLook],
            S::LookContent | S::LookTypes => &[DirectLookContent],
            S::Addons => &[AddonStore, AddonHyperDownload, AddonHyperTask, AddonHypersnip, AddonHyperdrive],
            S::Ferry => &[Ferry],
            S::Organizer => &[Organizer],
            S::Performance => &[Performance, AppearanceWindow],
            S::Admin => &[Permissions],
            S::Developer => &[Tools],
            S::Diagnostics | S::Speed => &[Diagnostics],
            S::About => &[Updates],
        }
    }

    /// Guard 2 of the design (5.2), page by page, until M25: a field that an old page's "Reset to defaults" resets is placed on
    /// one of the new pages that old page's rows go to, so a field reset by the wrong page fails here. And no old page claims a
    /// new page that none of its fields is placed on, so the map above cannot quietly allow more than the lists hold.
    #[test]
    fn each_page_reset_holds_the_fields_placed_on_its_pages() {
        use crate::settings_reset as r;
        for (sub, fields) in r::FIELDS_ON {
            let pages = new_pages_of(*sub);
            for f in fields.iter() {
                let page = place_of(f).and_then(|p| p.page);
                assert!(
                    page.is_some_and(|p| pages.contains(&p)),
                    "{f} is reset by the old page {sub:?}, but it is placed on {page:?}, not on one of {pages:?}"
                );
            }
            if !fields.is_empty() {
                for page in pages {
                    assert!(
                        fields.iter().any(|f| place_of(f).and_then(|p| p.page) == Some(*page)),
                        "{sub:?} is mapped to {page:?}, but none of the fields it resets is placed there"
                    );
                }
            }
        }
    }

    /// Every page has its own address, and an add-on's page is an add-on of `addons.json`.
    #[test]
    fn every_page_has_its_own_address() {
        let mut seen = HashSet::new();
        for page in Page::ALL {
            assert!(seen.insert(page.address()), "{page:?} shares its address");
        }
        let list = include_str!("../../../addons.json");
        for page in [Page::AddonHyperDownload, Page::AddonHyperTask, Page::AddonInalterm, Page::AddonHypersnip, Page::AddonHyperdrive] {
            let id = page.address().strip_prefix("addons/").unwrap();
            assert!(list.contains(&format!("\"id\": \"{id}\"")), "{id} is not an add-on of addons.json");
        }
    }
}
