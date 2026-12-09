use std::path::{Path, PathBuf};

use freya::elements::image::{AspectRatio, ImageCover};
use freya::prelude::*;

use crate::components::{Button, Icon, IconType, ScrollArea};
use crate::hooks::{GameEdition, use_edition};
use crate::i18n::t;
use crate::theme::{colors, rounded, text_size};
use crate::ui::border_all_color;

#[derive(Clone, Copy, PartialEq)]
enum ReplayFilter {
    All,
    Java,
    Bedrock,
}

#[derive(Debug, Clone, PartialEq)]
struct ReplayEntry {
    name: String,
    is_bedrock: bool,
    edition: &'static str,
    instance: String,
    path: PathBuf,
    size_bytes: u64,
}

fn dir_or_file_size(path: &Path) -> u64 {
    if path.is_file() {
        return path.metadata().map(|m| m.len()).unwrap_or(0);
    }
    let mut sum = 0u64;
    if let Ok(rd) = std::fs::read_dir(path) {
        for e in rd.flatten() {
            sum += dir_or_file_size(&e.path());
        }
    }
    sum
}

fn scan_java_root(root: &Path, out: &mut Vec<ReplayEntry>) {
    let Ok(rd) = std::fs::read_dir(root) else {
        return;
    };
    for entry in rd.flatten() {
        let inst_path = entry.path();
        if !inst_path.is_dir() {
            continue;
        }
        let inst_name = entry.file_name().to_string_lossy().to_string();
        for (sub, label) in [
            ("flashback", "Java · Flashback"),
            ("replay_recordings", "Java · ReplayMod"),
        ] {
            let dir = inst_path.join(sub);
            if let Ok(files) = std::fs::read_dir(&dir) {
                for f in files.flatten() {
                    let p = f.path();
                    let name = f.file_name().to_string_lossy().to_string();
                    if name.starts_with('.') {
                        continue;
                    }
                    if out.iter().any(|r| r.path == p) {
                        continue;
                    }
                    out.push(ReplayEntry {
                        name,
                        is_bedrock: false,
                        edition: label,
                        instance: inst_name.clone(),
                        size_bytes: dir_or_file_size(&p),
                        path: p,
                    });
                }
            }
        }
    }
}

fn scan_replays() -> Vec<ReplayEntry> {
    let mut out = Vec::new();

    // 1. Gala Client (One) clusters
    if let Ok(clusters_dir) = oneclient_common::paths::clusters_dir() {
        scan_java_root(&clusters_dir, &mut out);
    }
    // 2. Also scan Gala Client (Main & Dev) Java profiles + shared .minecraft
    if let Ok(home) = std::env::var("HOME") {
        let home_p = PathBuf::from(&home);
        for java_base in [
            home_p.join("Library/Application Support/GalaClient/One/.minecraft"),
            home_p.join("Library/Application Support/GalaLauncher/profiles"),
            home_p.join("Library/Application Support/org.stsstudio.gala.dev/profiles"),
            home_p.join("Library/Application Support/NexusLauncher/profiles"),
        ] {
            if java_base.ends_with(".minecraft") {
                for (sub, label) in [
                    ("flashback", "Java · Flashback"),
                    ("replay_recordings", "Java · ReplayMod"),
                ] {
                    let dir = java_base.join(sub);
                    if let Ok(files) = std::fs::read_dir(&dir) {
                        for f in files.flatten() {
                            let p = f.path();
                            let name = f.file_name().to_string_lossy().to_string();
                            if name.starts_with('.') || out.iter().any(|r| r.path == p) {
                                continue;
                            }
                            out.push(ReplayEntry {
                                name,
                                is_bedrock: false,
                                edition: label,
                                instance: "Gala Shared".to_string(),
                                size_bytes: dir_or_file_size(&p),
                                path: p,
                            });
                        }
                    }
                }
            } else {
                scan_java_root(&java_base, &mut out);
            }
        }
    }
    #[cfg(target_os = "windows")]
    if let Ok(appdata) = std::env::var("APPDATA") {
        let base = PathBuf::from(appdata);
        scan_java_root(&base.join("GalaLauncher/profiles"), &mut out);
        scan_java_root(&base.join("org.stsstudio.gala.dev/profiles"), &mut out);
    }

    // 3. Bedrock Edition replays (.flrreplay / .mcpr)
    let mut bedrock_dirs: Vec<PathBuf> = Vec::new();
    if let Ok(home) = std::env::var("HOME") {
        let home = PathBuf::from(home);
        for prefix_root in [
            "GalaClient/bedrock-wine/prefix",
            "GalaLauncher/bedrock-wine/prefix",
            "NexusLauncher/bedrock-wine/prefix",
            "Flarial/macOS/prefix",
        ] {
            let u_root = home
                .join("Library/Application Support")
                .join(prefix_root)
                .join("drive_c/users");
            if let Ok(rd) = std::fs::read_dir(&u_root) {
                for u in rd.flatten() {
                    let p = u.path();
                    if p.is_dir() {
                        bedrock_dirs.push(p.join("AppData/Local/Gala/Client/replays"));
                        bedrock_dirs.push(p.join("AppData/Local/Flarial/Client/replays"));
                    }
                }
            }
        }
    }
    #[cfg(target_os = "windows")]
    if let Ok(local_appdata) = std::env::var("LOCALAPPDATA") {
        let base = PathBuf::from(local_appdata);
        bedrock_dirs.push(base.join("Gala/Client/replays"));
        bedrock_dirs.push(base.join("Flarial/Client/replays"));
    }

    for dir in bedrock_dirs {
        if let Ok(files) = std::fs::read_dir(&dir) {
            for f in files.flatten() {
                let p = f.path();
                let name = f.file_name().to_string_lossy().to_string();
                let lower = name.to_ascii_lowercase();
                if !(lower.ends_with(".flrreplay") || lower.ends_with(".mcpr")) {
                    continue;
                }
                if out.iter().any(|r| r.path == p) {
                    continue;
                }
                let size_bytes = p.metadata().map(|m| m.len()).unwrap_or(0);
                out.push(ReplayEntry {
                    name,
                    is_bedrock: true,
                    edition: "Bedrock · Gala Client",
                    instance: "Minecraft Bedrock".to_string(),
                    path: p,
                    size_bytes,
                });
            }
        }
    }

    out
}

