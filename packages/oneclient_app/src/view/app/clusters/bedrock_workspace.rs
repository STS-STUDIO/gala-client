use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use freya::prelude::*;
use freya::query::MutationStateData;
use freya::router::RouterContext;
use oneclient_cluster::naming::{MAX_NAME_CHARS, validate_instance_name};
use oneclient_core::game::bedrock::{
    BedrockGameOptions, BedrockInstanceSettingsUpdate, BedrockLogFile, BedrockPackItem,
    BedrockWorldItem, bedrock_log_path, bedrock_logs_dir, bedrock_options_txt_paths,
    bedrock_screenshots_dir, clear_bedrock_shader_cache, com_mojang_dir, create_bedrock_shortcut,
    default_description_for_version, detect_wine_runtime, export_bedrock_instance,
    import_bedrock_package, list_available_versions, list_bedrock_logs_files, list_bedrock_packs,
    list_bedrock_screenshots, list_bedrock_worlds, migrate_bedrock_content, read_bedrock_game_options,
    read_bedrock_log, repair_bedrock_runtime, repatch_gala_bedrock_client,
    resolve_bedrock_folder, write_bedrock_game_options,
};
use oneclient_core::{LogFileInfo, LogKind, ScreenshotInfo};

use super::instance::{DetailsState, details_body};
use crate::components::upload_mclogs::use_mclogs_feedback;
use crate::components::{
    ART_PREVIEW_EDGE, Button, DynamicArt, GalaProfilePill, Icon, IconType, LocalImage, LogViewer,
    ScreenshotViewer, ScrollArea, TabBar, TabItem, TextInput, sized_open_folder_button,
    toggle_controlled,
};
use crate::hooks::{
    ScreenshotAction, UseScreenshotAction, invalidate_logs_queries, try_log_content,
    use_bedrock_hub, use_dispatch, use_log_action, use_log_content, use_screenshot_action,
    use_upload_log, use_version_art_gallery,
};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, rounded, text_size};
use crate::ui::{border_all_color, fixed_grid};
use crate::view::app::cluster::logs::{
    Category, Confirm, LevelFilter, confirm_overlay, top_bar_with_refresh, viewer_controls,
    viewer_header,
};
use crate::view::app::cluster::process_logs::{LiveLogFilter, not_running};
use crate::view::app::settings::{section_header, settings_row, settings_row_danger};

const SIDE_PADDING: f32 = 40.;
const TABS_HEIGHT: f32 = 38.;
const ACTION_HEIGHT: f32 = 40.;

#[derive(Clone, Copy, PartialEq, Eq)]
enum BedrockTab {
    Overview,
    Logs,
    Screenshots,
    Addons,
    Shaders,
    Textures,
    Worlds,
    DataPacks,
    Settings,
    LiveLog,
}

impl BedrockTab {
    const ALL: [BedrockTab; 10] = [
        BedrockTab::Overview,
        BedrockTab::Logs,
        BedrockTab::Screenshots,
        BedrockTab::Addons,
        BedrockTab::Shaders,
        BedrockTab::Textures,
        BedrockTab::Worlds,
        BedrockTab::DataPacks,
        BedrockTab::Settings,
        BedrockTab::LiveLog,
    ];

    fn from_slug(s: &str) -> Self {
        match s {
            "logs" => Self::Logs,
            "screenshots" => Self::Screenshots,
            "addons" | "mods" => Self::Addons,
            "shaders" => Self::Shaders,
            "textures" => Self::Textures,
            "worlds" => Self::Worlds,
            "datapacks" => Self::DataPacks,
            "settings" => Self::Settings,
            "process" | "livelog" => Self::LiveLog,
            _ => Self::Overview,
        }
    }

    fn slug(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Logs => "logs",
            Self::Screenshots => "screenshots",
            Self::Addons => "addons",
            Self::Shaders => "shaders",
            Self::Textures => "textures",
            Self::Worlds => "worlds",
            Self::DataPacks => "datapacks",
            Self::Settings => "settings",
            Self::LiveLog => "livelog",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Overview => t("oneclient.bedrock.workspace.overview"),
            Self::Logs => t("oneclient.bedrock.workspace.logs"),
            Self::Screenshots => t("oneclient.bedrock.workspace.screenshots"),
            Self::Addons => t("oneclient.bedrock.workspace.addons"),
            Self::Shaders => t("oneclient.bedrock.workspace.shaders"),
            Self::Textures => t("oneclient.bedrock.workspace.textures"),
            Self::Worlds => t("oneclient.bedrock.workspace.worlds"),
            Self::DataPacks => t("oneclient.bedrock.workspace.datapacks"),
            Self::Settings => t("oneclient.bedrock.workspace.settings"),
            Self::LiveLog => t("oneclient.bedrock.workspace.livelog"),
        }
    }
}

fn format_bytes(b: u64) -> String {
    if b >= 1024 * 1024 {
        format!("{:.1} MB", b as f64 / (1024. * 1024.))
    } else if b >= 1024 {
        format!("{:.1} KB", b as f64 / 1024.)
    } else {
        format!("{b} B")
    }
}

fn load_bedrock_shot_infos() -> Vec<ScreenshotInfo> {
    list_bedrock_screenshots()
        .into_iter()
        .map(|s| {
            let created = s
                .path
                .metadata()
                .and_then(|m| m.created().or_else(|_| m.modified()))
                .map(DateTime::<Utc>::from)
                .unwrap_or_else(|_| Utc::now());
            let resolution = image::image_dimensions(&s.path).ok();
            ScreenshotInfo {
                name: s.name,
                size_bytes: s.size_bytes,
                created,
                resolution,
                path: s.path,
            }
        })
        .collect()
}

fn bedrock_logs_to_info(files: &[BedrockLogFile]) -> Vec<LogFileInfo> {
    files
        .iter()
        .map(|f| {
            let lower = f.name.to_ascii_lowercase();
            let kind = if lower.contains("crash") || lower.ends_with(".dmp") || lower.ends_with(".txt") {
                LogKind::CrashReport
            } else if lower == "bedrock.log" {
                LogKind::Game { cluster_id: 0 }
            } else if lower.ends_with(".log") || lower.ends_with(".log.gz") {
                LogKind::Minecraft
            } else {
                LogKind::Other
            };
            let modified = f
                .path
                .metadata()
                .and_then(|m| m.modified())
                .map(DateTime::<Utc>::from)
                .unwrap_or_else(|_| Utc::now());
            LogFileInfo {
                name: f.name.clone(),
                kind,
                size_bytes: f.size_bytes,
                modified,
                path: f.path.clone(),
            }
        })
        .collect()
}

fn read_lines_arc(text: &str) -> Vec<Arc<str>> {
    if text == "No Bedrock log recorded yet." || text.trim().is_empty() {
        return Vec::new();
    }
    text.lines().map(Arc::<str>::from).collect()
}

fn sync_stream_lines(mut state: State<Arc<Vec<Arc<str>>>>, raw: &str) {
    let next_raw: Vec<&str> = if raw == "No Bedrock log recorded yet." || raw.trim().is_empty() {
        Vec::new()
    } else {
        raw.lines().collect()
    };
    let mut updated = {
        let cur = state.peek();
        if next_raw.len() >= cur.len()
            && !cur.is_empty()
            && cur
                .iter()
                .zip(next_raw.iter())
                .all(|(old, new)| &**old == *new)
        {
            if next_raw.len() == cur.len() {
                return;
            }
            let mut v = (**cur).clone();
            v.extend(next_raw[cur.len()..].iter().map(|s| Arc::<str>::from(*s)));
            Arc::new(v)
        } else {
            let v: Vec<Arc<str>> = next_raw.into_iter().map(Arc::<str>::from).collect();
            if v.len() == cur.len() && cur.is_empty() {
                return;
            }
            Arc::new(v)
        }
    };
    let _ = &mut updated;
    state.set(updated);
}

#[derive(PartialEq)]
pub struct BedrockClusterWorkspace {
    pub instance_id: String,
    pub tab: String,
}

