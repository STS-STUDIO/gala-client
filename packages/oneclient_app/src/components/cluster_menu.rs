use freya::prelude::*;
use freya::router::RouterContext;
use oneclient_core::clusters::Cluster;

use crate::components::{ContextMenu, IconType};
use crate::hooks::{modpack_job_running, use_game_snapshot};
use crate::i18n::t;
use crate::routes::Route;
use crate::view::app::DeleteInstanceModal;

#[derive(Clone, PartialEq)]
pub struct ClusterMenuTarget {
    pub cluster_id: i64,
    pub title: String,
    pub mod_tabs: bool,
    pub deletable: bool,
}

impl ClusterMenuTarget {
    pub fn for_cluster(cluster: &Cluster, deletable: bool) -> Self {
        Self {
            cluster_id: cluster.id,
            title: cluster_title(cluster),
            mod_tabs: !cluster.lacks_mod_loader(),
            deletable: deletable && cluster.user_created,
        }
    }
}

pub fn cluster_title(cluster: &Cluster) -> String {
    cluster.name.clone()
}

pub(crate) fn cluster_menu_entries(cluster_id: i64) -> [(IconType, &'static str, Route); 7] {
    [
        (
            IconType::InfoCircle,
            t("oneclient.components.cluster_menu.overview"),
            Route::ClusterOverview { cluster_id },
        ),
        (
            IconType::Terminal,
            t("oneclient.components.cluster_menu.logs"),
            Route::ClusterLogs { cluster_id },
        ),
        (
            IconType::Eye,
            t("oneclient.components.cluster_menu.screenshots"),
            Route::ClusterScreenshots { cluster_id },
        ),
        (
            IconType::CodeSnippet02,
            t("oneclient.components.cluster_menu.mods"),
            Route::ClusterMods { cluster_id },
        ),
        (
            IconType::PaintPour,
            t("oneclient.components.cluster_menu.shaders"),
            Route::ClusterShaders { cluster_id },
        ),
        (
            IconType::Colors,
            t("oneclient.components.cluster_menu.textures"),
            Route::ClusterTextures { cluster_id },
        ),
        (
            IconType::Settings01,
            t("oneclient.components.cluster_menu.settings"),
            Route::ClusterSettings { cluster_id },
        ),
    ]
}

pub(crate) fn shows_entry(route: &Route, mod_tabs: bool) -> bool {
    mod_tabs
        || !matches!(
            route,
            Route::ClusterMods { .. } | Route::ClusterShaders { .. }
        )
}

pub(crate) fn open_menu_at(
    mut position: State<Option<(f32, f32)>>,
) -> impl FnMut(Event<PressEventData>) {
    move |e: Event<PressEventData>| {
        if let PressEventData::Mouse(m) = e.data() {
            position.set(Some((
                m.global_location.x as f32,
                m.global_location.y as f32,
            )));
        }
    }
}

#[derive(PartialEq)]
pub struct ClusterContextMenu {
    pub target: ClusterMenuTarget,
    pub position: State<Option<(f32, f32)>>,
}

impl Component for ClusterContextMenu {
    fn render(&self) -> impl IntoElement {
        let game = use_game_snapshot();
        let mut deleting = use_state(|| false);
        let mut position = self.position;
        let target = self.target.clone();
        let cluster_id = target.cluster_id;
        let can_delete =
            target.deletable && !game.is_running(cluster_id) && !modpack_job_running(cluster_id);

        let menu = (*position.read()).map(|(x, y)| {
            let mut context = ContextMenu::new(x, y)
                .title(target.title.clone())
                .on_close(move |_| position.set(None));
            for (icon, label, route) in cluster_menu_entries(cluster_id)
                .into_iter()
                .filter(|(_, _, route)| shows_entry(route, target.mod_tabs))
            {
                context = context.action(icon, label, move |()| {
                    position.set(None);
                    let _ = RouterContext::get().push(route.clone());
                });
            }
            if can_delete {
                context = context.separator().danger_action(
                    IconType::Trash01,
                    t("oneclient.common.delete"),
                    move |()| {
                        position.set(None);
                        deleting.set(true);
                    },
                );
            }
            context.into_element()
        });

        let modal = deleting.read().then(|| {
            DeleteInstanceModal::new(cluster_id, target.title.clone(), move |()| {
                deleting.set(false)
            })
            .stay_on_page()
            .into_element()
        });

        rect().maybe_child(menu).maybe_child(modal)
    }
}

#[derive(Clone, PartialEq)]
pub struct BedrockMenuTarget {
    pub instance_id: String,
    pub version: String,
    pub title: String,
}

pub(crate) fn bedrock_menu_entries(instance_id: &str) -> [(IconType, &'static str, Route); 8] {
    let mk = |tab: &str| Route::BedrockCluster {
        instance_id: instance_id.to_string(),
        tab: tab.to_string(),
    };
    [
        (
            IconType::InfoCircle,
            t("oneclient.bedrock.workspace.overview"),
            mk("overview"),
        ),
        (
            IconType::Terminal,
            t("oneclient.bedrock.workspace.logs"),
            mk("logs"),
        ),
        (
            IconType::Eye,
            t("oneclient.bedrock.workspace.screenshots"),
            mk("screenshots"),
        ),
        (
            IconType::CodeSnippet02,
            t("oneclient.bedrock.workspace.addons"),
            mk("addons"),
        ),
        (
            IconType::PaintPour,
            t("oneclient.bedrock.workspace.shaders"),
            mk("shaders"),
        ),
        (
            IconType::Colors,
            t("oneclient.bedrock.workspace.textures"),
            mk("textures"),
        ),
        (
            IconType::Globe01,
            t("oneclient.bedrock.workspace.worlds"),
            mk("worlds"),
        ),
        (
            IconType::Settings01,
            t("oneclient.bedrock.workspace.settings"),
            mk("settings"),
        ),
    ]
}

#[derive(PartialEq)]
pub struct BedrockContextMenu {
    pub target: BedrockMenuTarget,
    pub position: State<Option<(f32, f32)>>,
}

impl Component for BedrockContextMenu {
    fn render(&self) -> impl IntoElement {
        let mut position = self.position;
        let target = self.target.clone();
        let dispatch = crate::hooks::use_dispatch();

        let menu = (*position.read()).map(|(x, y)| {
            let ver = target.version.clone();
            let d = dispatch.clone();
            let mut context = ContextMenu::new(x, y)
                .title(target.title.clone())
                .on_close(move |_| position.set(None))
                .action(
                    IconType::Play,
                    t("oneclient.bedrock.actions.launch"),
                    move |()| {
                        position.set(None);
                        d.launch_bedrock(ver.clone());
                    },
                )
                .separator();
            for (icon, lbl, route) in bedrock_menu_entries(&target.instance_id) {
                context = context.action(icon, lbl, move |()| {
                    position.set(None);
                    let _ = RouterContext::get().push(route.clone());
                });
            }
            context.into_element()
        });

        rect().maybe_child(menu)
    }
}
