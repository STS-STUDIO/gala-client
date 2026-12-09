use freya::animation::*;
use freya::prelude::*;
use freya::router::RouterContext;

use crate::components::{Button, Icon, IconType, LobbyHeroChip};
use oneclient_common::parse_mc_version;
use oneclient_core::clusters::ClusterKind;

use crate::hooks::{
    GameEdition, settled_or_loading, use_active_cluster_id, use_bedrock_hub, use_clusters,
    use_dispatch, use_edition, use_game_snapshot, use_launcher, use_version_metadata,
};
use crate::i18n::t;
use crate::routes::Route;
use crate::theme::{colors, text_size};
use crate::utils::sort_clusters_for_home;
use crate::view::app::{launch_button_state, launch_syncing, shared_dir_taken};

#[derive(PartialEq)]
pub struct ActiveClusterPanel;

impl Component for ActiveClusterPanel {
    fn render(&self) -> impl IntoElement {
        if use_edition() == GameEdition::Bedrock {
            BedrockHeroPanel.into_element()
        } else {
            JavaHeroPanel.into_element()
        }
    }
}

#[derive(PartialEq)]
struct JavaHeroPanel;

impl Component for JavaHeroPanel {
    fn render(&self) -> impl IntoElement {
        let clusters_query = use_clusters();
        let mut active_id = use_active_cluster_id();
        let dispatch = use_dispatch();
        let game = use_game_snapshot();
        let launcher = use_launcher();

        let clusters = settled_or_loading(&clusters_query).unwrap_or_default();

        let sorted = sort_clusters_for_home(clusters);

        if active_id.read().is_none()
            && let Some(first) = sorted.first()
        {
            *active_id.write() = Some(first.id);
        }

        let active = active_id
            .read()
            .and_then(|id| sorted.iter().find(|c| c.id == id).cloned())
            .or_else(|| sorted.first().cloned());

        let dep = active.as_ref().map(|c| c.id);
        let intro = use_animation_with_dependencies(&dep, |conf, _| {
            conf.on_creation(OnCreation::Run);
            conf.on_change(OnChange::Rerun);
            AnimNum::new(0., 1.)
                .time(440)
                .ease(Ease::Out)
                .function(Function::Cubic)
        });
        let p = intro.get().value();
        let slide_x = (p - 1.0) * 48.0;

        let parsed = active
            .as_ref()
            .and_then(|c| parse_mc_version(&c.mc_version));
        let metadata = use_version_metadata(
            parsed.as_ref().map(|p| p.major),
            parsed.and_then(|p| p.key()),
            active.as_ref().map(|c| c.mc_loader),
        );

        let Some(cluster) = active else {
            return rect()
                .vertical()
                .width(Size::fill())
                .main_align(Alignment::Center)
                .child(
                    label()
                        .text(t("oneclient.components.active_cluster_panel.empty"))
                        .font_size(text_size(24.))
                        .color(colors::on_art_secondary()),
                )
                .child(LobbyHeroChip)
                .into_element();
        };

        let version = cluster.default_name();
        let (title, subtitle) = if cluster.user_created && cluster.kind != ClusterKind::OneClient {
            (cluster.name.clone(), version)
        } else {
            let mut parts = vec!["Gala Client".to_string()];
            let title = if cluster.has_own_name() {
                parts.push(version);
                cluster.name.clone()
            } else {
                version
            };
            parts.extend(metadata.map(|m| m.name.clone()));
            (title, parts.join(" · "))
        };
        let cluster_id = cluster.id;
        let syncing = launch_syncing(&launcher, cluster.uses_bundles());
        let shared_dir_taken = shared_dir_taken(&game, &sorted, cluster_id);

        rect()
            .vertical()
            .width(Size::fill())
            .main_align(Alignment::Center)
            .cross_align(Alignment::Start)
            .offset_x(slide_x)
            .opacity(p)
            .child(
                label()
                    .text(title)
                    .width(Size::fill())
                    .max_lines(1)
                    .text_overflow(TextOverflow::Ellipsis)
                    .font_size(text_size(56.))
                    .line_height(1.1)
                    .font_weight(FontWeight::BOLD)
                    .color(colors::on_art()),
            )
            .child(
                label()
                    .text(subtitle)
                    .font_size(text_size(16.))
                    .font_weight(FontWeight::SEMI_BOLD)
                    .color(colors::on_art_secondary()),
            )
            .child(
                rect()
                    .horizontal()
                    .spacing(8.)
                    .cross_align(Alignment::Center)
                    .margin(Gaps::new(8., 0., 0., 0.))
                    .child(launch_button(
                        cluster_id,
                        dispatch,
                        launch_button_state(&game, cluster_id, syncing, shared_dir_taken),
                    ))
                    .child(cluster_settings_button(cluster_id))
                    .child(crate::components::GalaProfilePill { over_art: true }),
            )
            .child(LobbyHeroChip)
            .into_element()
    }
}