impl Component for BedrockClusterWorkspace {
    fn render(&self) -> impl IntoElement {
        let hub = use_bedrock_hub();
        let dispatch = use_dispatch();

        let inst = hub
            .instances
            .iter()
            .find(|i| i.id == self.instance_id)
            .or_else(|| hub.instances.first())
            .cloned();

        let initial_name = inst.as_ref().map(|i| i.name.clone()).unwrap_or_default();
        let initial_ver = inst
            .as_ref()
            .map(|i| i.version.clone())
            .unwrap_or_else(|| "1.26.65.1".to_string());
        let initial_srv = inst
            .as_ref()
            .and_then(|i| i.server_address.clone())
            .unwrap_or_default();
        let initial_desc = inst
            .as_ref()
            .and_then(|i| i.description.clone())
            .unwrap_or_default();
        let initial_tags = inst.as_ref().map(|i| i.tags.clone()).unwrap_or_default();
        let initial_folder = inst
            .as_ref()
            .map(|i| i.folder_mode.clone())
            .unwrap_or_else(|| "Shared".to_string());
        let initial_res_w = inst
            .as_ref()
            .and_then(|i| i.resolution_w)
            .map(|v| v.to_string())
            .unwrap_or_default();
        let initial_res_h = inst
            .as_ref()
            .and_then(|i| i.resolution_h)
            .map(|v| v.to_string())
            .unwrap_or_default();
        let initial_env = inst
            .as_ref()
            .and_then(|i| i.launch_env.clone())
            .unwrap_or_default();
        let initial_args = inst
            .as_ref()
            .and_then(|i| i.launch_args.clone())
            .unwrap_or_default();

        let mut current_tab = use_state(|| BedrockTab::from_slug(&self.tab));
        let last_route_tab = use_state(|| self.tab.clone());
        if *last_route_tab.peek() != self.tab {
            let mut lrt = last_route_tab;
            lrt.set(self.tab.clone());
            current_tab.set(BedrockTab::from_slug(&self.tab));
        }

        let packs = use_state(list_bedrock_packs);
        let worlds = use_state(list_bedrock_worlds);
        let mut logs = use_state(list_bedrock_logs_files);
        let mut screenshots = use_state(load_bedrock_shot_infos);
        let mut selected_log_path = use_state(PathBuf::new);
        let log_search = use_state(String::new);
        let log_level = use_state(|| LevelFilter::All);
        let log_category = use_state(|| Category::Logs);
        let confirm_log = use_state(|| Option::<Confirm>::None);
        let log_search_id = use_a11y();

        let live_lines = use_state(|| Arc::new(read_lines_arc(&read_bedrock_log())));
        let live_search = use_state(String::new);
        let live_level = use_state(|| LevelFilter::All);
        let live_search_id = use_a11y();
        let live_filter = use_hook(|| Rc::new(RefCell::new(LiveLogFilter::new())));

        let upload = use_upload_log();
        use_mclogs_feedback(upload);
        let log_action = use_log_action();
        let screenshot_action = use_screenshot_action();
        let mut viewing_shot = use_state(|| Option::<usize>::None);
        let gallery = use_version_art_gallery();

        let mut handled_log_action = use_state(|| match &*log_action.peek().state() {
            MutationStateData::Settled {
                settlement_instant, ..
            } => Some(*settlement_instant),
            _ => None,
        });
        use_side_effect(move || {
            let reader = log_action.read();
            let state = reader.state();
            let MutationStateData::Settled {
                settlement_instant, ..
            } = &*state
            else {
                return;
            };
            if *handled_log_action.peek() == Some(*settlement_instant) {
                return;
            }
            handled_log_action.set(Some(*settlement_instant));
            logs.set(list_bedrock_logs_files());
            spawn(async move {
                invalidate_logs_queries().await;
            });
        });

        let mut handled_shot_action = use_state(|| match &*screenshot_action.peek().state() {
            MutationStateData::Settled {
                settlement_instant, ..
            } => Some(*settlement_instant),
            _ => None,
        });
        use_side_effect(move || {
            let reader = screenshot_action.read();
            let state = reader.state();
            let MutationStateData::Settled {
                settlement_instant, ..
            } = &*state
            else {
                return;
            };
            if *handled_shot_action.peek() == Some(*settlement_instant) {
                return;
            }
            handled_shot_action.set(Some(*settlement_instant));
            screenshots.set(load_bedrock_shot_infos());
        });

        use_side_effect(move || {
            let info_files = bedrock_logs_to_info(&logs.read());
            let cat = *log_category.read();
            let visible: Vec<LogFileInfo> = info_files
                .into_iter()
                .filter(|f| cat.accepts(f.kind))
                .collect();
            if visible.is_empty() {
                if !selected_log_path.peek().as_os_str().is_empty() {
                    selected_log_path.set(PathBuf::new());
                }
                return;
            }
            let cur = selected_log_path.peek().clone();
            if cur.as_os_str().is_empty() || !visible.iter().any(|f| f.path == cur) {
                let pick = visible
                    .iter()
                    .find(|f| f.name == "bedrock.log")
                    .or_else(|| visible.first());
                if let Some(f) = pick {
                    selected_log_path.set(f.path.clone());
                }
            }
        });

        let selected_path = selected_log_path.read().clone();
        let search_query = {
            let value = log_search.read().clone();
            (!value.trim().is_empty()).then_some(value)
        };
        let log_content_query = use_log_content(
            selected_path.clone(),
            log_level.read().to_level(),
            search_query,
            None,
        );

        let bedrock_active = hub.status.busy || hub.status.running;
        let mut active_polling = use_state(|| false);
        if *active_polling.peek() != bedrock_active {
            active_polling.set(bedrock_active);
        }
        use_side_effect_with_deps(&bedrock_active, move |is_active| {
            if *is_active {
                sync_stream_lines(live_lines, &read_bedrock_log());
                logs.set(list_bedrock_logs_files());
                spawn(async move {
                    let mut last_sig: Option<(u64, u128)> = None;
                    while *active_polling.peek() {
                        if let Some(lp) = bedrock_log_path()
                            && let Ok(meta) = std::fs::metadata(&lp)
                        {
                            let len = meta.len();
                            let mtime = meta
                                .modified()
                                .ok()
                                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                                .map(|d| d.as_nanos())
                                .unwrap_or(0);
                            let sig = (len, mtime);
                            if last_sig != Some(sig) {
                                last_sig = Some(sig);
                                sync_stream_lines(live_lines, &read_bedrock_log());
                                logs.set(list_bedrock_logs_files());
                                invalidate_logs_queries().await;
                            }
                        }
                        tokio::time::sleep(std::time::Duration::from_millis(650)).await;
                    }
                    sync_stream_lines(live_lines, &read_bedrock_log());
                    logs.set(list_bedrock_logs_files());
                    screenshots.set(load_bedrock_shot_infos());
                    invalidate_logs_queries().await;
                });
            } else {
                logs.set(list_bedrock_logs_files());
                screenshots.set(load_bedrock_shot_infos());
            }
        });

        let pack_search = use_state(String::new);
        let details = DetailsState::seeded(
            &initial_name,
            (!initial_desc.is_empty()).then_some(initial_desc.as_str()),
            &initial_tags,
        );
        let edit_ver = use_state(move || initial_ver);
        let edit_srv = use_state(move || initial_srv);
        let edit_folder = use_state(move || initial_folder);
        let edit_res_w = use_state(move || initial_res_w);
        let edit_res_h = use_state(move || initial_res_h);
        let edit_launch_env = use_state(move || initial_env);
        let edit_launch_args = use_state(move || initial_args);
        let game_options = use_state(read_bedrock_game_options);
        let mut avail_versions = use_state(Vec::<String>::new);
        let mut notice = use_state(|| Option::<String>::None);

        use_hook(move || {
            spawn(async move {
                if let Ok(list) = tokio::spawn(async { list_available_versions().await })
                    .await
                    .ok()
                    .unwrap_or(Err(String::new()))
                {
                    avail_versions.set(list.into_iter().map(|v| v.version).collect());
                }
            });
        });

        let Some(inst) = inst else {
            return rect()
                .width(Size::fill())
                .height(Size::fill())
                .center()
                .child(
                    label()
                        .text("Bedrock instance not found")
                        .font_size(text_size(14.))
                        .color(colors::fg_secondary()),
                )
                .into_element();
        };

        let active_tab = *current_tab.read();
        let status = hub.status.clone();
        let busy = status.busy;
        let running = status.running;
        let launch_label = if busy {
            format!(
                "{} {}%",
                if status.stage == "downloading" {
                    "Downloading"
                } else {
                    "Preparing"
                },
                status.percent
            )
        } else if running {
            "Running (Gala)".to_string()
        } else if inst.installed {
            "Launch Gala Client".to_string()
        } else {
            "Install & Launch Gala".to_string()
        };

        let d_launch = dispatch.clone();
        let d_stop = dispatch.clone();
        let ver_launch = inst.version.clone();
        let com_dir = com_mojang_dir().or_else(|| bedrock_logs_dir());
        let logs_dir = bedrock_logs_dir();
        let shots_dir = bedrock_screenshots_dir();
        let inst_id = inst.id.clone();

        let tab_items = BedrockTab::ALL
            .into_iter()
            .filter(|t| *t != BedrockTab::LiveLog || bedrock_active || active_tab == BedrockTab::LiveLog)
            .map(|t| {
                let mut item = TabItem::new(t.label(), t == active_tab);
                if t == BedrockTab::LiveLog {
                    item = item.accent(colors::brand());
                }
                let iid = inst_id.clone();
                item.on_press(move |_| {
                    current_tab.set(t);
                    let _ = RouterContext::get().replace(Route::BedrockCluster {
                        instance_id: iid.clone(),
                        tab: t.slug().to_string(),
                    });
                })
            });

        let wine = detect_wine_runtime();
        let all_packs = packs.read().clone();
        let all_worlds = worlds.read().clone();
        let all_logs = bedrock_logs_to_info(&logs.read());
        let all_shots = screenshots.read().clone();
        let viewer_lines: Arc<Vec<Arc<str>>> = {
            let lines = try_log_content(&log_content_query).unwrap_or_default();
            Arc::new(
                lines
                    .iter()
                    .map(|l| Arc::<str>::from(l.text.as_str()))
                    .collect(),
            )
        };
        let viewer_numbers: Arc<Vec<usize>> = {
            let lines = try_log_content(&log_content_query).unwrap_or_default();
            Arc::new(lines.iter().map(|l| l.number).collect())
        };

        let reload_all = {
            let mut packs = packs;
            let mut worlds = worlds;
            let mut logs = logs;
            let mut screenshots = screenshots;
            move || {
                packs.set(list_bedrock_packs());
                worlds.set(list_bedrock_worlds());
                logs.set(list_bedrock_logs_files());
                screenshots.set(load_bedrock_shot_infos());
                sync_stream_lines(live_lines, &read_bedrock_log());
                spawn(async move {
                    invalidate_logs_queries().await;
                });
            }
        };

        let confirm_target_path = if active_tab == BedrockTab::LiveLog {
            bedrock_log_path().unwrap_or(selected_path.clone())
        } else {
            selected_path.clone()
        };

        let body: Element = match active_tab {
            BedrockTab::Overview => render_overview(
                &inst,
                &wine.name,
                all_packs.len(),
                all_worlds.len(),
                all_logs.len(),
                all_shots.len(),
                com_dir.clone(),
                inst_id.clone(),
                current_tab,
            ),
            BedrockTab::Logs => render_logs_tab(
                all_logs,
                selected_log_path,
                selected_path.clone(),
                log_category,
                log_search,
                log_level,
                confirm_log,
                log_search_id,
                viewer_lines,
                viewer_numbers,
                logs,
                logs_dir,
            ),
            BedrockTab::Screenshots => render_screenshots_tab(
                all_shots.clone(),
                screenshots,
                shots_dir,
                viewing_shot,
                screenshot_action,
            ),
            BedrockTab::Addons => render_packs_tab(
                "Mods & Behavior Addons",
                "Behavior packs, script modules, and add-ons active in Bedrock.",
                all_packs
                    .into_iter()
                    .filter(|p| p.pack_type.contains("Behavior"))
                    .collect(),
                pack_search,
                packs,
                notice,
                "addons",
            ),
            BedrockTab::Shaders => render_packs_tab(
                "Shaders & Vibrant Visuals",
                "Deferred Lighting, PBR, and RenderDragon shader packs.",
                all_packs
                    .into_iter()
                    .filter(|p| p.pack_type == "Shader Pack")
                    .collect(),
                pack_search,
                packs,
                notice,
                "textures",
            ),
            BedrockTab::Textures => render_packs_tab(
                "Textures & Skin Packs",
                "Resource packs and custom skin packs installed into com.mojang.",
                all_packs
                    .into_iter()
                    .filter(|p| p.pack_type.contains("Resource") || p.pack_type == "Skin Pack")
                    .collect(),
                pack_search,
                packs,
                notice,
                "textures",
            ),
            BedrockTab::Worlds => {
                render_worlds_tab(all_worlds, worlds, notice)
            }
            BedrockTab::DataPacks => render_packs_tab(
                "Data Packs & Scripts",
                "World behavior/data scripts and developer packs in Bedrock.",
                all_packs
                    .into_iter()
                    .filter(|p| p.pack_type.contains("Behavior") || p.pack_type.contains("Dev"))
                    .collect(),
                pack_search,
                packs,
                notice,
                "scripts",
            ),
            BedrockTab::Settings => render_settings_tab(
                &inst,
                &wine,
                &gallery,
                details,
                edit_ver,
                edit_srv,
                edit_folder,
                edit_res_w,
                edit_res_h,
                edit_launch_env,
                edit_launch_args,
                game_options,
                avail_versions,
                dispatch.clone(),
                notice,
            ),
            BedrockTab::LiveLog => render_live_log_tab(
                bedrock_active,
                live_lines,
                live_filter,
                live_search,
                live_level,
                confirm_log,
                bedrock_log_path(),
                live_search_id,
            ),
        };

        let mut reload_cb = reload_all;
        rect()
            .vertical()
            .width(Size::fill())
            .height(Size::fill())
            .overflow(Overflow::Clip)
            .child(
                rect()
                    .vertical()
                    .width(Size::fill())
                    .padding(Gaps::new(16., SIDE_PADDING, 16., SIDE_PADDING))
                    .spacing(14.)
                    .child(
                        rect()
                            .horizontal()
                            .content(Content::Flex)
                            .width(Size::fill())
                            .cross_align(Alignment::Center)
                            .spacing(12.)
                            .child(
                                rect()
                                    .vertical()
                                    .width(Size::flex(1.0))
                                    .spacing(4.)
                                    .child(
                                        label()
                                            .text(inst.name.clone())
                                            .font_size(text_size(28.))
                                            .font_weight(FontWeight::BOLD)
                                            .color(colors::fg_primary()),
                                    )
                                    .child(
                                        label()
                                            .text(format!("{} · {}", inst.subtitle, inst.version))
                                            .font_size(text_size(12.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .color(colors::fg_secondary()),
                                    ),
                            )
                            .child(
                                rect()
                                    .horizontal()
                                    .cross_align(Alignment::Center)
                                    .spacing(10.)
                                    .child(GalaProfilePill { over_art: false })
                                    .child(
                                        Button::new()
                                            .secondary()
                                            .icon()
                                            .width(Size::px(ACTION_HEIGHT))
                                            .height(Size::px(ACTION_HEIGHT))
                                            .tooltip("Refresh instance data")
                                            .on_press(move |_| reload_cb())
                                            .child(Icon::new(IconType::RefreshCw01).size(18.)),
                                    )
                                    .maybe_child(com_dir.map(|folder| {
                                        sized_open_folder_button(folder, 20.)
                                            .width(Size::px(ACTION_HEIGHT))
                                            .height(Size::px(ACTION_HEIGHT))
                                    }))
                                    .maybe(running, |el| {
                                        el.child(
                                            Button::new()
                                                .danger()
                                                .icon()
                                                .width(Size::px(ACTION_HEIGHT))
                                                .height(Size::px(ACTION_HEIGHT))
                                                .tooltip("Stop Bedrock Client")
                                                .on_press(move |_| d_stop.stop_bedrock())
                                                .child(Icon::new(IconType::Square).size(18.)),
                                        )
                                    })
                                    .child(
                                        Button::new()
                                            .primary()
                                            .large()
                                            .height(Size::px(ACTION_HEIGHT))
                                            .enabled(!busy && !running)
                                            .on_press(move |_| {
                                                if !busy && !running {
                                                    d_launch.launch_bedrock(ver_launch.clone());
                                                }
                                            })
                                            .text(launch_label),
                                    ),
                            ),
                    )
                    .child(
                        rect()
                            .horizontal()
                            .width(Size::fill())
                            .height(Size::px(TABS_HEIGHT))
                            .cross_align(Alignment::Center)
                            .border(
                                Border::new()
                                    .fill(colors::component_border())
                                    .width(BorderWidth {
                                        top: 0.,
                                        right: 0.,
                                        bottom: 1.,
                                        left: 0.,
                                    }),
                            )
                            .child(
                                ScrollArea::new()
                                    .horizontal(920.)
                                    .width(Size::fill())
                                    .height(Size::fill())
                                    .show_scrollbar(false)
                                    .child(
                                        TabBar::new()
                                            .width(Size::auto())
                                            .height(Size::fill())
                                            .spacing(16.)
                                            .font_size(text_size(13.))
                                            .tabs(tab_items),
                                    ),
                            ),
                    ),
            )
            .maybe_child(notice.read().clone().map(|msg| {
                rect()
                    .width(Size::fill())
                    .margin(Gaps::new(0., SIDE_PADDING, 10., SIDE_PADDING))
                    .padding(Gaps::new_symmetric(8., 12.))
                    .corner_radius(rounded(10.))
                    .background(colors::component_bg())
                    .border(border_all_color(1., colors::brand()))
                    .horizontal()
                    .main_align(Alignment::SpaceBetween)
                    .child(
                        label()
                            .text(msg)
                            .font_size(text_size(12.5))
                            .color(colors::fg_primary()),
                    )
                    .child(
                        Button::new()
                            .ghost()
                            .small()
                            .on_press(move |_| notice.set(None))
                            .text("Dismiss"),
                    )
            }))
            .child(
                rect()
                    .width(Size::fill())
                    .height(Size::flex(1.0))
                    .overflow(Overflow::Clip)
                    .padding(Gaps::new(0., SIDE_PADDING, SIDE_PADDING, SIDE_PADDING))
                    .child(body),
            )
            .maybe_child((*viewing_shot.read()).map(|start| {
                ScreenshotViewer::new(all_shots.clone(), start, move |_| viewing_shot.set(None))
                    .into_element()
            }))
            .maybe_child((*confirm_log.read()).map(move |kind| {
                confirm_overlay(
                    kind,
                    confirm_log,
                    log_action,
                    upload,
                    confirm_target_path.clone(),
                )
            }))
            .into_element()
    }
}

fn stat_card(title: &str, value: String, hint: &str) -> Element {
    rect()
        .vertical()
        .width(Size::fill())
        .padding(Gaps::new_all(16.))
        .spacing(6.)
        .corner_radius(rounded(12.))
        .background(colors::page_elevated())
        .border(border_all_color(1., colors::component_border()))
        .child(
            label()
                .text(title.to_string())
                .font_size(text_size(11.5))
                .color(colors::fg_secondary()),
        )
        .child(
            label()
                .text(value)
                .font_size(text_size(18.))
                .font_weight(FontWeight::BOLD)
                .max_lines(1)
                .text_overflow(TextOverflow::Ellipsis)
                .color(colors::fg_primary()),
        )
        .child(
            label()
                .text(hint.to_string())
                .font_size(text_size(11.))
                .color(colors::fg_secondary()),
        )
        .into_element()
}

#[allow(clippy::too_many_arguments)]
fn render_overview(
    inst: &oneclient_core::game::bedrock::BedrockInstance,
    wine_name: &str,
    pack_count: usize,
    world_count: usize,
    log_count: usize,
    shot_count: usize,
    com_dir: Option<PathBuf>,
    inst_id: String,
    mut current_tab: State<BedrockTab>,
) -> Element {
    let runtime_sub = if cfg!(target_os = "windows") {
        inst.graphics_backend
            .as_deref()
            .unwrap_or("Native DirectX Pipeline")
    } else {
        inst.graphics_backend
            .as_deref()
            .unwrap_or("DXMT / Metal Translation")
    };
    let cards = vec![
        stat_card(
            "Bedrock Version",
            inst.version.clone(),
            if inst.installed { "Installed & Cached" } else { "Downloadable on Launch" },
        ),
        stat_card("Client Injection", "Gala.Bedrock.Client.dll".into(), "Exclusive Gala Client Mode"),
        stat_card("Runtime Engine", wine_name.to_string(), runtime_sub),
        stat_card(
            "Last Played",
            inst.last_played.clone().unwrap_or_else(|| "Ready to Launch".to_string()),
            &format!("{pack_count} Packs · {world_count} Worlds"),
        ),
    ];

    ScrollArea::new()
        .width(Size::fill())
        .height(Size::fill())
        .scrollbar_gutter(true)
        .child(
            rect()
                .vertical()
                .width(Size::fill())
                .spacing(20.)
                .child(
                    rect()
                        .vertical()
                        .spacing(6.)
                        .child(
                            label()
                                .text("Overview")
                                .font_size(text_size(20.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            label()
                                .text(
                                    inst.description
                                        .clone()
                                        .unwrap_or_else(|| default_description_for_version(&inst.version)),
                                )
                                .font_size(text_size(12.5))
                                .color(colors::fg_secondary()),
                        )
                        .maybe_child((!inst.tags.is_empty()).then(|| {
                            rect()
                                .horizontal()
                                .content(Content::wrap_spacing(6.))
                                .spacing(6.)
                                .children(inst.tags.iter().map(|tag| {
                                    rect()
                                        .padding(Gaps::new_symmetric(3., 8.))
                                        .corner_radius(rounded(6.))
                                        .background(colors::component_bg())
                                        .border(border_all_color(1., colors::component_border()))
                                        .child(
                                            label()
                                                .text(tag.clone())
                                                .font_size(text_size(11.))
                                                .color(colors::fg_primary()),
                                        )
                                        .into_element()
                                }))
                                .into_element()
                        })),
                )
                .child(fixed_grid(cards, 2, 112., 12.))
                .child(
                    rect()
                        .vertical()
                        .width(Size::fill())
                        .padding(Gaps::new_all(18.))
                        .spacing(12.)
                        .corner_radius(rounded(12.))
                        .background(colors::page_elevated())
                        .border(border_all_color(1., colors::component_border()))
                        .child(
                            label()
                                .text("Quick Workspace Shortcuts")
                                .font_size(text_size(14.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            rect()
                                .horizontal()
                                .content(Content::wrap_spacing(8.))
                                .spacing(8.)
                                .child({
                                    let iid = inst_id.clone();
                                    Button::new()
                                        .secondary()
                                        .on_press(move |_| {
                                            current_tab.set(BedrockTab::Logs);
                                            let _ = RouterContext::get().replace(Route::BedrockCluster {
                                                instance_id: iid.clone(),
                                                tab: BedrockTab::Logs.slug().to_string(),
                                            });
                                        })
                                        .text(format!("Logs ({log_count})"))
                                })
                                .child({
                                    let iid = inst_id.clone();
                                    Button::new()
                                        .secondary()
                                        .on_press(move |_| {
                                            current_tab.set(BedrockTab::Screenshots);
                                            let _ = RouterContext::get().replace(Route::BedrockCluster {
                                                instance_id: iid.clone(),
                                                tab: BedrockTab::Screenshots.slug().to_string(),
                                            });
                                        })
                                        .text(format!("Screenshots ({shot_count})"))
                                })
                                .child({
                                    let iid = inst_id.clone();
                                    Button::new()
                                        .secondary()
                                        .on_press(move |_| {
                                            current_tab.set(BedrockTab::Textures);
                                            let _ = RouterContext::get().replace(Route::BedrockCluster {
                                                instance_id: iid.clone(),
                                                tab: BedrockTab::Textures.slug().to_string(),
                                            });
                                        })
                                        .text(format!("Packs ({pack_count})"))
                                })
                                .child({
                                    let iid = inst_id.clone();
                                    Button::new()
                                        .secondary()
                                        .on_press(move |_| {
                                            current_tab.set(BedrockTab::Worlds);
                                            let _ = RouterContext::get().replace(Route::BedrockCluster {
                                                instance_id: iid.clone(),
                                                tab: BedrockTab::Worlds.slug().to_string(),
                                            });
                                        })
                                        .text(format!("Worlds ({world_count})"))
                                })
                                .child(
                                    Button::new()
                                        .primary()
                                        .on_press(move |_| {
                                            let _ = RouterContext::get().push(Route::Browser {
                                                cluster_id: 0,
                                                package_type: "addons".to_string(),
                                                pick_cluster: false,
                                            });
                                        })
                                        .text("Browse Bedrock Marketplace"),
                                )
                                .maybe_child(com_dir.map(|d| {
                                    Button::new()
                                        .secondary()
                                        .on_press(move |_| {
                                            let _ = open::that(&d);
                                        })
                                        .child(Icon::new(IconType::Folder).size(14.))
                                        .text("Open com.mojang")
                                })),
                        ),
                ),
        )
        .into_element()
}

#[allow(clippy::too_many_arguments)]
fn render_logs_tab(
    all_files: Vec<LogFileInfo>,
    selected_path_state: State<PathBuf>,
    selected_path: PathBuf,
    category: State<Category>,
    mut search: State<String>,
    mut level: State<LevelFilter>,
    confirm: State<Option<Confirm>>,
    search_id: AccessibilityId,
    viewer_lines: Arc<Vec<Arc<str>>>,
    viewer_numbers: Arc<Vec<usize>>,
    mut logs_state: State<Vec<BedrockLogFile>>,
    folder: Option<PathBuf>,
) -> Element {
    let cat = *category.read();
    let files: Vec<LogFileInfo> = all_files
        .into_iter()
        .filter(|file| cat.accepts(file.kind))
        .collect();
    let has_log = !files.is_empty();
    let selected_info = files.iter().find(|f| f.path == selected_path).cloned();
    let upload_path = selected_info.as_ref().map(|info| info.path.clone());
    let filtered = !search.read().trim().is_empty() || *level.read() != LevelFilter::All;
    let on_jump = filtered.then(|| {
        EventHandler::from(move |()| {
            search.set(String::new());
            level.set(LevelFilter::All);
        })
    });

    rect()
        .vertical()
        .width(Size::fill())
        .height(Size::fill())
        .spacing(12.)
        .child(top_bar_with_refresh(
            files,
            selected_info,
            folder,
            selected_path_state,
            confirm,
            category,
            None,
            EventHandler::from(move |()| {
                logs_state.set(list_bedrock_logs_files());
                spawn(async move {
                    invalidate_logs_queries().await;
                });
            }),
        ))
        .child(
            rect()
                .width(Size::fill())
                .height(Size::flex(1.0))
                .child(
                    LogViewer::new("", viewer_lines)
                        .numbers(viewer_numbers)
                        .on_jump(on_jump)
                        .header(viewer_header(
                            search,
                            level,
                            confirm,
                            has_log,
                            upload_path,
                            search_id,
                        )),
                ),
        )
        .into_element()
}

fn render_screenshots_tab(
    shots: Vec<ScreenshotInfo>,
    mut state: State<Vec<ScreenshotInfo>>,
    shots_dir: Option<PathBuf>,
    mut viewing: State<Option<usize>>,
    action: UseScreenshotAction,
) -> Element {
    let cards: Vec<Element> = shots
        .into_iter()
        .enumerate()
        .map(|(idx, s)| {
            let p_open = s.path.clone();
            let p_del = s.path.clone();
            let res_label = s
                .resolution
                .map(|(w, h)| format!(" · {w}x{h}"))
                .unwrap_or_default();
            rect()
                .vertical()
                .width(Size::fill())
                .padding(Gaps::new_all(10.))
                .spacing(8.)
                .corner_radius(rounded(10.))
                .background(colors::page_elevated())
                .border(border_all_color(1., colors::component_border()))
                .child(
                    rect()
                        .width(Size::fill())
                        .height(Size::px(148.))
                        .corner_radius(rounded(8.))
                        .overflow(Overflow::Clip)
                        .background(colors::component_bg())
                        .cursor(CursorIcon::Pointer)
                        .on_press(move |_| viewing.set(Some(idx)))
                        .child(
                            LocalImage::new(s.path.clone(), 360, true)
                                .skeleton(true)
                                .retained(true),
                        ),
                )
                .child(
                    rect()
                        .horizontal()
                        .width(Size::fill())
                        .main_align(Alignment::SpaceBetween)
                        .cross_align(Alignment::Center)
                        .child(
                            label()
                                .text(format!("{}{res_label} · {}", s.name, format_bytes(s.size_bytes)))
                                .width(Size::flex(1.))
                                .max_lines(1)
                                .text_overflow(TextOverflow::Ellipsis)
                                .font_size(text_size(12.))
                                .color(colors::fg_primary()),
                        )
                        .child(
                            Button::new()
                                .ghost()
                                .icon()
                                .tooltip(t("oneclient.components.screenshot_viewer.open_in_folder"))
                                .on_press(move |_| {
                                    if let Some(dir) = p_open.parent() {
                                        crate::platform::open_path(&dir.to_string_lossy());
                                    }
                                })
                                .child(Icon::new(IconType::Folder).size(14.)),
                        )
                        .child(
                            Button::new()
                                .ghost()
                                .icon()
                                .on_press(move |_| {
                                    action.mutate(ScreenshotAction::Delete { path: p_del.clone() });
                                })
                                .child(Icon::new(IconType::Trash01).size(14.)),
                        ),
                )
                .into_element()
        })
        .collect();

    ScrollArea::new()
        .width(Size::fill())
        .height(Size::fill())
        .scrollbar_gutter(true)
        .child(
            rect()
                .vertical()
                .width(Size::fill())
                .spacing(16.)
                .child(
                    rect()
                        .horizontal()
                        .width(Size::fill())
                        .main_align(Alignment::SpaceBetween)
                        .cross_align(Alignment::Center)
                        .child(
                            label()
                                .text(t("oneclient.cluster.screenshots.title"))
                                .font_size(text_size(20.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            rect()
                                .horizontal()
                                .spacing(8.)
                                .maybe_child(shots_dir.map(|sd| {
                                    let _ = std::fs::create_dir_all(&sd);
                                    crate::components::open_folder_button(sd)
                                }))
                                .child(
                                    Button::new()
                                        .secondary()
                                        .on_press(move |_| state.set(load_bedrock_shot_infos()))
                                        .child(Icon::new(IconType::RefreshCw01).size(14.))
                                        .text(t("oneclient.common.refresh")),
                                ),
                        ),
                )
                .child(if cards.is_empty() {
                    rect()
                        .width(Size::fill())
                        .padding(Gaps::new_all(24.))
                        .corner_radius(rounded(12.))
                        .background(colors::page_elevated())
                        .border(border_all_color(1., colors::component_border()))
                        .child(
                            label()
                                .text(t("oneclient.cluster.screenshots.empty"))
                                .font_size(text_size(13.))
                                .color(colors::fg_secondary()),
                        )
                        .into_element()
                } else {
                    fixed_grid(cards, 3, 210., 12.)
                }),
        )
        .into_element()
}

fn render_packs_tab(
    title: &str,
    subtitle: &str,
    items: Vec<BedrockPackItem>,
    query: State<String>,
    mut packs_state: State<Vec<BedrockPackItem>>,
    mut notice: State<Option<String>>,
    browse_slug: &'static str,
) -> Element {
    let q = query.read().trim().to_ascii_lowercase();
    let shown: Vec<BedrockPackItem> = items
        .into_iter()
        .filter(|p| q.is_empty() || p.name.to_ascii_lowercase().contains(&q))
        .collect();

    ScrollArea::new()
        .width(Size::fill())
        .height(Size::fill())
        .scrollbar_gutter(true)
        .child(
            rect()
                .vertical()
                .width(Size::fill())
                .spacing(12.)
                .child(
                    rect()
                        .horizontal()
                        .width(Size::fill())
                        .main_align(Alignment::SpaceBetween)
                        .cross_align(Alignment::Center)
                        .spacing(12.)
                        .child(
                            rect()
                                .vertical()
                                .spacing(2.)
                                .child(
                                    label()
                                        .text(title.to_string())
                                        .font_size(text_size(18.))
                                        .font_weight(FontWeight::SEMI_BOLD)
                                        .color(colors::fg_primary()),
                                )
                                .child(
                                    label()
                                        .text(subtitle.to_string())
                                        .font_size(text_size(12.))
                                        .color(colors::fg_secondary()),
                                ),
                        )
                        .child(
                            rect()
                                .horizontal()
                                .spacing(8.)
                                .child(
                                    TextInput::new(query)
                                        .width(Size::px(200.))
                                        .height(Size::px(34.))
                                        .placeholder("Search installed..."),
                                )
                                .child(
                                    Button::new()
                                        .secondary()
                                        .on_press(move |_| {
                                            spawn(async move {
                                                if let Some(file) = rfd::AsyncFileDialog::new()
                                                    .set_title("Import Bedrock Package")
                                                    .add_filter(
                                                        "Bedrock Packs",
                                                        &["mcpack", "mcaddon", "mcworld", "zip"],
                                                    )
                                                    .pick_file()
                                                    .await
                                                {
                                                    let p = file.path().to_path_buf();
                                                    let msg = tokio::spawn(async move {
                                                        import_bedrock_package(&p).await
                                                    })
                                                    .await
                                                    .ok()
                                                    .and_then(|r| r.ok())
                                                    .unwrap_or_else(|| "Import failed.".into());
                                                    packs_state.set(list_bedrock_packs());
                                                    notice.set(Some(msg));
                                                }
                                            });
                                        })
                                        .child(Icon::new(IconType::Plus).size(14.))
                                        .text("Import"),
                                )
                                .child(
                                    Button::new()
                                        .primary()
                                        .on_press(move |_| {
                                            let _ = RouterContext::get().push(Route::Browser {
                                                cluster_id: 0,
                                                package_type: browse_slug.to_string(),
                                                pick_cluster: false,
                                            });
                                        })
                                        .text("Browse Marketplace"),
                                ),
                        ),
                )
                .children(if shown.is_empty() {
                    vec![
                        rect()
                            .width(Size::fill())
                            .padding(Gaps::new_all(20.))
                            .corner_radius(rounded(10.))
                            .background(colors::page_elevated())
                            .border(border_all_color(1., colors::component_border()))
                            .child(
                                label()
                                    .text("Nothing installed here yet. Use Import or Browse Marketplace to add Bedrock packs!")
                                    .font_size(text_size(13.))
                                    .color(colors::fg_secondary()),
                            )
                            .into_element(),
                    ]
                } else {
                    shown
                        .into_iter()
                        .map(|p| {
                            let op = p.path.clone();
                            let dp = p.path.clone();
                            rect()
                                .horizontal()
                                .width(Size::fill())
                                .padding(Gaps::new_symmetric(12., 16.))
                                .corner_radius(rounded(10.))
                                .background(colors::page_elevated())
                                .border(border_all_color(1., colors::component_border()))
                                .cross_align(Alignment::Center)
                                .spacing(12.)
                                .child(
                                    rect()
                                        .vertical()
                                        .width(Size::flex(1.0))
                                        .spacing(2.)
                                        .child(
                                            label()
                                                .text(p.name)
                                                .font_size(text_size(14.))
                                                .font_weight(FontWeight::SEMI_BOLD)
                                                .color(colors::fg_primary()),
                                        )
                                        .child(
                                            label()
                                                .text(format!("{} · {} · {}", p.pack_type, p.folder, format_bytes(p.size_bytes)))
                                                .font_size(text_size(12.))
                                                .color(colors::fg_secondary()),
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .secondary()
                                        .on_press(move |_| {
                                            let _ = open::that(&op);
                                        })
                                        .text("Show"),
                                )
                                .child(
                                    Button::new()
                                        .ghost()
                                        .icon()
                                        .on_press(move |_| {
                                            let _ = std::fs::remove_dir_all(&dp);
                                            packs_state.set(list_bedrock_packs());
                                            notice.set(Some("Removed pack from com.mojang.".into()));
                                        })
                                        .child(Icon::new(IconType::Trash01).size(15.)),
                                )
                                .into_element()
                        })
                        .collect()
                }),
        )
        .into_element()
}

fn render_worlds_tab(
    worlds: Vec<BedrockWorldItem>,
    mut worlds_state: State<Vec<BedrockWorldItem>>,
    mut notice: State<Option<String>>,
) -> Element {
    ScrollArea::new()
        .width(Size::fill())
        .height(Size::fill())
        .scrollbar_gutter(true)
        .child(
            rect()
                .vertical()
                .width(Size::fill())
                .spacing(12.)
                .child(
                    rect()
                        .horizontal()
                        .width(Size::fill())
                        .main_align(Alignment::SpaceBetween)
                        .cross_align(Alignment::Center)
                        .child(
                            label()
                                .text("Bedrock Worlds")
                                .font_size(text_size(18.))
                                .font_weight(FontWeight::SEMI_BOLD)
                                .color(colors::fg_primary()),
                        )
                        .child(
                            Button::new()
                                .primary()
                                .on_press(move |_| {
                                    let _ = RouterContext::get().push(Route::Browser {
                                        cluster_id: 0,
                                        package_type: "worlds".to_string(),
                                        pick_cluster: false,
                                    });
                                })
                                .text("Browse Maps"),
                        ),
                )
                .children(if worlds.is_empty() {
                    vec![
                        rect()
                            .width(Size::fill())
                            .padding(Gaps::new_all(20.))
                            .corner_radius(rounded(10.))
                            .background(colors::page_elevated())
                            .border(border_all_color(1., colors::component_border()))
                            .child(
                                label()
                                    .text("No Bedrock worlds found in minecraftWorlds yet.")
                                    .font_size(text_size(13.))
                                    .color(colors::fg_secondary()),
                            )
                            .into_element(),
                    ]
                } else {
                    worlds
                        .into_iter()
                        .map(|w| {
                            let op = w.path.clone();
                            let dp = w.path.clone();
                            rect()
                                .horizontal()
                                .width(Size::fill())
                                .padding(Gaps::new_symmetric(12., 16.))
                                .corner_radius(rounded(10.))
                                .background(colors::page_elevated())
                                .border(border_all_color(1., colors::component_border()))
                                .cross_align(Alignment::Center)
                                .spacing(12.)
                                .child(
                                    rect()
                                        .vertical()
                                        .width(Size::flex(1.0))
                                        .spacing(2.)
                                        .child(
                                            label()
                                                .text(w.name)
                                                .font_size(text_size(14.))
                                                .font_weight(FontWeight::SEMI_BOLD)
                                                .color(colors::fg_primary()),
                                        )
                                        .child(
                                            label()
                                                .text(format!("{} · {}", w.folder, format_bytes(w.size_bytes)))
                                                .font_size(text_size(12.))
                                                .color(colors::fg_secondary()),
                                        ),
                                )
                                .child(
                                    Button::new()
                                        .secondary()
                                        .on_press(move |_| {
                                            let _ = open::that(&op);
                                        })
                                        .text("Open Folder"),
                                )
                                .child(
                                    Button::new()
                                        .ghost()
                                        .icon()
                                        .on_press(move |_| {
                                            let _ = std::fs::remove_dir_all(&dp);
                                            worlds_state.set(list_bedrock_worlds());
                                            notice.set(Some("Deleted world.".into()));
                                        })
                                        .child(Icon::new(IconType::Trash01).size(15.)),
                                )
                                .into_element()
                        })
                        .collect()
                }),
        )
        .into_element()
}

#[allow(clippy::too_many_arguments)]
fn render_settings_tab(
    inst: &oneclient_core::game::bedrock::BedrockInstance,
    wine: &oneclient_core::game::bedrock::WineRuntimeInfo,
    gallery: &[String],
    details: DetailsState,
    mut edit_ver: State<String>,
    edit_srv: State<String>,
    mut edit_folder: State<String>,
    edit_res_w: State<String>,
    edit_res_h: State<String>,
    edit_launch_env: State<String>,
    edit_launch_args: State<String>,
    mut game_options: State<BedrockGameOptions>,
    mut avail_versions: State<Vec<String>>,
    dispatch: crate::Actions,
    mut notice: State<Option<String>>,
) -> Element {
    let inst_id = inst.id.clone();
    let d_save = dispatch.clone();
    let d_del = dispatch.clone();
    let can_delete = !matches!(
        inst.id.as_str(),
        "bedrock-1.26.65.1" | "bedrock-1.26.63.1" | "bedrock-1.26.60.5"
    );

    let remote_list = avail_versions.read().clone();
    let picks: Vec<String> = if remote_list.is_empty() {
        vec![
            "1.26.65.1".to_string(),
            "1.26.63.1".to_string(),
            "1.26.60.5".to_string(),
            "1.26.52.3".to_string(),
            "1.26.42.1".to_string(),
        ]
    } else {
        remote_list.into_iter().take(9).collect()
    };

    let selected_ver = edit_ver.read().clone();
    let existing_cover = inst
        .cover_path
        .as_deref()
        .map(PathBuf::from)
        .filter(|p| p.is_file());
    let ver_art = DynamicArt::for_bedrock_version(
        &selected_ver,
        &inst.art_asset,
        None,
        false,
        gallery,
    )
    .max_edge(ART_PREVIEW_EDGE);
    let typed_name = details.typed_name();
    let name_problem = if typed_name.is_empty() {
        None
    } else {
        validate_instance_name(&typed_name).err()
    };
    let can_save = name_problem.is_none();

    let opts = game_options.read().clone();
    let effective_fullscreen = inst.fullscreen.unwrap_or(opts.fullscreen);
    let effective_fps = inst.fps_cap.unwrap_or(opts.max_framerate);
    let current_backend = inst
        .graphics_backend
        .clone()
        .unwrap_or_else(|| {
            if cfg!(target_os = "windows") {
                "Auto (DirectX)".to_string()
            } else {
                "DXMT Metal".to_string()
            }
        });
    let backend_choices: &[&str] = if cfg!(target_os = "windows") {
        &["Auto (DirectX)", "DirectX 11", "DirectX 12"]
    } else {
        &["DXMT Metal", "Metal Auto", "Vulkan"]
    };

    let inst_id_auto = inst.id.clone();
    let d_auto = dispatch.clone();
    let inst_auto_on = inst.auto_update_tools;

    let inst_id_fs = inst.id.clone();
    let d_fs = dispatch.clone();
    let opts_fs = opts.clone();

    let inst_id_export = inst.id.clone();
    let inst_name_export = inst.name.clone();

    let inst_id_shortcut = inst.id.clone();

    let inst_id_reset = inst.id.clone();
    let d_reset = dispatch.clone();
    let mut edit_res_w_reset = edit_res_w;
    let mut edit_res_h_reset = edit_res_h;
    let mut edit_env_reset = edit_launch_env;
    let mut edit_args_reset = edit_launch_args;
    let mut edit_srv_reset = edit_srv;

    let inst_id_overrides = inst.id.clone();
    let d_overrides = dispatch.clone();

    let com_folder = resolve_bedrock_folder(Some("com.mojang"));
    let options_folder = bedrock_options_txt_paths()
        .into_iter()
        .next()
        .and_then(|p| p.parent().map(PathBuf::from))
        .or_else(|| com_folder.clone());

    ScrollArea::new()
        .width(Size::fill())
        .height(Size::fill())
        .scrollbar_gutter(true)
        .child(
            rect()
                .vertical()
                .width(Size::fill())
                .spacing(4.)
        .child(section_header("Instance"))
        .child(
            rect()
                .vertical()
                .padding(Gaps::new_all(18.))
                .spacing(16.)
                .corner_radius(rounded(12.))
                .background(colors::page_elevated())
                .border(border_all_color(1., colors::component_border()))
                .child(details_body(
                    details,
                    format!("{selected_ver} Bedrock"),
                    existing_cover,
                    ver_art,
                    name_problem,
                    Some(MAX_NAME_CHARS),
                ))
                .child(
                    label()
                        .text(format!("Bedrock Version: {}", *edit_ver.read()))
                        .font_size(text_size(12.))
                        .color(colors::fg_secondary()),
                )
                .child(fixed_grid(
                    picks
                        .into_iter()
                        .map(|v| {
                            let active = *edit_ver.read() == v;
                            let vc = v.clone();
                            Button::new()
                                .secondary()
                                .width(Size::fill())
                                .on_press(move |_| edit_ver.set(vc.clone()))
                                .text(if active { format!("✓ {v}") } else { v })
                                .into_element()
                        })
                        .collect(),
                    3,
                    34.,
                    6.,
                ))
                .child(
                    Button::new()
                        .primary()
                        .enabled(can_save)
                        .on_press(move |_| {
                            let srv = edit_srv.read().trim().to_string();
                            let cover_change = if *details.cover_cleared.read() {
                                Some(None)
                            } else {
                                details.cover.read().clone().map(Some)
                            };
                            d_save.update_bedrock_instance_detailed(
                                inst_id.clone(),
                                Some(details.effective_name(&format!(
                                    "{} Bedrock",
                                    *edit_ver.read()
                                ))),
                                Some(edit_ver.read().clone()),
                                Some(if srv.is_empty() { None } else { Some(srv) }),
                                Some(details.description_value()),
                                Some(details.tags.read().clone()),
                                cover_change,
                                Some(edit_folder.read().clone()),
                            );
                            notice.set(Some("Saved Bedrock instance details and version!".into()));
                        })
                        .text("Save Instance Details"),
                ),
        )
        .child(settings_row(
            IconType::RefreshCw01,
            "Check for updates",
            "Refresh available Bedrock GDK catalog versions and verify Gala Client tools.",
            Button::new()
                .small()
                .secondary()
                .on_press(move |_| {
                    spawn(async move {
                        let vers = tokio::spawn(async { list_available_versions().await })
                            .await
                            .ok()
                            .and_then(|r| r.ok())
                            .unwrap_or_default();
                        if !vers.is_empty() {
                            avail_versions.set(vers.into_iter().map(|v| v.version).collect());
                        }
                        let msg = tokio::spawn(async { repatch_gala_bedrock_client().await })
                            .await
                            .ok()
                            .and_then(|r| r.ok())
                            .unwrap_or_else(|| "Checked Bedrock catalog & tools.".into());
                        notice.set(Some(msg));
                    });
                })
                .text("Check now"),
        ))
        .child(settings_row(
            IconType::Folder,
            "Files location",
            format!(
                "Mode: {} · Shared shares packs/worlds across Bedrock instances.",
                *edit_folder.read()
            ),
            rect()
                .horizontal()
                .spacing(6.)
                .cross_align(Alignment::Center)
                .children(["Shared", "Dedicated"].map(|mode| {
                    let active = *edit_folder.read() == mode;
                    let inst_f = inst.id.clone();
                    let d_f = dispatch.clone();
                    Button::new()
                        .small()
                        .secondary()
                        .on_press(move |_| {
                            edit_folder.set(mode.to_string());
                            d_f.update_bedrock_instance_detailed(
                                inst_f.clone(),
                                None,
                                None,
                                None,
                                None,
                                None,
                                None,
                                Some(mode.to_string()),
                            );
                            notice.set(Some(format!("Folder mode set to {mode}.")));
                        })
                        .text(if active {
                            format!("✓ {mode}")
                        } else {
                            mode.to_string()
                        })
                        .into_element()
                }))
                .maybe_child(com_folder.map(|p| sized_open_folder_button(p, 16.))),
        ))
        .child(section_header("Sharing"))
        .child(settings_row(
            IconType::Download01,
            "Export instance",
            "Package instance settings, options.txt, resource/behavior packs, and worlds into a .zip archive.",
            Button::new()
                .small()
                .secondary()
                .on_press(move |_| {
                    let iid = inst_id_export.clone();
                    let safe: String = inst_name_export
                        .chars()
                        .map(|c| {
                            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                                c
                            } else {
                                '-'
                            }
                        })
                        .collect();
                    spawn(async move {
                        let Some(file) = rfd::AsyncFileDialog::new()
                            .set_title("Export Bedrock Instance")
                            .set_file_name(format!("{safe}-bedrock.zip"))
                            .add_filter("Zip Archive", &["zip"])
                            .save_file()
                            .await
                        else {
                            return;
                        };
                        let dest = file.path().to_path_buf();
                        let res = tokio::spawn(async move { export_bedrock_instance(&iid, &dest).await })
                            .await
                            .ok();
                        match res {
                            Some(Ok(path)) => {
                                notice.set(Some(format!("Exported Bedrock archive to {}", path.display())));
                            }
                            Some(Err(err)) => notice.set(Some(format!("Export failed: {err}"))),
                            None => notice.set(Some("Export task cancelled.".into())),
                        }
                    });
                })
                .text("Export .zip"),
        ))
        .child(section_header("Content"))
        .child(settings_row(
            IconType::DownloadCloud02,
            "Auto-update Gala Client tools",
            "Automatically verify and fetch the latest Gala.Bedrock.Client.dll and injector before launching.",
            toggle_controlled(
                inst_auto_on,
                (move |()| {
                    let next = !inst_auto_on;
                    d_auto.update_bedrock_instance_settings(
                        inst_id_auto.clone(),
                        BedrockInstanceSettingsUpdate {
                            auto_update_tools: Some(next),
                            ..Default::default()
                        },
                    );
                    notice.set(Some(format!(
                        "Auto-update Gala Client tools {}",
                        if next { "enabled" } else { "disabled" }
                    )));
                })
                .into(),
            ),
        ))
        .child(settings_row(
            IconType::Copy01,
            "Migrate packs & worlds",
            "Copy missing resource packs, addons, skin packs, and worlds from legacy Bedrock folders.",
            Button::new()
                .small()
                .secondary()
                .on_press(move |_| {
                    match migrate_bedrock_content() {
                        Ok(msg) => notice.set(Some(msg)),
                        Err(err) => notice.set(Some(format!("Migration failed: {err}"))),
                    }
                })
                .text("Migrate content"),
        ))
        .child(section_header("Shortcut"))
        .child(settings_row(
            IconType::Rocket02,
            "Create Desktop shortcut",
            if cfg!(target_os = "macos") {
                "Create a launch shortcut (.command) for Gala Bedrock on your Desktop."
            } else {
                "Create a Desktop shortcut (.lnk) for Gala Bedrock."
            },
            Button::new()
                .small()
                .secondary()
                .on_press(move |_| {
                    match create_bedrock_shortcut(&inst_id_shortcut) {
                        Ok(p) => notice.set(Some(format!("Created shortcut at {}", p.display()))),
                        Err(err) => notice.set(Some(format!("Shortcut error: {err}"))),
                    }
                })
                .text("Create shortcut"),
        ))
        .child(section_header("Game"))
        .child(settings_row(
            IconType::LayoutTop,
            "Force fullscreen",
            "Launch Minecraft Bedrock fullscreen (syncs instance profile & options.txt).",
            toggle_controlled(
                effective_fullscreen,
                (move |()| {
                    let next = !effective_fullscreen;
                    let mut updated = opts_fs.clone();
                    updated.fullscreen = next;
                    game_options.set(updated.clone());
                    let _ = write_bedrock_game_options(&updated);
                    d_fs.update_bedrock_instance_settings(
                        inst_id_fs.clone(),
                        BedrockInstanceSettingsUpdate {
                            fullscreen: Some(Some(next)),
                            ..Default::default()
                        },
                    );
                    notice.set(Some(format!(
                        "Fullscreen {}",
                        if next { "enabled" } else { "disabled" }
                    )));
                })
                .into(),
            ),
        ))
        .child(settings_row(
            IconType::Sliders04,
            "Framerate limit",
            if effective_fps == 0 {
                "Unlimited FPS (updates DXMT & options.txt).".to_string()
            } else {
                format!("Capped at {effective_fps} FPS (updates DXMT & options.txt).")
            },
            rect()
                .horizontal()
                .spacing(6.)
                .children([60u32, 120, 144, 240, 0].into_iter().map(|cap| {
                    let active = effective_fps == cap;
                    let iid = inst.id.clone();
                    let d = dispatch.clone();
                    let o = opts.clone();
                    Button::new()
                        .small()
                        .secondary()
                        .on_press(move |_| {
                            let mut next = o.clone();
                            next.max_framerate = cap;
                            game_options.set(next.clone());
                            let _ = write_bedrock_game_options(&next);
                            d.update_bedrock_instance_settings(
                                iid.clone(),
                                BedrockInstanceSettingsUpdate {
                                    fps_cap: Some(Some(cap)),
                                    ..Default::default()
                                },
                            );
                            notice.set(Some(if cap == 0 {
                                "FPS cap set to Unlimited.".into()
                            } else {
                                format!("FPS cap set to {cap} FPS.")
                            }));
                        })
                        .text(if cap == 0 {
                            if active { "✓ Unlim".into() } else { "Unlim".into() }
                        } else if active {
                            format!("✓ {cap}")
                        } else {
                            format!("{cap}")
                        })
                        .into_element()
                })),
        ))
        .child(settings_row(
            IconType::Maximize01,
            "Render distance",
            format!("{} chunks written to Bedrock options.txt.", opts.render_distance_chunks),
            rect()
                .horizontal()
                .spacing(6.)
                .children([8u32, 12, 16, 24, 32].into_iter().map(|chunks| {
                    let active = opts.render_distance_chunks == chunks;
                    let o = opts.clone();
                    Button::new()
                        .small()
                        .secondary()
                        .on_press(move |_| {
                            let mut next = o.clone();
                            next.render_distance_chunks = chunks;
                            game_options.set(next.clone());
                            let msg = match write_bedrock_game_options(&next) {
                                Ok(()) => format!("Render distance saved ({chunks} chunks)."),
                                Err(e) => e,
                            };
                            notice.set(Some(msg));
                        })
                        .text(if active {
                            format!("✓ {chunks}")
                        } else {
                            format!("{chunks}")
                        })
                        .into_element()
                })),
        ))
        .child(settings_row(
            IconType::PaintPour,
            "Video toggles (VSync / Smooth Lighting / Skies)",
            format!(
                "VSync: {} · Smooth: {} · Skies: {}",
                if opts.vsync { "On" } else { "Off" },
                if opts.smooth_lighting { "On" } else { "Off" },
                if opts.fancy_skies { "On" } else { "Off" }
            ),
            rect()
                .horizontal()
                .spacing(6.)
                .child({
                    let o = opts.clone();
                    Button::new()
                        .small()
                        .secondary()
                        .on_press(move |_| {
                            let mut next = o.clone();
                            next.vsync = !next.vsync;
                            game_options.set(next.clone());
                            let _ = write_bedrock_game_options(&next);
                            notice.set(Some(format!(
                                "VSync {}",
                                if next.vsync { "enabled" } else { "disabled" }
                            )));
                        })
                        .text(if opts.vsync { "✓ VSync" } else { "VSync" })
                })
                .child({
                    let o = opts.clone();
                    Button::new()
                        .small()
                        .secondary()
                        .on_press(move |_| {
                            let mut next = o.clone();
                            next.smooth_lighting = !next.smooth_lighting;
                            game_options.set(next.clone());
                            let _ = write_bedrock_game_options(&next);
                        })
                        .text(if opts.smooth_lighting {
                            "✓ Smooth Light"
                        } else {
                            "Smooth Light"
                        })
                })
                .child({
                    let o = opts.clone();
                    Button::new()
                        .small()
                        .secondary()
                        .on_press(move |_| {
                            let mut next = o.clone();
                            next.fancy_skies = !next.fancy_skies;
                            game_options.set(next.clone());
                            let _ = write_bedrock_game_options(&next);
                        })
                        .text(if opts.fancy_skies {
                            "✓ Fancy Skies"
                        } else {
                            "Fancy Skies"
                        })
                }),
        ))
        .child(settings_row(
            IconType::Sliders04,
            "Graphics backend",
            if cfg!(target_os = "windows") {
                "Select preferred Windows DirectX rendering pipeline."
            } else {
                "Select macOS Metal / DXMT translation profile."
            },
            rect()
                .horizontal()
                .spacing(6.)
                .children(backend_choices.iter().copied().map(|choice| {
                    let active = current_backend == choice;
                    let iid = inst.id.clone();
                    let d = dispatch.clone();
                    Button::new()
                        .small()
                        .secondary()
                        .on_press(move |_| {
                            d.update_bedrock_instance_settings(
                                iid.clone(),
                                BedrockInstanceSettingsUpdate {
                                    graphics_backend: Some(Some(choice.to_string())),
                                    ..Default::default()
                                },
                            );
                            notice.set(Some(format!("Graphics backend set to {choice}.")));
                        })
                        .text(if active {
                            format!("✓ {choice}")
                        } else {
                            choice.to_string()
                        })
                        .into_element()
                })),
        ))
        .child(settings_row(
            IconType::Pencil01,
            "Game options file (options.txt)",
            "Open the minecraftpe folder containing Bedrock's options.txt.",
            rect()
                .horizontal()
                .spacing(6.)
                .maybe_child(options_folder.map(|p| sized_open_folder_button(p, 16.))),
        ))
        .child(
            rect()
                .vertical()
                .padding(Gaps::new_all(18.))
                .spacing(12.)
                .corner_radius(rounded(12.))
                .background(colors::page_elevated())
                .border(border_all_color(1., colors::component_border()))
                .child(
                    label()
                        .text("WINDOW, SERVER & LAUNCH OVERRIDES")
                        .font_size(text_size(11.))
                        .font_weight(FontWeight::BOLD)
                        .color(colors::fg_secondary()),
                )
                .child(
                    rect()
                        .horizontal()
                        .spacing(8.)
                        .cross_align(Alignment::Center)
                        .child(
                            TextInput::new(edit_res_w)
                                .width(Size::px(110.))
                                .placeholder("Width (e.g. 1280)"),
                        )
                        .child(
                            label()
                                .text("×")
                                .font_size(text_size(14.))
                                .color(colors::fg_secondary()),
                        )
                        .child(
                            TextInput::new(edit_res_h)
                                .width(Size::px(110.))
                                .placeholder("Height (e.g. 720)"),
                        )
                        .child(
                            TextInput::new(edit_srv)
                                .width(Size::flex(1.))
                                .placeholder("Optional Auto-Join Server Address (e.g. play.example.net)"),
                        ),
                )
                .child(
                    TextInput::new(edit_launch_args)
                        .width(Size::fill())
                        .placeholder("Extra launch arguments (optional)"),
                )
                .child(
                    TextInput::new(edit_launch_env)
                        .width(Size::fill())
                        .placeholder("Custom environment variables (e.g. KEY=VALUE)"),
                )
                .child(
                    Button::new()
                        .primary()
                        .on_press(move |_| {
                            let w = edit_res_w.read().trim().parse::<u32>().ok().filter(|&v| v > 0);
                            let h = edit_res_h.read().trim().parse::<u32>().ok().filter(|&v| v > 0);
                            let srv = edit_srv.read().trim().to_string();
                            let args = edit_launch_args.read().trim().to_string();
                            let env = edit_launch_env.read().trim().to_string();
                            d_overrides.update_bedrock_instance_settings(
                                inst_id_overrides.clone(),
                                BedrockInstanceSettingsUpdate {
                                    server_address: Some((!srv.is_empty()).then_some(srv)),
                                    resolution_w: Some(w),
                                    resolution_h: Some(h),
                                    launch_args: Some((!args.is_empty()).then_some(args)),
                                    launch_env: Some((!env.is_empty()).then_some(env)),
                                    ..Default::default()
                                },
                            );
                            notice.set(Some("Saved Bedrock window, server & launch overrides!".into()));
                        })
                        .text("Save Game & Launch Overrides"),
                ),
        )
        .child(section_header(if cfg!(target_os = "windows") {
            "Client & Windows Runtime"
        } else {
            "Client & Wine Runtime"
        }))
        .child(settings_row(
            IconType::ClipboardCheck,
            "Runtime & Gala Client injection",
            format!(
                "{} ({}) · Exclusive Gala.Bedrock.Client.dll injection",
                wine.name,
                if wine.detected {
                    "Ready"
                } else {
                    "Auto-download on Launch"
                }
            ),
            Button::new()
                .small()
                .secondary()
                .on_press(move |_| {
                    spawn(async move {
                        let msg = tokio::spawn(async { repatch_gala_bedrock_client().await })
                            .await
                            .ok()
                            .and_then(|r| r.ok())
                            .unwrap_or_else(|| "Verified & re-patched Gala Client DLL.".into());
                        notice.set(Some(msg));
                    });
                })
                .text("Verify & Re-patch DLL"),
        ))
        .child(section_header("Repair"))
        .child(settings_row(
            IconType::RefreshCw01,
            if cfg!(target_os = "windows") {
                "Verify & repair client files"
            } else {
                "Repair Wine prefix & WinRT shims"
            },
            if cfg!(target_os = "windows") {
                "Re-download, verify, and re-patch Gala.Bedrock.Client.dll, injector.exe, and Gala assets."
            } else {
                "Repair Wine system32 shims, re-import WinRT/GameInput registry keys for all versions, and re-patch Gala Client."
            },
            Button::new()
                .small()
                .secondary()
                .on_press(move |_| {
                    spawn(async move {
                        let res = tokio::spawn(async { repair_bedrock_runtime().await })
                            .await
                            .ok();
                        match res {
                            Some(Ok(msg)) => notice.set(Some(msg)),
                            Some(Err(err)) => notice.set(Some(format!("Repair failed: {err}"))),
                            None => notice.set(Some("Repair task failed.".into())),
                        }
                    });
                })
                .text("Repair now"),
        ))
        .child(settings_row(
            IconType::Trash01,
            "Clear graphics & shader cache",
            "Delete cached DXMT / DirectX shader caches if you experience rendering artifacts.",
            Button::new()
                .small()
                .secondary()
                .on_press(move |_| {
                    match clear_bedrock_shader_cache() {
                        Ok(msg) => notice.set(Some(msg)),
                        Err(err) => notice.set(Some(format!("Cache cleanup failed: {err}"))),
                    }
                })
                .text("Clear cache"),
        ))
        .child(settings_row_danger(
            IconType::RefreshCcw02,
            "Reset instance settings",
            "Restore default Bedrock video options, FPS cap, backend, and launch arguments without deleting worlds or packs.",
            Button::new()
                .small()
                .danger()
                .on_press(move |_| {
                    d_reset.reset_bedrock_instance_settings(inst_id_reset.clone());
                    game_options.set(BedrockGameOptions::default());
                    edit_res_w_reset.set(String::new());
                    edit_res_h_reset.set(String::new());
                    edit_env_reset.set(String::new());
                    edit_args_reset.set(String::new());
                    edit_srv_reset.set(String::new());
                    notice.set(Some("Reset Bedrock instance settings and video options to defaults.".into()));
                })
                .text("Reset settings"),
        ))
        .maybe_child(can_delete.then(|| {
            let del_id = inst.id.clone();
            settings_row_danger(
                IconType::Trash01,
                "Delete instance",
                "Remove this custom Bedrock instance from Gala Client.",
                Button::new()
                    .small()
                    .danger()
                    .on_press(move |_| {
                        d_del.delete_bedrock_instance(del_id.clone());
                        let _ = RouterContext::get().replace(Route::Clusters {});
                    })
                    .text("Delete"),
            )
            .into_element()
        }))
        )
        .into_element()
}

#[allow(clippy::too_many_arguments)]
fn render_live_log_tab(
    active: bool,
    live_lines: State<Arc<Vec<Arc<str>>>>,
    filter: Rc<RefCell<LiveLogFilter>>,
    mut search: State<String>,
    mut level: State<LevelFilter>,
    confirm: State<Option<Confirm>>,
    output_path: Option<PathBuf>,
    search_id: AccessibilityId,
) -> Element {
    if !active {
        *filter.borrow_mut() = LiveLogFilter::new();
        return not_running();
    }

    let lines = live_lines.read().clone();
    let has_log = !lines.is_empty();
    let (visible, numbers) = filter
        .borrow_mut()
        .update(&lines, &search.read(), *level.read());
    let on_jump = numbers.is_some().then(|| {
        EventHandler::from(move |()| {
            search.set(String::new());
            level.set(LevelFilter::All);
        })
    });

    LogViewer::new(t("oneclient.cluster.process_logs.title"), visible)
        .numbers(numbers)
        .on_jump(on_jump)
        .streaming(true)
        .actions(viewer_controls(
            search,
            level,
            confirm,
            has_log,
            output_path.filter(|_| has_log),
            search_id,
        ))
        .into_element()
}
