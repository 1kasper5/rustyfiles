//! "İlgili ayarlar" at the end of a Settings sub-page: settings that live on another sub-page but that someone on this one may be
//! looking for. WHY: the settings people did not find where they looked (Discord, 2026-12-06/07: "Kısayol oluştur" looked for among
//! the copying settings while its switch was the context menu's; "Dock boyutu" wanted where "Yan adalar…" was switched on). A link
//! opens the other sub-page with the setting's row marked, as a search result does.
//!
//! The titles are the Turkish source texts the settings are drawn with (`t!`), the key the search marks a row by.

use crate::settings_nav::Sub;

/// The start-at-sign-in switch's title, as `settings_view` draws it on this system.
const START_WITH_SYSTEM: &str =
    if cfg!(target_os = "linux") { "Oturum açıldığında rustyfiles'ı aç" } else { "Windows başladığında rustyfiles'ı aç" };

/// The related settings of a sub-page: (the sub-page it is on, its title).
pub fn related(sub: Sub) -> &'static [(Sub, &'static str)] {
    match sub {
        Sub::FilesCopy => &[(Sub::ContextMenu, "Tüm komutları göster")],
        // (design 1.13: Windows' icons in the menus are a Window setting since M22)
        Sub::ContextMenu => &[(Sub::FilesArchives, "Sıkıştır'a tıklayınca"), (Sub::FilesArchives, "Çıkar'a tıklayınca"), (Sub::AppearanceWindow, "Windows'un simgeleri: menülerde")],
        Sub::FilesArchives => &[(Sub::ContextMenu, "Tüm komutları göster")],
        // (the preview's folder size is a Folder sizes setting since the three met there, design 1.4.7)
        Sub::FilesPreview => &[(Sub::LookWindow, "DirectLook: Boşlukla önizleme"), (Sub::FilesSizes, "Klasör boyutu yalnızca istenince")],
        Sub::FilesBehaviour => &[(Sub::FilesSizes, "Üzerine gelince klasör boyutlarını hesapla")],
        Sub::FileSearch => &[(Sub::HyperSearch, "Web araması"), (Sub::FilesSizes, "Klasör boyutlarını Everything'den al")],
        Sub::FilesSizes => &[(Sub::FileSearch, "rustyfiles'ın ad dizini (hızlı)")],
        Sub::AppearanceWindow => &[(Sub::AppearanceGlass, "Düz Dock (camsız)")],
        // (design 1.13: the other two of the five "compact" places, and the Dock's tray, whose homes are their own pages)
        Sub::AppearanceText => &[(Sub::FilesView, "Sıkışık öğeler"), (Sub::AppearanceWindow, "Kompakt menüler"), (Sub::DockRight, "Tepsi simgeleri sık dursun")],
        // (design 1.2.2: the two other places glass is, whose homes are elsewhere)
        Sub::AppearanceGlass => &[(Sub::DockAltTab, "Değiştiricinin arkasında cam"), (Sub::WindowsDialogs, "Aç / Kaydet penceresinde de HyperGlass")],
        Sub::DockGeneral => &[(Sub::Desktop, "Masaüstü simgelerini göster")],
        Sub::WindowsExplorer => &[(Sub::WindowsStartup, START_WITH_SYSTEM)],
        Sub::Tabs => &[(Sub::TwinPane, "Yeni sekmeleri çift bölmeyle aç")],
        Sub::TwinPane => &[(Sub::Tabs, "Yeni sekme şunu açar")],
        // (design 1.13: what a click does is a mouse question too, but its home is Clicking and selecting)
        Sub::Scrolling => &[(Sub::FilesBehaviour, "Öğeleri tek tıklamayla aç"), (Sub::FilesBehaviour, "Üzerine gelince seç")],
        // (design 1.9.2: the keys whose home is another page, shown with the ones that work everywhere; links, not second switches,
        // so one setting stays one row; the Windows key and Alt+Tab join when the Dock's parts get their switches, M28)
        // (design 1.12: the update rows went to System › Updates, M21; people looked for them on About)
        Sub::About => &[(Sub::Updates, "Güncelleme kanalı")],
        // (design 1.13: the Dock has a performance mode of its own, on the Glass page)
        Sub::Performance => &[(Sub::AppearanceGlass, "Dock performans kipi")],
        // (HyperTask's key is on its add-on's page, M23: the link shows only while HyperTask is installed, `related_rows`)
        Sub::ShortcutsGlobal => &[
            (Sub::HyperSearch, "HyperSearch kısayolu"),
            (Sub::AddonHyperTask, "Ctrl+Shift+Esc HyperTask'i açsın"),
            (Sub::LookContent, "Metinde satır numaraları"),
            (Sub::LookContent, "Metinde sözcük kaydırma"),
        ],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::related;
    use crate::settings_nav::{SUBS, Sub};

    /// The sub-page a setting is drawn on, read from the sources (the same way the placement tests read them): the Dock's and the
    /// desktop's entry tables, else the page functions of `settings_view` with their marks.
    fn sub_of_title(title: &str) -> Option<Sub> {
        if let Some(e) = crate::dock_page::entries().into_iter().find(|e| e.title == title) {
            return Some(e.section.sub());
        }
        if crate::desktop_page::entries().iter().any(|e| e.title == title) {
            return Some(Sub::Desktop);
        }
        let src = include_str!("settings_view.rs");
        // (the Look and feel page function puts each row in a group, `ag(AppearanceGroup::…)`, and a group is a sub-page)
        if let Some(sub) = sub_in_appearance(src, title) {
            return Some(sub);
        }
        // (an add-on's settings are on its page: the arm of `addons_page::addon_settings` they are drawn in)
        if let Some(sub) = sub_in_addon_settings(title) {
            return Some(sub);
        }
        let names: Vec<(String, Sub)> = SUBS.iter().map(|i| (format!("{:?}", i.sub), i.sub)).collect();
        let by_name = |n: &str| names.iter().find(|(s, _)| s == n).map(|x| x.1);
        for (func, home) in [
            ("general", Sub::GeneralLanguage),
            ("files", Sub::FilesView),
            ("advanced", Sub::GeneralBackup),
            ("look", Sub::LookWindow),
            ("layout", Sub::FilesLayout),
            ("quick_search_cards", Sub::HyperSearch),
            ("actions", Sub::Shortcuts),
            ("about", Sub::About),
        ] {
            let start = src.find(&format!("\nfn {func}(")).unwrap_or_else(|| panic!("fn {func}"));
            let end = src[start + 1..].find("\nfn ").map_or(src.len(), |e| start + 1 + e);
            let body = &src[start..end];
            let Some(at) = body.find(&format!("t!(\"{title}\")")) else { continue };
            let before = &body[..at];
            let mark = ["part_at(", "note_as("].iter().filter_map(|m| before.rfind(m)).max();
            return Some(match mark {
                Some(m) => {
                    let line = &before[m..];
                    let s = line.find("Sub::").expect("a mark names a sub") + 5;
                    by_name(&line[s..].chars().take_while(|c| c.is_alphanumeric()).collect::<String>()).expect("a known sub")
                }
                None => home,
            });
        }
        None
    }

    /// The add-on page a row of `addons_page::addon_settings` is on, by the add-on's arm named last before its title.
    fn sub_in_addon_settings(title: &str) -> Option<Sub> {
        let src = include_str!("addons_page.rs");
        let start = src.find("\nfn addon_settings(")?;
        let end = src[start + 1..].find("\nfn ").map_or(src.len(), |e| start + 1 + e);
        let body = &src[start..end];
        let at = body.find(&format!("t!(\"{title}\")"))?;
        let before = &body[..at];
        [
            ("crate::hyperdownload::ID =>", Sub::AddonHyperDownload),
            ("\"hypertask\" =>", Sub::AddonHyperTask),
            ("crate::ctx_menu::INALTERM =>", Sub::AddonInalterm),
            ("\"hypersnip\" =>", Sub::AddonHypersnip),
            ("crate::hyperdrive::ID =>", Sub::AddonHyperdrive),
        ]
        .iter()
        .filter_map(|(arm, sub)| before.rfind(arm).map(|i| (i, *sub)))
        .max_by_key(|x| x.0)
        .map(|x| x.1)
    }

    /// The sub-page of a row of `settings_view::appearance`, by the group named last before its title (`AppearanceGroup::sub`).
    fn sub_in_appearance(src: &str, title: &str) -> Option<Sub> {
        let start = src.find("\nfn appearance(")?;
        let end = src[start + 1..].find("\nfn ").map_or(src.len(), |e| start + 1 + e);
        let body = &src[start..end];
        let at = body.find(&format!("t!(\"{title}\")"))?;
        let g = body[..at].rfind("ag(AppearanceGroup::")? + "ag(AppearanceGroup::".len();
        Some(match body[g..].split(')').next()? {
            "Theme" => Sub::AppearanceTheme,
            "Glass" => Sub::AppearanceGlass,
            "Text" => Sub::AppearanceText,
            "Window" | "WinIcons" => Sub::AppearanceWindow,
            "Tabs" => Sub::Tabs,
            "Toolbar" => Sub::AppearanceBars,
            "Sidebar" => Sub::AppearanceSidebar,
            "Files" => Sub::FilesView,
            "Preview" => Sub::FilesPreview,
            "Home" => Sub::AppearanceHome,
            _ => return None,
        })
    }

    #[test]
    fn every_related_setting_exists_where_it_points() {
        for info in &SUBS {
            for &(to, title) in related(info.sub) {
                assert_ne!(to, info.sub, "{:?} links to itself", info.sub);
                // (guard 10 of the design: a link goes to a page of the list; one this system leaves out, an add-on that is not
                // installed or the Dock on Linux, is not drawn: `settings_view::related_rows`)
                assert!(crate::settings_nav::info(to).ready, "{title} (linked from {:?}) is on a page that is not ready", info.sub);
                assert_eq!(sub_of_title(title), Some(to), "{title} (linked from {:?}) is not on {to:?}", info.sub);
                // (and its English is there: the link is drawn with the setting's own title)
                assert!(crate::i18n_en::EN.iter().any(|(k, _)| *k == title), "{title} has no English");
            }
        }
    }

    /// Guard 11 of the design (5.2) for Shortcuts everywhere, the mirror place of design 1.0 built so far (M20): the keys whose
    /// home is another page are links to that home, not second controls. So its own fields are reset by no other page, and no
    /// field of a linked key is reset (or drawn) here.
    #[test]
    fn the_shortcuts_everywhere_links_are_not_copies() {
        use crate::settings_reset::fields_on;
        let here = fields_on(Sub::ShortcutsGlobal);
        assert!(!here.is_empty(), "the page resets its fields");
        for sub in crate::settings_nav::SUBS.iter().map(|i| i.sub).filter(|s| *s != Sub::ShortcutsGlobal) {
            let fields = fields_on(sub);
            for f in &here {
                assert!(!fields.contains(f), "{f} is on Shortcuts everywhere and is reset by {sub:?} too");
            }
        }
        assert!(!here.contains(&"quick_search_keys"), "HyperSearch's key has its home on HyperSearch's page");
        for &(to, title) in related(Sub::ShortcutsGlobal) {
            assert_ne!(sub_of_title(title), Some(Sub::ShortcutsGlobal), "{title} is drawn on Shortcuts everywhere: a copy");
            assert_ne!(to, Sub::ShortcutsGlobal);
        }
    }
}