fn launch_button(
    cluster_id: i64,
    dispatch: crate::Actions,
    state: (&'static str, bool),
) -> impl IntoElement {
    let (label, enabled) = state;
    Button::new()
        .primary()
        .medium()
        .font_size(text_size(16.))
        .font_weight(FontWeight::from(450))
        .enabled(enabled)
        .padding(Gaps::new_symmetric(8., 24.))
        .on_press(move |_| {
            if enabled {
                dispatch.launch_cluster(cluster_id);
            }
        })
        .text(label)
}

fn cluster_settings_button(cluster_id: i64) -> impl IntoElement {
    Button::new()
        .ghost()
        .icon()
        .foreground(colors::on_art())
        .tooltip(t("oneclient.components.active_cluster_panel.settings"))
        .on_press(move |_| {
            let _ = RouterContext::get().push(Route::ClusterOverview { cluster_id });
        })
        .child(Icon::new(IconType::Settings04).size(20.))
}

#[derive(PartialEq)]
struct BedrockHeroPanel;

impl Component for BedrockHeroPanel {
    fn render(&self) -> impl IntoElement {
        let bedrock = use_bedrock_hub();
        let dispatch = use_dispatch();
        let active = bedrock
            .instances
            .iter()
            .find(|i| i.id == bedrock.active_id)
            .or_else(|| bedrock.instances.first())
            .cloned();

        let dep = active.as_ref().map(|i| i.id.clone()).unwrap_or_default();
        let intro = use_animation_with_dependencies(&dep, |conf, _| {
            conf.on_creation(OnCreation::Run);
            conf.on_change(OnChange::Rerun);
            AnimNum::new(0., 1.)
                .time(440)
                .ease(Ease::Out)
                .function(Function::Cubic)
        });
        let p = intro.get().value();
        let slide_x = (p - 1.0) * 48.0;

        let Some(inst) = active else {
            return rect()
                .vertical()
                .width(Size::fill())
                .main_align(Alignment::Center)
                .child(
                    label()
                        .text("No Bedrock version selected")
                        .font_size(text_size(24.))
                        .color(colors::on_art_secondary()),
                )
                .into_element();
        };

        let status = bedrock.status;
    let ver = inst.version.clone();
    let settings_id = inst.id.clone();
    let busy = status.busy;
    let running = status.running;
    let btn_label = if busy {
        format!("{} {}%", if status.stage == "downloading" { "Downloading" } else { "Preparing" }, status.percent)
    } else if running {
        t("oneclient.bedrock.actions.running").to_string()
    } else if inst.installed {
        t("oneclient.bedrock.actions.launch").to_string()
    } else {
        t("oneclient.bedrock.actions.install_launch").to_string()
    };

    let dispatch_launch = dispatch.clone();
    let dispatch_stop = dispatch.clone();

    rect()
        .vertical()
        .width(Size::fill())
        .main_align(Alignment::Center)
        .cross_align(Alignment::Start)
        .offset_x(slide_x)
        .opacity(p)
        .child(
            label()
                .text(inst.name)
                .width(Size::fill())
                .max_lines(1)
                .text_overflow(TextOverflow::Ellipsis)
                .font_size(text_size(56.))
                .line_height(1.1)
                .font_weight(FontWeight::BOLD)
                .color(colors::on_art()),
        )
        .child(
            label()
                .text(format!("{} · {}", inst.subtitle, inst.version))
                .font_size(text_size(16.))
                .font_weight(FontWeight::SEMI_BOLD)
                .color(colors::on_art_secondary()),
        )
        .child(
            rect()
                .horizontal()
                .spacing(8.)
                .cross_align(Alignment::Center)
                .margin(Gaps::new(8., 0., 0., 0.))
                .child(
                    Button::new()
                        .primary()
                        .medium()
                        .font_size(text_size(16.))
                        .font_weight(FontWeight::from(450))
                        .enabled(!busy && !running)
                        .padding(Gaps::new_symmetric(8., 24.))
                        .on_press(move |_| {
                            if !busy && !running {
                                dispatch_launch.launch_bedrock(ver.clone());
                            }
                        })
                        .text(btn_label),
                )
                .maybe_child(running.then(|| {
                    Button::new()
                        .secondary()
                        .medium()
                        .on_press(move |_| {
                            dispatch_stop.stop_bedrock();
                        })
                        .text(t("oneclient.bedrock.actions.stop"))
                }))
                .child(
                    Button::new()
                        .ghost()
                        .icon()
                        .foreground(colors::on_art())
                        .tooltip("Bedrock Instance Settings & Packs")
                        .on_press(move |_| {
                            let _ = RouterContext::get().push(Route::BedrockCluster {
                                instance_id: settings_id.clone(),
                                tab: "overview".to_string(),
                            });
                        })
                        .child(Icon::new(IconType::Settings04).size(20.)),
                )
                .child(crate::components::GalaProfilePill { over_art: true }),
        )
        .maybe_child(busy.then(|| {
            label()
                .text(status.message.clone())
                .margin(Gaps::new(6., 0., 0., 0.))
                .font_size(text_size(13.))
                .color(colors::on_art_secondary())
        }))
        .maybe_child(status.error.clone().map(|err| {
            label()
                .text(err)
                .margin(Gaps::new(6., 0., 0., 0.))
                .font_size(text_size(13.))
                .color(colors::danger())
        }))
        .into_element()
    }
}