fn format_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

fn open_parent(path: &Path) {
    let target = path.parent().unwrap_or(path);
    let _ = open::that(target);
}

#[derive(PartialEq)]
pub struct Replays;

impl Component for Replays {
    fn render(&self) -> impl IntoElement {
        let global_edition = use_edition();
        let mut replays = use_state(scan_replays);
        let mut filter = use_state(|| ReplayFilter::All);
        let list: Vec<ReplayEntry> = replays
            .read()
            .iter()
            .filter(|r| match *filter.read() {
                ReplayFilter::All => true,
                ReplayFilter::Java => !r.is_bedrock,
                ReplayFilter::Bedrock => r.is_bedrock,
            })
            .cloned()
            .collect();

        let java_count = replays.read().iter().filter(|r| !r.is_bedrock).count();
        let bedrock_count = replays.read().iter().filter(|r| r.is_bedrock).count();

        let mut rows = rect().vertical().width(Size::fill()).spacing(8.);
        if list.is_empty() {
            rows = rows.child(
                rect()
                    .width(Size::fill())
                    .padding(Gaps::new_all(24.))
                    .corner_radius(rounded(12.))
                    .background(colors::component_bg())
                    .border(border_all_color(1., colors::component_border()))
                    .child(
                        label()
                            .text("No replays found for this filter yet. Record a Flashback/ReplayMod replay in Java or a .flrreplay in Bedrock and hit Refresh.")
                            .font_size(text_size(14.))
                            .color(colors::fg_secondary()),
                    ),
            );
        } else {
            let java_thumb = crate::AppAssets::get_bytes("backgrounds/CavesAndCliffs.jpg").unwrap_or_default();
            let bedrock_thumb = crate::AppAssets::get_bytes("bedrock/bedrock_tricky_trials.jpg")
                .or_else(|| crate::AppAssets::get_bytes("backgrounds/BedrockHero.jpg"))
                .unwrap_or_default();

            for item in list {
                let path = item.path.clone();
                let del_path = item.path.clone();
                let thumb = if item.is_bedrock {
                    ("replay-bedrock", bedrock_thumb.clone())
                } else {
                    ("replay-java", java_thumb.clone())
                };
                rows = rows.child(
                    rect()
                        .horizontal()
                        .width(Size::fill())
                        .cross_align(Alignment::Center)
                        .main_align(Alignment::SpaceBetween)
                        .padding(Gaps::new_symmetric(10., 14.))
                        .corner_radius(rounded(10.))
                        .background(colors::component_bg())
                        .border(border_all_color(1., colors::component_border()))
                        .child(
                            rect()
                                .horizontal()
                                .spacing(12.)
                                .cross_align(Alignment::Center)
                                .child(
                                    rect()
                                        .width(Size::px(64.))
                                        .height(Size::px(38.))
                                        .corner_radius(rounded(6.))
                                        .overflow(Overflow::Clip)
                                        .border(border_all_color(
                                            1.,
                                            if item.is_bedrock {
                                                colors::brand()
                                            } else {
                                                colors::component_border()
                                            },
                                        ))
                                        .child(
                                            ImageViewer::new(thumb)
                                                .width(Size::fill())
                                                .height(Size::fill())
                                                .aspect_ratio(AspectRatio::Max)
                                                .image_cover(ImageCover::Center),
                                        ),
                                )
                                .child(
                                    rect()
                                        .vertical()
                                        .spacing(3.)
                                        .child(
                                            label()
                                                .text(item.name)
                                                .font_size(text_size(14.5))
                                                .font_weight(FontWeight::MEDIUM)
                                                .color(colors::fg_primary()),
                                        )
                                        .child(
                                            label()
                                                .text(format!(
                                                    "{} · {} · {}",
                                                    item.edition,
                                                    item.instance,
                                                    format_size(item.size_bytes)
                                                ))
                                                .font_size(text_size(12.))
                                                .color(colors::fg_secondary()),
                                        ),
                                ),
                        )
                        .child(
                            rect()
                                .horizontal()
                                .spacing(8.)
                                .child(
                                    Button::new()
                                        .secondary()
                                        .on_press(move |_| open_parent(&path))
                                        .child(Icon::new(IconType::Folder).size(15.))
                                        .text("Show in Folder"),
                                )
                                .child(
                                    Button::new()
                                        .ghost()
                                        .on_press(move |_| {
                                            if del_path.is_dir() {
                                                let _ = std::fs::remove_dir_all(&del_path);
                                            } else {
                                                let _ = std::fs::remove_file(&del_path);
                                            }
                                            replays.set(scan_replays());
                                        })
                                        .child(Icon::new(IconType::Trash01).size(14.)),
                                ),
                        ),
                );
            }
        }

        let current_filter = *filter.read();

        ScrollArea::new().child(
            rect()
                .vertical()
                .width(Size::fill())
                .padding(Gaps::new(0., 40., 40., 40.))
                .spacing(16.)
                .child(
                    rect()
                        .horizontal()
                        .width(Size::fill())
                        .main_align(Alignment::SpaceBetween)
                        .cross_align(Alignment::Center)
                        .child(
                            rect()
                                .vertical()
                                .spacing(4.)
                                .child(
                                    label()
                                        .text(t("oneclient.components.navbar.replays"))
                                        .font_size(text_size(32.))
                                        .font_weight(FontWeight::SEMI_BOLD)
                                        .color(colors::fg_strong()),
                                )
                                .child(
                                    label()
                                        .text(format!(
                                            "Unified Java ({java_count}) & Bedrock ({bedrock_count}) Edition recordings ({})",
                                            if global_edition == GameEdition::Bedrock {
                                                "Bedrock active"
                                            } else {
                                                "Java active"
                                            }
                                        ))
                                        .font_size(text_size(13.))
                                        .color(colors::fg_secondary()),
                                ),
                        )
                        .child(
                            Button::new()
                                .secondary()
                                .on_press(move |_| replays.set(scan_replays()))
                                .child(Icon::new(IconType::RefreshCw01).size(14.))
                                .text("Refresh"),
                        ),
                )
                .child(
                    rect()
                        .horizontal()
                        .spacing(8.)
                        .child(replay_chip(t("oneclient.bedrock.picker.all"), current_filter == ReplayFilter::All, move || filter.set(ReplayFilter::All)))
                        .child(replay_chip(t("oneclient.components.navbar.java"), current_filter == ReplayFilter::Java, move || filter.set(ReplayFilter::Java)))
                        .child(replay_chip(t("oneclient.components.navbar.bedrock"), current_filter == ReplayFilter::Bedrock, move || filter.set(ReplayFilter::Bedrock))),
                )
                .child(rows),
        )
    }
}

fn replay_chip(text: &'static str, active: bool, mut on_click: impl FnMut() + 'static) -> Element {
    rect()
        .padding(Gaps::new_symmetric(6., 14.))
        .corner_radius(rounded(8.))
        .background(if active { colors::brand() } else { colors::component_bg() })
        .border(border_all_color(
            1.,
            if active { colors::brand() } else { colors::component_border() },
        ))
        .cursor(CursorIcon::Pointer)
        .on_press(move |_| on_click())
        .child(
            label()
                .text(text)
                .font_size(text_size(12.5))
                .font_weight(FontWeight::MEDIUM)
                .color(if active { Color::WHITE } else { colors::fg_secondary() }),
        )
        .into_element()
}
